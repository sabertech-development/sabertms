use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{api::auth::api_error, state::AppState};

const MIN_QUERY_LEN: usize = 2;

pub fn search_routes() -> Router<AppState> {
    Router::new().route("/", get(search))
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub scope: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub result_type: String,
    pub status: String,
    pub reference: String,
    pub updated: DateTime<Utc>,
    pub summary: String,
    pub href: String,
}

#[derive(Debug, FromRow)]
struct LoadMatch {
    id: Uuid,
    load_number: String,
    status: String,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct EventMatch {
    id: Uuid,
    load_id: Uuid,
    load_number: String,
    event_type: String,
    created_at: DateTime<Utc>,
}

async fn search(State(state): State<AppState>, Query(query): Query<SearchQuery>) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let Some(term) = normalize_query(query.q.as_deref()) else {
        return Json(Vec::<SearchResult>::new()).into_response();
    };

    let scope = SearchScope::from_raw(query.scope.as_deref());
    let pattern = format!("%{}%", escape_like_pattern(&term));
    let mut results = Vec::new();

    if scope.includes_loads() {
        let loads = sqlx::query_as::<_, LoadMatch>(
            r#"
            select id, load_number, status, updated_at
            from loads
            where load_number ilike $1 escape '\'
               or status ilike $1 escape '\'
            order by updated_at desc
            limit 25
            "#,
        )
        .bind(&pattern)
        .fetch_all(db)
        .await;

        let Ok(loads) = loads else {
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "search_loads_failed");
        };

        results.extend(loads.into_iter().map(load_result));
    }

    if scope.includes_events() {
        let events = sqlx::query_as::<_, EventMatch>(
            r#"
            select load_events.id, load_events.load_id, loads.load_number,
                   load_events.event_type, load_events.created_at
            from load_events
            join loads on loads.id = load_events.load_id
            where load_events.event_type ilike $1 escape '\'
               or load_events.event_data::text ilike $1 escape '\'
               or loads.load_number ilike $1 escape '\'
            order by load_events.created_at desc
            limit 25
            "#,
        )
        .bind(&pattern)
        .fetch_all(db)
        .await;

        let Ok(events) = events else {
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "search_events_failed");
        };

        results.extend(events.into_iter().map(event_result));
    }

    results.sort_by(|left, right| right.updated.cmp(&left.updated));
    results.truncate(50);
    Json(results).into_response()
}

fn load_result(load: LoadMatch) -> SearchResult {
    SearchResult {
        id: load.id.to_string(),
        title: load.load_number.clone(),
        result_type: "Load".to_string(),
        status: load.status.clone(),
        reference: load.load_number,
        updated: load.updated_at,
        summary: "Saber load record".to_string(),
        href: "/loads".to_string(),
    }
}

fn event_result(event: EventMatch) -> SearchResult {
    SearchResult {
        id: event.id.to_string(),
        title: event.event_type.replace('_', " "),
        result_type: "Event".to_string(),
        status: "Audit".to_string(),
        reference: event.load_number,
        updated: event.created_at,
        summary: format!("Load event for {}", event.load_id),
        href: "/audit".to_string(),
    }
}

fn normalize_query(raw: Option<&str>) -> Option<String> {
    let value = raw?.trim();
    (value.chars().count() >= MIN_QUERY_LEN).then(|| value.to_string())
}

fn escape_like_pattern(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SearchScope {
    All,
    Loads,
    Events,
}

impl SearchScope {
    fn from_raw(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            "loads" => Self::Loads,
            "events" | "audit" => Self::Events,
            _ => Self::All,
        }
    }

    fn includes_loads(self) -> bool {
        matches!(self, Self::All | Self::Loads)
    }

    fn includes_events(self) -> bool {
        matches!(self, Self::All | Self::Events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_or_blank_queries_do_not_hit_database() {
        assert_eq!(normalize_query(Some("  ")), None);
        assert_eq!(normalize_query(Some("a")), None);
        assert_eq!(normalize_query(Some("ab")).as_deref(), Some("ab"));
    }

    #[test]
    fn like_patterns_escape_wildcards() {
        assert_eq!(escape_like_pattern("SBR_%"), "SBR\\_\\%");
    }

    #[test]
    fn scopes_define_searched_domains() {
        assert!(SearchScope::from_raw(Some("all")).includes_loads());
        assert!(SearchScope::from_raw(Some("audit")).includes_events());
        assert!(!SearchScope::from_raw(Some("loads")).includes_events());
    }
}
