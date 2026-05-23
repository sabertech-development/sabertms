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
    api::auth::{api_error, require_user, AuthUser},
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};
use std::time::Instant;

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
    let started = Instant::now();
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
        Ok(record) => {
            write_alert_audit(
                db,
                &user,
                &headers,
                "alert_create",
                Some(record.id),
                true,
                started,
            )
            .await;
            (StatusCode::CREATED, Json(record.into_response())).into_response()
        }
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
    let started = Instant::now();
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
        Ok(Some(record)) => {
            write_alert_audit(
                db,
                &user,
                &headers,
                "alert_update",
                Some(record.id),
                true,
                started,
            )
            .await;
            Json(record.into_response()).into_response()
        }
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
    let started = Instant::now();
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
        Ok(result) if result.rows_affected() > 0 => {
            write_alert_audit(db, &user, &headers, "alert_delete", Some(id), true, started).await;
            StatusCode::NO_CONTENT.into_response()
        }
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
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !check_alert_test_rate_limit(&state, &user) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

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
        Ok(Some(record)) => {
            write_alert_audit(
                db,
                &user,
                &headers,
                "alert_test",
                Some(record.id),
                true,
                started,
            )
            .await;
            Json(SearchAlertTestResponse {
                alert_id: record.id,
                matched_count: 0,
                checked_at: record.last_checked_at.unwrap_or_else(Utc::now),
            })
            .into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_test_failed",
        ),
    }
}

async fn write_alert_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    operation: &str,
    record_id: Option<Uuid>,
    success: bool,
    started: Instant,
) {
    let event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "alerts",
            audit_filters(&[("operation", Some(operation))]),
            1,
            started.elapsed().as_millis(),
        )
    } else {
        SearchAuditEvent::rejected(
            Some(user.id),
            None,
            "alerts",
            audit_filters(&[("operation", Some(operation))]),
            started.elapsed().as_millis(),
        )
    }
    .for_company(user.company_name.as_deref())
    .with_route(match operation {
        "alert_create" => "POST /api/search/alerts",
        "alert_update" => "PUT /api/search/alerts/:id",
        "alert_delete" => "DELETE /api/search/alerts/:id",
        "alert_test" => "POST /api/search/alerts/:id/test",
        _ => "/api/search/alerts",
    })
    .with_operation(operation)
    .with_record(
        Some("search_alert"),
        record_id.as_ref().map(|id| id.to_string()).as_deref(),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref());

    let _ = write_search_audit(db, event).await;
}

fn is_alert_owner(record_user_id: Uuid, user_id: Uuid) -> bool {
    record_user_id == user_id
}

fn check_alert_test_rate_limit(state: &AppState, user: &AuthUser) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(RateLimitTier::AlertTest, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(RateLimitTier::AlertTest, user.company_name.as_deref())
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
    fn admin_like_users_do_not_bypass_alert_ownership() {
        let owner = Uuid::new_v4();
        let admin_like_other_user = Uuid::new_v4();

        assert!(!super::is_alert_owner(owner, admin_like_other_user));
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
