use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user},
    state::AppState,
};

pub fn search_alert_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_alerts).post(create_alert))
        .route("/:id", put(update_alert).delete(delete_alert))
        .route("/:id/test", post(test_alert))
}

#[derive(Debug, Deserialize)]
struct SearchAlertRequest {
    name: String,
    query: String,
    scope: String,
    filters: Option<serde_json::Value>,
    enabled: bool,
}

#[derive(Debug)]
struct NormalizedAlertRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
}

impl SearchAlertRequest {
    fn normalized(self) -> Result<NormalizedAlertRequest, &'static str> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err("invalid_alert_name");
        }

        Ok(NormalizedAlertRequest {
            name,
            query: self.query.trim().to_string(),
            scope: normalize_scope(&self.scope),
            filters: self.filters.unwrap_or_else(|| serde_json::json!({})),
            enabled: self.enabled,
        })
    }
}

#[derive(Debug, Serialize)]
struct SearchAlert {
    id: Uuid,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
    last_checked_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct SearchAlertsResponse {
    alerts: Vec<SearchAlert>,
}

#[derive(Debug, Serialize)]
struct SearchAlertTestResponse {
    alert_id: Uuid,
    matched_count: usize,
    checked_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct SearchAlertRecord {
    id: Uuid,
    user_id: Uuid,
    name: String,
    query: String,
    scope: String,
    filters_json: String,
    enabled: bool,
    last_checked_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl SearchAlertRecord {
    fn into_response(self) -> SearchAlert {
        let filters =
            serde_json::from_str(&self.filters_json).unwrap_or_else(|_| serde_json::json!({}));

        SearchAlert {
            id: self.id,
            name: self.name,
            query: self.query,
            scope: self.scope,
            filters,
            enabled: self.enabled,
            last_checked_at: self.last_checked_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

async fn list_alerts(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        select id, user_id, name, query, scope, filters::text as filters_json,
               enabled, last_checked_at, created_at, updated_at
        from search_alerts
        where user_id = $1
        order by enabled desc, lower(name), updated_at desc
        "#,
    )
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(records) => Json(SearchAlertsResponse {
            alerts: records
                .into_iter()
                .filter(|record| is_alert_owner(record.user_id, user.id))
                .map(SearchAlertRecord::into_response)
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alerts_query_failed",
        ),
    }
}

async fn create_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<SearchAlertRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = match request.normalized() {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        insert into search_alerts (id, user_id, name, query, scope, filters, enabled)
        values ($1, $2, $3, $4, $5, $6::jsonb, $7)
        returning id, user_id, name, query, scope, filters::text as filters_json,
                  enabled, last_checked_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(request.name)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.enabled)
    .fetch_one(db)
    .await
    {
        Ok(record) => (StatusCode::CREATED, Json(record.into_response())).into_response(),
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "search_alert_name_exists")
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_create_failed",
        ),
    }
}

async fn update_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<SearchAlertRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = match request.normalized() {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        update search_alerts
        set name = $3,
            query = $4,
            scope = $5,
            filters = $6::jsonb,
            enabled = $7,
            updated_at = now()
        where id = $1 and user_id = $2
        returning id, user_id, name, query, scope, filters::text as filters_json,
                  enabled, last_checked_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(request.name)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.enabled)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record.into_response()).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "search_alert_name_exists")
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_update_failed",
        ),
    }
}

async fn delete_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query(
        r#"
        delete from search_alerts
        where id = $1 and user_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .execute(db)
    .await
    {
        Ok(result) if result.rows_affected() > 0 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_delete_failed",
        ),
    }
}

async fn test_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        update search_alerts
        set last_checked_at = now(),
            updated_at = now()
        where id = $1 and user_id = $2
        returning id, user_id, name, query, scope, filters::text as filters_json,
                  enabled, last_checked_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(SearchAlertTestResponse {
            alert_id: record.id,
            matched_count: 0,
            checked_at: record.last_checked_at.unwrap_or_else(Utc::now),
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_test_failed",
        ),
    }
}

fn is_alert_owner(record_user_id: Uuid, user_id: Uuid) -> bool {
    record_user_id == user_id
}

fn normalize_scope(raw: &str) -> String {
    match raw.trim() {
        "loads" | "events" | "network" | "customers" | "carriers" | "locations" | "contacts"
        | "documents" | "messages" | "invoices" | "tasks" | "loadboard" => raw.trim().to_string(),
        _ => "all".to_string(),
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database_error| database_error.code())
        .as_deref()
        == Some("23505")
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    #[test]
    fn ownership_check_only_allows_the_record_owner() {
        let owner = Uuid::new_v4();
        let other_user = Uuid::new_v4();

        assert!(super::is_alert_owner(owner, owner));
        assert!(!super::is_alert_owner(owner, other_user));
    }

    #[test]
    fn write_request_rejects_blank_name() {
        let request = super::SearchAlertRequest {
            name: "   ".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: None,
            enabled: true,
        };

        assert_eq!(request.normalized().unwrap_err(), "invalid_alert_name");
    }

    #[test]
    fn write_request_preserves_enabled_flag_and_filters() {
        let request = super::SearchAlertRequest {
            name: "  Entered Loads  ".to_string(),
            query: "  SBR  ".to_string(),
            scope: "loads".to_string(),
            filters: Some(serde_json::json!({"status":"entered"})),
            enabled: false,
        };

        let normalized = request.normalized().unwrap();

        assert_eq!(normalized.name, "Entered Loads");
        assert_eq!(normalized.query, "SBR");
        assert_eq!(normalized.scope, "loads");
        assert_eq!(normalized.filters["status"], "entered");
        assert!(!normalized.enabled);
    }
}
