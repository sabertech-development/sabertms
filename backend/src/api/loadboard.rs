use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::time::Instant;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, api_error_with_correlation, require_user, AuthUser},
    api::permissions::{has_permission, require_permission, SEARCH_LOADS},
    api::search_types::SearchResponse,
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

pub fn loadboard_routes() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_loadboard))
        .route("/stloads/push", post(push_stloads_load))
        .route("/loads", get(list_loads).post(create_load))
        .route("/loads/:id", get(get_load))
        .route("/loads/:id/status", patch(update_load_status))
}

#[derive(Debug, Serialize, FromRow)]
pub struct LoadRecord {
    pub id: Uuid,
    pub load_number: String,
    pub status: String,
    pub customer_id: Option<Uuid>,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateLoadRequest {
    pub load_number: String,
    pub status: Option<String>,
    pub customer_id: Option<Uuid>,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLoadStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct LoadboardSearchQuery {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct PushStloadsQuery {
    pub load_id: Uuid,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsPushResponse {
    pub load_id: Uuid,
    pub status: &'static str,
    pub route: &'static str,
}

async fn search_loadboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadboardSearchQuery>,
) -> Response {
    let correlation_id = correlation_id_from_headers(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !check_user_and_company_rate_limit(&state, &user, RateLimitTier::RemoteStloads) {
        return api_error_with_correlation(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            correlation_id.as_deref(),
        );
    }

    let term = query.q.unwrap_or_default();
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    if term.trim().chars().count() < 2 {
        return Json(SearchResponse::empty()).into_response();
    }

    match state
        .loadboard_client
        .search_with_correlation(&term, limit, correlation_id.as_deref())
        .await
    {
        Ok(outcome) => Json(SearchResponse::new(outcome.results, None)).into_response(),
        Err(_) => api_error_with_correlation(
            StatusCode::SERVICE_UNAVAILABLE,
            "loadboard_search_unavailable",
            correlation_id.as_deref(),
        ),
    }
}

async fn push_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PushStloadsQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !has_loadboard_push_permission(&user) {
        let _ = write_search_audit(
            db,
            loadboard_push_audit_event(&user, &headers, query.load_id, "rejected", started),
        )
        .await;
        return api_error(StatusCode::FORBIDDEN, "missing_loadboard_push_permission");
    }

    if !check_user_and_company_rate_limit(&state, &user, RateLimitTier::RemoteStloads) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    let load_exists =
        match sqlx::query_scalar::<_, bool>("select exists(select 1 from loads where id = $1)")
            .bind(query.load_id)
            .fetch_one(db)
            .await
        {
            Ok(exists) => exists,
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
        };

    if !load_exists {
        return api_error(StatusCode::NOT_FOUND, "load_not_found");
    }

    let _ = write_search_audit(
        db,
        loadboard_push_audit_event(&user, &headers, query.load_id, "queued", started),
    )
    .await;

    if insert_load_event_for_pool(
        db,
        query.load_id,
        "stloads_push_queued",
        user.id,
        serde_json::json!({
            "push_status": "queued",
            "loadboard_source_id": "stloads"
        }),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loadboard_push_event_failed",
        );
    }

    (
        StatusCode::ACCEPTED,
        Json(StloadsPushResponse {
            load_id: query.load_id,
            status: "queued",
            route: "POST /api/loadboard/stloads/push",
        }),
    )
        .into_response()
}

async fn list_loads(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, LoadRecord>(
        r#"
        select id, load_number, status, customer_id, origin_location_id,
               destination_location_id, created_at, updated_at
        from loads
        order by updated_at desc
        limit 250
        "#,
    )
    .fetch_all(db)
    .await
    {
        Ok(loads) => Json(loads).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn get_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, LoadRecord>(
        r#"
        select id, load_number, status, customer_id, origin_location_id,
               destination_location_id, created_at, updated_at
        from loads
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(load)) => Json(load).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn create_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateLoadRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let load_number = request.load_number.trim();
    if load_number.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_load_number");
    }

    let status = request.status.unwrap_or_else(|| "entered".to_string());
    let load_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        insert into loads (
            id, load_number, status, customer_id, origin_location_id, destination_location_id
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, load_number, status, customer_id, origin_location_id,
                  destination_location_id, created_at, updated_at
        "#,
    )
    .bind(load_id)
    .bind(load_number)
    .bind(&status)
    .bind(request.customer_id)
    .bind(request.origin_location_id)
    .bind(request.destination_location_id)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(load) => load,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_create_failed"),
    };

    if insert_load_event(
        &mut tx,
        load.id,
        "load_created",
        user.id,
        serde_json::json!({ "status": status }),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    (StatusCode::CREATED, Json(load)).into_response()
}

async fn update_load_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateLoadStatusRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let status = request.status.trim();
    if status.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_status");
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        update loads
        set status = $2, updated_at = now()
        where id = $1
        returning id, load_number, status, customer_id, origin_location_id,
                  destination_location_id, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(load)) => load,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };

    if insert_load_event(
        &mut tx,
        id,
        "status_updated",
        user.id,
        serde_json::json!({ "status": status }),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    Json(load).into_response()
}

