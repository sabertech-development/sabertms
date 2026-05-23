use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};
use std::time::Instant;

pub fn recent_search_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_recent_searches).post(record_recent_search))
        .route("/:id", get(get_recent_search).delete(delete_recent_search))
}

#[derive(Debug, Deserialize)]
pub struct RecentSearchRequest {
    query: String,
    scope: String,
    filters: Option<serde_json::Value>,
    sort: String,
}

#[derive(Debug)]
struct NormalizedRecentSearchRequest {
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    search_key: String,
}

impl RecentSearchRequest {
    fn normalized(self) -> NormalizedRecentSearchRequest {
        let query = self.query.trim().to_string();
        let scope = normalize_scope(&self.scope);
        let filters = self.filters.unwrap_or_else(|| serde_json::json!({}));
        let sort = normalize_sort(&self.sort);
        let search_key = recent_search_key(&query, &scope, &filters, &sort);

        NormalizedRecentSearchRequest {
            query,
            scope,
            filters,
            sort,
            search_key,
        }
    }
}

#[derive(Debug, Serialize)]
struct RecentSearch {
    id: Uuid,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    last_used_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct RecentSearchesResponse {
    searches: Vec<RecentSearch>,
}

#[derive(Debug, FromRow)]
struct RecentSearchRecord {
    id: Uuid,
    user_id: Uuid,
    query: String,
    scope: String,
    filters_json: String,
    sort: String,
    last_used_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl RecentSearchRecord {
    fn into_response(self) -> RecentSearch {
        let filters =
            serde_json::from_str(&self.filters_json).unwrap_or_else(|_| serde_json::json!({}));

        RecentSearch {
            id: self.id,
            query: self.query,
            scope: self.scope,
            filters,
            sort: self.sort,
            last_used_at: self.last_used_at,
            created_at: self.created_at,
        }
    }
}

async fn list_recent_searches(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, RecentSearchRecord>(
        r#"
        select id, user_id, query, scope, filters::text as filters_json, sort, last_used_at, created_at
        from recent_searches
        where user_id = $1
        order by last_used_at desc
        limit 10
        "#,
    )
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(records) => Json(RecentSearchesResponse {
            searches: records
                .into_iter()
                .filter(|record| is_recent_search_owner(record.user_id, user.id))
                .map(RecentSearchRecord::into_response)
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "recent_searches_query_failed",
        ),
    }
}

async fn get_recent_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, RecentSearchRecord>(
        r#"
        select id, user_id, query, scope, filters::text as filters_json, sort, last_used_at, created_at
        from recent_searches
        where id = $1 and user_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record.into_response()).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "recent_search_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "recent_search_query_failed",
        ),
    }
}

async fn record_recent_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RecentSearchRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = request.normalized();

    match sqlx::query_as::<_, RecentSearchRecord>(
        r#"
        insert into recent_searches (id, user_id, query, scope, filters, sort, search_key)
        values ($1, $2, $3, $4, $5::jsonb, $6, $7)
        on conflict (user_id, search_key)
        do update set
            query = excluded.query,
            scope = excluded.scope,
            filters = excluded.filters,
            sort = excluded.sort,
            last_used_at = now()
        returning id, user_id, query, scope, filters::text as filters_json, sort, last_used_at, created_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.sort)
    .bind(request.search_key)
    .fetch_one(db)
    .await
    {
        Ok(record) => {
            write_recent_audit(
                db,
                &user,
                &headers,
                "recent_search_reuse",
                Some(record.id),
                started,
            )
            .await;
            Json(record.into_response()).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "recent_search_record_failed",
        ),
    }
}

async fn write_recent_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    operation: &str,
    record_id: Option<Uuid>,
    started: Instant,
) {
    let event = SearchAuditEvent::new(
        Some(user.id),
        None,
        "recent_searches",
        audit_filters(&[("operation", Some(operation))]),
        1,
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route("POST /api/search/recent")
    .with_operation(operation)
    .with_record(
        Some("recent_search"),
        record_id.as_ref().map(|id| id.to_string()).as_deref(),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref());

    let _ = write_search_audit(db, event).await;
}

async fn delete_recent_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_search_read_permission(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query(
        r#"
        delete from recent_searches
        where id = $1 and user_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .execute(db)
    .await
    {
        Ok(result) if result.rows_affected() > 0 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => api_error(StatusCode::NOT_FOUND, "recent_search_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "recent_search_delete_failed",
        ),
    }
}

fn is_recent_search_owner(record_user_id: Uuid, user_id: Uuid) -> bool {
    record_user_id == user_id
}

fn has_search_read_permission(user: &AuthUser) -> bool {
    user.permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case("search.read"))
}

fn normalize_scope(raw: &str) -> String {
    match raw.trim() {
        "loads" | "events" | "network" | "customers" | "carriers" | "locations" | "contacts"
        | "documents" | "messages" | "invoices" | "tasks" | "loadboard" => raw.trim().to_string(),
        _ => "all".to_string(),
    }
}

fn normalize_sort(raw: &str) -> String {
    match raw.trim() {
        "updated_asc" | "relevance" | "status" => raw.trim().to_string(),
        _ => "updated_desc".to_string(),
    }
}

fn recent_search_key(query: &str, scope: &str, filters: &serde_json::Value, sort: &str) -> String {
    serde_json::json!({
        "query": query,
        "scope": scope,
        "filters": filters,
        "sort": sort,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    #[test]
    fn ownership_check_only_allows_the_record_owner() {
        let owner = Uuid::new_v4();
        let other_user = Uuid::new_v4();

        assert!(super::is_recent_search_owner(owner, owner));
        assert!(!super::is_recent_search_owner(owner, other_user));
    }

    #[test]
    fn admin_like_users_do_not_bypass_recent_search_ownership() {
        let owner = Uuid::new_v4();
        let admin_like_other_user = Uuid::new_v4();

        assert!(!super::is_recent_search_owner(owner, admin_like_other_user));
    }

    #[test]
    fn recent_searches_require_search_read_permission() {
        assert!(super::has_search_read_permission(&user(vec![
            "search.read"
        ])));
        assert!(super::has_search_read_permission(&user(vec![
            "Search.Read"
        ])));
        assert!(!super::has_search_read_permission(&user(vec![
            "search.loads",
            "search.admin"
        ])));
    }

    #[test]
    fn write_request_normalizes_scope_sort_and_filters() {
        let request = super::RecentSearchRequest {
            query: "  Dallas  ".to_string(),
            scope: "bad-scope".to_string(),
            filters: Some(serde_json::json!({"status":"open","limit":"25"})),
            sort: "bad-sort".to_string(),
        };

        let normalized = request.normalized();

        assert_eq!(normalized.query, "Dallas");
        assert_eq!(normalized.scope, "all");
        assert_eq!(normalized.sort, "updated_desc");
        assert_eq!(normalized.filters["status"], "open");
    }

    #[test]
    fn recent_search_key_changes_with_filters() {
        let first = super::recent_search_key(
            "Dallas",
            "loads",
            &serde_json::json!({"status":"open"}),
            "updated_desc",
        );
        let second = super::recent_search_key(
            "Dallas",
            "loads",
            &serde_json::json!({"status":"covered"}),
            "updated_desc",
        );

        assert_ne!(first, second);
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