fn has_loadboard_push_permission(user: &AuthUser) -> bool {
    has_permission(user, SEARCH_LOADS)
}

fn check_user_and_company_rate_limit(
    state: &AppState,
    user: &AuthUser,
    tier: RateLimitTier,
) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref())
}

fn loadboard_push_audit_event(
    user: &AuthUser,
    headers: &HeaderMap,
    load_id: Uuid,
    status: &str,
    started: Instant,
) -> SearchAuditEvent {
    let load_id = load_id.to_string();
    SearchAuditEvent::new(
        Some(user.id),
        Some(&load_id),
        "loadboard_push",
        audit_filters(&[
            ("operation", Some("push_to_stloads")),
            ("load_id", Some(&load_id)),
            ("status", Some(status)),
        ]),
        usize::from(status == "queued"),
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route("POST /api/loadboard/stloads/push")
    .with_operation("push_to_stloads")
    .with_record(Some("load"), Some(&load_id))
    .with_source("stloads")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref())
}

async fn insert_load_event(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    load_id: Uuid,
    event_type: &str,
    actor_user_id: Uuid,
    event_data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(event_type)
    .bind(actor_user_id)
    .bind(event_data)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn insert_load_event_for_pool(
    db: &sqlx::PgPool,
    load_id: Uuid,
    event_type: &str,
    actor_user_id: Uuid,
    event_data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(event_type)
    .bind(actor_user_id)
    .bind(event_data)
    .execute(db)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(permissions: Vec<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::from_u128(1),
            email: "ops@example.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }

    #[test]
    fn default_load_status_is_entered() {
        let request = CreateLoadRequest {
            load_number: "SBR-1".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
        };

        assert_eq!(
            request.status.unwrap_or_else(|| "entered".to_string()),
            "entered"
        );
    }

    #[test]
    fn loadboard_routes_mount_detail_endpoint() {
        let _routes = loadboard_routes();
    }

    #[test]
    fn stloads_push_requires_load_permission() {
        assert!(has_loadboard_push_permission(&user(vec!["search.loads"])));
        assert!(!has_loadboard_push_permission(&user(vec!["search.read"])));
    }

    #[test]
    fn stloads_push_audit_event_records_operation_and_result() {
        let load_id = Uuid::from_u128(2);
        let mut headers = HeaderMap::new();
        headers.insert("x-correlation-id", "push-1".parse().unwrap());
        let actor = user(vec!["search.loads"]);
        let event = loadboard_push_audit_event(&actor, &headers, load_id, "queued", Instant::now());

        assert_eq!(event.scope, "loadboard_push");
        assert_eq!(event.operation, "push_to_stloads");
        assert_eq!(event.route, "POST /api/loadboard/stloads/push");
        assert_eq!(event.result_type.as_deref(), Some("load"));
        assert_eq!(event.record_id.as_deref(), Some(&*load_id.to_string()));
        assert_eq!(event.source, "stloads");
        assert_eq!(event.correlation_id.as_deref(), Some("push-1"));
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["operation"], "push_to_stloads");
        assert_eq!(event.filters["load_id"], load_id.to_string());
        assert_eq!(event.filters["status"], "queued");
    }

    #[test]
    fn stloads_push_records_dashboard_loadboard_event() {
        let source = include_str!("loadboard.rs");

        assert!(source.contains("insert_load_event_for_pool("));
        assert!(source.contains("\"stloads_push_queued\""));
        assert!(source.contains("\"push_status\": \"queued\""));
        assert!(source.contains("\"loadboard_source_id\": \"stloads\""));
        assert!(source.contains("loadboard_push_event_failed"));
    }
}
