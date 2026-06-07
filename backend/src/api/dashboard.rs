use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::time::Instant;

use axum::{
    body::{Body, Bytes},
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use chrono::{DateTime, Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use futures_util::stream;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::{
        auth::{require_user, AuthUser},
        dashboard_types::{
            DashboardAccountingReadiness, DashboardActivity, DashboardBulkResponse,
            DashboardDocumentReadiness, DashboardException, DashboardHealth, DashboardLoad,
            DashboardMessageIndicator, DashboardPreferences, DashboardResponse,
            DashboardSavedLayoutContract, DashboardSummary, DashboardTask,
            DashboardTrackingReadiness, DashboardWarning,
        },
        permissions::{
            has_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_LOADS, SEARCH_READ,
        },
    },
    config::DEFAULT_LOADBOARD_BASE_URL,
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_for_request, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

pub(crate) const DASHBOARD_ROUTE: &str = "/";
pub(crate) const DASHBOARD_SUMMARY_ROUTE: &str = "/summary";
pub(crate) const DASHBOARD_LOADS_ROUTE: &str = "/loads";
pub(crate) const DASHBOARD_EXCEPTIONS_ROUTE: &str = "/exceptions";
pub(crate) const DASHBOARD_TASKS_ROUTE: &str = "/tasks";
pub(crate) const DASHBOARD_HEALTH_ROUTE: &str = "/health";
pub(crate) const DASHBOARD_ACTIVITY_ROUTE: &str = "/activity";
pub(crate) const DASHBOARD_PREFERENCES_ROUTE: &str = "/preferences";
pub(crate) const DASHBOARD_LAYOUTS_ROUTE: &str = "/layouts";
pub(crate) const DASHBOARD_LAYOUT_ROUTE: &str = "/layouts/:layout_id";
pub(crate) const DASHBOARD_REFRESH_ROUTE: &str = "/refresh";
pub(crate) const DASHBOARD_RECORD_ROUTE: &str = "/records/:record_kind/:record_id";
pub(crate) const DASHBOARD_CREATE_TASK_ROUTE: &str = "/actions/create-task";
pub(crate) const DASHBOARD_ASSIGN_ROUTE: &str = "/actions/assign";
pub(crate) const DASHBOARD_STATUS_ROUTE: &str = "/actions/status";
pub(crate) const DASHBOARD_PUSH_LOADBOARD_ROUTE: &str = "/actions/push-loadboard";
pub(crate) const DASHBOARD_BULK_ROUTE: &str = "/bulk";
pub(crate) const DASHBOARD_EXPORT_ROUTE: &str = "/export";
pub(crate) const DASHBOARD_STREAM_ROUTE: &str = "/stream";
const CORRELATION_ID_HEADER: &str = "x-correlation-id";
const DASHBOARD_TASK_EXPORT_ROUTE_CONTEXT: &str = "GET /api/dashboard/export?section=tasks";
const DASHBOARD_LIMIT: i64 = 25;
const DASHBOARD_MAX_LIMIT: i64 = 100;
const DASHBOARD_EXPORT_MAX_ROWS: i64 = 100;
const DASHBOARD_MAX_CURSOR: i64 = 5_000;
const DASHBOARD_EXPORT_AUDIT_SINK: &str = "search_audit_log";
const DASHBOARD_TASK_EXPORT_COLUMNS: &[&str] = &[
    "id",
    "title",
    "status",
    "priority",
    "owner",
    "queue",
    "due",
    "source_kind",
    "source_id",
    "source",
    "updated",
    "sla",
    "route",
];
const DASHBOARD_TASK_EXPORT_RESTRICTED_FIELDS: &[&str] = &[
    "company_name",
    "created_by",
    "created_by_user_id",
    "assigned_user_id",
    "internal_notes",
    "comment_body",
    "credential",
    "token",
    "session",
    "cookie",
    "authorization",
    "api_key",
];
const DASHBOARD_ADMIN_PERMISSION: &str = "search.admin";
const DASHBOARD_EXPORT_PERMISSION: &str = "search.export";
const DASHBOARD_CSRF_HEADER: &str = "x-sabertms-csrf";
const DASHBOARD_CSRF_TOKEN: &str = "dashboard.v1";
const DASHBOARD_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const DASHBOARD_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const DASHBOARD_IDEMPOTENCY_TTL_HOURS: i64 = 24;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardRateLimitBucket {
    Refresh,
    Search,
    Bulk,
    Action,
    Stream,
    Export,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardCacheSection {
    Summary,
    Health,
    Activity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardCacheScope {
    Company,
    UserPermission,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardCachePolicy {
    section: DashboardCacheSection,
    ttl_seconds: u64,
    scope: DashboardCacheScope,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DashboardPermissionPolicyRoute {
    route: &'static str,
    permission: &'static str,
    purpose: &'static str,
}

#[derive(Debug, Serialize)]
struct DashboardErrorBody {
    error: &'static str,
    message: &'static str,
    correlation_id: String,
    retryable: bool,
    section: Option<&'static str>,
}

#[derive(Debug)]
struct DashboardIdempotencyReservation {
    id: Uuid,
}

#[derive(Debug)]
enum DashboardIdempotencyClaim {
    Reserved(DashboardIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, FromRow)]
struct DashboardIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<serde_json::Value>,
    response_text: Option<String>,
    response_filename: Option<String>,
    response_content_type: Option<String>,
    http_status: Option<i32>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardQueryLayerContract {
    name: &'static str,
    route: &'static str,
    query_fn: &'static str,
    typed_row: Option<&'static str>,
    company_scoped: bool,
    fixture_marker: &'static str,
}

pub fn dashboard_routes() -> Router<AppState> {
    Router::new()
        .route(DASHBOARD_ROUTE, get(dashboard))
        .route(DASHBOARD_SUMMARY_ROUTE, get(dashboard_summary_endpoint))
        .route(DASHBOARD_LOADS_ROUTE, get(dashboard_loads_endpoint))
        .route(
            DASHBOARD_EXCEPTIONS_ROUTE,
            get(dashboard_exceptions_endpoint),
        )
        .route(DASHBOARD_TASKS_ROUTE, get(dashboard_tasks_endpoint))
        .route(DASHBOARD_HEALTH_ROUTE, get(dashboard_health_endpoint))
        .route(DASHBOARD_ACTIVITY_ROUTE, get(dashboard_activity_endpoint))
        .route(
            DASHBOARD_PREFERENCES_ROUTE,
            get(dashboard_preferences_endpoint).put(put_dashboard_preferences_endpoint),
        )
        .route(
            DASHBOARD_LAYOUTS_ROUTE,
            get(dashboard_layouts_endpoint).post(post_dashboard_layout_endpoint),
        )
        .route(
            DASHBOARD_LAYOUT_ROUTE,
            put(put_dashboard_layout_endpoint).delete(delete_dashboard_layout_endpoint),
        )
        .route(DASHBOARD_REFRESH_ROUTE, post(dashboard_refresh_endpoint))
        .route(DASHBOARD_RECORD_ROUTE, get(dashboard_record_endpoint))
        .route(
            DASHBOARD_CREATE_TASK_ROUTE,
            post(dashboard_create_task_endpoint),
        )
        .route(DASHBOARD_ASSIGN_ROUTE, post(dashboard_assign_endpoint))
        .route(DASHBOARD_STATUS_ROUTE, post(dashboard_status_endpoint))
        .route(
            DASHBOARD_PUSH_LOADBOARD_ROUTE,
            post(dashboard_push_loadboard_endpoint),
        )
        .route(DASHBOARD_BULK_ROUTE, post(dashboard_bulk_endpoint))
        .route(DASHBOARD_EXPORT_ROUTE, get(dashboard_export_endpoint))
        .route(DASHBOARD_STREAM_ROUTE, get(dashboard_stream_endpoint))
}

async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardLoadsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = dashboard_company_scope(&user) {
        return response;
    }

    let query = match normalize_dashboard_loads_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_response_from_db(&state, db, &user, &query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "dashboard_query_failed"),
    }
}

async fn dashboard_summary_endpoint(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_summary(db, dashboard_company_scope(&user).unwrap_or_default()).await {
        Ok(summary) => Json(summary).into_response(),
        Err(_) => dashboard_section_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_summary_query_failed",
            "summary",
        ),
    }
}

async fn dashboard_loads_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardLoadsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_loads_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_loads(
        db,
        dashboard_company_scope(&user).unwrap_or_default(),
        &query,
    )
    .await
    {
        Ok((loads, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.loads = loads;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_loads_query_failed",
        ),
    }
}

async fn dashboard_exceptions_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardExceptionsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_exceptions_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_exceptions(
        db,
        dashboard_company_scope(&user).unwrap_or_default(),
        &query,
    )
    .await
    {
        Ok((exceptions, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.exceptions = exceptions;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_exceptions_query_failed",
        ),
    }
}

async fn dashboard_export_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardExportQuery>,
) -> Response {
    let started = Instant::now();
    let correlation_id = correlation_id_for_request(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = dashboard_require_export_permission(&user) {
        if let Some(db) = &state.db {
            dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id).await;
        }
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Export).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let Some(section) = dashboard_export_section(query.section.as_deref()) else {
        dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id).await;
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_export_section");
    };

    let idempotency =
        match dashboard_idempotency_claim(db, &user, &headers, "GET /api/dashboard/export", &query)
            .await
        {
            Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
            Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let export = match section {
        "loads" | "load-console" => {
            let export_query = DashboardLoadsQuery {
                q: query.q.clone(),
                status: query.status.clone(),
                customer: query.customer.clone(),
                carrier: query.carrier.clone(),
                loadboard_scope: query.loadboard_scope.clone(),
                date_field: query.date_field.clone(),
                date_from: query.date_from.clone(),
                date_to: query.date_to.clone(),
                limit: Some(DASHBOARD_EXPORT_MAX_ROWS.to_string()),
                cursor: Some("0".to_string()),
                sort: query.sort.clone(),
                selected_id: None,
            };
            match normalize_dashboard_loads_query(export_query) {
                Ok(spec) => dashboard_loads_export_csv(db, company_name, &spec).await,
                Err(code) => {
                    dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id)
                        .await;
                    return api_error(StatusCode::BAD_REQUEST, code);
                }
            }
        }
        "exceptions" => {
            let export_query = DashboardExceptionsQuery {
                q: query.q.clone(),
                exception: query.exception.clone(),
                status: query.status.clone(),
                owner: query.owner.clone(),
                limit: Some(DASHBOARD_EXPORT_MAX_ROWS.to_string()),
                cursor: Some("0".to_string()),
            };
            match normalize_dashboard_exceptions_query(export_query) {
                Ok(spec) => dashboard_exceptions_export_csv(db, company_name, &spec).await,
                Err(code) => {
                    dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id)
                        .await;
                    return api_error(StatusCode::BAD_REQUEST, code);
                }
            }
        }
        "tasks" => {
            let export_query = DashboardTasksQuery {
                q: query.q.clone(),
                status: query.status.clone(),
                owner: query.owner.clone(),
                view: query.view.clone(),
                priority: query.priority.clone(),
                queue: query.queue.clone(),
                due: query.due.clone(),
                r#type: query.r#type.clone(),
                source: query.source.clone(),
                related_type: query.related_type.clone(),
                related: query.related.clone(),
                sla: query.sla.clone(),
                escalation: query.escalation.clone(),
                sort: query.sort.clone(),
                limit: Some(DASHBOARD_EXPORT_MAX_ROWS.to_string()),
                cursor: Some("0".to_string()),
            };
            match normalize_dashboard_tasks_query(export_query) {
                Ok(spec) => {
                    if let Some(task_type) = spec.task_type_pattern.as_deref() {
                        if !dashboard_task_type_is_permitted(task_type, &user) {
                            dashboard_export_audit(
                                db,
                                &user,
                                &query,
                                false,
                                0,
                                started,
                                &correlation_id,
                            )
                            .await;
                            return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
                        }
                    }
                    dashboard_tasks_export_csv(db, company_name, &user, &spec).await
                }
                Err(code) => {
                    dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id)
                        .await;
                    return api_error(StatusCode::BAD_REQUEST, code);
                }
            }
        }
        _ => unreachable!("dashboard_export_section limits supported sections"),
    };

    match export {
        Ok(export) => {
            let count = export.row_count;
            let filename = export.filename.clone();
            let csv = export.as_text();
            dashboard_export_audit(db, &user, &query, true, count, started, &correlation_id).await;
            if dashboard_store_idempotency_text(
                db,
                &idempotency,
                StatusCode::OK,
                &csv,
                &filename,
                "text/csv; charset=utf-8",
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            dashboard_streaming_csv_response(export.chunks, &filename)
        }
        Err(_) => {
            dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id).await;
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_export_query_failed",
            )
        }
    }
}

async fn dashboard_tasks_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardTasksQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_tasks_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    if let Some(task_type) = query.task_type_pattern.as_deref() {
        if !dashboard_task_type_is_permitted(task_type, &user) {
            return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
        }
    }

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match dashboard_tasks(db, company_name, &user, &query).await {
        Ok((tasks, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.tasks = tasks;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_tasks_query_failed",
        ),
    }
}

async fn dashboard_health_endpoint(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };

    if let Err(response) = dashboard_require_admin_permission(&user) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_health(db, &state).await {
        Ok(health) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.health = health;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_health_query_failed",
        ),
    }
}

async fn dashboard_activity_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardActivityQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_activity_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_activity(
        db,
        dashboard_company_scope(&user).unwrap_or_default(),
        &query,
    )
    .await
    {
        Ok((activity, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.activity = activity;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_activity_query_failed",
        ),
    }
}

async fn dashboard_preferences_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_preferences_from_db(db, &user).await {
        Ok(preferences) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.preferences = preferences;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_preferences_query_failed",
        ),
    }
}

async fn put_dashboard_preferences_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(preferences): Json<DashboardPreferences>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match upsert_dashboard_preferences(db, &user, preferences).await {
        Ok(preferences) => {
            dashboard_write_audit(
                db,
                &user,
                "PUT /api/dashboard/preferences",
                "preferences_update",
                None,
                None,
                dashboard_preferences_audit_filters(&preferences),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.preferences = preferences;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_preferences_write_failed",
        ),
    }
}

async fn dashboard_layouts_endpoint(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_preferences_from_db(db, &user).await {
        Ok(preferences) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.preferences.saved_layouts = preferences.saved_layouts;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_layouts_query_failed",
        ),
    }
}

async fn post_dashboard_layout_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(layout): Json<DashboardSavedLayoutContract>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !dashboard_saved_layout_is_mutable(&layout.id, &layout.label) {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_layout");
    }

    match upsert_dashboard_saved_layout(db, &user, layout).await {
        Ok(preferences) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/layouts",
                "preferences_update",
                Some("dashboard_layout"),
                preferences.active_layout_id.as_deref(),
                dashboard_preferences_audit_filters(&preferences),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.preferences = preferences;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_layout_write_failed",
        ),
    }
}

#[derive(Debug, Deserialize)]
struct DashboardLayoutPath {
    layout_id: String,
}

async fn put_dashboard_layout_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(path): Path<DashboardLayoutPath>,
    Json(mut layout): Json<DashboardSavedLayoutContract>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let layout_id = path.layout_id.trim();
    layout.id = layout_id.to_string();
    if !dashboard_saved_layout_is_mutable(layout_id, &layout.label) {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_layout");
    }

    match upsert_dashboard_saved_layout(db, &user, layout).await {
        Ok(preferences) => {
            dashboard_write_audit(
                db,
                &user,
                "PUT /api/dashboard/layouts/:layout_id",
                "preferences_update",
                Some("dashboard_layout"),
                Some(layout_id),
                dashboard_preferences_audit_filters(&preferences),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.preferences = preferences;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_layout_write_failed",
        ),
    }
}

async fn delete_dashboard_layout_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(path): Path<DashboardLayoutPath>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let layout_id = path.layout_id.trim();
    if layout_id == "default" || layout_id == "workspace" || layout_id.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_layout");
    }

    match delete_dashboard_saved_layout(db, &user, layout_id).await {
        Ok(preferences) => {
            dashboard_write_audit(
                db,
                &user,
                "DELETE /api/dashboard/layouts/:layout_id",
                "preferences_update",
                Some("dashboard_layout"),
                Some(layout_id),
                dashboard_preferences_audit_filters(&preferences),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.preferences = preferences;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_layout_delete_failed",
        ),
    }
}

#[derive(Debug, Default, Deserialize)]
struct DashboardRefreshRequest {
    #[serde(default)]
    sections: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct DashboardStreamQuery {
    sections: Option<String>,
}

async fn dashboard_refresh_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardRefreshRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Refresh).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = dashboard_company_scope(&user) {
        return response;
    }

    let sections = match normalize_dashboard_refresh_sections(&request.sections, &user) {
        Ok(sections) => sections,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let correlation_id = dashboard_correlation_id(&headers);

    let response = dashboard_refresh_response_from_db(&state, db, &user, &sections).await;
    dashboard_write_audit(
        db,
        &user,
        "POST /api/dashboard/refresh",
        "refresh",
        None,
        None,
        dashboard_sections_audit_filters(&sections),
        sections.len(),
        started,
        Some(&correlation_id),
        response.warnings.is_empty(),
    )
    .await;
    dashboard_json_response_with_correlation(response, &correlation_id)
}

async fn dashboard_stream_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardStreamQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Stream).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = dashboard_company_scope(&user) {
        return response;
    }

    let sections = match normalize_dashboard_stream_sections(query.sections.as_deref(), &user) {
        Ok(sections) => sections,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let correlation_id = dashboard_correlation_id(&headers);

    let response = dashboard_stream_polling_response(&state, db, &user, &sections).await;
    dashboard_write_audit(
        db,
        &user,
        "GET /api/dashboard/stream",
        "stream_poll",
        None,
        None,
        dashboard_sections_audit_filters(&sections),
        response.bulk.as_ref().map(|bulk| bulk.changed).unwrap_or(0),
        started,
        Some(&correlation_id),
        response.warnings.is_empty(),
    )
    .await;
    dashboard_json_response_with_correlation(response, &correlation_id)
}

#[derive(Debug, Deserialize)]
struct DashboardRecordPath {
    record_kind: String,
    record_id: String,
}

async fn dashboard_record_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(path): Path<DashboardRecordPath>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_view_permission(&user) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Search).await {
        return dashboard_rate_limited(Some(&dashboard_correlation_id(&headers)));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = dashboard_company_scope(&user) {
        return response;
    }

    let Some(record_kind) = dashboard_record_kind(&path.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };

    match dashboard_record_response_from_db(&state, db, &user, record_kind, &path.record_id).await {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "dashboard_record_not_found"),
        Err(DashboardRecordHydrationError::InvalidId) => {
            api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id")
        }
        Err(DashboardRecordHydrationError::Forbidden) => {
            api_error(StatusCode::FORBIDDEN, "forbidden")
        }
        Err(DashboardRecordHydrationError::Database) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_record_query_failed",
        ),
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardCreateTaskRequest {
    title: String,
    #[serde(default)]
    source_record_kind: Option<String>,
    #[serde(default)]
    source_record_id: Option<String>,
    #[serde(default)]
    assignee_email: Option<String>,
    #[serde(default)]
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardAssignRequest {
    record_kind: String,
    record_id: String,
    assignee_email: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardStatusRequest {
    record_kind: String,
    record_id: String,
    status: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardPushLoadboardRequest {
    load_id: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct DashboardExportQuery {
    section: Option<String>,
    q: Option<String>,
    status: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    loadboard_scope: Option<String>,
    date_field: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    owner: Option<String>,
    exception: Option<String>,
    sort: Option<String>,
    view: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    due: Option<String>,
    r#type: Option<String>,
    source: Option<String>,
    related_type: Option<String>,
    related: Option<String>,
    sla: Option<String>,
    escalation: Option<String>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct DashboardBulkRequest {
    action: String,
    record_kind: String,
    record_ids: Vec<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    assignee_email: Option<String>,
}

async fn dashboard_create_task_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardCreateTaskRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(code) = validate_dashboard_create_task_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }
    if let Err(response) = dashboard_action_requires_permission(&user, "create-task", "task") {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency = match dashboard_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/dashboard/actions/create-task",
        &request,
    )
    .await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let title = request.title.trim();
    if title.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_action");
    }

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let source_kind = request
        .source_record_kind
        .as_deref()
        .and_then(dashboard_action_record_kind);
    let source_record_ref = request
        .source_record_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let source_id = match (source_kind, source_record_ref) {
        (Some("health"), Some(_)) => None,
        (Some(_), Some(value)) => match dashboard_record_uuid(value) {
            Ok(id) => Some(id),
            Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id"),
        },
        _ => None,
    };

    if let (Some(kind), Some(record_ref)) = (source_kind, source_record_ref) {
        match dashboard_source_record_exists(db, company_name, kind, record_ref).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch")
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_action_query_failed",
                )
            }
        }
    }

    let assignee_id = match request.assignee_email.as_deref() {
        Some(email) if !email.trim().is_empty() => {
            match dashboard_company_user_id(db, company_name, email).await {
                Ok(Some(id)) => Some(id),
                Ok(None) => {
                    return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch")
                }
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "dashboard_action_query_failed",
                    )
                }
            }
        }
        _ => Some(user.id),
    };

    match dashboard_insert_task(
        db,
        company_name,
        title,
        source_kind.unwrap_or("dashboard"),
        source_id,
        source_record_ref,
        assignee_id,
        request.due_at,
        user.id,
    )
    .await
    {
        Ok(task) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/create-task",
                "inspector_create_task",
                Some("task"),
                Some(&task.id),
                dashboard_action_audit_filters(
                    "create-task",
                    source_kind.unwrap_or("dashboard"),
                    source_record_ref,
                    None,
                ),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.tasks.push(task);
            response.bulk = Some(dashboard_action_bulk("Task created"));
            if dashboard_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_action_write_failed",
        ),
    }
}

async fn dashboard_assign_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardAssignRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(code) = validate_dashboard_assign_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "assign", record_kind) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency = match dashboard_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/dashboard/actions/assign",
        &request,
    )
    .await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let record_id = match dashboard_record_uuid(&request.record_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id"),
    };

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let assignee_id =
        match dashboard_company_user_id(db, company_name, &request.assignee_email).await {
            Ok(Some(id)) => id,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_action_query_failed",
                )
            }
        };

    match dashboard_assign_record(db, company_name, record_kind, record_id, assignee_id).await {
        Ok(true) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/assign",
                "inspector_assign",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_action_audit_filters(
                    "assign",
                    record_kind,
                    Some(&request.record_id),
                    Some(("assignee_email", request.assignee_email.as_str())),
                ),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            match record_kind {
                "load" => {
                    if let Some(load) = dashboard_load_record(db, company_name, record_id)
                        .await
                        .ok()
                        .flatten()
                    {
                        response.loads.push(load);
                    }
                }
                "exception" => {
                    if let Some(exception) = dashboard_exception_record(db, company_name, record_id)
                        .await
                        .ok()
                        .flatten()
                    {
                        response.exceptions.push(exception);
                    }
                }
                _ => {
                    if let Some(task) = dashboard_task_record(db, company_name, &user, record_id)
                        .await
                        .ok()
                        .flatten()
                    {
                        response.tasks.push(task);
                    }
                }
            }
            response.bulk = Some(dashboard_action_bulk("Assignment updated"));
            if dashboard_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(false) => api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_action_write_failed",
        ),
    }
}

async fn dashboard_status_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardStatusRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(code) = validate_dashboard_status_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "status", record_kind) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency = match dashboard_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/dashboard/actions/status",
        &request,
    )
    .await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let record_id = match dashboard_record_uuid(&request.record_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id"),
    };
    let status = request.status.trim();
    if status.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_action");
    }

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match dashboard_update_record_status(db, company_name, record_kind, record_id, status).await {
        Ok(Some(response)) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/status",
                "inspector_status",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_action_audit_filters(
                    "status",
                    record_kind,
                    Some(&request.record_id),
                    Some(("status", status)),
                ),
                response.bulk.as_ref().map(|bulk| bulk.changed).unwrap_or(1),
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            if dashboard_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_action_write_failed",
        ),
    }
}

async fn dashboard_push_loadboard_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardPushLoadboardRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(code) = validate_dashboard_push_loadboard_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }
    if let Err(response) = dashboard_action_requires_permission(&user, "push-loadboard", "load") {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency = match dashboard_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/dashboard/actions/push-loadboard",
        &request,
    )
    .await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let load_id = match dashboard_record_uuid(&request.load_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id"),
    };
    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match dashboard_load_can_be_pushed(db, company_name, load_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::CONFLICT, "dashboard_loadboard_push_rejected"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }

    if dashboard_insert_loadboard_push_event(db, load_id, user.id)
        .await
        .is_err()
    {
        dashboard_write_audit(
            db,
            &user,
            "POST /api/dashboard/actions/push-loadboard",
            "dashboard_push_loadboard",
            Some("load"),
            Some(&request.load_id),
            dashboard_action_audit_filters(
                "push-loadboard",
                "load",
                Some(&request.load_id),
                Some(("status", "failed")),
            ),
            0,
            started,
            Some(&correlation_id),
            false,
        )
        .await;
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_loadboard_push_failed",
        );
    }

    dashboard_write_audit(
        db,
        &user,
        "POST /api/dashboard/actions/push-loadboard",
        "dashboard_push_loadboard",
        Some("load"),
        Some(&request.load_id),
        dashboard_action_audit_filters(
            "push-loadboard",
            "load",
            Some(&request.load_id),
            Some(("status", "queued")),
        ),
        1,
        started,
        Some(&correlation_id),
        true,
    )
    .await;

    match dashboard_load_record(db, company_name, load_id).await {
        Ok(Some(load)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.loads.push(load);
            response.bulk = Some(dashboard_action_bulk("Loadboard push queued"));
            if dashboard_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_action_query_failed",
        ),
    }
}

async fn dashboard_bulk_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardBulkRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if let Err(response) = dashboard_require_csrf(&headers) {
        return response;
    }
    if let Err(code) = validate_dashboard_bulk_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    let action = request.action.trim();
    if let Err(response) = dashboard_action_requires_permission(&user, action, record_kind) {
        return response;
    }
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Bulk).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency = match dashboard_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/dashboard/bulk",
        &request,
    )
    .await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let (record_ids, skipped) = dashboard_bulk_record_ids(&request.record_ids)
        .expect("dashboard bulk request validation rejects malformed selections");

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let bulk = match action {
        "status" => {
            let Some(status) = request
                .status
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_action");
            };
            dashboard_bulk_update_status(
                db,
                company_name,
                record_kind,
                &record_ids,
                status,
                skipped,
            )
            .await
        }
        "assign" => {
            let Some(email) = request
                .assignee_email
                .as_deref()
                .map(str::trim)
                .filter(|email| !email.is_empty())
            else {
                return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_action");
            };
            let assignee_id = match dashboard_company_user_id(db, company_name, email).await {
                Ok(Some(id)) => id,
                Ok(None) => {
                    return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch")
                }
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "dashboard_action_query_failed",
                    )
                }
            };
            dashboard_bulk_assign_records(
                db,
                company_name,
                record_kind,
                &record_ids,
                assignee_id,
                skipped,
            )
            .await
        }
        "priority" => {
            let Some(priority) = request
                .priority
                .as_deref()
                .and_then(dashboard_task_priority_token)
            else {
                return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority");
            };
            dashboard_bulk_update_priority(
                db,
                company_name,
                record_kind,
                &record_ids,
                priority,
                skipped,
            )
            .await
        }
        _ => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_action"),
    };

    match bulk {
        Ok(bulk) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/bulk",
                "bulk_action",
                Some(record_kind),
                None,
                dashboard_bulk_audit_filters(&request, record_kind),
                bulk.changed,
                started,
                Some(&correlation_id),
                bulk.failed == 0,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.bulk = Some(bulk);
            if dashboard_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_action_write_failed",
        ),
    }
}

async fn dashboard_response_from_db(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
    loads_query: &DashboardLoadsQuerySpec,
) -> Result<DashboardResponse, sqlx::Error> {
    let company_name = dashboard_company_scope(user).map_err(|_| sqlx::Error::RowNotFound)?;
    let mut response = empty_dashboard_response_for_user(user);

    response.summary = dashboard_summary(db, company_name).await?;
    response.loads = dashboard_loads(db, company_name, loads_query).await?.0;
    response.exceptions =
        dashboard_exceptions(db, company_name, &DashboardExceptionsQuerySpec::default())
            .await?
            .0;
    response.tasks = dashboard_tasks(db, company_name, user, &DashboardTasksQuerySpec::default())
        .await?
        .0;
    response.health = dashboard_health(db, state).await?;
    response.activity =
        dashboard_activity(db, company_name, &DashboardActivityQuerySpec::default())
            .await?
            .0;
    response.preferences = dashboard_preferences_from_db(db, user).await?;

    Ok(filter_dashboard_response_for_user(response, user))
}

fn empty_dashboard_response_for_user(_user: &AuthUser) -> DashboardResponse {
    DashboardResponse {
        preferences: DashboardPreferences::default(),
        bulk: None::<DashboardBulkResponse>,
        ..DashboardResponse::empty()
    }
}

fn filter_dashboard_response_for_user(
    mut response: DashboardResponse,
    user: &AuthUser,
) -> DashboardResponse {
    if !has_permission(user, "search.admin") {
        response.health.clear();
    }
    if !has_permission(user, "search.accounting") {
        for load in &mut response.loads {
            load.accounting_readiness.clear();
        }
    }
    if !has_permission(user, SEARCH_LOADS) {
        for load in &mut response.loads {
            load.tracking_readiness.clear();
        }
    }
    if !has_permission(user, "search.documents") {
        for load in &mut response.loads {
            load.message_indicators.clear();
        }
    }
    response
}

async fn dashboard_refresh_response_from_db(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
    sections: &[&'static str],
) -> DashboardResponse {
    let company_name = match dashboard_company_scope(user) {
        Ok(company_name) => company_name,
        Err(_) => {
            let mut response = empty_dashboard_response_for_user(user);
            response
                .warnings
                .push(dashboard_stale_section_warning("tasks"));
            return response;
        }
    };
    let mut response = empty_dashboard_response_for_user(user);

    for section in sections {
        match *section {
            "summary" => match dashboard_summary(db, company_name).await {
                Ok(summary) => response.summary = summary,
                Err(_) => response
                    .warnings
                    .push(dashboard_stale_section_warning("summary")),
            },
            "loads" | "load-console" => {
                match dashboard_loads(db, company_name, &DashboardLoadsQuerySpec::default()).await {
                    Ok((loads, next_cursor)) => {
                        response.loads = loads;
                        response.next_cursor = next_cursor;
                    }
                    Err(_) => response
                        .warnings
                        .push(dashboard_stale_section_warning("loads")),
                }
            }
            "exceptions" => {
                match dashboard_exceptions(
                    db,
                    company_name,
                    &DashboardExceptionsQuerySpec::default(),
                )
                .await
                {
                    Ok((exceptions, next_cursor)) => {
                        response.exceptions = exceptions;
                        response.next_cursor = next_cursor;
                    }
                    Err(_) => response
                        .warnings
                        .push(dashboard_stale_section_warning("exceptions")),
                }
            }
            "tasks" | "my-work" => {
                match dashboard_tasks(db, company_name, user, &DashboardTasksQuerySpec::default())
                    .await
                {
                    Ok((tasks, next_cursor)) => {
                        response.tasks = tasks;
                        response.next_cursor = next_cursor;
                    }
                    Err(_) => response
                        .warnings
                        .push(dashboard_stale_section_warning("tasks")),
                }
            }
            "health" | "operational-health" => {
                if !has_permission(user, "search.admin") {
                    continue;
                }
                match dashboard_health(db, state).await {
                    Ok(health) => response.health = health,
                    Err(_) => response
                        .warnings
                        .push(dashboard_stale_section_warning("health")),
                }
            }
            "activity" => {
                match dashboard_activity(db, company_name, &DashboardActivityQuerySpec::default())
                    .await
                {
                    Ok((activity, next_cursor)) => {
                        response.activity = activity;
                        response.next_cursor = next_cursor;
                    }
                    Err(_) => response
                        .warnings
                        .push(dashboard_stale_section_warning("activity")),
                }
            }
            "preferences" => match dashboard_preferences_from_db(db, user).await {
                Ok(preferences) => response.preferences = preferences,
                Err(_) => response
                    .warnings
                    .push(dashboard_stale_section_warning("preferences")),
            },
            _ => {}
        }
    }

    filter_dashboard_response_for_user(response, user)
}

async fn dashboard_stream_polling_response(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
    sections: &[&'static str],
) -> DashboardResponse {
    let mut response = dashboard_refresh_response_from_db(state, db, user, sections).await;
    response.bulk = Some(dashboard_stream_bulk(&response, sections));
    response
}

fn dashboard_stream_bulk(
    response: &DashboardResponse,
    sections: &[&'static str],
) -> DashboardBulkResponse {
    let failed = response.warnings.len();
    let succeeded = sections.len().saturating_sub(failed);
    let mut changed = response.loads.len()
        + response.exceptions.len()
        + response.tasks.len()
        + response.health.len()
        + response.activity.len();

    if sections.contains(&"summary") {
        changed += 1;
    }
    if sections.contains(&"preferences") {
        changed += 1;
    }

    DashboardBulkResponse {
        succeeded,
        failed,
        skipped: 0,
        changed,
        message: Some("Stream poll".to_string()),
    }
}

fn dashboard_cache_policy(section: DashboardCacheSection) -> DashboardCachePolicy {
    match section {
        DashboardCacheSection::Summary => DashboardCachePolicy {
            section,
            ttl_seconds: 15,
            scope: DashboardCacheScope::Company,
        },
        DashboardCacheSection::Health => DashboardCachePolicy {
            section,
            ttl_seconds: 30,
            scope: DashboardCacheScope::UserPermission,
        },
        DashboardCacheSection::Activity => DashboardCachePolicy {
            section,
            ttl_seconds: 10,
            scope: DashboardCacheScope::Company,
        },
    }
}

fn dashboard_cache_section_for_route(route: &str) -> Option<DashboardCacheSection> {
    match route.trim() {
        "GET /api/dashboard/summary" => Some(DashboardCacheSection::Summary),
        "GET /api/dashboard/health" => Some(DashboardCacheSection::Health),
        "GET /api/dashboard/activity" => Some(DashboardCacheSection::Activity),
        _ => None,
    }
}

fn dashboard_cache_key(
    section: DashboardCacheSection,
    company_name: &str,
    user_email: Option<&str>,
    permissions: &[&str],
) -> String {
    let policy = dashboard_cache_policy(section);
    let section = match section {
        DashboardCacheSection::Summary => "summary",
        DashboardCacheSection::Health => "health",
        DashboardCacheSection::Activity => "activity",
    };
    let company = company_name.trim().to_ascii_lowercase();

    match policy.scope {
        DashboardCacheScope::Company => format!("dashboard:{section}:company:{company}"),
        DashboardCacheScope::UserPermission => {
            let mut permissions = permissions
                .iter()
                .map(|permission| permission.trim().to_ascii_lowercase())
                .filter(|permission| !permission.is_empty())
                .collect::<Vec<_>>();
            permissions.sort();
            permissions.dedup();
            let user = user_email
                .map(str::trim)
                .filter(|email| !email.is_empty())
                .unwrap_or("unknown")
                .to_ascii_lowercase();
            format!(
                "dashboard:{section}:company:{company}:user:{user}:perm:{}",
                permissions.join(",")
            )
        }
    }
}

fn dashboard_cache_invalidation_for_route(route: &str) -> Vec<DashboardCacheSection> {
    match route.trim() {
        "POST /api/dashboard/actions/create-task"
        | "POST /api/dashboard/actions/assign"
        | "POST /api/dashboard/actions/status"
        | "POST /api/dashboard/bulk" => vec![
            DashboardCacheSection::Summary,
            DashboardCacheSection::Activity,
        ],
        "POST /api/dashboard/refresh" => vec![
            DashboardCacheSection::Summary,
            DashboardCacheSection::Health,
            DashboardCacheSection::Activity,
        ],
        _ => Vec::new(),
    }
}

fn normalize_dashboard_stream_sections(
    sections: Option<&str>,
    user: &AuthUser,
) -> Result<Vec<&'static str>, &'static str> {
    let requested_sections = sections
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|section| !section.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    normalize_dashboard_refresh_sections(&requested_sections, user)
}

fn normalize_dashboard_refresh_sections(
    requested_sections: &[String],
    user: &AuthUser,
) -> Result<Vec<&'static str>, &'static str> {
    let raw_sections = if requested_sections.is_empty() {
        vec![
            "summary",
            "loads",
            "exceptions",
            "tasks",
            "health",
            "activity",
            "preferences",
        ]
    } else {
        requested_sections.iter().map(String::as_str).collect()
    };

    let mut sections = Vec::<&'static str>::new();
    for section in raw_sections {
        let Some(section) = dashboard_refresh_section_id(section) else {
            return Err("invalid_dashboard_refresh_section");
        };
        if matches!(section, "health" | "operational-health")
            && !has_permission(user, "search.admin")
        {
            continue;
        }
        if !sections.contains(&section) {
            sections.push(section);
        }
    }

    Ok(sections)
}

fn dashboard_refresh_section_id(value: &str) -> Option<&'static str> {
    match value.trim() {
        "summary" => Some("summary"),
        "loads" | "load-console" => Some("loads"),
        "exceptions" => Some("exceptions"),
        "tasks" | "my-work" => Some("tasks"),
        "health" | "operational-health" => Some("health"),
        "activity" => Some("activity"),
        "preferences" => Some("preferences"),
        _ => None,
    }
}

fn dashboard_stale_section_warning(section: &'static str) -> DashboardWarning {
    DashboardWarning {
        code: "stale_section".to_string(),
        section: Some(section.to_string()),
        message: "Section unavailable".to_string(),
    }
}

fn dashboard_correlation_id(headers: &HeaderMap) -> String {
    headers
        .get(CORRELATION_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

fn dashboard_json_response_with_correlation(
    response: DashboardResponse,
    correlation_id: &str,
) -> Response {
    let mut response = Json(response).into_response();
    if let Ok(value) = HeaderValue::from_str(correlation_id) {
        response.headers_mut().insert(CORRELATION_ID_HEADER, value);
    }
    response
}

fn api_error(status: StatusCode, code: &'static str) -> Response {
    dashboard_route_error_with_correlation(status, code, None, "")
}

fn dashboard_section_error(
    status: StatusCode,
    code: &'static str,
    section: &'static str,
) -> Response {
    dashboard_route_error(status, code, Some(section), None)
}

fn dashboard_route_error_with_correlation(
    status: StatusCode,
    code: &'static str,
    section: Option<&'static str>,
    correlation_id: &str,
) -> Response {
    dashboard_route_error(status, code, section, Some(correlation_id))
}

fn dashboard_route_error(
    status: StatusCode,
    code: &'static str,
    section: Option<&'static str>,
    correlation_id: Option<&str>,
) -> Response {
    let correlation_id = correlation_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let body = DashboardErrorBody {
        error: code,
        message: dashboard_error_message(code),
        correlation_id: correlation_id.clone(),
        retryable: dashboard_error_is_retryable(status, code),
        section,
    };
    let mut response = (status, Json(body)).into_response();
    if let Ok(value) = HeaderValue::from_str(&correlation_id) {
        response.headers_mut().insert(CORRELATION_ID_HEADER, value);
    }
    response
}

fn dashboard_rate_limit_tier(bucket: DashboardRateLimitBucket) -> RateLimitTier {
    match bucket {
        DashboardRateLimitBucket::Refresh => RateLimitTier::DashboardRefresh,
        DashboardRateLimitBucket::Search => RateLimitTier::DashboardSearch,
        DashboardRateLimitBucket::Bulk => RateLimitTier::DashboardBulk,
        DashboardRateLimitBucket::Action => RateLimitTier::DashboardAction,
        DashboardRateLimitBucket::Stream => RateLimitTier::DashboardStream,
        DashboardRateLimitBucket::Export => RateLimitTier::DashboardExport,
    }
}

fn dashboard_rate_limit_label(bucket: DashboardRateLimitBucket) -> &'static str {
    match bucket {
        DashboardRateLimitBucket::Refresh => "refresh",
        DashboardRateLimitBucket::Search => "search",
        DashboardRateLimitBucket::Bulk => "bulk",
        DashboardRateLimitBucket::Action => "action",
        DashboardRateLimitBucket::Stream => "stream",
        DashboardRateLimitBucket::Export => "export",
    }
}

async fn dashboard_check_rate_limit(
    state: &AppState,
    user: &AuthUser,
    bucket: DashboardRateLimitBucket,
) -> bool {
    let tier = dashboard_rate_limit_tier(bucket);
    let allowed = state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref());

    if !allowed {
        dashboard_record_rate_limit_event(state, user, bucket).await;
    }

    allowed
}

async fn dashboard_record_rate_limit_event(
    state: &AppState,
    user: &AuthUser,
    bucket: DashboardRateLimitBucket,
) {
    let Some(db) = &state.db else {
        return;
    };
    let bucket_label = dashboard_rate_limit_label(bucket);
    let event = SearchAuditEvent::rejected(
        Some(user.id),
        Some("rate_limited"),
        "dashboard",
        audit_filters(&[
            ("event_type", Some("rate_limited")),
            ("tier", Some(bucket_label)),
        ]),
        0,
    )
    .for_company(user.company_name.as_deref())
    .with_route("dashboard_rate_limit")
    .with_operation("rate_limited")
    .with_source("saber_tms");
    let _ = write_search_audit(db, event).await;
}

fn dashboard_rate_limited(correlation_id: Option<&str>) -> Response {
    dashboard_route_error_with_correlation(
        StatusCode::TOO_MANY_REQUESTS,
        "rate_limited",
        None,
        correlation_id.unwrap_or_default(),
    )
}

fn dashboard_error_message(code: &str) -> &'static str {
    match code {
        "authentication_required" => "Sign in required",
        "forbidden" | "dashboard_action_forbidden" | "dashboard_export_forbidden" => {
            "Access denied"
        }
        "rate_limited" => "Try again shortly",
        code if code.starts_with("invalid_") => "Invalid request",
        code if code.ends_with("_not_found") => "Record unavailable",
        code if code.contains("_query_failed")
            || code.contains("_write_failed")
            || code.contains("_delete_failed")
            || code.contains("_create_failed")
            || code.contains("_update_failed")
            || code == "database_unconfigured" =>
        {
            "Temporarily unavailable"
        }
        "dashboard_action_scope_mismatch" => "Record unavailable",
        _ => "Request failed",
    }
}

fn dashboard_error_is_retryable(status: StatusCode, code: &str) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || status == StatusCode::SERVICE_UNAVAILABLE
        || status == StatusCode::INTERNAL_SERVER_ERROR
        || code == "rate_limited"
}

#[derive(Debug)]
enum DashboardRecordHydrationError {
    InvalidId,
    Forbidden,
    Database,
}

impl From<sqlx::Error> for DashboardRecordHydrationError {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}

async fn dashboard_record_response_from_db(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
    record_kind: &'static str,
    record_id: &str,
) -> Result<Option<DashboardResponse>, DashboardRecordHydrationError> {
    let company_name =
        dashboard_company_scope(user).map_err(|_| DashboardRecordHydrationError::Forbidden)?;
    let mut response = empty_dashboard_response_for_user(user);

    match record_kind {
        "load" => {
            let id = dashboard_record_uuid(record_id)?;
            let Some(load) = dashboard_load_record(db, company_name, id).await? else {
                return Ok(None);
            };
            response.loads.push(load);
        }
        "task" => {
            let id = dashboard_record_uuid(record_id)?;
            let Some(task) = dashboard_task_record(db, company_name, user, id).await? else {
                return Ok(None);
            };
            response.tasks.push(task);
        }
        "exception" => {
            let id = dashboard_record_uuid(record_id)?;
            let Some(exception) = dashboard_exception_record(db, company_name, id).await? else {
                return Ok(None);
            };
            response.exceptions.push(exception);
        }
        "health" => {
            if !has_permission(user, "search.admin") {
                return Err(DashboardRecordHydrationError::Forbidden);
            }
            let health = dashboard_health(db, state).await?;
            let Some(record) = health
                .into_iter()
                .find(|record| record.provider == record_id.trim())
            else {
                return Ok(None);
            };
            response.health.push(record);
        }
        "activity" => {
            let id = dashboard_record_uuid(record_id)?;
            let Some(activity) = dashboard_activity_record(db, company_name, id).await? else {
                return Ok(None);
            };
            response.activity.push(activity);
        }
        _ => return Ok(None),
    }

    Ok(Some(filter_dashboard_response_for_user(response, user)))
}

fn dashboard_record_uuid(record_id: &str) -> Result<Uuid, DashboardRecordHydrationError> {
    Uuid::parse_str(record_id.trim()).map_err(|_| DashboardRecordHydrationError::InvalidId)
}

fn dashboard_record_kind(record_kind: &str) -> Option<&'static str> {
    match record_kind.trim() {
        "load" | "loads" => Some("load"),
        "task" | "tasks" => Some("task"),
        "exception" | "exceptions" => Some("exception"),
        "health" | "operational-health" => Some("health"),
        "activity" => Some("activity"),
        _ => None,
    }
}

fn dashboard_action_record_kind(record_kind: &str) -> Option<&'static str> {
    dashboard_record_kind(record_kind)
}

fn validate_dashboard_create_task_request(
    request: &DashboardCreateTaskRequest,
) -> Result<(), &'static str> {
    if request.title.trim().is_empty() {
        return Err("invalid_dashboard_action");
    }

    let source_kind = request
        .source_record_kind
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let source_id = request
        .source_record_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    match (source_kind, source_id) {
        (Some(kind), Some(id)) => {
            if dashboard_action_record_kind(kind).is_none() {
                return Err("invalid_dashboard_record_kind");
            }
            if dashboard_action_record_kind(kind) != Some("health") {
                dashboard_record_uuid(id).map_err(|_| "invalid_dashboard_record_id")?;
            } else if !dashboard_known_health_provider(id) {
                return Err("invalid_dashboard_record_id");
            }
        }
        (Some(_), None) | (None, Some(_)) => return Err("invalid_dashboard_action"),
        (None, None) => {}
    }

    if !dashboard_optional_email_is_valid(request.assignee_email.as_deref()) {
        return Err("invalid_dashboard_assignee");
    }

    let due_at = request.due_at.as_ref().map(DateTime::<Utc>::to_rfc3339);
    validate_dashboard_task_due_at(due_at.as_deref())?;

    Ok(())
}

fn validate_dashboard_assign_request(request: &DashboardAssignRequest) -> Result<(), &'static str> {
    if dashboard_action_record_kind(&request.record_kind).is_none() {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;
    if !dashboard_required_email_is_valid(&request.assignee_email) {
        return Err("invalid_dashboard_assignee");
    }
    Ok(())
}

fn validate_dashboard_status_request(request: &DashboardStatusRequest) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;
    if request.status.trim().is_empty() {
        return Err("invalid_dashboard_action");
    }
    if record_kind == "task" && !dashboard_task_status_is_valid(&request.status) {
        return Err("invalid_task_status");
    }
    Ok(())
}

fn validate_dashboard_push_loadboard_request(
    request: &DashboardPushLoadboardRequest,
) -> Result<(), &'static str> {
    dashboard_record_uuid(&request.load_id).map_err(|_| "invalid_dashboard_record_id")?;
    Ok(())
}

fn validate_dashboard_bulk_request(request: &DashboardBulkRequest) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    dashboard_bulk_record_ids(&request.record_ids)
        .map_err(|_| "invalid_dashboard_bulk_selection")?;

    match request.action.trim() {
        "status" => {
            let Some(status) = request
                .status
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            else {
                return Err("invalid_dashboard_action");
            };
            if record_kind == "task" && !dashboard_task_status_is_valid(status) {
                return Err("invalid_task_status");
            }
        }
        "assign" => {
            if !matches!(record_kind, "task" | "exception")
                || !dashboard_optional_email_is_valid(request.assignee_email.as_deref())
                || request
                    .assignee_email
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .is_none()
            {
                return Err("invalid_dashboard_assignee");
            }
        }
        "priority" => {
            if record_kind != "task" {
                return Err("invalid_dashboard_action");
            }
            let Some(priority) = request
                .priority
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            else {
                return Err("invalid_dashboard_action");
            };
            if dashboard_task_priority_token(priority).is_none() {
                return Err("invalid_task_priority");
            }
        }
        _ => return Err("invalid_dashboard_action"),
    }

    Ok(())
}

fn dashboard_optional_email_is_valid(raw: Option<&str>) -> bool {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => dashboard_email_is_valid(value),
        None => true,
    }
}

fn dashboard_required_email_is_valid(raw: &str) -> bool {
    let value = raw.trim();
    !value.is_empty() && dashboard_email_is_valid(value)
}

fn dashboard_email_is_valid(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.trim().is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

fn dashboard_task_lifecycle_statuses() -> Vec<&'static str> {
    vec!["open", "in_progress", "blocked", "completed", "cancelled"]
}

fn dashboard_task_status_token(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "started" | "working" => "in_progress".to_string(),
        "complete" | "done" | "closed" => "completed".to_string(),
        "canceled" => "cancelled".to_string(),
        value => value.to_string(),
    }
}

fn dashboard_task_status_is_valid(value: &str) -> bool {
    let token = dashboard_task_status_token(value);
    dashboard_task_lifecycle_statuses().contains(&token.as_str())
}

fn dashboard_task_transition_allowed(from: &str, to: &str) -> bool {
    let from = dashboard_task_status_token(from);
    let to = dashboard_task_status_token(to);
    if from == to {
        return false;
    }
    if !dashboard_task_status_is_valid(&from) || !dashboard_task_status_is_valid(&to) {
        return false;
    }
    match from.as_str() {
        "open" => matches!(
            to.as_str(),
            "in_progress" | "blocked" | "completed" | "cancelled"
        ),
        "in_progress" => matches!(to.as_str(), "open" | "blocked" | "completed" | "cancelled"),
        "blocked" => matches!(to.as_str(), "open" | "in_progress" | "cancelled"),
        "completed" | "cancelled" => to == "open",
        _ => false,
    }
}

#[cfg(test)]
fn dashboard_permission_policy_routes() -> Vec<DashboardPermissionPolicyRoute> {
    vec![
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard",
            permission: SEARCH_READ,
            purpose: "view",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/summary",
            permission: SEARCH_READ,
            purpose: "view",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/loads",
            permission: SEARCH_READ,
            purpose: "view",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/exceptions",
            permission: SEARCH_READ,
            purpose: "view",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/tasks",
            permission: SEARCH_READ,
            purpose: "view",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/health",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "admin health",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/activity",
            permission: SEARCH_READ,
            purpose: "view",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/preferences",
            permission: SEARCH_READ,
            purpose: "view preferences",
        },
        DashboardPermissionPolicyRoute {
            route: "PUT /api/dashboard/preferences",
            permission: SEARCH_READ,
            purpose: "write preferences",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/layouts",
            permission: SEARCH_READ,
            purpose: "view layouts",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/layouts",
            permission: SEARCH_READ,
            purpose: "write layouts",
        },
        DashboardPermissionPolicyRoute {
            route: "PUT /api/dashboard/layouts/:layout_id",
            permission: SEARCH_READ,
            purpose: "write layouts",
        },
        DashboardPermissionPolicyRoute {
            route: "DELETE /api/dashboard/layouts/:layout_id",
            permission: SEARCH_READ,
            purpose: "write layouts",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/refresh",
            permission: SEARCH_READ,
            purpose: "view refresh",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/stream",
            permission: SEARCH_READ,
            purpose: "view stream",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/records/:record_kind/:record_id",
            permission: SEARCH_READ,
            purpose: "record hydration",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/create-task",
            permission: SEARCH_READ,
            purpose: "create task",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/assign",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "assignment",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/status",
            permission: SEARCH_LOADS,
            purpose: "load status change",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/status",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "task or exception status change",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/push-loadboard",
            permission: SEARCH_LOADS,
            purpose: "push eligible load to STLoads",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/bulk",
            permission: SEARCH_LOADS,
            purpose: "bulk load status change",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/bulk",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "bulk assignment or task/exception status change",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/export",
            permission: DASHBOARD_EXPORT_PERMISSION,
            purpose: "export",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/export",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "admin export",
        },
    ]
}

fn dashboard_company_scope(user: &AuthUser) -> Result<&str, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "dashboard_company_scope_required"))
}

fn dashboard_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(DASHBOARD_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == DASHBOARD_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "dashboard_csrf_required"))
}

fn dashboard_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(DASHBOARD_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "dashboard_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "dashboard_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn dashboard_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    let payload = serde_json::to_vec(payload).unwrap_or_default();
    hasher.update(payload);
    hex::encode(hasher.finalize())
}

async fn dashboard_idempotency_claim<T: Serialize>(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<DashboardIdempotencyClaim, Response> {
    let key = dashboard_idempotency_key(headers)?;
    let request_hash = dashboard_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, DashboardIdempotencyStoredResponse>(
        r#"
        select request_hash,
               response_body,
               response_text,
               response_filename,
               response_content_type,
               http_status
        from dashboard_idempotency_keys
        where user_id = $1
          and route = $2
          and idempotency_key = $3
          and expires_at > now()
        "#,
    )
    .bind(user.id)
    .bind(route)
    .bind(&key)
    .fetch_optional(db)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(api_error(
                StatusCode::CONFLICT,
                "dashboard_idempotency_conflict",
            ));
        }
        if let Some(response) = dashboard_idempotency_replay_response(existing) {
            return Ok(DashboardIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "dashboard_idempotency_in_progress",
        ));
    }

    let company_name = dashboard_company_scope(user).unwrap_or_default();
    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into dashboard_idempotency_keys (
            id,
            user_id,
            company_name,
            route,
            idempotency_key,
            request_hash,
            expires_at
        )
        values ($1, $2, $3, $4, $5, $6, now() + ($7::int * interval '1 hour'))
        on conflict (user_id, route, idempotency_key) do update
        set id = excluded.id,
            company_name = excluded.company_name,
            request_hash = excluded.request_hash,
            response_body = null,
            response_text = null,
            response_filename = null,
            response_content_type = null,
            http_status = null,
            completed_at = null,
            expires_at = excluded.expires_at,
            created_at = now()
        where dashboard_idempotency_keys.expires_at <= now()
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(company_name)
    .bind(route)
    .bind(&key)
    .bind(request_hash)
    .bind(DASHBOARD_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "dashboard_idempotency_in_progress",
        ));
    }

    Ok(DashboardIdempotencyClaim::Reserved(
        DashboardIdempotencyReservation { id },
    ))
}

fn dashboard_idempotency_replay_response(
    existing: DashboardIdempotencyStoredResponse,
) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);

    let mut response = if let Some(body) = existing.response_body {
        (status, Json(body)).into_response()
    } else if let Some(text) = existing.response_text {
        let content_type = existing
            .response_content_type
            .unwrap_or_else(|| "text/plain; charset=utf-8".to_string());
        let filename = existing.response_filename.unwrap_or_default();
        let mut response = (status, text).into_response();
        if let Ok(value) = HeaderValue::from_str(&content_type) {
            response.headers_mut().insert(header::CONTENT_TYPE, value);
        }
        if !filename.trim().is_empty() {
            let disposition = format!(
                "attachment; filename=\"{}\"",
                dashboard_safe_export_filename(&filename)
            );
            if let Ok(value) = HeaderValue::from_str(&disposition) {
                response
                    .headers_mut()
                    .insert(header::CONTENT_DISPOSITION, value);
            }
        }
        response
    } else {
        return None;
    };

    response.headers_mut().insert(
        DASHBOARD_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn dashboard_store_idempotency_json<T: Serialize>(
    db: &PgPool,
    reservation: &DashboardIdempotencyReservation,
    status: StatusCode,
    body: &T,
) -> Result<(), sqlx::Error> {
    let body = serde_json::to_value(body).unwrap_or(serde_json::Value::Null);
    sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = $2,
            response_text = null,
            response_filename = null,
            response_content_type = 'application/json',
            http_status = $3,
            completed_at = now()
        where id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
}

async fn dashboard_store_idempotency_text(
    db: &PgPool,
    reservation: &DashboardIdempotencyReservation,
    status: StatusCode,
    body: &str,
    filename: &str,
    content_type: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = null,
            response_text = $2,
            response_filename = $3,
            response_content_type = $4,
            http_status = $5,
            completed_at = now()
        where id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body)
    .bind(filename)
    .bind(content_type)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
}

fn dashboard_require_view_permission(user: &AuthUser) -> Result<(), Response> {
    if !has_permission(user, SEARCH_READ) {
        return Err(api_error(StatusCode::FORBIDDEN, "dashboard_view_forbidden"));
    }
    dashboard_company_scope(user).map(|_| ())
}

fn dashboard_require_admin_permission(user: &AuthUser) -> Result<(), Response> {
    if !has_permission(user, DASHBOARD_ADMIN_PERMISSION) {
        return Err(api_error(StatusCode::FORBIDDEN, "forbidden"));
    }
    dashboard_company_scope(user).map(|_| ())
}

fn dashboard_require_export_permission(user: &AuthUser) -> Result<(), Response> {
    if !dashboard_has_export_permission(user) {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "dashboard_export_forbidden",
        ));
    }
    dashboard_company_scope(user).map(|_| ())
}

fn dashboard_action_requires_permission(
    user: &AuthUser,
    action: &str,
    record_kind: &str,
) -> Result<(), Response> {
    let allowed = match action {
        "create-task" => has_permission(user, SEARCH_READ),
        "assign" => has_permission(user, DASHBOARD_ADMIN_PERMISSION),
        "push-loadboard" if record_kind == "load" => has_permission(user, SEARCH_LOADS),
        "status" if record_kind == "load" => has_permission(user, SEARCH_LOADS),
        "status" if matches!(record_kind, "task" | "exception") => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
        _ => false,
    };

    if !allowed {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "dashboard_action_forbidden",
        ));
    }
    dashboard_company_scope(user).map(|_| ())
}

fn dashboard_action_bulk(message: &str) -> DashboardBulkResponse {
    DashboardBulkResponse {
        succeeded: 1,
        failed: 0,
        skipped: 0,
        changed: 1,
        message: Some(message.to_string()),
    }
}

fn dashboard_bulk_record_ids(record_ids: &[String]) -> Result<(Vec<Uuid>, usize), Response> {
    if record_ids.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_dashboard_bulk_selection",
        ));
    }

    let mut seen = HashSet::new();
    let mut selected = Vec::with_capacity(record_ids.len());
    let mut skipped = 0;

    for record_id in record_ids {
        let id = dashboard_record_uuid(record_id)
            .map_err(|_| api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_bulk_selection"))?;
        if seen.insert(id) {
            selected.push(id);
        } else {
            skipped += 1;
        }
    }

    if selected.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_dashboard_bulk_selection",
        ));
    }

    Ok((selected, skipped))
}

fn dashboard_bulk_response(
    succeeded: usize,
    failed: usize,
    skipped: usize,
    changed: usize,
    message: &str,
) -> DashboardBulkResponse {
    DashboardBulkResponse {
        succeeded,
        failed,
        skipped,
        changed,
        message: Some(message.to_string()),
    }
}

fn dashboard_export_section(section: Option<&str>) -> Option<&'static str> {
    match section.unwrap_or("loads").trim() {
        "" | "loads" | "load" | "load-console" | "load_console" => Some("loads"),
        "exceptions" | "exception" => Some("exceptions"),
        "tasks" | "task" | "my-work" | "my_work" => Some("tasks"),
        _ => None,
    }
}

fn dashboard_has_export_permission(user: &AuthUser) -> bool {
    has_permission(user, DASHBOARD_EXPORT_PERMISSION)
        || has_permission(user, DASHBOARD_ADMIN_PERMISSION)
}

fn dashboard_audit_event(
    user: &AuthUser,
    route: &str,
    operation: &str,
    result_type: Option<&str>,
    record_id: Option<&str>,
    filters: serde_json::Value,
    result_count: usize,
    duration_ms: u128,
    correlation_id: Option<&str>,
    success: bool,
) -> SearchAuditEvent {
    let event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "dashboard",
            filters,
            result_count,
            duration_ms,
        )
    } else {
        SearchAuditEvent::rejected(Some(user.id), None, "dashboard", filters, duration_ms)
    };

    event
        .for_company(Some(dashboard_company_scope(&user).unwrap_or_default()))
        .with_route(route)
        .with_operation(operation)
        .with_record(result_type, record_id)
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

async fn dashboard_write_audit(
    db: &PgPool,
    user: &AuthUser,
    route: &str,
    operation: &str,
    result_type: Option<&str>,
    record_id: Option<&str>,
    filters: serde_json::Value,
    result_count: usize,
    started: Instant,
    correlation_id: Option<&str>,
    success: bool,
) {
    let event = dashboard_audit_event(
        user,
        route,
        operation,
        result_type,
        record_id,
        filters,
        result_count,
        started.elapsed().as_millis(),
        correlation_id,
        success,
    );
    let _ = write_search_audit(db, event).await;
}

fn dashboard_preferences_audit_filters(preferences: &DashboardPreferences) -> serde_json::Value {
    serde_json::json!({
        "layout_count": preferences.layout.len(),
        "column_count": preferences.columns.len(),
        "open_section_count": preferences.open_sections.len(),
        "saved_layout_count": preferences.saved_layouts.len(),
        "inspector_pinned": preferences.inspector_pinned,
        "inspector_collapsed": preferences.inspector_collapsed,
        "active_layout_id": preferences.active_layout_id,
    })
}

fn dashboard_sections_audit_filters(sections: &[&str]) -> serde_json::Value {
    serde_json::json!({
        "sections": sections,
        "section_count": sections.len(),
    })
}

fn dashboard_action_audit_filters(
    action: &str,
    record_kind: &str,
    record_id: Option<&str>,
    extra: Option<(&str, &str)>,
) -> serde_json::Value {
    let mut value = serde_json::json!({
        "action": action,
        "record_kind": record_kind,
        "record_id": record_id,
    });

    if let (Some((key, extra_value)), Some(object)) = (extra, value.as_object_mut()) {
        object.insert(
            key.to_string(),
            serde_json::Value::String(extra_value.to_string()),
        );
    }

    value
}

fn dashboard_bulk_audit_filters(
    request: &DashboardBulkRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": request.action.trim(),
        "record_kind": record_kind,
        "record_ids": request.record_ids,
        "record_count": request.record_ids.len(),
        "status": request.status,
        "priority": request.priority,
        "assignee_email": request.assignee_email,
    })
}

async fn dashboard_export_audit(
    db: &PgPool,
    user: &AuthUser,
    query: &DashboardExportQuery,
    success: bool,
    result_count: usize,
    started: Instant,
    correlation_id: &str,
) {
    let scope = dashboard_export_section(query.section.as_deref()).unwrap_or("invalid");
    let filters = if scope == "tasks" {
        dashboard_task_export_audit_filters(query, result_count)
    } else {
        dashboard_export_audit_filters(query, result_count)
    };
    let event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            query.q.as_deref(),
            &format!("dashboard_export:{scope}"),
            filters,
            result_count,
            started.elapsed().as_millis(),
        )
    } else {
        SearchAuditEvent::rejected(
            Some(user.id),
            query.q.as_deref(),
            &format!("dashboard_export:{scope}"),
            filters,
            started.elapsed().as_millis(),
        )
    }
    .for_company(Some(dashboard_company_scope(&user).unwrap_or_default()))
    .with_route("GET /api/dashboard/export")
    .with_operation("export")
    .with_source("saber_tms")
    .with_correlation_id(Some(correlation_id));

    let _ = write_search_audit(db, event).await;
}

fn dashboard_export_audit_filters(
    query: &DashboardExportQuery,
    result_count: usize,
) -> serde_json::Value {
    let mut filters = audit_filters(&[
        ("section", query.section.as_deref()),
        ("status", query.status.as_deref()),
        ("customer", query.customer.as_deref()),
        ("carrier", query.carrier.as_deref()),
        ("owner", query.owner.as_deref()),
        ("exception", query.exception.as_deref()),
        ("sort", query.sort.as_deref()),
        ("view", query.view.as_deref()),
        ("priority", query.priority.as_deref()),
        ("due", query.due.as_deref()),
        ("type", query.r#type.as_deref()),
        ("related", query.related.as_deref()),
    ]);
    dashboard_export_attach_control_filters(&mut filters, result_count);
    filters
}

fn dashboard_task_export_audit_filters(
    query: &DashboardExportQuery,
    result_count: usize,
) -> serde_json::Value {
    let mut filters = audit_filters(&[
        ("section", Some("tasks")),
        ("query", query.q.as_deref()),
        ("status", query.status.as_deref()),
        ("owner", query.owner.as_deref()),
        ("sort", query.sort.as_deref()),
        ("view", query.view.as_deref()),
        ("priority", query.priority.as_deref()),
        ("queue", query.queue.as_deref()),
        ("due", query.due.as_deref()),
        ("type", query.r#type.as_deref()),
        ("source", query.source.as_deref()),
        ("related_type", query.related_type.as_deref()),
        ("related", query.related.as_deref()),
        ("sla", query.sla.as_deref()),
        ("escalation", query.escalation.as_deref()),
    ]);
    dashboard_export_attach_control_filters(&mut filters, result_count);
    if let Some(object) = filters.as_object_mut() {
        object.insert(
            "audit_sink".to_string(),
            serde_json::Value::String(DASHBOARD_EXPORT_AUDIT_SINK.to_string()),
        );
        object.insert(
            "route_context".to_string(),
            serde_json::Value::String(DASHBOARD_TASK_EXPORT_ROUTE_CONTEXT.to_string()),
        );
        object.insert(
            "restricted_fields_excluded".to_string(),
            serde_json::Value::Bool(true),
        );
        object.insert(
            "columns".to_string(),
            serde_json::Value::Array(
                DASHBOARD_TASK_EXPORT_COLUMNS
                    .iter()
                    .map(|column| serde_json::Value::String((*column).to_string()))
                    .collect(),
            ),
        );
    }
    filters
}

fn dashboard_export_attach_control_filters(filters: &mut serde_json::Value, result_count: usize) {
    if let Some(object) = filters.as_object_mut() {
        object.insert(
            "max_rows".to_string(),
            serde_json::Value::Number(DASHBOARD_EXPORT_MAX_ROWS.into()),
        );
        object.insert(
            "row_count".to_string(),
            serde_json::Value::Number((result_count as u64).into()),
        );
        object.insert(
            "frequency_bucket".to_string(),
            serde_json::Value::String(
                dashboard_rate_limit_label(DashboardRateLimitBucket::Export).to_string(),
            ),
        );
    }
}

struct DashboardCsvExport {
    chunks: Vec<String>,
    row_count: usize,
    filename: String,
}

impl DashboardCsvExport {
    fn new(chunks: Vec<String>, row_count: usize, filename: &str) -> Self {
        Self {
            chunks,
            row_count,
            filename: filename.to_string(),
        }
    }

    fn single(csv: String, row_count: usize, filename: &str) -> Self {
        Self::new(vec![csv], row_count, filename)
    }

    fn as_text(&self) -> String {
        self.chunks.concat()
    }
}

async fn dashboard_loads_export_csv(
    db: &PgPool,
    company_name: &str,
    query: &DashboardLoadsQuerySpec,
) -> Result<DashboardCsvExport, sqlx::Error> {
    let (loads, _) = dashboard_loads(db, company_name, query).await?;
    let count = loads.len();
    let mut csv = String::from(
        "id,load,status,customer,origin,destination,pickup,delivery,carrier,owner,updated,route\n",
    );

    for load in loads {
        csv.push_str(
            &[
                dashboard_csv_cell(&load.id),
                dashboard_csv_cell(&load.load_number),
                dashboard_csv_cell(&load.status),
                dashboard_csv_cell(&load.customer),
                dashboard_csv_cell(&load.origin),
                dashboard_csv_cell(&load.destination),
                dashboard_csv_cell(
                    &load
                        .pickup_at
                        .map(|value| value.to_rfc3339())
                        .unwrap_or_default(),
                ),
                dashboard_csv_cell(
                    &load
                        .delivery_at
                        .map(|value| value.to_rfc3339())
                        .unwrap_or_default(),
                ),
                dashboard_csv_cell(load.carrier.as_deref().unwrap_or_default()),
                dashboard_csv_cell(load.owner.as_deref().unwrap_or_default()),
                dashboard_csv_cell(&load.updated_at.to_rfc3339()),
                dashboard_csv_cell(&load.route_target),
            ]
            .join(","),
        );
        csv.push('\n');
    }

    Ok(DashboardCsvExport::single(
        csv,
        count,
        "saber-dashboard-loads.csv",
    ))
}

async fn dashboard_exceptions_export_csv(
    db: &PgPool,
    company_name: &str,
    query: &DashboardExceptionsQuerySpec,
) -> Result<DashboardCsvExport, sqlx::Error> {
    let (exceptions, _) = dashboard_exceptions(db, company_name, query).await?;
    let count = exceptions.len();
    let mut csv =
        String::from("id,type,severity,source_kind,source_id,owner,status,updated,route\n");

    for exception in exceptions {
        csv.push_str(
            &[
                dashboard_csv_cell(&exception.id),
                dashboard_csv_cell(&exception.exception_type),
                dashboard_csv_cell(&exception.severity),
                dashboard_csv_cell(&exception.source_record_kind),
                dashboard_csv_cell(&exception.source_record_id),
                dashboard_csv_cell(exception.owner.as_deref().unwrap_or_default()),
                dashboard_csv_cell(&exception.status),
                dashboard_csv_cell(
                    &exception
                        .updated_at
                        .map(|value| value.to_rfc3339())
                        .unwrap_or_default(),
                ),
                dashboard_csv_cell(&exception.route_target),
            ]
            .join(","),
        );
        csv.push('\n');
    }

    Ok(DashboardCsvExport::single(
        csv,
        count,
        "saber-dashboard-exceptions.csv",
    ))
}

async fn dashboard_tasks_export_csv(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: &DashboardTasksQuerySpec,
) -> Result<DashboardCsvExport, sqlx::Error> {
    let (tasks, _) = dashboard_tasks(db, company_name, user, query).await?;
    let count = tasks.len();
    Ok(DashboardCsvExport::new(
        dashboard_tasks_export_csv_chunks(tasks),
        count,
        "saber-dashboard-tasks.csv",
    ))
}

fn dashboard_tasks_export_csv_chunks(tasks: Vec<DashboardTask>) -> Vec<String> {
    let mut chunks = Vec::with_capacity(tasks.len() + 1);
    chunks.push(dashboard_task_export_header());

    for task in tasks {
        let mut row = [
            dashboard_csv_cell(&task.id),
            dashboard_csv_cell(&task.title),
            dashboard_csv_cell(&task.status),
            dashboard_csv_cell(task.priority.as_deref().unwrap_or_default()),
            dashboard_csv_cell(task.owner.as_deref().unwrap_or_default()),
            dashboard_csv_cell(task.queue.as_deref().unwrap_or_default()),
            dashboard_csv_cell(
                &task
                    .due_at
                    .map(|value| value.to_rfc3339())
                    .unwrap_or_default(),
            ),
            dashboard_csv_cell(task.source_record_kind.as_deref().unwrap_or_default()),
            dashboard_csv_cell(task.source_record_id.as_deref().unwrap_or_default()),
            dashboard_csv_cell(task.source.as_deref().unwrap_or_default()),
            dashboard_csv_cell(
                &task
                    .updated_at
                    .map(|value| value.to_rfc3339())
                    .unwrap_or_default(),
            ),
            dashboard_csv_cell(task.sla_state.as_deref().unwrap_or_default()),
            dashboard_csv_cell(&task.route_target),
        ]
        .join(",");
        row.push('\n');
        chunks.push(row);
    }

    chunks
}

fn dashboard_task_export_header() -> String {
    format!("{}\n", DASHBOARD_TASK_EXPORT_COLUMNS.join(","))
}

fn dashboard_task_export_restricted_fields() -> &'static [&'static str] {
    DASHBOARD_TASK_EXPORT_RESTRICTED_FIELDS
}

fn dashboard_streaming_csv_response(chunks: Vec<String>, filename: &str) -> Response {
    let disposition = format!(
        "attachment; filename=\"{}\"",
        dashboard_safe_export_filename(filename)
    );
    let disposition = HeaderValue::from_str(&disposition).unwrap_or_else(|_| {
        HeaderValue::from_static("attachment; filename=\"saber-dashboard-export.csv\"")
    });
    let csv_stream = stream::iter(
        chunks
            .into_iter()
            .map(|chunk| Ok::<Bytes, Infallible>(Bytes::from(chunk))),
    );
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    headers.insert(header::CONTENT_DISPOSITION, disposition);

    (headers, Body::from_stream(csv_stream)).into_response()
}

fn dashboard_csv_cell(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

fn dashboard_safe_export_filename(filename: &str) -> String {
    let safe = filename
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    let safe = safe.trim_matches('-').to_string();
    if safe.ends_with(".csv") && safe.len() > ".csv".len() {
        safe
    } else {
        "saber-dashboard-export.csv".to_string()
    }
}

async fn dashboard_company_user_id(
    db: &PgPool,
    company_name: &str,
    email: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from users
        where lower(email) = lower($2)
          and disabled = false
          and company_name = $1
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(email.trim())
    .fetch_optional(db)
    .await
}

async fn dashboard_source_record_exists(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: &str,
) -> Result<bool, sqlx::Error> {
    let exists = match record_kind {
        "load" => {
            let record_id = match Uuid::parse_str(record_id.trim()) {
                Ok(id) => id,
                Err(_) => return Ok(false),
            };
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from loads where id = $2 and company_name = $1)",
            )
            .bind(company_name)
            .bind(record_id)
            .fetch_one(db)
            .await?
        }
        "task" | "exception" => {
            let record_id = match Uuid::parse_str(record_id.trim()) {
                Ok(id) => id,
                Err(_) => return Ok(false),
            };
            let entity_guard = if record_kind == "exception" {
                " and entity_type in ('load', 'exception', 'health')"
            } else {
                ""
            };
            let sql = format!(
                "select exists(select 1 from tasks where id = $2 and company_name = $1{entity_guard})"
            );
            sqlx::query_scalar::<_, bool>(&sql)
                .bind(company_name)
                .bind(record_id)
                .fetch_one(db)
                .await?
        }
        "activity" => {
            let record_id = match Uuid::parse_str(record_id.trim()) {
                Ok(id) => id,
                Err(_) => return Ok(false),
            };
            sqlx::query_scalar::<_, bool>(
                r#"
                select exists(
                    select 1 from load_events
                    join loads on loads.id = load_events.load_id
                    where load_events.id = $2
                      and loads.company_name = $1
                )
                "#,
            )
            .bind(company_name)
            .bind(record_id)
            .fetch_one(db)
            .await?
        }
        "health" => dashboard_known_health_provider(record_id),
        _ => false,
    };

    Ok(exists)
}

fn dashboard_known_health_provider(provider: &str) -> bool {
    matches!(
        provider.trim(),
        "database" | "loadboard" | "search" | "document" | "auth" | "stloads"
    )
}

async fn dashboard_insert_task(
    db: &PgPool,
    company_name: &str,
    title: &str,
    entity_type: &str,
    entity_id: Option<Uuid>,
    source_record_ref: Option<&str>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
    created_by_user_id: Uuid,
) -> Result<DashboardTask, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardTaskRow>(
        r#"
        insert into tasks (
            id,
            entity_type,
            entity_id,
            title,
            status,
            assigned_user_id,
            due_at,
            company_name,
            source_record_ref,
            priority,
            source,
            created_by_user_id
        )
        values ($1, $2, $3, $4, 'open', $5, $6, $7, $8, 'normal', 'dashboard', $9)
        returning
            id,
            title,
            status,
            coalesce(nullif(task_type, ''), 'load_follow_up') as task_type,
            priority,
            null::text as owner,
            queue,
            due_at,
            coalesce(source_record_ref, entity_id::text) as source_record_id,
            entity_type as source_record_kind,
            source,
            null::text as created_by,
            updated_at,
            case
                when status in ('done', 'closed', 'cancelled') then 'closed'
                when due_at < now() then 'overdue'
                when due_at <= now() + interval '24 hours' then 'due_soon'
                when updated_at <= now() - (case
                    when lower(coalesce(priority, '')) in ('critical', 'high') then 4
                    when lower(coalesce(priority, '')) = 'low' then 72
                    when coalesce(nullif(task_type, ''), 'load_follow_up') in ('stloads_sync_issue', 'tracking_check') then 6
                    else 24
                end * interval '1 hour') then 'stale'
                when due_at is null then 'no_due_date'
                else 'open'
            end as sla_state
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(entity_type)
    .bind(entity_id)
    .bind(title)
    .bind(assigned_user_id)
    .bind(due_at)
    .bind(company_name)
    .bind(source_record_ref)
    .bind(created_by_user_id)
    .fetch_one(db)
    .await?;

    Ok(row.into())
}

async fn dashboard_assign_record(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    assignee_id: Uuid,
) -> Result<bool, sqlx::Error> {
    match record_kind {
        "load" => {
            let result = sqlx::query(
                r#"
                update loads
                set assigned_user_id = $3,
                    updated_at = now()
                where loads.id = $2
                  and loads.company_name = $1
                "#,
            )
            .bind(company_name)
            .bind(record_id)
            .bind(assignee_id)
            .execute(db)
            .await?;
            Ok(result.rows_affected() == 1)
        }
        "task" | "exception" => {
            let entity_guard = if record_kind == "exception" {
                " and tasks.entity_type in ('load', 'exception', 'health')"
            } else {
                ""
            };
            let sql = format!(
                r#"
                update tasks
                set assigned_user_id = $3,
                    updated_at = now()
                where tasks.id = $2
                  and tasks.company_name = $1
                  {entity_guard}
                "#
            );

            let result = sqlx::query(&sql)
                .bind(company_name)
                .bind(record_id)
                .bind(assignee_id)
                .execute(db)
                .await?;
            Ok(result.rows_affected() == 1)
        }
        _ => Ok(false),
    }
}

async fn dashboard_bulk_assign_records(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_ids: &[Uuid],
    assignee_id: Uuid,
    skipped: usize,
) -> Result<DashboardBulkResponse, sqlx::Error> {
    if !matches!(record_kind, "load" | "task" | "exception") {
        return Ok(dashboard_bulk_response(
            0,
            record_ids.len(),
            skipped,
            0,
            "Bulk assignment rejected",
        ));
    }

    let mut succeeded = 0;
    let mut failed = 0;
    for record_id in record_ids {
        match dashboard_assign_record(db, company_name, record_kind, *record_id, assignee_id)
            .await?
        {
            true => succeeded += 1,
            false => failed += 1,
        }
    }

    Ok(dashboard_bulk_response(
        succeeded,
        failed,
        skipped,
        succeeded,
        "Bulk assignment updated",
    ))
}

async fn dashboard_bulk_update_status(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_ids: &[Uuid],
    status: &str,
    skipped: usize,
) -> Result<DashboardBulkResponse, sqlx::Error> {
    let mut succeeded = 0;
    let mut failed = 0;

    for record_id in record_ids {
        let updated = match record_kind {
            "load" => {
                sqlx::query_scalar::<_, bool>(
                    r#"
                    update loads
                    set status = $3,
                        updated_at = now()
                    where id = $2
                      and company_name = $1
                    returning true
                    "#,
                )
                .bind(company_name)
                .bind(record_id)
                .bind(status)
                .fetch_optional(db)
                .await?
            }
            "task" | "exception" => {
                if record_kind == "task" {
                    let current_status = sqlx::query_scalar::<_, String>(
                        r#"
                        select status
                        from tasks
                        where id = $2
                          and company_name = $1
                        "#,
                    )
                    .bind(company_name)
                    .bind(record_id)
                    .fetch_optional(db)
                    .await?;
                    let Some(current_status) = current_status else {
                        failed += 1;
                        continue;
                    };
                    if !dashboard_task_transition_allowed(&current_status, status) {
                        failed += 1;
                        continue;
                    }
                }
                let entity_guard = if record_kind == "exception" {
                    " and entity_type in ('load', 'exception', 'health')"
                } else {
                    ""
                };
                let sql = format!(
                    r#"
                    update tasks
                    set status = $3,
                        updated_at = now()
                    where id = $2
                      and company_name = $1
                      {entity_guard}
                    returning true
                    "#
                );
                sqlx::query_scalar::<_, bool>(&sql)
                    .bind(company_name)
                    .bind(record_id)
                    .bind(status)
                    .fetch_optional(db)
                    .await?
            }
            _ => None,
        };

        if updated == Some(true) {
            succeeded += 1;
        } else {
            failed += 1;
        }
    }

    Ok(dashboard_bulk_response(
        succeeded,
        failed,
        skipped,
        succeeded,
        "Bulk status updated",
    ))
}

async fn dashboard_bulk_update_priority(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_ids: &[Uuid],
    priority: &str,
    skipped: usize,
) -> Result<DashboardBulkResponse, sqlx::Error> {
    if record_kind != "task" {
        return Ok(dashboard_bulk_response(
            0,
            record_ids.len(),
            skipped,
            0,
            "Bulk priority rejected",
        ));
    }

    let mut succeeded = 0;
    let mut failed = 0;
    for record_id in record_ids {
        let updated = sqlx::query_scalar::<_, bool>(
            r#"
            update tasks
            set priority = $3,
                updated_at = now()
            where id = $2
              and company_name = $1
            returning true
            "#,
        )
        .bind(company_name)
        .bind(record_id)
        .bind(priority)
        .fetch_optional(db)
        .await?;

        if updated == Some(true) {
            succeeded += 1;
        } else {
            failed += 1;
        }
    }

    Ok(dashboard_bulk_response(
        succeeded,
        failed,
        skipped,
        succeeded,
        "Bulk priority updated",
    ))
}

async fn dashboard_load_can_be_pushed(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(dashboard_load_record(db, company_name, load_id)
        .await?
        .as_ref()
        .map(dashboard_loadboard_push_is_eligible)
        .unwrap_or(false))
}

fn dashboard_loadboard_push_is_eligible(load: &DashboardLoad) -> bool {
    let status = load.status.trim().to_ascii_lowercase();
    if matches!(
        status.as_str(),
        "cancelled" | "canceled" | "closed" | "delivered" | "void"
    ) {
        return false;
    }

    let push_status = load
        .push_status
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase();
    !matches!(
        push_status.as_str(),
        "queued" | "posted" | "pushed" | "published" | "synced" | "closed"
    )
}

async fn dashboard_insert_loadboard_push_event(
    db: &PgPool,
    load_id: Uuid,
    actor_user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, 'stloads_push_queued', $3, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(actor_user_id)
    .bind(serde_json::json!({
        "push_status": "queued",
        "loadboard_source_id": "stloads",
        "route": "POST /api/loadboard/stloads/push",
        "queued_by": "dashboard"
    }))
    .execute(db)
    .await?;

    Ok(())
}

async fn dashboard_update_record_status(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    status: &str,
) -> Result<Option<DashboardResponse>, sqlx::Error> {
    let mut response = DashboardResponse::empty();
    response.bulk = Some(dashboard_action_bulk("Status updated"));

    match record_kind {
        "load" => {
            let updated = sqlx::query_scalar::<_, bool>(
                r#"
                update loads
                set status = $3,
                    updated_at = now()
                where id = $2
                  and company_name = $1
                returning true
                "#,
            )
            .bind(company_name)
            .bind(record_id)
            .bind(status)
            .fetch_optional(db)
            .await?;
            if updated != Some(true) {
                return Ok(None);
            }
            if let Some(load) = dashboard_load_record(db, company_name, record_id).await? {
                response.loads.push(load);
            }
        }
        "task" | "exception" => {
            if record_kind == "task" {
                let current_status = sqlx::query_scalar::<_, String>(
                    r#"
                    select status
                    from tasks
                    where id = $2
                      and company_name = $1
                    "#,
                )
                .bind(company_name)
                .bind(record_id)
                .fetch_optional(db)
                .await?;
                let Some(current_status) = current_status else {
                    return Ok(None);
                };
                if !dashboard_task_transition_allowed(&current_status, status) {
                    return Ok(None);
                }
            }
            let entity_guard = if record_kind == "exception" {
                " and entity_type in ('load', 'exception', 'health')"
            } else {
                ""
            };
            let sql = format!(
                r#"
                update tasks
                set status = $3,
                    updated_at = now()
                where id = $2
                  and company_name = $1
                  {entity_guard}
                returning true
                "#
            );
            let updated = sqlx::query_scalar::<_, bool>(&sql)
                .bind(company_name)
                .bind(record_id)
                .bind(status)
                .fetch_optional(db)
                .await?;
            if updated != Some(true) {
                return Ok(None);
            }
            if record_kind == "exception" {
                if let Some(exception) =
                    dashboard_exception_record(db, company_name, record_id).await?
                {
                    response.exceptions.push(exception);
                }
            } else if let Some(task) = dashboard_task_record(
                db,
                company_name,
                &AuthUser {
                    id: Uuid::nil(),
                    email: String::new(),
                    display_name: String::new(),
                    company_name: Some(company_name.to_string()),
                    permissions: vec!["search.admin".to_string()],
                },
                record_id,
            )
            .await?
            {
                response.tasks.push(task);
            }
        }
        _ => return Ok(None),
    }

    Ok(Some(response))
}

async fn dashboard_summary(
    db: &PgPool,
    company_name: &str,
) -> Result<DashboardSummary, sqlx::Error> {
    let counts = sqlx::query_as::<_, DashboardSummaryCounts>(
        r#"
        select
            count(*) filter (where status not in ('delivered', 'cancelled'))::bigint as active_loads,
            count(*) filter (where status in ('entered', 'uncovered'))::bigint as uncovered_loads,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and lower(title) like '%late pickup%'
                  and company_name = $1
            ) as late_pickups,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and lower(title) like '%late delivery%'
                  and company_name = $1
            ) as late_deliveries,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and entity_type in ('load', 'exception', 'health')
                  and company_name = $1
            ) as open_exceptions,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and due_at is not null
                  and due_at < now()
                  and company_name = $1
            ) as overdue_tasks,
            max(updated_at) as last_refreshed_at
        from loads
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await?;

    Ok(DashboardSummary {
        active_loads: counts.active_loads,
        uncovered_loads: counts.uncovered_loads,
        late_pickups: counts.late_pickups,
        late_deliveries: counts.late_deliveries,
        open_exceptions: counts.open_exceptions,
        overdue_tasks: counts.overdue_tasks,
        last_refreshed_at: counts.last_refreshed_at,
    })
}

async fn dashboard_loads(
    db: &PgPool,
    company_name: &str,
    query: &DashboardLoadsQuerySpec,
) -> Result<(Vec<DashboardLoad>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let rows = sqlx::query_as::<_, DashboardLoadRow>(
        r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            coalesce(customers.name, '') as customer,
            coalesce(origin.city || ', ' || origin.state, origin.name, '') as origin,
            coalesce(destination.city || ', ' || destination.state, destination.name, '') as destination,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier_id,
            carrier_event.carrier,
            load_owner.email as owner,
            loads.updated_at,
            loadboard_event.loadboard_source_id,
            loadboard_event.push_status,
            loadboard_event.last_sync_at as loadboard_last_sync_at,
            loadboard_event.sync_error as loadboard_sync_error
        from loads
        left join customers on customers.id = loads.customer_id
            and customers.company_name = loads.company_name
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and load_owner.company_name = loads.company_name
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'pickup_at'
                  or load_events.event_data ? 'pickup'
                  or load_events.event_data ? 'pickup_window_start'
                  or load_events.event_data ? 'delivery_at'
                  or load_events.event_data ? 'delivery'
                  or load_events.event_data ? 'delivery_window_start'
              )
            order by load_events.created_at desc
            limit 1
        ) schedule_event on true
        left join lateral (
            select
                case
                    when load_events.event_data->>'carrier_id' ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                    then (load_events.event_data->>'carrier_id')::uuid
                    else null::uuid
                end as carrier_id,
                load_events.event_data->>'carrier' as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select
                nullif(coalesce(
                    load_events.event_data->>'loadboard_source_id',
                    load_events.event_data->>'stloads_id',
                    load_events.event_data->>'loadboard_post_id',
                    load_events.event_data->>'remote_load_id'
                ), '') as loadboard_source_id,
                nullif(coalesce(
                    load_events.event_data->>'push_status',
                    load_events.event_data->>'status',
                    case
                        when load_events.event_type ilike '%queued%' then 'queued'
                        when load_events.event_type ilike '%posted%' then 'posted'
                        when load_events.event_type ilike '%withdrawn%' then 'withdrawn'
                        when load_events.event_type ilike '%closed%' then 'closed'
                        when load_events.event_type ilike '%stloads%' or load_events.event_type ilike '%loadboard%' then 'posted'
                        else null::text
                    end
                ), '') as push_status
                ,
                load_events.created_at as last_sync_at,
                nullif(coalesce(
                    load_events.event_data->>'sync_error',
                    load_events.event_data->>'error',
                    load_events.event_data->>'failure_reason'
                ), '') as sync_error
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_type ilike '%loadboard%'
                  or load_events.event_data ? 'loadboard_source_id'
                  or load_events.event_data ? 'stloads_id'
                  or load_events.event_data ? 'loadboard_post_id'
                  or load_events.event_data ? 'remote_load_id'
                  or load_events.event_data ? 'push_status'
              )
            order by load_events.created_at desc
            limit 1
        ) loadboard_event on true
        where loads.company_name = $1
          and ($2::text is null or loads.status ilike $2 escape '\')
          and (
              ($10::uuid is not null and loads.customer_id = $10)
              or ($10::uuid is null and ($3::text is null or customers.name ilike $3 escape '\'))
          )
          and ($4::text is null or (
              loads.load_number ilike $4 escape '\'
              or loads.status ilike $4 escape '\'
              or customers.name ilike $4 escape '\'
              or origin.name ilike $4 escape '\'
              or destination.name ilike $4 escape '\'
              or origin.city ilike $4 escape '\'
              or destination.city ilike $4 escape '\'
              or carrier_event.carrier ilike $4 escape '\'
          ))
          and (
              ($11::uuid is not null and carrier_event.carrier_id = $11)
              or ($11::uuid is null and ($9::text is null or carrier_event.carrier ilike $9 escape '\'))
          )
          and ($12::timestamptz is null or (
              case
                  when $14::text = 'delivery' then schedule_event.delivery_at
                  else schedule_event.pickup_at
              end
          ) >= $12)
          and ($13::timestamptz is null or (
              case
                  when $14::text = 'delivery' then schedule_event.delivery_at
                  else schedule_event.pickup_at
              end
          ) < $13)
          and (
              $15::text is null
              or ($15::text = 'internal' and loadboard_event.loadboard_source_id is null and loadboard_event.push_status is null)
              or ($15::text = 'stloads' and loadboard_event.loadboard_source_id is not null)
              or ($15::text = 'posted' and lower(loadboard_event.push_status) in ('posted', 'pushed', 'published', 'synced'))
              or ($15::text = 'queued' and lower(loadboard_event.push_status) = 'queued')
              or ($15::text = 'withdrawn' and lower(loadboard_event.push_status) = 'withdrawn')
              or ($15::text = 'closed' and lower(loadboard_event.push_status) = 'closed')
          )
        order by
            case when $5::uuid is not null and loads.id = $5 then 0 else 1 end,
            case when $8::text = 'load_asc' then loads.load_number end asc,
            case when $8::text = 'load_desc' then loads.load_number end desc,
            case when $8::text = 'status_asc' then loads.status end asc,
            case when $8::text = 'status_desc' then loads.status end desc,
            case when $8::text = 'customer_asc' then customers.name end asc,
            case when $8::text = 'customer_desc' then customers.name end desc,
            case when $8::text = 'origin_asc' then coalesce(origin.city || ', ' || origin.state, origin.name, '') end asc,
            case when $8::text = 'origin_desc' then coalesce(origin.city || ', ' || origin.state, origin.name, '') end desc,
            case when $8::text = 'destination_asc' then coalesce(destination.city || ', ' || destination.state, destination.name, '') end asc,
            case when $8::text = 'destination_desc' then coalesce(destination.city || ', ' || destination.state, destination.name, '') end desc,
            case when $8::text = 'pickup_asc' then schedule_event.pickup_at end asc,
            case when $8::text = 'pickup_desc' then schedule_event.pickup_at end desc,
            case when $8::text = 'delivery_asc' then schedule_event.delivery_at end asc,
            case when $8::text = 'delivery_desc' then schedule_event.delivery_at end desc,
            case when $8::text = 'carrier_asc' then carrier_event.carrier end asc,
            case when $8::text = 'carrier_desc' then carrier_event.carrier end desc,
            case when $8::text = 'updated_asc' then loads.updated_at end asc,
            case when $8::text = 'updated_desc' then loads.updated_at end desc,
            loads.updated_at desc,
            loads.id asc
        limit $6
        offset $7
        "#,
    )
    .bind(company_name)
    .bind(query.status_pattern.as_deref())
    .bind(query.customer_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(query.selected_id)
    .bind(limit_plus_one)
    .bind(query.cursor)
    .bind(query.sort.as_str())
    .bind(query.carrier_pattern.as_deref())
    .bind(query.customer_id)
    .bind(query.carrier_id)
    .bind(query.date_from)
    .bind(query.date_to)
    .bind(query.date_field.as_str())
    .bind(query.loadboard_scope.map(DashboardLoadboardScope::as_str))
    .fetch_all(db)
    .await?;

    let mut loads: Vec<DashboardLoad> = rows.into_iter().map(DashboardLoad::from).collect();
    let next_cursor = if loads.len() > query.limit as usize {
        loads.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };
    dashboard_attach_document_readiness(db, company_name, &mut loads).await?;
    dashboard_attach_accounting_readiness(db, company_name, &mut loads).await?;
    dashboard_attach_tracking_readiness(db, company_name, &mut loads).await?;
    dashboard_attach_message_indicators(db, company_name, &mut loads).await?;

    Ok((loads, next_cursor))
}

async fn dashboard_load_record(
    db: &PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<DashboardLoad>, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardLoadRow>(
        r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            coalesce(customers.name, '') as customer,
            coalesce(origin.city || ', ' || origin.state, origin.name, '') as origin,
            coalesce(destination.city || ', ' || destination.state, destination.name, '') as destination,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier_id,
            carrier_event.carrier,
            load_owner.email as owner,
            loads.updated_at,
            loadboard_event.loadboard_source_id,
            loadboard_event.push_status,
            loadboard_event.last_sync_at as loadboard_last_sync_at,
            loadboard_event.sync_error as loadboard_sync_error
        from loads
        left join customers on customers.id = loads.customer_id
            and customers.company_name = loads.company_name
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and load_owner.company_name = loads.company_name
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'pickup_at'
                  or load_events.event_data ? 'pickup'
                  or load_events.event_data ? 'pickup_window_start'
                  or load_events.event_data ? 'delivery_at'
                  or load_events.event_data ? 'delivery'
                  or load_events.event_data ? 'delivery_window_start'
              )
            order by load_events.created_at desc
            limit 1
        ) schedule_event on true
        left join lateral (
            select
                case
                    when load_events.event_data->>'carrier_id' ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                    then (load_events.event_data->>'carrier_id')::uuid
                    else null::uuid
                end as carrier_id,
                load_events.event_data->>'carrier' as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select
                nullif(coalesce(
                    load_events.event_data->>'loadboard_source_id',
                    load_events.event_data->>'stloads_id',
                    load_events.event_data->>'loadboard_post_id',
                    load_events.event_data->>'remote_load_id'
                ), '') as loadboard_source_id,
                nullif(coalesce(
                    load_events.event_data->>'push_status',
                    load_events.event_data->>'status',
                    case
                        when load_events.event_type ilike '%queued%' then 'queued'
                        when load_events.event_type ilike '%posted%' then 'posted'
                        when load_events.event_type ilike '%withdrawn%' then 'withdrawn'
                        when load_events.event_type ilike '%closed%' then 'closed'
                        when load_events.event_type ilike '%stloads%' or load_events.event_type ilike '%loadboard%' then 'posted'
                        else null::text
                    end
                ), '') as push_status
                ,
                load_events.created_at as last_sync_at,
                nullif(coalesce(
                    load_events.event_data->>'sync_error',
                    load_events.event_data->>'error',
                    load_events.event_data->>'failure_reason'
                ), '') as sync_error
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_type ilike '%loadboard%'
                  or load_events.event_data ? 'loadboard_source_id'
                  or load_events.event_data ? 'stloads_id'
                  or load_events.event_data ? 'loadboard_post_id'
                  or load_events.event_data ? 'remote_load_id'
                  or load_events.event_data ? 'push_status'
              )
            order by load_events.created_at desc
            limit 1
        ) loadboard_event on true
        where loads.id = $2
          and loads.company_name = $1
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };
    let mut load = DashboardLoad::from(row);
    dashboard_attach_document_readiness(db, company_name, std::slice::from_mut(&mut load)).await?;
    dashboard_attach_accounting_readiness(db, company_name, std::slice::from_mut(&mut load))
        .await?;
    dashboard_attach_tracking_readiness(db, company_name, std::slice::from_mut(&mut load)).await?;
    dashboard_attach_message_indicators(db, company_name, std::slice::from_mut(&mut load)).await?;
    Ok(Some(load))
}

async fn dashboard_attach_document_readiness(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
) -> Result<(), sqlx::Error> {
    if loads.is_empty() {
        return Ok(());
    }

    let load_ids = loads
        .iter()
        .filter_map(|load| Uuid::parse_str(&load.id).ok())
        .collect::<Vec<_>>();
    if load_ids.is_empty() {
        return Ok(());
    }

    let rows = sqlx::query_as::<_, DashboardDocumentRow>(
        r#"
        select
            documents.entity_id as load_id,
            documents.id as record_id,
            documents.document_type,
            documents.status,
            'document'::text as source_kind
        from documents
        where documents.company_name = $1
          and documents.entity_type = 'load'
          and documents.entity_id = any($2)
        union all
        select
            invoices.load_id,
            invoices.id as record_id,
            'invoice'::text as document_type,
            invoices.status,
            'invoice'::text as source_kind
        from invoices
        where invoices.company_name = $1
          and invoices.load_id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&load_ids)
    .fetch_all(db)
    .await?;

    let mut by_load = HashMap::<Uuid, Vec<DashboardDocumentRow>>::new();
    for row in rows {
        by_load.entry(row.load_id).or_default().push(row);
    }

    for load in loads {
        let Ok(load_id) = Uuid::parse_str(&load.id) else {
            continue;
        };
        let rows = by_load.remove(&load_id).unwrap_or_default();
        load.document_readiness = dashboard_document_readiness(load_id, &rows);
    }

    Ok(())
}

async fn dashboard_attach_accounting_readiness(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
) -> Result<(), sqlx::Error> {
    if loads.is_empty() {
        return Ok(());
    }

    let load_ids = loads
        .iter()
        .filter_map(|load| Uuid::parse_str(&load.id).ok())
        .collect::<Vec<_>>();
    if load_ids.is_empty() {
        return Ok(());
    }

    let rows = sqlx::query_as::<_, DashboardAccountingRow>(
        r#"
        select
            invoices.load_id,
            invoices.id as record_id,
            'invoice'::text as source_kind,
            invoices.status,
            invoices.total_amount::text as total_amount,
            null::text as title
        from invoices
        where invoices.company_name = $1
          and invoices.load_id = any($2)
        union all
        select
            tasks.entity_id as load_id,
            tasks.id as record_id,
            'task'::text as source_kind,
            tasks.status,
            null::text as total_amount,
            tasks.title
        from tasks
        where tasks.company_name = $1
          and tasks.entity_type = 'load'
          and tasks.entity_id = any($2)
          and tasks.status not in ('done', 'closed', 'cancelled')
          and (
              lower(tasks.title) like '%billing hold%'
              or lower(tasks.title) like '%payment issue%'
              or lower(tasks.title) like '%margin review%'
          )
        "#,
    )
    .bind(company_name)
    .bind(&load_ids)
    .fetch_all(db)
    .await?;

    let mut by_load = HashMap::<Uuid, Vec<DashboardAccountingRow>>::new();
    for row in rows {
        by_load.entry(row.load_id).or_default().push(row);
    }

    for load in loads {
        let Ok(load_id) = Uuid::parse_str(&load.id) else {
            continue;
        };
        let rows = by_load.remove(&load_id).unwrap_or_default();
        load.accounting_readiness = dashboard_accounting_readiness(load_id, &rows);
    }

    Ok(())
}

fn dashboard_accounting_readiness(
    load_id: Uuid,
    rows: &[DashboardAccountingRow],
) -> Vec<DashboardAccountingReadiness> {
    dashboard_required_accounting_kinds()
        .iter()
        .map(|required| {
            let matched = rows
                .iter()
                .find(|row| dashboard_accounting_kind_matches(row, required.kind));
            DashboardAccountingReadiness {
                kind: required.kind.to_string(),
                label: required.label.to_string(),
                state: dashboard_accounting_state(required.kind, matched).to_string(),
                route_target: dashboard_accounting_route_target(load_id, required.kind, matched),
            }
        })
        .collect()
}

fn dashboard_accounting_state(kind: &str, row: Option<&DashboardAccountingRow>) -> &'static str {
    match kind {
        "billing_hold" | "payment_issue" | "margin_review" => {
            if row.is_some() {
                "issue"
            } else {
                "clear"
            }
        }
        "invoice_ready" => match row.map(|row| row.status.trim().to_ascii_lowercase()) {
            Some(status)
                if matches!(
                    status.as_str(),
                    "ready" | "approved" | "sent" | "submitted" | "posted" | "paid"
                ) =>
            {
                "ready"
            }
            Some(_) => "pending",
            None => "pending",
        },
        "invoice_sent" => match row.map(|row| row.status.trim().to_ascii_lowercase()) {
            Some(status)
                if matches!(
                    status.as_str(),
                    "sent" | "submitted" | "posted" | "paid" | "collected"
                ) =>
            {
                "ready"
            }
            Some(_) => "pending",
            None => "pending",
        },
        _ => "pending",
    }
}

fn dashboard_accounting_route_target(
    load_id: Uuid,
    kind: &str,
    row: Option<&DashboardAccountingRow>,
) -> Option<String> {
    if let Some(row) = row {
        return Some(match row.source_kind.as_str() {
            "task" => format!("/tasks/{}", row.record_id),
            _ => format!("/accounting/invoices/{}", row.record_id),
        });
    }

    match kind {
        "billing_hold" => Some(format!(
            "/dashboard?section=exceptions&exception=billing_hold&selected_id={load_id}"
        )),
        "invoice_ready" | "invoice_sent" => Some(format!(
            "/dashboard?section=exceptions&exception=billing_hold&selected_id={load_id}"
        )),
        "payment_issue" | "margin_review" => Some(format!(
            "/dashboard?section=exceptions&exception=billing_hold&selected_id={load_id}"
        )),
        _ => None,
    }
}

fn dashboard_accounting_kind_matches(row: &DashboardAccountingRow, required: &str) -> bool {
    let status = row.status.trim().to_ascii_lowercase();
    let title = row
        .title
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match required {
        "billing_hold" => title.contains("billing hold"),
        "invoice_ready" => {
            row.source_kind == "invoice"
                && matches!(
                    status.as_str(),
                    "ready" | "approved" | "sent" | "submitted" | "posted" | "paid"
                )
        }
        "invoice_sent" => {
            row.source_kind == "invoice"
                && matches!(
                    status.as_str(),
                    "sent" | "submitted" | "posted" | "paid" | "collected"
                )
        }
        "payment_issue" => {
            title.contains("payment issue")
                || matches!(
                    status.as_str(),
                    "overdue" | "disputed" | "short_paid" | "payment_issue" | "collections"
                )
        }
        "margin_review" => {
            title.contains("margin review")
                || (row.source_kind == "invoice" && dashboard_amount_is_zero_or_negative(row))
        }
        _ => false,
    }
}

fn dashboard_amount_is_zero_or_negative(row: &DashboardAccountingRow) -> bool {
    row.total_amount
        .as_deref()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .map(|value| value <= 0.0)
        .unwrap_or(false)
}

fn dashboard_required_accounting_kinds() -> &'static [DashboardRequiredAccountingKind] {
    &[
        DashboardRequiredAccountingKind {
            kind: "billing_hold",
            label: "Hold",
        },
        DashboardRequiredAccountingKind {
            kind: "invoice_ready",
            label: "Ready",
        },
        DashboardRequiredAccountingKind {
            kind: "invoice_sent",
            label: "Sent",
        },
        DashboardRequiredAccountingKind {
            kind: "payment_issue",
            label: "Pay",
        },
        DashboardRequiredAccountingKind {
            kind: "margin_review",
            label: "Margin",
        },
    ]
}

async fn dashboard_attach_tracking_readiness(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
) -> Result<(), sqlx::Error> {
    if loads.is_empty() {
        return Ok(());
    }

    let load_ids = loads
        .iter()
        .filter_map(|load| Uuid::parse_str(&load.id).ok())
        .collect::<Vec<_>>();
    if load_ids.is_empty() {
        return Ok(());
    }

    let rows = sqlx::query_as::<_, DashboardTrackingEventRow>(
        r#"
        select
            load_events.load_id,
            load_events.id as record_id,
            load_events.event_type,
            load_events.event_data,
            load_events.created_at as occurred_at
        from load_events
        join loads on loads.id = load_events.load_id
        where loads.company_name = $1
          and load_events.load_id = any($2)
          and (
              load_events.event_type ilike '%tracking%'
              or load_events.event_type ilike '%location%'
              or load_events.event_type ilike '%eta%'
              or load_events.event_type ilike '%carrier%'
              or load_events.event_data ?| array[
                  'location',
                  'last_location',
                  'latitude',
                  'lat',
                  'longitude',
                  'lng',
                  'eta',
                  'estimated_delivery_at',
                  'carrier_update',
                  'tracking_status'
              ]
          )
        order by load_events.created_at desc
        "#,
    )
    .bind(company_name)
    .bind(&load_ids)
    .fetch_all(db)
    .await?;

    let mut by_load = HashMap::<Uuid, Vec<DashboardTrackingEventRow>>::new();
    for row in rows {
        by_load.entry(row.load_id).or_default().push(row);
    }

    let now = Utc::now();
    for load in loads {
        let Ok(load_id) = Uuid::parse_str(&load.id) else {
            continue;
        };
        let rows = by_load.remove(&load_id).unwrap_or_default();
        load.tracking_readiness = dashboard_tracking_readiness(load, &rows, now);
    }

    Ok(())
}

fn dashboard_tracking_readiness(
    load: &DashboardLoad,
    rows: &[DashboardTrackingEventRow],
    now: DateTime<Utc>,
) -> Vec<DashboardTrackingReadiness> {
    dashboard_required_tracking_kinds()
        .iter()
        .map(|required| {
            let matched = dashboard_tracking_row_for_kind(rows, required.kind);
            DashboardTrackingReadiness {
                kind: required.kind.to_string(),
                label: required.label.to_string(),
                state: dashboard_tracking_state(load, rows, required.kind, now).to_string(),
                route_target: Some(dashboard_tracking_route_target(
                    load,
                    required.kind,
                    matched,
                )),
            }
        })
        .collect()
}

fn dashboard_tracking_state(
    load: &DashboardLoad,
    rows: &[DashboardTrackingEventRow],
    kind: &str,
    now: DateTime<Utc>,
) -> &'static str {
    match kind {
        "tracking_stale" => {
            let Some(row) = dashboard_latest_tracking_row(rows) else {
                return "stale";
            };
            if now.signed_duration_since(row.occurred_at) > Duration::hours(6) {
                "stale"
            } else {
                "ok"
            }
        }
        "location_missing" => {
            if rows.iter().any(dashboard_tracking_row_has_location) {
                "ok"
            } else {
                "missing"
            }
        }
        "eta_risk" => {
            if dashboard_tracking_has_eta_risk(load, rows) {
                "risk"
            } else {
                "ok"
            }
        }
        "carrier_update_needed" => {
            let Some(row) = dashboard_latest_carrier_tracking_row(rows) else {
                return "needed";
            };
            if now.signed_duration_since(row.occurred_at) > Duration::hours(4) {
                "needed"
            } else {
                "ok"
            }
        }
        _ => "ok",
    }
}

fn dashboard_tracking_row_for_kind<'a>(
    rows: &'a [DashboardTrackingEventRow],
    kind: &str,
) -> Option<&'a DashboardTrackingEventRow> {
    match kind {
        "tracking_stale" => dashboard_latest_tracking_row(rows),
        "location_missing" => rows
            .iter()
            .find(|row| !dashboard_tracking_row_has_location(row)),
        "eta_risk" => rows
            .iter()
            .find(|row| dashboard_tracking_row_has_eta_signal(row)),
        "carrier_update_needed" => dashboard_latest_carrier_tracking_row(rows),
        _ => None,
    }
}

fn dashboard_latest_tracking_row(
    rows: &[DashboardTrackingEventRow],
) -> Option<&DashboardTrackingEventRow> {
    rows.iter().max_by_key(|row| row.occurred_at)
}

fn dashboard_latest_carrier_tracking_row(
    rows: &[DashboardTrackingEventRow],
) -> Option<&DashboardTrackingEventRow> {
    rows.iter()
        .filter(|row| {
            let event_type = row.event_type.trim().to_ascii_lowercase();
            event_type.contains("carrier")
                || row.event_data.get("carrier_update").is_some()
                || row.event_data.get("tracking_status").is_some()
        })
        .max_by_key(|row| row.occurred_at)
}

fn dashboard_tracking_has_eta_risk(
    load: &DashboardLoad,
    rows: &[DashboardTrackingEventRow],
) -> bool {
    rows.iter().any(|row| {
        dashboard_json_bool(&row.event_data, "eta_risk")
            || dashboard_json_text(&row.event_data, "tracking_status")
                .map(|value| {
                    let value = value.to_ascii_lowercase();
                    value.contains("delay") || value.contains("late")
                })
                .unwrap_or(false)
            || dashboard_tracking_eta(row)
                .zip(load.delivery_at.as_ref())
                .map(|(eta, delivery)| eta > delivery.clone())
                .unwrap_or(false)
    })
}

fn dashboard_tracking_eta(row: &DashboardTrackingEventRow) -> Option<DateTime<Utc>> {
    dashboard_json_text(&row.event_data, "eta")
        .or_else(|| dashboard_json_text(&row.event_data, "estimated_delivery_at"))
        .or_else(|| dashboard_json_text(&row.event_data, "delivery_eta"))
        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
        .map(|value| value.with_timezone(&Utc))
}

fn dashboard_tracking_row_has_eta_signal(row: &DashboardTrackingEventRow) -> bool {
    dashboard_tracking_eta(row).is_some()
        || dashboard_json_bool(&row.event_data, "eta_risk")
        || dashboard_json_text(&row.event_data, "tracking_status")
            .map(|value| {
                let value = value.to_ascii_lowercase();
                value.contains("delay") || value.contains("late")
            })
            .unwrap_or(false)
}

fn dashboard_tracking_row_has_location(row: &DashboardTrackingEventRow) -> bool {
    dashboard_json_text(&row.event_data, "location").is_some()
        || dashboard_json_text(&row.event_data, "last_location").is_some()
        || (dashboard_json_text(&row.event_data, "latitude").is_some()
            && dashboard_json_text(&row.event_data, "longitude").is_some())
        || (dashboard_json_text(&row.event_data, "lat").is_some()
            && dashboard_json_text(&row.event_data, "lng").is_some())
        || (dashboard_json_text(&row.event_data, "city").is_some()
            && dashboard_json_text(&row.event_data, "state").is_some())
}

fn dashboard_json_text(value: &serde_json::Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn dashboard_json_bool(value: &serde_json::Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn dashboard_tracking_route_target(
    load: &DashboardLoad,
    kind: &str,
    row: Option<&DashboardTrackingEventRow>,
) -> String {
    match row {
        Some(row) => format!(
            "/tracking?load_id={}&event_id={}&indicator={kind}",
            load.id, row.record_id
        ),
        None => format!("/tracking?load_id={}&indicator={kind}", load.id),
    }
}

fn dashboard_required_tracking_kinds() -> &'static [DashboardRequiredTrackingKind] {
    &[
        DashboardRequiredTrackingKind {
            kind: "tracking_stale",
            label: "Stale",
        },
        DashboardRequiredTrackingKind {
            kind: "location_missing",
            label: "Loc",
        },
        DashboardRequiredTrackingKind {
            kind: "eta_risk",
            label: "ETA",
        },
        DashboardRequiredTrackingKind {
            kind: "carrier_update_needed",
            label: "Carrier",
        },
    ]
}

async fn dashboard_attach_message_indicators(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
) -> Result<(), sqlx::Error> {
    if loads.is_empty() {
        return Ok(());
    }

    let load_ids = loads
        .iter()
        .filter_map(|load| Uuid::parse_str(&load.id).ok())
        .collect::<Vec<_>>();
    if load_ids.is_empty() {
        return Ok(());
    }

    let rows = sqlx::query_as::<_, DashboardMessageRow>(
        r#"
        select
            messages.entity_id as load_id,
            messages.id as record_id,
            messages.channel,
            messages.updated_at
        from messages
        where messages.company_name = $1
          and messages.entity_type = 'load'
          and messages.entity_id = any($2)
          and lower(messages.status) in ('unread', 'new', 'open')
        order by messages.updated_at desc
        "#,
    )
    .bind(company_name)
    .bind(&load_ids)
    .fetch_all(db)
    .await?;

    let mut by_load = HashMap::<Uuid, Vec<DashboardMessageRow>>::new();
    for row in rows {
        by_load.entry(row.load_id).or_default().push(row);
    }

    for load in loads {
        let Ok(load_id) = Uuid::parse_str(&load.id) else {
            continue;
        };
        let rows = by_load.remove(&load_id).unwrap_or_default();
        load.message_indicators = dashboard_message_indicators(&rows);
    }

    Ok(())
}

fn dashboard_message_indicators(rows: &[DashboardMessageRow]) -> Vec<DashboardMessageIndicator> {
    dashboard_required_message_kinds()
        .iter()
        .map(|required| {
            let matching = rows
                .iter()
                .filter(|row| dashboard_message_kind(&row.channel) == required.kind)
                .collect::<Vec<_>>();
            let latest = matching.iter().max_by_key(|row| row.updated_at);
            DashboardMessageIndicator {
                kind: required.kind.to_string(),
                label: required.label.to_string(),
                unread_count: matching.len() as i64,
                route_target: latest.map(|row| format!("/messages/{}", row.record_id)),
            }
        })
        .collect()
}

fn dashboard_message_kind(channel: &str) -> &'static str {
    let normalized = channel.trim().to_ascii_lowercase();
    if normalized.contains("customer") || normalized.contains("shipper") {
        "customer"
    } else if normalized.contains("carrier") || normalized.contains("driver") {
        "carrier"
    } else {
        "internal"
    }
}

fn dashboard_required_message_kinds() -> &'static [DashboardRequiredMessageKind] {
    &[
        DashboardRequiredMessageKind {
            kind: "customer",
            label: "Cust",
        },
        DashboardRequiredMessageKind {
            kind: "carrier",
            label: "Carr",
        },
        DashboardRequiredMessageKind {
            kind: "internal",
            label: "Int",
        },
    ]
}

fn dashboard_document_readiness(
    load_id: Uuid,
    rows: &[DashboardDocumentRow],
) -> Vec<DashboardDocumentReadiness> {
    dashboard_required_document_kinds()
        .iter()
        .map(|required| {
            rows.iter()
                .find(|row| dashboard_document_kind_matches(&row.document_type, required.kind))
                .map(|row| DashboardDocumentReadiness {
                    kind: required.kind.to_string(),
                    label: required.label.to_string(),
                    state: dashboard_document_state(&row.status).to_string(),
                    route_target: Some(dashboard_document_route_target(row)),
                })
                .unwrap_or_else(|| DashboardDocumentReadiness {
                    kind: required.kind.to_string(),
                    label: required.label.to_string(),
                    state: "missing".to_string(),
                    route_target: Some(format!(
                        "/dashboard?section=exceptions&exception=missing_document&selected_id={load_id}"
                    )),
                })
        })
        .collect()
}

fn dashboard_document_state(status: &str) -> &'static str {
    match status.trim().to_ascii_lowercase().as_str() {
        "active" | "approved" | "complete" | "completed" | "received" | "sent" | "uploaded" => {
            "ready"
        }
        "void" | "voided" | "rejected" | "deleted" | "cancelled" | "canceled" => "missing",
        _ => "pending",
    }
}

fn dashboard_document_route_target(row: &DashboardDocumentRow) -> String {
    match row.source_kind.as_str() {
        "invoice" => format!("/accounting/invoices/{}", row.record_id),
        _ => format!("/documents/{}", row.record_id),
    }
}

fn dashboard_document_kind_matches(raw: &str, required: &str) -> bool {
    dashboard_document_kind_key(raw) == required
}

fn dashboard_document_kind_key(raw: &str) -> String {
    let normalized = raw.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    match normalized.as_str() {
        "proof_of_delivery" | "delivery_receipt" => "pod".to_string(),
        "rate_confirm" | "rate_confirmation" | "ratecon" | "rate_con" => {
            "rate_confirmation".to_string()
        }
        "bill_of_lading" => "bol".to_string(),
        "customer_invoice" | "carrier_invoice" => "invoice".to_string(),
        "edi_tender" | "load_tender" => "tender".to_string(),
        other => other.to_string(),
    }
}

fn dashboard_required_document_kinds() -> &'static [DashboardRequiredDocumentKind] {
    &[
        DashboardRequiredDocumentKind {
            kind: "pod",
            label: "POD",
        },
        DashboardRequiredDocumentKind {
            kind: "rate_confirmation",
            label: "RC",
        },
        DashboardRequiredDocumentKind {
            kind: "bol",
            label: "BOL",
        },
        DashboardRequiredDocumentKind {
            kind: "invoice",
            label: "INV",
        },
        DashboardRequiredDocumentKind {
            kind: "tender",
            label: "Tender",
        },
    ]
}

async fn dashboard_exceptions(
    db: &PgPool,
    company_name: &str,
    query: &DashboardExceptionsQuerySpec,
) -> Result<(Vec<DashboardException>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let rows = sqlx::query_as::<_, DashboardExceptionRow>(
        r#"
        select
            tasks.id,
            tasks.title as exception_type,
            case
                when lower(tasks.title) like '%billing hold%' then 'critical'
                when lower(tasks.title) like '%missing document%' then 'high'
                when lower(tasks.title) like '%carrier issue%' then 'high'
                when lower(tasks.title) like '%late pickup%' then 'high'
                when lower(tasks.title) like '%late delivery%' then 'high'
                else 'medium'
            end as severity,
            coalesce(tasks.source_record_ref, tasks.entity_id::text, tasks.id::text) as source_record_id,
            tasks.entity_type as source_record_kind,
            users.email as owner,
            tasks.status,
            tasks.updated_at
        from tasks
        left join users on users.id = tasks.assigned_user_id
        where tasks.status not in ('done', 'closed', 'cancelled')
          and tasks.entity_type in ('load', 'exception', 'health')
          and tasks.company_name = $1
          and ($2::text is null or tasks.status ilike $2 escape '\')
          and ($3::text is null or users.email ilike $3 escape '\')
          and ($4::text is null or lower(tasks.title) like $4 escape '\')
          and ($5::text is null or (
              tasks.title ilike $5 escape '\'
              or tasks.status ilike $5 escape '\'
              or users.email ilike $5 escape '\'
              or tasks.entity_type ilike $5 escape '\'
          ))
        order by tasks.updated_at desc, tasks.id asc
        limit $6
        offset $7
        "#,
    )
    .bind(company_name)
    .bind(query.status_pattern.as_deref())
    .bind(query.owner_pattern.as_deref())
    .bind(query.exception_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(limit_plus_one)
    .bind(query.cursor)
    .fetch_all(db)
    .await?;

    let mut exceptions: Vec<DashboardException> =
        rows.into_iter().map(DashboardException::from).collect();
    let next_cursor = if exceptions.len() > query.limit as usize {
        exceptions.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };

    Ok((exceptions, next_cursor))
}

async fn dashboard_exception_record(
    db: &PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<DashboardException>, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardExceptionRow>(
        r#"
        select
            tasks.id,
            tasks.title as exception_type,
            case
                when lower(tasks.title) like '%billing hold%' then 'critical'
                when lower(tasks.title) like '%missing document%' then 'high'
                when lower(tasks.title) like '%carrier issue%' then 'high'
                when lower(tasks.title) like '%late pickup%' then 'high'
                when lower(tasks.title) like '%late delivery%' then 'high'
                else 'medium'
            end as severity,
            coalesce(tasks.source_record_ref, tasks.entity_id::text, tasks.id::text) as source_record_id,
            tasks.entity_type as source_record_kind,
            users.email as owner,
            tasks.status,
            tasks.updated_at
        from tasks
        left join users on users.id = tasks.assigned_user_id
        where tasks.id = $2
          and tasks.status not in ('done', 'closed', 'cancelled')
          and tasks.entity_type in ('load', 'exception', 'health')
          and tasks.company_name = $1
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(DashboardException::from))
}

async fn dashboard_tasks(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: &DashboardTasksQuerySpec,
) -> Result<(Vec<DashboardTask>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let admin_owner_filter = has_permission(user, "search.admin") && query.owner_pattern.is_some();
    let rows = sqlx::query_as::<_, DashboardTaskRow>(
        r#"
        select
            tasks.id,
            tasks.title,
            tasks.status,
            coalesce(nullif(tasks.task_type, ''), case
                when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                when tasks.title ilike '%rate confirmation%' or tasks.title ilike '%rate con%' then 'rate_confirmation'
                when tasks.title ilike '%claim%' or tasks.title ilike '%os&d%' or tasks.title ilike '%osd%' then 'claim_osd_follow_up'
                when tasks.entity_type = 'document' or tasks.title ilike '%document%' then 'document_request'
                when tasks.entity_type in ('accounting', 'invoice') or tasks.title ilike '%billing%' then 'billing_review'
                when tasks.title ilike '%carrier%' then 'carrier_call'
                when tasks.title ilike '%customer%' then 'customer_update'
                when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                when tasks.entity_type = 'exception' or tasks.title ilike '%exception%' then 'exception_resolution'
                when tasks.entity_type = 'health' or tasks.title ilike '%admin%' then 'internal_admin'
                else 'load_follow_up'
            end) as task_type,
            tasks.priority,
            users.email as owner,
            tasks.queue,
            tasks.due_at,
            coalesce(tasks.source_record_ref, tasks.entity_id::text) as source_record_id,
            tasks.entity_type as source_record_kind,
            tasks.source,
            task_creator.email as created_by,
            tasks.updated_at,
            case
                when tasks.status in ('done', 'closed', 'cancelled') then 'closed'
                when tasks.status = 'blocked' and (
                    coalesce(nullif(tasks.task_type, ''), case
                        when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                        when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                        when tasks.entity_type = 'document' or tasks.title ilike '%document%' then 'document_request'
                        when tasks.entity_type in ('accounting', 'invoice') or tasks.title ilike '%billing%' then 'billing_review'
                        else 'load_follow_up'
                    end) in ('stloads_sync_issue', 'tracking_check', 'document_request', 'billing_review')
                    or tasks.source = 'stloads'
                    or tasks.entity_type in ('load', 'document', 'accounting', 'invoice')
                    or tasks.queue ilike any(array['%close%', '%billing%', '%accounting%', '%document%', '%tracking%', '%stloads%'])
                    or tasks.title ilike any(array['%close%', '%closeout%', '%billing%', '%invoice%', '%document%', '%pod%', '%tracking%', '%check call%', '%stloads%'])
                ) then 'blocked'
                when tasks.due_at < now() then 'overdue'
                when tasks.due_at <= now() + interval '24 hours' then 'due_soon'
                when tasks.updated_at <= now() - (case
                    when lower(coalesce(tasks.priority, '')) in ('critical', 'high') then 4
                    when lower(coalesce(tasks.priority, '')) = 'low' then 72
                    when coalesce(nullif(tasks.task_type, ''), case
                        when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                        when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                        else 'load_follow_up'
                    end) in ('stloads_sync_issue', 'tracking_check') then 6
                    else 24
                end * interval '1 hour') then 'stale'
                when tasks.due_at is null then 'no_due_date'
                else 'open'
            end as sla_state
        from tasks
        left join users on users.id = tasks.assigned_user_id
        left join users task_creator on task_creator.id = tasks.created_by_user_id
        left join loads on tasks.entity_type = 'load'
            and loads.id = tasks.entity_id
            and loads.company_name = tasks.company_name
        left join customers on customers.id = loads.customer_id
            and customers.company_name = tasks.company_name
        left join documents on (
            (tasks.entity_type = 'document' and documents.id = tasks.entity_id)
            or (documents.entity_type = tasks.entity_type and documents.entity_id = tasks.entity_id)
        )
            and documents.company_name = tasks.company_name
        left join invoices on (
            (tasks.entity_type = 'invoice' and invoices.id = tasks.entity_id)
            or (tasks.entity_type = 'load' and invoices.load_id = tasks.entity_id)
        )
            and invoices.company_name = tasks.company_name
        left join lateral (
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        where tasks.status not in ('done', 'closed', 'cancelled')
          and ($4::text is null or ($3::bool and users.email ilike $4 escape '\'))
          and ($5::text is null or tasks.status ilike $5 escape '\')
          and ($6::text is null or (
              tasks.id::text ilike $6 escape '\'
              or tasks.title ilike $6 escape '\'
              or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $6 escape '\'
              or tasks.status ilike $6 escape '\'
              or users.email ilike $6 escape '\'
              or tasks.entity_type ilike $6 escape '\'
              or tasks.queue ilike $6 escape '\'
              or tasks.source ilike $6 escape '\'
              or tasks.source_record_ref ilike $6 escape '\'
              or loads.load_number ilike $6 escape '\'
              or customers.name ilike $6 escape '\'
              or carrier_event.carrier ilike $6 escape '\'
              or documents.file_name ilike $6 escape '\'
              or invoices.invoice_number ilike $6 escape '\'
          ))
          and (
              $9::text <> 'my_tasks'
              or tasks.assigned_user_id = $2
              or ($3::bool and $4::text is not null)
          )
          and ($9::text <> 'unassigned' or tasks.assigned_user_id is null)
          and ($9::text <> 'overdue' or tasks.due_at < now())
          and (
              $9::text <> 'due_today'
              or (
                  tasks.due_at >= date_trunc('day', now())
                  and tasks.due_at < date_trunc('day', now()) + interval '1 day'
              )
          )
          and ($9::text <> 'exceptions' or tasks.entity_type = 'exception')
          and ($9::text <> 'load_followups' or tasks.entity_type = 'load')
          and ($9::text <> 'document_followups' or tasks.entity_type = 'document')
          and (
              $9::text <> 'accounting_followups'
              or tasks.entity_type in ('accounting', 'invoice')
          )
          and (
              $9::text <> 'stloads_issues'
              or tasks.source = 'stloads'
              or tasks.title ilike '%stloads%'
              or tasks.source_record_ref ilike '%stloads%'
          )
          and ($10::text is null or tasks.priority ilike $10 escape '\')
          and (
              $11::text is null
              or ($11::text = 'overdue' and tasks.due_at < now())
              or ($11::text = 'due_soon' and tasks.due_at >= now() and tasks.due_at <= now() + interval '24 hours')
              or ($11::text = 'no_due_date' and tasks.due_at is null)
              or (
                  $11::text = 'today'
                  and tasks.due_at >= date_trunc('day', now())
                  and tasks.due_at < date_trunc('day', now()) + interval '1 day'
              )
              or (
                  $11::text = 'tomorrow'
                  and tasks.due_at >= date_trunc('day', now()) + interval '1 day'
                  and tasks.due_at < date_trunc('day', now()) + interval '2 days'
              )
              or (
                  $11::text = 'this_week'
                  and tasks.due_at >= date_trunc('day', now())
                  and tasks.due_at < date_trunc('day', now()) + interval '7 days'
              )
          )
          and ($12::text is null or coalesce(nullif(tasks.task_type, ''), case
                when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                when tasks.title ilike '%rate confirmation%' or tasks.title ilike '%rate con%' then 'rate_confirmation'
                when tasks.title ilike '%claim%' or tasks.title ilike '%os&d%' or tasks.title ilike '%osd%' then 'claim_osd_follow_up'
                when tasks.entity_type = 'document' or tasks.title ilike '%document%' then 'document_request'
                when tasks.entity_type in ('accounting', 'invoice') or tasks.title ilike '%billing%' then 'billing_review'
                when tasks.title ilike '%carrier%' then 'carrier_call'
                when tasks.title ilike '%customer%' then 'customer_update'
                when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                when tasks.entity_type = 'exception' or tasks.title ilike '%exception%' then 'exception_resolution'
                when tasks.entity_type = 'health' or tasks.title ilike '%admin%' then 'internal_admin'
                else 'load_follow_up'
            end) = $12)
          and (
              $13::text is null
              or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $13 escape '\'
          )
          and ($14::text is null or tasks.queue ilike $14 escape '\')
          and ($15::text is null or tasks.source ilike $15 escape '\')
          and ($16::text is null or tasks.entity_type ilike $16 escape '\')
          and (
              $17::text is null
              or ($17::text = 'overdue' and tasks.due_at < now())
              or ($17::text = 'due_soon' and tasks.due_at >= now() and tasks.due_at <= now() + interval '24 hours')
              or ($17::text = 'blocked' and tasks.status = 'blocked' and (
                    coalesce(nullif(tasks.task_type, ''), case
                        when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                        when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                        when tasks.entity_type = 'document' or tasks.title ilike '%document%' then 'document_request'
                        when tasks.entity_type in ('accounting', 'invoice') or tasks.title ilike '%billing%' then 'billing_review'
                        else 'load_follow_up'
                    end) in ('stloads_sync_issue', 'tracking_check', 'document_request', 'billing_review')
                    or tasks.source = 'stloads'
                    or tasks.entity_type in ('load', 'document', 'accounting', 'invoice')
                    or tasks.queue ilike any(array['%close%', '%billing%', '%accounting%', '%document%', '%tracking%', '%stloads%'])
                    or tasks.title ilike any(array['%close%', '%closeout%', '%billing%', '%invoice%', '%document%', '%pod%', '%tracking%', '%check call%', '%stloads%'])
              ))
              or ($17::text = 'stale' and (tasks.due_at is null or tasks.due_at >= now() + interval '24 hours') and tasks.updated_at <= now() - (case
                    when lower(coalesce(tasks.priority, '')) in ('critical', 'high') then 4
                    when lower(coalesce(tasks.priority, '')) = 'low' then 72
                    when coalesce(nullif(tasks.task_type, ''), case
                        when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                        when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                        else 'load_follow_up'
                    end) in ('stloads_sync_issue', 'tracking_check') then 6
                    else 24
                end * interval '1 hour'))
              or ($17::text = 'open' and (tasks.due_at is null or tasks.due_at > now() + interval '24 hours'))
          )
          and (
              $18::text is null
              or ($18::text = 'escalated' and (
                  tasks.priority ilike 'critical'
                  or tasks.priority ilike 'high'
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
              ))
              or ($18::text = 'normal' and not (
                  tasks.priority ilike 'critical'
                  or tasks.priority ilike 'high'
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
              ))
          )
          and tasks.company_name = $1
        order by
            case when $19::text = 'priority_desc' then
                case lower(coalesce(tasks.priority, ''))
                    when 'critical' then 4
                    when 'high' then 3
                    when 'normal' then 2
                    when 'low' then 1
                    else 0
                end
            end desc,
            case when $19::text = 'priority_asc' then
                case lower(coalesce(tasks.priority, ''))
                    when 'critical' then 4
                    when 'high' then 3
                    when 'normal' then 2
                    when 'low' then 1
                    else 0
                end
            end asc,
            case when $19::text = 'due_asc' then tasks.due_at end asc nulls last,
            case when $19::text = 'due_desc' then tasks.due_at end desc nulls last,
            case when $19::text = 'status_asc' then tasks.status end asc,
            case when $19::text = 'status_desc' then tasks.status end desc,
            case when $19::text = 'owner_asc' then users.email end asc,
            case when $19::text = 'owner_desc' then users.email end desc,
            case when $19::text = 'queue_asc' then tasks.queue end asc,
            case when $19::text = 'queue_desc' then tasks.queue end desc,
            case when $19::text = 'related_asc' then coalesce(tasks.source_record_ref, tasks.entity_id::text) end asc,
            case when $19::text = 'related_desc' then coalesce(tasks.source_record_ref, tasks.entity_id::text) end desc,
            case when $19::text = 'source_asc' then tasks.source end asc,
            case when $19::text = 'source_desc' then tasks.source end desc,
            case when $19::text = 'updated_desc' then tasks.updated_at end desc,
            case when $19::text = 'updated_asc' then tasks.updated_at end asc,
            case when $19::text = 'sla_desc' then
                case
                    when tasks.status in ('done', 'closed', 'cancelled') then 0
                    when tasks.status = 'blocked' then 4
                    when tasks.due_at is null then 1
                    when tasks.due_at < now() then 5
                    when tasks.due_at <= now() + interval '24 hours' then 3
                    when tasks.updated_at <= now() - (case
                        when lower(coalesce(tasks.priority, '')) in ('critical', 'high') then 4
                        when lower(coalesce(tasks.priority, '')) = 'low' then 72
                        when coalesce(nullif(tasks.task_type, ''), case
                            when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                            when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                            else 'load_follow_up'
                        end) in ('stloads_sync_issue', 'tracking_check') then 6
                        else 24
                    end * interval '1 hour') then 2
                    else 1
                end
            end desc,
            case when $19::text = 'sla_asc' then
                case
                    when tasks.status in ('done', 'closed', 'cancelled') then 0
                    when tasks.status = 'blocked' then 4
                    when tasks.due_at is null then 1
                    when tasks.due_at < now() then 5
                    when tasks.due_at <= now() + interval '24 hours' then 3
                    when tasks.updated_at <= now() - (case
                        when lower(coalesce(tasks.priority, '')) in ('critical', 'high') then 4
                        when lower(coalesce(tasks.priority, '')) = 'low' then 72
                        when coalesce(nullif(tasks.task_type, ''), case
                            when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                            when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                            else 'load_follow_up'
                        end) in ('stloads_sync_issue', 'tracking_check') then 6
                        else 24
                    end * interval '1 hour') then 2
                    else 1
                end
            end asc,
            tasks.due_at asc nulls last, tasks.updated_at desc, tasks.id asc
        limit $7
        offset $8
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(admin_owner_filter)
    .bind(query.owner_pattern.as_deref())
    .bind(query.status_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(limit_plus_one)
    .bind(query.cursor)
    .bind(query.view.as_str())
    .bind(query.priority_pattern.as_deref())
    .bind(query.due_filter.as_deref())
    .bind(query.task_type_pattern.as_deref())
    .bind(query.related_pattern.as_deref())
    .bind(query.queue_pattern.as_deref())
    .bind(query.source_pattern.as_deref())
    .bind(query.related_type_pattern.as_deref())
    .bind(query.sla_filter.as_deref())
    .bind(query.escalation_filter.as_deref())
    .bind(query.sort.as_str())
    .fetch_all(db)
    .await?;

    let mut tasks: Vec<DashboardTask> = rows.into_iter().map(DashboardTask::from).collect();
    let next_cursor = if tasks.len() > query.limit as usize {
        tasks.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };

    Ok((tasks, next_cursor))
}

async fn dashboard_task_record(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    record_id: Uuid,
) -> Result<Option<DashboardTask>, sqlx::Error> {
    let admin_user = has_permission(user, "search.admin");
    let row = sqlx::query_as::<_, DashboardTaskRow>(
        r#"
        select
            tasks.id,
            tasks.title,
            tasks.status,
            coalesce(nullif(tasks.task_type, ''), case
                when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                when tasks.title ilike '%rate confirmation%' or tasks.title ilike '%rate con%' then 'rate_confirmation'
                when tasks.title ilike '%claim%' or tasks.title ilike '%os&d%' or tasks.title ilike '%osd%' then 'claim_osd_follow_up'
                when tasks.entity_type = 'document' or tasks.title ilike '%document%' then 'document_request'
                when tasks.entity_type in ('accounting', 'invoice') or tasks.title ilike '%billing%' then 'billing_review'
                when tasks.title ilike '%carrier%' then 'carrier_call'
                when tasks.title ilike '%customer%' then 'customer_update'
                when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                when tasks.entity_type = 'exception' or tasks.title ilike '%exception%' then 'exception_resolution'
                when tasks.entity_type = 'health' or tasks.title ilike '%admin%' then 'internal_admin'
                else 'load_follow_up'
            end) as task_type,
            tasks.priority,
            users.email as owner,
            tasks.queue,
            tasks.due_at,
            coalesce(tasks.source_record_ref, tasks.entity_id::text) as source_record_id,
            tasks.entity_type as source_record_kind,
            tasks.source,
            task_creator.email as created_by,
            tasks.updated_at,
            case
                when tasks.status in ('done', 'closed', 'cancelled') then 'closed'
                when tasks.status = 'blocked' and (
                    coalesce(nullif(tasks.task_type, ''), case
                        when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                        when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                        when tasks.entity_type = 'document' or tasks.title ilike '%document%' then 'document_request'
                        when tasks.entity_type in ('accounting', 'invoice') or tasks.title ilike '%billing%' then 'billing_review'
                        else 'load_follow_up'
                    end) in ('stloads_sync_issue', 'tracking_check', 'document_request', 'billing_review')
                    or tasks.source = 'stloads'
                    or tasks.entity_type in ('load', 'document', 'accounting', 'invoice')
                    or tasks.queue ilike any(array['%close%', '%billing%', '%accounting%', '%document%', '%tracking%', '%stloads%'])
                    or tasks.title ilike any(array['%close%', '%closeout%', '%billing%', '%invoice%', '%document%', '%pod%', '%tracking%', '%check call%', '%stloads%'])
                ) then 'blocked'
                when tasks.due_at < now() then 'overdue'
                when tasks.due_at <= now() + interval '24 hours' then 'due_soon'
                when tasks.updated_at <= now() - (case
                    when lower(coalesce(tasks.priority, '')) in ('critical', 'high') then 4
                    when lower(coalesce(tasks.priority, '')) = 'low' then 72
                    when coalesce(nullif(tasks.task_type, ''), case
                        when tasks.source = 'stloads' or tasks.title ilike '%stloads%' then 'stloads_sync_issue'
                        when tasks.title ilike '%tracking%' or tasks.title ilike '%check call%' then 'tracking_check'
                        else 'load_follow_up'
                    end) in ('stloads_sync_issue', 'tracking_check') then 6
                    else 24
                end * interval '1 hour') then 'stale'
                when tasks.due_at is null then 'no_due_date'
                else 'open'
            end as sla_state
        from tasks
        left join users on users.id = tasks.assigned_user_id
        left join users task_creator on task_creator.id = tasks.created_by_user_id
        where tasks.id = $3
          and tasks.status not in ('done', 'closed', 'cancelled')
          and (tasks.assigned_user_id = $2 or $4::bool)
          and tasks.company_name = $1
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(record_id)
    .bind(admin_user)
    .fetch_optional(db)
    .await?;

    Ok(row.map(DashboardTask::from))
}

async fn dashboard_health(
    db: &PgPool,
    state: &AppState,
) -> Result<Vec<DashboardHealth>, sqlx::Error> {
    sqlx::query_scalar::<_, i64>("select 1::bigint")
        .fetch_one(db)
        .await?;

    let checked_at = Utc::now();
    let loadboard_state = if state.config.loadboard_base_url.trim().is_empty() {
        ("offline", Some("loadboard_url_unconfigured"))
    } else {
        ("online", None)
    };

    let mut health = vec![
        provider_health("database", "online", checked_at, None),
        provider_health(
            "loadboard",
            loadboard_state.0,
            checked_at,
            loadboard_state.1,
        ),
        provider_health("search", "online", checked_at, None),
        provider_health("document", "online", checked_at, None),
        provider_health("auth", "online", checked_at, None),
        provider_health(
            "queue",
            "unconfigured",
            checked_at,
            Some("queue_unconfigured"),
        ),
    ];

    health.extend(dashboard_data_quality_health_checks(db, checked_at).await?);

    Ok(health)
}

async fn dashboard_data_quality_health_checks(
    db: &PgPool,
    checked_at: DateTime<Utc>,
) -> Result<Vec<DashboardHealth>, sqlx::Error> {
    let counts = sqlx::query_as::<_, DashboardDataQualityCounts>(
        r#"
        select
            (
                select count(*)::bigint
                from invoices
                left join loads on loads.id = invoices.load_id
                where invoices.load_id is not null
                  and loads.id is null
            ) + (
                select count(*)::bigint
                from load_events
                left join loads on loads.id = load_events.load_id
                where loads.id is null
            ) as orphaned_load_references,
            (
                select count(*)::bigint
                from tasks
                left join loads on tasks.entity_type = 'load' and loads.id = tasks.entity_id
                where tasks.entity_type = 'load'
                  and tasks.entity_id is not null
                  and loads.id is null
            ) as orphaned_task_references,
            (
                select count(*)::bigint
                from tasks
                where tasks.entity_type = 'exception'
                  and tasks.entity_id is not null
                  and not exists (
                      select 1
                      from tasks source_tasks
                      where source_tasks.id = tasks.entity_id
                  )
            ) as orphaned_exception_references,
            (
                select count(*)::bigint
                from documents
                left join loads on documents.entity_type = 'load' and loads.id = documents.entity_id
                where documents.entity_type = 'load'
                  and documents.entity_id is not null
                  and loads.id is null
            ) as orphaned_document_references,
            (
                select count(*)::bigint
                from load_events
                left join loads on loads.id = load_events.load_id
                where loads.id is null
            ) as orphaned_activity_references,
            (
                select count(*)::bigint
                from loads
                where lower(status) not in ('entered', 'uncovered', 'covered', 'dispatched', 'in-transit', 'in_transit', 'delivered', 'cancelled', 'canceled', 'closed')
            ) + (
                select count(*)::bigint
                from tasks
                where lower(status) not in ('open', 'pending', 'in_progress', 'in-progress', 'done', 'closed', 'cancelled', 'canceled')
            ) + (
                select count(*)::bigint
                from documents
                where lower(status) not in ('active', 'approved', 'complete', 'completed', 'received', 'sent', 'uploaded', 'void', 'voided', 'rejected', 'deleted', 'cancelled', 'canceled', 'draft', 'pending')
            ) + (
                select count(*)::bigint
                from messages
                where lower(status) not in ('open', 'unread', 'new', 'read', 'closed', 'archived')
            ) + (
                select count(*)::bigint
                from invoices
                where lower(status) not in ('draft', 'ready', 'approved', 'sent', 'submitted', 'posted', 'paid', 'collected', 'overdue', 'disputed', 'short_paid', 'payment_issue', 'collections', 'void', 'voided', 'cancelled', 'canceled')
            ) as invalid_statuses,
            (
                select count(*)::bigint from loads where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from customers where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from carriers where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from locations where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from contacts where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from documents where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from messages where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from invoices where nullif(trim(company_name), '') is null
            ) + (
                select count(*)::bigint from tasks where nullif(trim(company_name), '') is null
            ) as missing_company_ids,
            (
                select count(*)::bigint
                from loads
                where origin_location_id is null
                   or destination_location_id is null
                   or customer_id is null
                   or not exists (
                       select 1
                       from load_events
                       where load_events.load_id = loads.id
                         and (
                             load_events.event_data ? 'rate'
                             or load_events.event_data ? 'revenue'
                             or load_events.event_data ? 'customer_rate'
                         )
                   )
                   or not exists (
                       select 1
                       from load_events
                       cross join lateral jsonb_each_text(load_events.event_data) as refs(reference_kind, reference_value)
                       where load_events.load_id = loads.id
                         and reference_kind in ('po_number', 'po', 'bol_number', 'bol', 'pro_number', 'pro', 'customer_reference', 'customer_ref', 'pickup_number', 'delivery_number', 'custom_reference', 'reference_number', 'reference', 'ref')
                         and nullif(trim(reference_value), '') is not null
                   )
                   or exists (
                       select 1
                       from load_appointments
                       where load_appointments.load_id = loads.id
                         and load_appointments.company_name = loads.company_name
                         and lower(load_appointments.state) in ('missing', 'changed', 'invalid')
                   )
            ) as load_data_quality_issues
        "#,
    )
    .fetch_one(db)
    .await?;

    Ok(vec![
        data_quality_health(
            "data-quality-loads",
            counts.orphaned_load_references,
            "orphaned_load_references",
            checked_at,
        ),
        data_quality_health(
            "data-quality-tasks",
            counts.orphaned_task_references,
            "orphaned_task_references",
            checked_at,
        ),
        data_quality_health(
            "data-quality-exceptions",
            counts.orphaned_exception_references,
            "orphaned_exception_references",
            checked_at,
        ),
        data_quality_health(
            "data-quality-documents",
            counts.orphaned_document_references,
            "orphaned_document_references",
            checked_at,
        ),
        data_quality_health(
            "data-quality-activity",
            counts.orphaned_activity_references,
            "orphaned_activity_references",
            checked_at,
        ),
        data_quality_health(
            "data-quality-status",
            counts.invalid_statuses,
            "invalid_statuses",
            checked_at,
        ),
        data_quality_health(
            "data-quality-company",
            counts.missing_company_ids,
            "missing_company_ids",
            checked_at,
        ),
        data_quality_health(
            "data-quality-load-fields",
            counts.load_data_quality_issues,
            "load_data_quality_issues",
            checked_at,
        ),
    ])
}

fn data_quality_health(
    provider: &str,
    failure_count: i64,
    failure_code: &str,
    checked_at: DateTime<Utc>,
) -> DashboardHealth {
    if failure_count == 0 {
        provider_health(provider, "online", checked_at, None)
    } else {
        let reason = format!("{failure_code}:{failure_count}");
        provider_health(provider, "degraded", checked_at, Some(&reason))
    }
}

fn provider_health(
    provider: &str,
    state: &str,
    checked_at: DateTime<Utc>,
    failure_reason: Option<&str>,
) -> DashboardHealth {
    DashboardHealth {
        provider: provider.to_string(),
        state: state.to_string(),
        latency_ms: None,
        last_checked_at: Some(checked_at),
        failure_reason: failure_reason.map(str::to_string),
    }
}

async fn dashboard_activity(
    db: &PgPool,
    company_name: &str,
    query: &DashboardActivityQuerySpec,
) -> Result<(Vec<DashboardActivity>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let rows = sqlx::query_as::<_, DashboardActivityRow>(
        r#"
        select *
        from (
            select
                load_events.id,
                'load'::text as activity_type,
                users.email as actor,
                load_events.load_id as source_record_id,
                'load'::text as source_record_kind,
                load_events.event_type as message,
                load_events.created_at as occurred_at
            from load_events
            join loads on loads.id = load_events.load_id
            left join users on users.id = load_events.actor_user_id
            where loads.company_name = $1
              and load_events.event_type not ilike '%loadboard%'
              and load_events.event_type not ilike '%stloads%'

            union all

            select
                load_events.id,
                'loadboard'::text as activity_type,
                users.email as actor,
                load_events.load_id as source_record_id,
                'load'::text as source_record_kind,
                load_events.event_type as message,
                load_events.created_at as occurred_at
            from load_events
            join loads on loads.id = load_events.load_id
            left join users on users.id = load_events.actor_user_id
            where loads.company_name = $1
              and (
                  load_events.event_type ilike '%loadboard%'
                  or load_events.event_type ilike '%stloads%'
              )

            union all

            select
                tasks.id,
                'task'::text as activity_type,
                users.email as actor,
                tasks.id as source_record_id,
                'task'::text as source_record_kind,
                tasks.title as message,
                tasks.updated_at as occurred_at
            from tasks
            left join users on users.id = tasks.assigned_user_id
            where tasks.company_name = $1

            union all

            select
                documents.id,
                'document'::text as activity_type,
                null::text as actor,
                documents.id as source_record_id,
                'document'::text as source_record_kind,
                documents.file_name as message,
                documents.updated_at as occurred_at
            from documents
            where documents.company_name = $1

            union all

            select
                messages.id,
                'message'::text as activity_type,
                null::text as actor,
                messages.id as source_record_id,
                'message'::text as source_record_kind,
                messages.subject as message,
                messages.updated_at as occurred_at
            from messages
            where messages.company_name = $1

            union all

            select
                invoices.id,
                'accounting'::text as activity_type,
                null::text as actor,
                invoices.id as source_record_id,
                'invoice'::text as source_record_kind,
                invoices.invoice_number || ' ' || invoices.status as message,
                invoices.updated_at as occurred_at
            from invoices
            where invoices.company_name = $1
        ) activity
        where ($2::text is null or activity.activity_type ilike $2 escape '\')
          and ($3::text is null or (
              activity.activity_type ilike $3 escape '\'
              or activity.message ilike $3 escape '\'
              or activity.actor ilike $3 escape '\'
              or activity.source_record_kind ilike $3 escape '\'
          ))
        order by activity.occurred_at desc, activity.id asc
        limit $4
        offset $5
        "#,
    )
    .bind(company_name)
    .bind(query.activity_type_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(limit_plus_one)
    .bind(query.cursor)
    .fetch_all(db)
    .await?;

    let mut activity: Vec<DashboardActivity> =
        rows.into_iter().map(DashboardActivity::from).collect();
    let next_cursor = if activity.len() > query.limit as usize {
        activity.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };

    Ok((activity, next_cursor))
}

async fn dashboard_activity_record(
    db: &PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<DashboardActivity>, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardActivityRow>(
        r#"
        select *
        from (
            select
                load_events.id,
                'load'::text as activity_type,
                users.email as actor,
                load_events.load_id as source_record_id,
                'load'::text as source_record_kind,
                load_events.event_type as message,
                load_events.created_at as occurred_at
            from load_events
            join loads on loads.id = load_events.load_id
            left join users on users.id = load_events.actor_user_id
            where loads.company_name = $1
              and load_events.event_type not ilike '%loadboard%'
              and load_events.event_type not ilike '%stloads%'

            union all

            select
                load_events.id,
                'loadboard'::text as activity_type,
                users.email as actor,
                load_events.load_id as source_record_id,
                'load'::text as source_record_kind,
                load_events.event_type as message,
                load_events.created_at as occurred_at
            from load_events
            join loads on loads.id = load_events.load_id
            left join users on users.id = load_events.actor_user_id
            where loads.company_name = $1
              and (
                  load_events.event_type ilike '%loadboard%'
                  or load_events.event_type ilike '%stloads%'
              )

            union all

            select
                tasks.id,
                'task'::text as activity_type,
                users.email as actor,
                tasks.id as source_record_id,
                'task'::text as source_record_kind,
                tasks.title as message,
                tasks.updated_at as occurred_at
            from tasks
            left join users on users.id = tasks.assigned_user_id
            where tasks.company_name = $1

            union all

            select
                documents.id,
                'document'::text as activity_type,
                null::text as actor,
                documents.id as source_record_id,
                'document'::text as source_record_kind,
                documents.file_name as message,
                documents.updated_at as occurred_at
            from documents
            where documents.company_name = $1

            union all

            select
                messages.id,
                'message'::text as activity_type,
                null::text as actor,
                messages.id as source_record_id,
                'message'::text as source_record_kind,
                messages.subject as message,
                messages.updated_at as occurred_at
            from messages
            where messages.company_name = $1

            union all

            select
                invoices.id,
                'accounting'::text as activity_type,
                null::text as actor,
                invoices.id as source_record_id,
                'invoice'::text as source_record_kind,
                invoices.invoice_number || ' ' || invoices.status as message,
                invoices.updated_at as occurred_at
            from invoices
            where invoices.company_name = $1
        ) activity
        where activity.id = $2
        order by activity.occurred_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(DashboardActivity::from))
}

async fn dashboard_preferences_from_db(
    db: &PgPool,
    user: &AuthUser,
) -> Result<DashboardPreferences, sqlx::Error> {
    let Some(row) = sqlx::query_as::<_, DashboardPreferencesRow>(
        r#"
        select
            layout,
            density,
            columns as columns_json,
            open_sections,
            inspector_width_px,
            inspector_pinned,
            inspector_collapsed,
            active_layout_id,
            saved_layouts
        from dashboard_preferences
        where user_id = $1
        limit 1
        "#,
    )
    .bind(user.id)
    .fetch_optional(db)
    .await?
    else {
        return Ok(DashboardPreferences::default());
    };

    Ok(row.into())
}

#[cfg(test)]
fn dashboard_query_layer_contract() -> Vec<DashboardQueryLayerContract> {
    vec![
        DashboardQueryLayerContract {
            name: "summary",
            route: "GET /api/dashboard/summary",
            query_fn: "dashboard_summary",
            typed_row: Some("DashboardSummaryCounts"),
            company_scoped: true,
            fixture_marker: "dashboard-fixture-summary",
        },
        DashboardQueryLayerContract {
            name: "loads",
            route: "GET /api/dashboard/loads",
            query_fn: "dashboard_loads",
            typed_row: Some("DashboardLoadRow"),
            company_scoped: true,
            fixture_marker: "dashboard-fixture-loads",
        },
        DashboardQueryLayerContract {
            name: "exceptions",
            route: "GET /api/dashboard/exceptions",
            query_fn: "dashboard_exceptions",
            typed_row: Some("DashboardExceptionRow"),
            company_scoped: true,
            fixture_marker: "dashboard-fixture-exceptions",
        },
        DashboardQueryLayerContract {
            name: "tasks",
            route: "GET /api/dashboard/tasks",
            query_fn: "dashboard_tasks",
            typed_row: Some("DashboardTaskRow"),
            company_scoped: true,
            fixture_marker: "dashboard-fixture-tasks",
        },
        DashboardQueryLayerContract {
            name: "health",
            route: "GET /api/dashboard/health",
            query_fn: "dashboard_health",
            typed_row: None,
            company_scoped: false,
            fixture_marker: "dashboard-fixture-health",
        },
        DashboardQueryLayerContract {
            name: "activity",
            route: "GET /api/dashboard/activity",
            query_fn: "dashboard_activity",
            typed_row: Some("DashboardActivityRow"),
            company_scoped: true,
            fixture_marker: "dashboard-fixture-activity",
        },
        DashboardQueryLayerContract {
            name: "preferences",
            route: "GET /api/dashboard/preferences",
            query_fn: "dashboard_preferences_from_db",
            typed_row: Some("DashboardPreferencesRow"),
            company_scoped: false,
            fixture_marker: "dashboard-fixture-preferences",
        },
    ]
}

async fn upsert_dashboard_preferences(
    db: &PgPool,
    user: &AuthUser,
    preferences: DashboardPreferences,
) -> Result<DashboardPreferences, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardPreferencesRow>(
        r#"
        insert into dashboard_preferences (
            user_id,
            company_name,
            layout,
            density,
            columns,
            open_sections,
            inspector_width_px,
            inspector_pinned,
            inspector_collapsed,
            active_layout_id,
            saved_layouts
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        on conflict (user_id) do update
        set company_name = excluded.company_name,
            layout = excluded.layout,
            density = excluded.density,
            columns = excluded.columns,
            open_sections = excluded.open_sections,
            inspector_width_px = excluded.inspector_width_px,
            inspector_pinned = excluded.inspector_pinned,
            inspector_collapsed = excluded.inspector_collapsed,
            active_layout_id = excluded.active_layout_id,
            saved_layouts = excluded.saved_layouts,
            updated_at = now()
        returning
            layout,
            density,
            columns as columns_json,
            open_sections,
            inspector_width_px,
            inspector_pinned,
            inspector_collapsed,
            active_layout_id,
            saved_layouts
        "#,
    )
    .bind(user.id)
    .bind(dashboard_company_scope(&user).unwrap_or_default())
    .bind(json_value(&preferences.layout))
    .bind(preferences.density.as_deref())
    .bind(json_value(&preferences.columns))
    .bind(json_value(&preferences.open_sections))
    .bind(preferences.inspector_width_px.map(i32::from))
    .bind(preferences.inspector_pinned)
    .bind(preferences.inspector_collapsed)
    .bind(preferences.active_layout_id.as_deref())
    .bind(json_value(&preferences.saved_layouts))
    .fetch_one(db)
    .await?;

    Ok(row.into())
}

async fn upsert_dashboard_saved_layout(
    db: &PgPool,
    user: &AuthUser,
    layout: DashboardSavedLayoutContract,
) -> Result<DashboardPreferences, sqlx::Error> {
    let mut preferences = dashboard_preferences_from_db(db, user).await?;
    preferences
        .saved_layouts
        .retain(|saved_layout| saved_layout.id != layout.id);
    preferences.saved_layouts.push(layout);
    upsert_dashboard_preferences(db, user, preferences).await
}

async fn delete_dashboard_saved_layout(
    db: &PgPool,
    user: &AuthUser,
    layout_id: &str,
) -> Result<DashboardPreferences, sqlx::Error> {
    let mut preferences = dashboard_preferences_from_db(db, user).await?;
    preferences
        .saved_layouts
        .retain(|saved_layout| saved_layout.id != layout_id);
    if preferences.active_layout_id.as_deref() == Some(layout_id) {
        preferences.active_layout_id = Some("default".to_string());
    }
    upsert_dashboard_preferences(db, user, preferences).await
}

fn dashboard_saved_layout_is_mutable(layout_id: &str, label: &str) -> bool {
    let layout_id = layout_id.trim();
    let label = label.trim();
    !layout_id.is_empty()
        && !label.is_empty()
        && !(layout_id == "default" || layout_id == "workspace")
}

fn json_value<T: serde::Serialize>(value: &T) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or(serde_json::Value::Null)
}

#[derive(Debug, FromRow)]
struct DashboardSummaryCounts {
    active_loads: i64,
    uncovered_loads: i64,
    late_pickups: i64,
    late_deliveries: i64,
    open_exceptions: i64,
    overdue_tasks: i64,
    last_refreshed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct DashboardDataQualityCounts {
    orphaned_load_references: i64,
    orphaned_task_references: i64,
    orphaned_exception_references: i64,
    orphaned_document_references: i64,
    orphaned_activity_references: i64,
    invalid_statuses: i64,
    missing_company_ids: i64,
    load_data_quality_issues: i64,
}

#[derive(Debug, FromRow)]
struct DashboardPreferencesRow {
    layout: serde_json::Value,
    density: Option<String>,
    columns_json: serde_json::Value,
    open_sections: serde_json::Value,
    inspector_width_px: Option<i32>,
    inspector_pinned: Option<bool>,
    inspector_collapsed: Option<bool>,
    active_layout_id: Option<String>,
    saved_layouts: serde_json::Value,
}

impl From<DashboardPreferencesRow> for DashboardPreferences {
    fn from(row: DashboardPreferencesRow) -> Self {
        Self {
            layout: json_vec_strings(row.layout),
            density: row.density,
            columns: json_vec_strings(row.columns_json),
            open_sections: json_vec_strings(row.open_sections),
            inspector_width_px: row
                .inspector_width_px
                .and_then(|value| u16::try_from(value).ok()),
            inspector_pinned: row.inspector_pinned,
            inspector_collapsed: row.inspector_collapsed,
            active_layout_id: row.active_layout_id,
            saved_layouts: serde_json::from_value::<Vec<DashboardSavedLayoutContract>>(
                row.saved_layouts,
            )
            .unwrap_or_default(),
        }
    }
}

fn json_vec_strings(value: serde_json::Value) -> Vec<String> {
    serde_json::from_value::<Vec<String>>(value).unwrap_or_default()
}

#[derive(Debug, Default, Deserialize)]
struct DashboardLoadsQuery {
    q: Option<String>,
    status: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    loadboard_scope: Option<String>,
    date_field: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
    sort: Option<String>,
    selected_id: Option<String>,
}

#[derive(Debug)]
struct DashboardLoadsQuerySpec {
    query_pattern: Option<String>,
    status_pattern: Option<String>,
    customer_id: Option<Uuid>,
    customer_pattern: Option<String>,
    carrier_id: Option<Uuid>,
    carrier_pattern: Option<String>,
    loadboard_scope: Option<DashboardLoadboardScope>,
    date_field: DashboardDateField,
    date_from: Option<DateTime<Utc>>,
    date_to: Option<DateTime<Utc>>,
    limit: i64,
    cursor: i64,
    sort: DashboardLoadsSort,
    selected_id: Option<Uuid>,
}

impl Default for DashboardLoadsQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            status_pattern: None,
            customer_id: None,
            customer_pattern: None,
            carrier_id: None,
            carrier_pattern: None,
            loadboard_scope: None,
            date_field: DashboardDateField::Pickup,
            date_from: None,
            date_to: None,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
            sort: DashboardLoadsSort::UpdatedDesc,
            selected_id: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardLoadsSort {
    UpdatedDesc,
    UpdatedAsc,
    LoadAsc,
    LoadDesc,
    StatusAsc,
    StatusDesc,
    CustomerAsc,
    CustomerDesc,
    OriginAsc,
    OriginDesc,
    DestinationAsc,
    DestinationDesc,
    PickupAsc,
    PickupDesc,
    DeliveryAsc,
    DeliveryDesc,
    CarrierAsc,
    CarrierDesc,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardDateField {
    Pickup,
    Delivery,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardLoadboardScope {
    Internal,
    Stloads,
    Posted,
    Queued,
    Withdrawn,
    Closed,
}

impl DashboardLoadboardScope {
    fn from_raw(raw: Option<&str>) -> Result<Option<Self>, &'static str> {
        let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
            return Ok(None);
        };

        match value.to_ascii_lowercase().as_str() {
            "internal" => Ok(Some(Self::Internal)),
            "stloads" | "stloads_originated" | "stloads-originated" => Ok(Some(Self::Stloads)),
            "posted" | "pushed" | "pushed_to_loadboard" | "pushed-to-loadboard" => {
                Ok(Some(Self::Posted))
            }
            "queued" => Ok(Some(Self::Queued)),
            "withdrawn" => Ok(Some(Self::Withdrawn)),
            "closed" => Ok(Some(Self::Closed)),
            _ => Err("invalid_loadboard_scope"),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Stloads => "stloads",
            Self::Posted => "posted",
            Self::Queued => "queued",
            Self::Withdrawn => "withdrawn",
            Self::Closed => "closed",
        }
    }
}

impl DashboardDateField {
    fn from_raw(raw: Option<&str>) -> Result<Self, &'static str> {
        match raw.unwrap_or("pickup").trim() {
            "" | "pickup" => Ok(Self::Pickup),
            "delivery" => Ok(Self::Delivery),
            _ => Err("invalid_date_field"),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Pickup => "pickup",
            Self::Delivery => "delivery",
        }
    }
}

impl DashboardLoadsSort {
    fn from_raw(raw: Option<&str>) -> Result<Self, &'static str> {
        match raw.unwrap_or("updated_desc").trim() {
            "" | "updated_desc" => Ok(Self::UpdatedDesc),
            "updated_asc" => Ok(Self::UpdatedAsc),
            "load_asc" => Ok(Self::LoadAsc),
            "load_desc" => Ok(Self::LoadDesc),
            "status" | "status_asc" => Ok(Self::StatusAsc),
            "status_desc" => Ok(Self::StatusDesc),
            "customer" | "customer_asc" => Ok(Self::CustomerAsc),
            "customer_desc" => Ok(Self::CustomerDesc),
            "origin_asc" => Ok(Self::OriginAsc),
            "origin_desc" => Ok(Self::OriginDesc),
            "destination_asc" => Ok(Self::DestinationAsc),
            "destination_desc" => Ok(Self::DestinationDesc),
            "pickup_asc" => Ok(Self::PickupAsc),
            "pickup_desc" => Ok(Self::PickupDesc),
            "delivery_asc" => Ok(Self::DeliveryAsc),
            "delivery_desc" => Ok(Self::DeliveryDesc),
            "carrier_asc" => Ok(Self::CarrierAsc),
            "carrier_desc" => Ok(Self::CarrierDesc),
            _ => Err("invalid_sort"),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::UpdatedDesc => "updated_desc",
            Self::UpdatedAsc => "updated_asc",
            Self::LoadAsc => "load_asc",
            Self::LoadDesc => "load_desc",
            Self::StatusAsc => "status_asc",
            Self::StatusDesc => "status_desc",
            Self::CustomerAsc => "customer_asc",
            Self::CustomerDesc => "customer_desc",
            Self::OriginAsc => "origin_asc",
            Self::OriginDesc => "origin_desc",
            Self::DestinationAsc => "destination_asc",
            Self::DestinationDesc => "destination_desc",
            Self::PickupAsc => "pickup_asc",
            Self::PickupDesc => "pickup_desc",
            Self::DeliveryAsc => "delivery_asc",
            Self::DeliveryDesc => "delivery_desc",
            Self::CarrierAsc => "carrier_asc",
            Self::CarrierDesc => "carrier_desc",
        }
    }
}

fn normalize_dashboard_loads_query(
    query: DashboardLoadsQuery,
) -> Result<DashboardLoadsQuerySpec, &'static str> {
    let limit = parse_dashboard_limit(query.limit.as_deref())?;
    let cursor = parse_dashboard_cursor(query.cursor.as_deref())?;
    let date_field = DashboardDateField::from_raw(query.date_field.as_deref())?;
    let loadboard_scope = DashboardLoadboardScope::from_raw(query.loadboard_scope.as_deref())?;
    let date_from =
        parse_dashboard_date_bound(query.date_from.as_deref(), "invalid_date_from", false)?;
    let date_to = parse_dashboard_date_bound(query.date_to.as_deref(), "invalid_date_to", true)?;
    if let (Some(date_from), Some(date_to)) = (date_from, date_to) {
        if date_from >= date_to {
            return Err("invalid_date_range");
        }
    }
    let selected_id = query
        .selected_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| Uuid::parse_str(value).map_err(|_| "invalid_selected_id"))
        .transpose()?;

    Ok(DashboardLoadsQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        status_pattern: like_filter(query.status.as_deref()),
        customer_id: parse_optional_uuid_filter(query.customer.as_deref()),
        customer_pattern: like_filter(query.customer.as_deref()),
        carrier_id: parse_optional_uuid_filter(query.carrier.as_deref()),
        carrier_pattern: like_filter(query.carrier.as_deref()),
        loadboard_scope,
        date_field,
        date_from,
        date_to,
        limit,
        cursor,
        sort: DashboardLoadsSort::from_raw(query.sort.as_deref())?,
        selected_id,
    })
}

fn parse_dashboard_date_bound(
    raw: Option<&str>,
    error_code: &'static str,
    exclusive_end: bool,
) -> Result<Option<DateTime<Utc>>, &'static str> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    if let Ok(value) = DateTime::parse_from_rfc3339(value) {
        return Ok(Some(value.with_timezone(&Utc)));
    }

    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| error_code)?;
    let date = if exclusive_end {
        date.checked_add_days(Days::new(1)).ok_or(error_code)?
    } else {
        date
    };
    let datetime = date.and_hms_opt(0, 0, 0).ok_or(error_code)?;
    Ok(Some(DateTime::from_naive_utc_and_offset(datetime, Utc)))
}

fn parse_optional_uuid_filter(raw: Option<&str>) -> Option<Uuid> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| Uuid::parse_str(value).ok())
}

fn parse_dashboard_limit(raw: Option<&str>) -> Result<i64, &'static str> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let limit = value.parse::<i64>().map_err(|_| "invalid_limit")?;
            if (1..=DASHBOARD_MAX_LIMIT).contains(&limit) {
                Ok(limit)
            } else {
                Err("invalid_limit")
            }
        })
        .transpose()
        .map(|limit| limit.unwrap_or(DASHBOARD_LIMIT))
}

fn parse_dashboard_cursor(raw: Option<&str>) -> Result<i64, &'static str> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let cursor = value.parse::<i64>().map_err(|_| "invalid_cursor")?;
            if (0..=DASHBOARD_MAX_CURSOR).contains(&cursor) {
                Ok(cursor)
            } else {
                Err("invalid_cursor")
            }
        })
        .transpose()
        .map(|cursor| cursor.unwrap_or(0))
}

fn like_filter(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let escaped = value
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            format!("%{escaped}%")
        })
}

#[derive(Debug, Default, Deserialize)]
struct DashboardExceptionsQuery {
    q: Option<String>,
    exception: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
}

#[derive(Debug)]
struct DashboardExceptionsQuerySpec {
    query_pattern: Option<String>,
    exception_pattern: Option<String>,
    status_pattern: Option<String>,
    owner_pattern: Option<String>,
    limit: i64,
    cursor: i64,
}

impl Default for DashboardExceptionsQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            exception_pattern: None,
            status_pattern: None,
            owner_pattern: None,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
        }
    }
}

fn normalize_dashboard_exceptions_query(
    query: DashboardExceptionsQuery,
) -> Result<DashboardExceptionsQuerySpec, &'static str> {
    Ok(DashboardExceptionsQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        exception_pattern: exception_filter(query.exception.as_deref()),
        status_pattern: like_filter(query.status.as_deref()),
        owner_pattern: like_filter(query.owner.as_deref()),
        limit: parse_dashboard_limit(query.limit.as_deref())?,
        cursor: parse_dashboard_cursor(query.cursor.as_deref())?,
    })
}

fn exception_filter(raw: Option<&str>) -> Option<String> {
    let value = raw?.trim();
    let normalized = match value {
        "late_pickup" | "late-pickup" => "late pickup",
        "late_delivery" | "late-delivery" => "late delivery",
        "missing_document" | "missing-document" => "missing document",
        "billing_hold" | "billing-hold" => "billing hold",
        "carrier_issue" | "carrier-issue" => "carrier issue",
        "" => return None,
        other => other,
    };

    let escaped = normalized
        .to_ascii_lowercase()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    Some(format!("%{escaped}%"))
}

#[derive(Debug, Default, Deserialize)]
struct DashboardTasksQuery {
    q: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    view: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    due: Option<String>,
    r#type: Option<String>,
    source: Option<String>,
    related_type: Option<String>,
    related: Option<String>,
    sla: Option<String>,
    escalation: Option<String>,
    sort: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
}

#[derive(Debug)]
struct DashboardTasksQuerySpec {
    query_pattern: Option<String>,
    status_pattern: Option<String>,
    owner_pattern: Option<String>,
    view: String,
    priority_pattern: Option<String>,
    queue_pattern: Option<String>,
    due_filter: Option<String>,
    task_type_pattern: Option<String>,
    source_pattern: Option<String>,
    related_type_pattern: Option<String>,
    related_pattern: Option<String>,
    sla_filter: Option<String>,
    escalation_filter: Option<String>,
    sort: DashboardTasksSort,
    limit: i64,
    cursor: i64,
}

impl Default for DashboardTasksQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            status_pattern: None,
            owner_pattern: None,
            view: "my_tasks".to_string(),
            priority_pattern: None,
            queue_pattern: None,
            due_filter: None,
            task_type_pattern: None,
            source_pattern: None,
            related_type_pattern: None,
            related_pattern: None,
            sla_filter: None,
            escalation_filter: None,
            sort: DashboardTasksSort::DueAsc,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardTasksSort {
    PriorityDesc,
    PriorityAsc,
    DueAsc,
    DueDesc,
    StatusAsc,
    StatusDesc,
    OwnerAsc,
    OwnerDesc,
    QueueAsc,
    QueueDesc,
    RelatedAsc,
    RelatedDesc,
    SourceAsc,
    SourceDesc,
    UpdatedDesc,
    UpdatedAsc,
    SlaDesc,
    SlaAsc,
}

impl DashboardTasksSort {
    fn from_raw(raw: Option<&str>) -> Result<Self, &'static str> {
        match raw.unwrap_or("due_asc").trim() {
            "" | "due_asc" => Ok(Self::DueAsc),
            "due_desc" => Ok(Self::DueDesc),
            "priority_desc" => Ok(Self::PriorityDesc),
            "priority_asc" => Ok(Self::PriorityAsc),
            "status" | "status_asc" => Ok(Self::StatusAsc),
            "status_desc" => Ok(Self::StatusDesc),
            "owner_asc" => Ok(Self::OwnerAsc),
            "owner_desc" => Ok(Self::OwnerDesc),
            "queue_asc" => Ok(Self::QueueAsc),
            "queue_desc" => Ok(Self::QueueDesc),
            "related_asc" => Ok(Self::RelatedAsc),
            "related_desc" => Ok(Self::RelatedDesc),
            "source_asc" => Ok(Self::SourceAsc),
            "source_desc" => Ok(Self::SourceDesc),
            "updated_desc" => Ok(Self::UpdatedDesc),
            "updated_asc" => Ok(Self::UpdatedAsc),
            "sla_desc" => Ok(Self::SlaDesc),
            "sla_asc" => Ok(Self::SlaAsc),
            _ => Err("invalid_sort"),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::PriorityDesc => "priority_desc",
            Self::PriorityAsc => "priority_asc",
            Self::DueAsc => "due_asc",
            Self::DueDesc => "due_desc",
            Self::StatusAsc => "status_asc",
            Self::StatusDesc => "status_desc",
            Self::OwnerAsc => "owner_asc",
            Self::OwnerDesc => "owner_desc",
            Self::QueueAsc => "queue_asc",
            Self::QueueDesc => "queue_desc",
            Self::RelatedAsc => "related_asc",
            Self::RelatedDesc => "related_desc",
            Self::SourceAsc => "source_asc",
            Self::SourceDesc => "source_desc",
            Self::UpdatedDesc => "updated_desc",
            Self::UpdatedAsc => "updated_asc",
            Self::SlaDesc => "sla_desc",
            Self::SlaAsc => "sla_asc",
        }
    }
}

fn normalize_dashboard_tasks_query(
    query: DashboardTasksQuery,
) -> Result<DashboardTasksQuerySpec, &'static str> {
    Ok(DashboardTasksQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        status_pattern: like_filter(query.status.as_deref()),
        owner_pattern: like_filter(query.owner.as_deref()),
        view: normalize_task_saved_view(query.view.as_deref())?.to_string(),
        priority_pattern: normalize_dashboard_task_priority_filter(query.priority.as_deref())?,
        queue_pattern: like_filter(query.queue.as_deref()),
        due_filter: normalize_task_due_filter(query.due.as_deref())?.map(str::to_string),
        task_type_pattern: normalize_dashboard_task_type_filter(query.r#type.as_deref())?,
        source_pattern: like_filter(query.source.as_deref()),
        related_type_pattern: like_filter(query.related_type.as_deref()),
        related_pattern: like_filter(query.related.as_deref()),
        sla_filter: normalize_task_sla_filter(query.sla.as_deref())?.map(str::to_string),
        escalation_filter: normalize_task_escalation_filter(query.escalation.as_deref())?
            .map(str::to_string),
        sort: DashboardTasksSort::from_raw(query.sort.as_deref())?,
        limit: parse_dashboard_limit(query.limit.as_deref())?,
        cursor: parse_dashboard_cursor(query.cursor.as_deref())?,
    })
}

fn normalize_task_saved_view(raw: Option<&str>) -> Result<&'static str, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
    else {
        return Ok("my_tasks");
    };

    match value.as_str() {
        "my_tasks" | "my-tasks" => Ok("my_tasks"),
        "unassigned" | "unassigned_queue" | "unassigned-queue" => Ok("unassigned"),
        "overdue" => Ok("overdue"),
        "due_today" | "due-today" => Ok("due_today"),
        "exceptions" => Ok("exceptions"),
        "load_followups" | "load-followups" | "load_follow-ups" => Ok("load_followups"),
        "document_followups" | "document-followups" | "document_follow-ups" => {
            Ok("document_followups")
        }
        "accounting_followups" | "accounting-followups" | "accounting_follow-ups" => {
            Ok("accounting_followups")
        }
        "stloads_issues" | "stloads-issues" => Ok("stloads_issues"),
        _ => Err("invalid_task_saved_view"),
    }
}

fn dashboard_task_type_taxonomy_tokens() -> Vec<&'static str> {
    vec![
        "load_follow_up",
        "carrier_call",
        "customer_update",
        "tracking_check",
        "document_request",
        "billing_review",
        "rate_confirmation",
        "stloads_sync_issue",
        "exception_resolution",
        "claim_osd_follow_up",
        "internal_admin",
    ]
}

fn normalize_dashboard_task_type_filter(raw: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    dashboard_task_type_token(value)
        .map(|token| Some(token.to_string()))
        .ok_or("invalid_task_type")
}

fn dashboard_task_type_token(value: &str) -> Option<&'static str> {
    let token = value
        .trim()
        .to_ascii_lowercase()
        .replace("st loads", "stloads")
        .replace("os&d", "osd")
        .replace("o s d", "osd")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    match token.as_str() {
        "load" | "load_followup" | "load_follow_up" | "follow_up" => Some("load_follow_up"),
        "carrier" | "carrier_call" | "call_carrier" => Some("carrier_call"),
        "customer" | "customer_update" | "customer_follow_up" => Some("customer_update"),
        "tracking" | "tracking_check" | "check_call" | "carrier_check_call" => {
            Some("tracking_check")
        }
        "document" | "document_request" | "documents" | "doc_request" => Some("document_request"),
        "billing" | "billing_review" | "accounting" | "invoice" => Some("billing_review"),
        "rate_confirmation" | "rate_confirm" | "ratecon" => Some("rate_confirmation"),
        "stloads" | "stloads_issue" | "stloads_sync" | "stloads_sync_issue" => {
            Some("stloads_sync_issue")
        }
        "exception" | "exception_resolution" | "resolve_exception" => Some("exception_resolution"),
        "claim" | "osd" | "claim_osd" | "claim_osd_follow_up" | "osd_follow_up" => {
            Some("claim_osd_follow_up")
        }
        "internal" | "internal_admin" | "admin" => Some("internal_admin"),
        _ => None,
    }
}

fn dashboard_normalize_task_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace("st loads", "stloads")
        .replace("os&d", "osd")
        .replace("o s d", "osd")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn dashboard_task_type_is_permitted(task_type: &str, user: &AuthUser) -> bool {
    if has_permission(user, "search.admin") {
        return true;
    }

    match dashboard_task_type_token(task_type).unwrap_or("load_follow_up") {
        "document_request" => has_permission(user, SEARCH_DOCUMENTS),
        "billing_review" | "claim_osd_follow_up" => has_permission(user, SEARCH_ACCOUNTING),
        "stloads_sync_issue" | "exception_resolution" | "rate_confirmation" => {
            has_permission(user, SEARCH_LOADS)
        }
        "internal_admin" => false,
        _ => has_permission(user, SEARCH_READ),
    }
}

fn dashboard_task_priority_tokens() -> Vec<&'static str> {
    vec!["critical", "high", "normal", "low"]
}

fn normalize_dashboard_task_priority_filter(
    raw: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    dashboard_task_priority_token(value)
        .map(|token| Some(token.to_string()))
        .ok_or("invalid_task_priority")
}

fn dashboard_task_priority_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "critical" | "urgent" | "escalated" | "p0" => Some("critical"),
        "high" | "p1" => Some("high"),
        "normal" | "medium" | "standard" | "p2" => Some("normal"),
        "low" | "deferred" | "p3" => Some("low"),
        _ => None,
    }
}

fn dashboard_task_priority_rank(value: &str) -> i32 {
    match dashboard_task_priority_token(value).unwrap_or("normal") {
        "critical" => 4,
        "high" => 3,
        "normal" => 2,
        "low" => 1,
        _ => 2,
    }
}

fn normalize_task_due_filter(raw: Option<&str>) -> Result<Option<&'static str>, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
    else {
        return Ok(None);
    };

    match value.as_str() {
        "overdue" => Ok(Some("overdue")),
        "due_soon" | "due-soon" | "due soon" | "soon" => Ok(Some("due_soon")),
        "today" | "due_today" | "due-today" | "due today" => Ok(Some("today")),
        "tomorrow" => Ok(Some("tomorrow")),
        "this_week" | "this-week" | "this week" => Ok(Some("this_week")),
        "no_due_date" | "no-due-date" | "no due date" | "none" | "missing" => {
            Ok(Some("no_due_date"))
        }
        _ => Err("invalid_task_due_filter"),
    }
}

fn validate_dashboard_task_due_at(
    raw: Option<&str>,
) -> Result<Option<DateTime<Utc>>, &'static str> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    DateTime::parse_from_rfc3339(value)
        .map(|value| Some(value.with_timezone(&Utc)))
        .map_err(|_| "invalid_task_due_date")
}

fn dashboard_task_due_state(
    status: &str,
    due_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> &'static str {
    if matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "done" | "closed" | "cancelled" | "canceled" | "completed"
    ) {
        return "closed";
    }

    let Some(due_at) = due_at else {
        return "no_due_date";
    };

    if due_at < now {
        "overdue"
    } else if due_at <= now + Duration::hours(24) {
        "due_soon"
    } else {
        "open"
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardTaskBusinessHoursCalendar {
    timezone_offset_minutes: i32,
    business_start_hour: u32,
    business_end_hour: u32,
    due_soon_business_minutes: i64,
    weekend_days: Vec<u32>,
    holidays: Vec<NaiveDate>,
    customer_id: Option<Uuid>,
    version: u64,
}

fn dashboard_task_due_state_with_business_calendar(
    status: &str,
    due_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> &'static str {
    if matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "done" | "closed" | "cancelled" | "canceled" | "completed"
    ) {
        return "closed";
    }

    let Some(due_at) = due_at else {
        return "no_due_date";
    };

    let now_local = dashboard_task_business_local_time(now, calendar);
    let due_local = dashboard_task_business_local_time(due_at, calendar);
    let effective_now = dashboard_task_next_business_instant(now_local, calendar);
    let effective_due = dashboard_task_due_business_instant(due_local, calendar);

    if effective_due <= effective_now {
        "overdue"
    } else if dashboard_task_business_minutes_between(effective_now, effective_due, calendar)
        <= calendar.due_soon_business_minutes
    {
        "due_soon"
    } else {
        "open"
    }
}

fn dashboard_task_business_local_time(
    value: DateTime<Utc>,
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> NaiveDateTime {
    (value + Duration::minutes(i64::from(calendar.timezone_offset_minutes))).naive_utc()
}

fn dashboard_task_business_day(
    day: NaiveDate,
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> bool {
    let weekday = day.weekday().number_from_monday();
    !calendar.weekend_days.contains(&weekday) && !calendar.holidays.contains(&day)
}

fn dashboard_task_business_start(calendar: &DashboardTaskBusinessHoursCalendar) -> NaiveTime {
    NaiveTime::from_hms_opt(calendar.business_start_hour, 0, 0).unwrap_or(NaiveTime::MIN)
}

fn dashboard_task_business_end(calendar: &DashboardTaskBusinessHoursCalendar) -> NaiveTime {
    NaiveTime::from_hms_opt(calendar.business_end_hour, 0, 0)
        .unwrap_or_else(|| NaiveTime::from_hms_opt(23, 59, 59).unwrap())
}

fn dashboard_task_next_business_instant(
    value: NaiveDateTime,
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> NaiveDateTime {
    let start = dashboard_task_business_start(calendar);
    let end = dashboard_task_business_end(calendar);
    let mut day = value.date();
    let time = value.time();

    if dashboard_task_business_day(day, calendar) {
        if time < start {
            return day.and_time(start);
        }
        if time < end {
            return value;
        }
    }

    loop {
        day = day.succ_opt().expect("business calendar date overflow");
        if dashboard_task_business_day(day, calendar) {
            return day.and_time(start);
        }
    }
}

fn dashboard_task_due_business_instant(
    value: NaiveDateTime,
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> NaiveDateTime {
    let start = dashboard_task_business_start(calendar);
    let end = dashboard_task_business_end(calendar);
    let mut day = value.date();
    let time = value.time();

    if dashboard_task_business_day(day, calendar) {
        if time < start {
            return day.and_time(start);
        }
        if time < end {
            return value;
        }
    }

    loop {
        day = day.succ_opt().expect("business calendar date overflow");
        if dashboard_task_business_day(day, calendar) {
            return day.and_time(start);
        }
    }
}

fn dashboard_task_business_minutes_between(
    start: NaiveDateTime,
    end: NaiveDateTime,
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> i64 {
    if end <= start {
        return 0;
    }

    let mut cursor = start;
    let mut minutes = 0;
    while cursor < end {
        let day_end = cursor
            .date()
            .and_time(dashboard_task_business_end(calendar))
            .min(end);
        if dashboard_task_business_day(cursor.date(), calendar) && day_end > cursor {
            minutes += (day_end - cursor).num_minutes();
        }
        cursor = dashboard_task_next_business_instant(day_end + Duration::minutes(1), calendar);
    }
    minutes
}

fn dashboard_task_sla_calendar_recalculation_key(
    calendar: &DashboardTaskBusinessHoursCalendar,
) -> String {
    let owner = calendar
        .customer_id
        .map(|id| format!("customer:{id}"))
        .unwrap_or_else(|| "company:default".to_string());
    let weekend = calendar
        .weekend_days
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let holidays = calendar
        .holidays
        .iter()
        .map(NaiveDate::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{owner}:tz:{}:hours:{}-{}:weekend:{weekend}:holidays:{holidays}:v{}",
        calendar.timezone_offset_minutes,
        calendar.business_start_hour,
        calendar.business_end_hour,
        calendar.version
    )
}

fn dashboard_task_stale_after_hours(task_type: &str, priority: &str) -> i64 {
    match dashboard_task_priority_token(priority).unwrap_or("normal") {
        "critical" | "high" => 4,
        "low" => 72,
        _ => match dashboard_task_type_token(task_type).unwrap_or("load_follow_up") {
            "stloads_sync_issue" | "tracking_check" => 6,
            _ => 24,
        },
    }
}

fn dashboard_task_blocker_category(
    task_type: &str,
    source: &str,
    related_kind: &str,
    queue: &str,
    title: &str,
) -> Option<&'static str> {
    let task_type = dashboard_task_type_token(task_type).unwrap_or("load_follow_up");
    let source = dashboard_normalize_task_token(source);
    let related_kind = dashboard_normalize_task_token(related_kind);
    let queue = dashboard_normalize_task_token(queue);
    let title = dashboard_normalize_task_token(title);

    if task_type == "document_request"
        || related_kind == "document"
        || queue.contains("document")
        || title.contains("document")
        || title.contains("pod")
    {
        return Some("documents");
    }
    if task_type == "billing_review"
        || matches!(related_kind.as_str(), "invoice" | "accounting")
        || queue.contains("billing")
        || queue.contains("accounting")
        || title.contains("billing")
        || title.contains("invoice")
    {
        return Some("billing");
    }
    if task_type == "tracking_check"
        || queue.contains("tracking")
        || title.contains("tracking")
        || title.contains("check_call")
    {
        return Some("tracking");
    }
    if task_type == "stloads_sync_issue"
        || source == "stloads"
        || queue.contains("stloads")
        || title.contains("stloads")
    {
        return Some("stloads_sync");
    }
    if related_kind == "load"
        && (queue.contains("close")
            || title.contains("close")
            || title.contains("closeout")
            || title.contains("load_close"))
    {
        return Some("load_close");
    }
    None
}

fn dashboard_task_blocker_reason(category: &str) -> &'static str {
    match category {
        "load_close" => "Load close blocked",
        "billing" => "Billing blocked",
        "documents" => "Documents blocked",
        "tracking" => "Tracking blocked",
        "stloads_sync" => "STLoads sync blocked",
        _ => "Blocked",
    }
}

fn dashboard_task_sla_state(
    status: &str,
    task_type: &str,
    priority: &str,
    due_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> &'static str {
    match dashboard_task_due_state(status, due_at, now) {
        "closed" => "closed",
        "overdue" => "overdue",
        "due_soon" => "due_soon",
        _ if updated_at
            <= now - Duration::hours(dashboard_task_stale_after_hours(task_type, priority)) =>
        {
            "stale"
        }
        "no_due_date" => "no_due_date",
        _ => "open",
    }
}

fn normalize_task_sla_filter(raw: Option<&str>) -> Result<Option<&'static str>, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
    else {
        return Ok(None);
    };

    match value.as_str() {
        "overdue" => Ok(Some("overdue")),
        "due_soon" | "due-soon" => Ok(Some("due_soon")),
        "stale" => Ok(Some("stale")),
        "blocked" => Ok(Some("blocked")),
        "open" => Ok(Some("open")),
        _ => Err("invalid_task_sla_filter"),
    }
}

fn normalize_task_escalation_filter(
    raw: Option<&str>,
) -> Result<Option<&'static str>, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
    else {
        return Ok(None);
    };

    match value.as_str() {
        "escalated" => Ok(Some("escalated")),
        "normal" => Ok(Some("normal")),
        _ => Err("invalid_task_escalation_filter"),
    }
}

#[derive(Debug, Default, Deserialize)]
struct DashboardActivityQuery {
    q: Option<String>,
    activity_type: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
}

#[derive(Debug)]
struct DashboardActivityQuerySpec {
    query_pattern: Option<String>,
    activity_type_pattern: Option<String>,
    limit: i64,
    cursor: i64,
}

impl Default for DashboardActivityQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            activity_type_pattern: None,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
        }
    }
}

fn normalize_dashboard_activity_query(
    query: DashboardActivityQuery,
) -> Result<DashboardActivityQuerySpec, &'static str> {
    Ok(DashboardActivityQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        activity_type_pattern: like_filter(query.activity_type.as_deref()),
        limit: parse_dashboard_limit(query.limit.as_deref())?,
        cursor: parse_dashboard_cursor(query.cursor.as_deref())?,
    })
}

#[derive(Debug, FromRow)]
struct DashboardLoadRow {
    id: Uuid,
    load_number: String,
    status: String,
    customer_id: Option<Uuid>,
    customer: String,
    origin: String,
    destination: String,
    pickup_at: Option<DateTime<Utc>>,
    delivery_at: Option<DateTime<Utc>>,
    carrier_id: Option<Uuid>,
    carrier: Option<String>,
    owner: Option<String>,
    updated_at: DateTime<Utc>,
    loadboard_source_id: Option<String>,
    push_status: Option<String>,
    loadboard_last_sync_at: Option<DateTime<Utc>>,
    loadboard_sync_error: Option<String>,
}

#[derive(Debug, FromRow)]
struct DashboardDocumentRow {
    load_id: Uuid,
    record_id: Uuid,
    document_type: String,
    status: String,
    source_kind: String,
}

#[derive(Debug, FromRow)]
struct DashboardAccountingRow {
    load_id: Uuid,
    record_id: Uuid,
    source_kind: String,
    status: String,
    total_amount: Option<String>,
    title: Option<String>,
}

#[derive(Debug, FromRow)]
struct DashboardTrackingEventRow {
    load_id: Uuid,
    record_id: Uuid,
    event_type: String,
    event_data: serde_json::Value,
    occurred_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct DashboardMessageRow {
    load_id: Uuid,
    record_id: Uuid,
    channel: String,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRequiredDocumentKind {
    kind: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRequiredAccountingKind {
    kind: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRequiredTrackingKind {
    kind: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRequiredMessageKind {
    kind: &'static str,
    label: &'static str,
}

impl From<DashboardLoadRow> for DashboardLoad {
    fn from(row: DashboardLoadRow) -> Self {
        let id = row.id.to_string();
        Self {
            id: id.clone(),
            load_number: row.load_number,
            status: row.status,
            customer_id: row.customer_id.map(|id| id.to_string()),
            customer: row.customer,
            origin: row.origin,
            destination: row.destination,
            pickup_at: row.pickup_at,
            delivery_at: row.delivery_at,
            carrier_id: row.carrier_id.map(|id| id.to_string()),
            carrier: row.carrier,
            owner: row.owner,
            updated_at: row.updated_at,
            route_target: format!("/loads/{id}"),
            loadboard_route_target: dashboard_loadboard_route_target(
                DEFAULT_LOADBOARD_BASE_URL,
                row.loadboard_source_id.as_deref(),
                row.push_status.as_deref(),
            ),
            loadboard_source_id: row.loadboard_source_id,
            push_status: row.push_status,
            loadboard_last_sync_at: row.loadboard_last_sync_at,
            loadboard_sync_error: row.loadboard_sync_error,
            document_readiness: Vec::new(),
            accounting_readiness: Vec::new(),
            tracking_readiness: Vec::new(),
            message_indicators: Vec::new(),
        }
    }
}

fn dashboard_loadboard_route_target(
    loadboard_base_url: &str,
    loadboard_source_id: Option<&str>,
    push_status: Option<&str>,
) -> Option<String> {
    let source_id = loadboard_source_id?.trim();
    if source_id.is_empty() || push_status.map(str::trim).unwrap_or_default().is_empty() {
        return None;
    }
    if source_id.starts_with("https://") || source_id.starts_with("http://") {
        return Some(source_id.to_string());
    }
    let base = loadboard_base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return None;
    }
    Some(format!("{base}/loads/{source_id}"))
}

#[derive(Debug, FromRow)]
struct DashboardExceptionRow {
    id: Uuid,
    exception_type: String,
    severity: String,
    source_record_id: String,
    source_record_kind: String,
    owner: Option<String>,
    status: String,
    updated_at: Option<DateTime<Utc>>,
}

impl From<DashboardExceptionRow> for DashboardException {
    fn from(row: DashboardExceptionRow) -> Self {
        let id = row.id.to_string();
        let route_target = route_for_record(&row.source_record_kind, &row.source_record_id);
        Self {
            id,
            exception_type: row.exception_type,
            severity: row.severity,
            source_record_id: row.source_record_id,
            source_record_kind: row.source_record_kind,
            owner: row.owner,
            status: row.status,
            route_target,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardTaskRow {
    id: Uuid,
    title: String,
    status: String,
    task_type: Option<String>,
    priority: Option<String>,
    owner: Option<String>,
    queue: Option<String>,
    due_at: Option<DateTime<Utc>>,
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    source: Option<String>,
    created_by: Option<String>,
    updated_at: Option<DateTime<Utc>>,
    sla_state: Option<String>,
}

impl From<DashboardTaskRow> for DashboardTask {
    fn from(row: DashboardTaskRow) -> Self {
        let id = row.id.to_string();
        Self {
            id: id.clone(),
            title: row.title,
            status: row.status,
            task_type: row.task_type,
            priority: row.priority,
            owner: row.owner,
            queue: row.queue,
            due_at: row.due_at,
            source_record_id: row.source_record_id,
            source_record_kind: row.source_record_kind,
            source: row.source,
            created_by: row.created_by,
            updated_at: row.updated_at,
            sla_state: row.sla_state,
            route_target: format!("/tasks/{id}"),
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardActivityRow {
    id: Uuid,
    activity_type: String,
    actor: Option<String>,
    source_record_id: Uuid,
    source_record_kind: String,
    message: String,
    occurred_at: DateTime<Utc>,
}

impl From<DashboardActivityRow> for DashboardActivity {
    fn from(row: DashboardActivityRow) -> Self {
        let source_record_id = row.source_record_id.to_string();
        let route_target = route_for_record(&row.source_record_kind, &source_record_id);
        Self {
            id: row.id.to_string(),
            activity_type: row.activity_type,
            actor: row.actor,
            source_record_id: Some(source_record_id),
            source_record_kind: Some(row.source_record_kind),
            message: row.message,
            occurred_at: row.occurred_at,
            route_target: Some(route_target),
        }
    }
}

fn route_for_record(record_kind: &str, record_id: &str) -> String {
    match record_kind {
        "load" => format!("/loads/{record_id}"),
        "task" => format!("/tasks/{record_id}"),
        "document" => format!("/documents/{record_id}"),
        "message" => format!("/messages/{record_id}"),
        "invoice" => format!("/accounting/invoices/{record_id}"),
        "health" => format!("/dashboard?section=operational-health&provider={record_id}"),
        _ => "/dashboard".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn dashboard_data_route_is_root_get() {
        assert_eq!(DASHBOARD_ROUTE, "/");
    }

    #[test]
    fn dashboard_summary_route_is_summary_get() {
        assert_eq!(DASHBOARD_SUMMARY_ROUTE, "/summary");
    }

    #[test]
    fn dashboard_loads_route_is_loads_get() {
        assert_eq!(DASHBOARD_LOADS_ROUTE, "/loads");
    }

    #[test]
    fn dashboard_exceptions_route_is_exceptions_get() {
        assert_eq!(DASHBOARD_EXCEPTIONS_ROUTE, "/exceptions");
    }

    #[test]
    fn dashboard_tasks_route_is_tasks_get() {
        assert_eq!(DASHBOARD_TASKS_ROUTE, "/tasks");
    }

    #[test]
    fn dashboard_health_route_is_health_get() {
        assert_eq!(DASHBOARD_HEALTH_ROUTE, "/health");
    }

    #[test]
    fn dashboard_activity_route_is_activity_get() {
        assert_eq!(DASHBOARD_ACTIVITY_ROUTE, "/activity");
    }

    #[test]
    fn dashboard_preferences_routes_are_preferences_get_and_put() {
        assert_eq!(DASHBOARD_PREFERENCES_ROUTE, "/preferences");
    }

    #[test]
    fn dashboard_layout_routes_cover_saved_layout_crud() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_LAYOUTS_ROUTE, "/layouts");
        assert_eq!(DASHBOARD_LAYOUT_ROUTE, "/layouts/:layout_id");
        assert!(
            source.contains("get(dashboard_layouts_endpoint).post(post_dashboard_layout_endpoint)")
        );
        assert!(source.contains(
            "put(put_dashboard_layout_endpoint).delete(delete_dashboard_layout_endpoint)"
        ));
    }

    #[test]
    fn dashboard_refresh_route_is_post_and_attaches_correlation() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_REFRESH_ROUTE, "/refresh");
        assert!(
            source.contains(".route(DASHBOARD_REFRESH_ROUTE, post(dashboard_refresh_endpoint))")
        );
        assert!(source.contains("dashboard_json_response_with_correlation"));
        assert!(source.contains("CORRELATION_ID_HEADER"));
        assert!(source.contains("HeaderValue::from_str(correlation_id)"));
    }

    #[test]
    fn dashboard_refresh_sections_normalize_and_gate_admin_health() {
        let operator = user(vec!["search.read"]);
        let admin = user(vec!["search.read", "search.admin"]);

        assert_eq!(
            normalize_dashboard_refresh_sections(&[], &operator).unwrap(),
            vec![
                "summary",
                "loads",
                "exceptions",
                "tasks",
                "activity",
                "preferences"
            ]
        );
        assert_eq!(
            normalize_dashboard_refresh_sections(
                &[
                    "load-console".to_string(),
                    "my-work".to_string(),
                    "operational-health".to_string()
                ],
                &admin,
            )
            .unwrap(),
            vec!["loads", "tasks", "health"]
        );
        assert_eq!(
            normalize_dashboard_refresh_sections(&["unknown".to_string()], &admin),
            Err("invalid_dashboard_refresh_section")
        );
    }

    #[test]
    fn dashboard_refresh_returns_stale_section_warnings() {
        let warning = dashboard_stale_section_warning("loads");

        assert_eq!(warning.code, "stale_section");
        assert_eq!(warning.section.as_deref(), Some("loads"));
        assert_eq!(warning.message, "Section unavailable");
    }

    #[test]
    fn dashboard_stream_route_is_polling_contract_with_counts_and_warnings() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_STREAM_ROUTE, "/stream");
        assert!(source.contains(".route(DASHBOARD_STREAM_ROUTE, get(dashboard_stream_endpoint))"));
        assert!(source.contains("DashboardStreamQuery"));
        assert!(source.contains("normalize_dashboard_stream_sections"));
        assert!(source.contains("dashboard_stream_polling_response"));
        assert!(source.contains("dashboard_stream_bulk"));
        assert!(source.contains("dashboard_stale_section_warning"));
    }

    #[test]
    fn dashboard_stream_sections_normalize_for_polling_query() {
        let operator = user(vec!["search.read"]);
        let admin = user(vec!["search.read", "search.admin"]);

        assert_eq!(
            normalize_dashboard_stream_sections(None, &operator).unwrap(),
            normalize_dashboard_refresh_sections(&[], &operator).unwrap()
        );
        assert_eq!(
            normalize_dashboard_stream_sections(Some("summary,load-console,exceptions"), &operator)
                .unwrap(),
            vec!["summary", "loads", "exceptions"]
        );
        assert_eq!(
            normalize_dashboard_stream_sections(Some("health,summary"), &admin).unwrap(),
            vec!["health", "summary"]
        );
        assert_eq!(
            normalize_dashboard_stream_sections(Some("unknown"), &admin),
            Err("invalid_dashboard_refresh_section")
        );
    }

    #[test]
    fn dashboard_route_errors_use_standard_contract_fields() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("struct DashboardErrorBody"));
        assert!(source.contains("message: dashboard_error_message(code)"));
        assert!(source.contains("retryable: dashboard_error_is_retryable(status, code)"));
        assert!(source.contains("section: Option<&'static str>"));
        assert!(source.contains("HeaderValue::from_str(&correlation_id)"));
        assert_eq!(
            dashboard_error_message("authentication_required"),
            "Sign in required"
        );
        assert_eq!(
            dashboard_error_message("invalid_dashboard_record_id"),
            "Invalid request"
        );
        assert_eq!(
            dashboard_error_message("dashboard_query_failed"),
            "Temporarily unavailable"
        );
        assert_eq!(
            dashboard_error_message("dashboard_record_not_found"),
            "Record unavailable"
        );
    }

    #[test]
    fn dashboard_route_errors_mark_retryable_failures() {
        assert!(dashboard_error_is_retryable(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited"
        ));
        assert!(dashboard_error_is_retryable(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_query_failed"
        ));
        assert!(!dashboard_error_is_retryable(
            StatusCode::BAD_REQUEST,
            "invalid_dashboard_record_id"
        ));
        assert!(!dashboard_error_is_retryable(
            StatusCode::FORBIDDEN,
            "forbidden"
        ));
    }

    #[test]
    fn dashboard_rate_limit_buckets_are_route_specific() {
        assert_eq!(
            dashboard_rate_limit_tier(DashboardRateLimitBucket::Refresh),
            RateLimitTier::DashboardRefresh
        );
        assert_eq!(
            dashboard_rate_limit_tier(DashboardRateLimitBucket::Search),
            RateLimitTier::DashboardSearch
        );
        assert_eq!(
            dashboard_rate_limit_tier(DashboardRateLimitBucket::Bulk),
            RateLimitTier::DashboardBulk
        );
        assert_eq!(
            dashboard_rate_limit_tier(DashboardRateLimitBucket::Action),
            RateLimitTier::DashboardAction
        );
        assert_eq!(
            dashboard_rate_limit_tier(DashboardRateLimitBucket::Stream),
            RateLimitTier::DashboardStream
        );
        assert_eq!(
            dashboard_rate_limit_tier(DashboardRateLimitBucket::Export),
            RateLimitTier::DashboardExport
        );

        let limiter =
            crate::middleware::rate_limit::RateLimiter::new(1, std::time::Duration::from_secs(60));
        let actor = Uuid::new_v4().to_string();
        assert!(limiter.check_user_tier(RateLimitTier::DashboardRefresh, &actor));
        assert!(!limiter.check_user_tier(RateLimitTier::DashboardRefresh, &actor));
        assert!(limiter.check_user_tier(RateLimitTier::DashboardSearch, &actor));
        assert!(!limiter.check_user_tier(RateLimitTier::DashboardSearch, &actor));
    }

    #[test]
    fn dashboard_rate_limited_response_is_safe_and_retryable() {
        let response = dashboard_rate_limited(Some("dashboard-123"));

        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            response
                .headers()
                .get(CORRELATION_ID_HEADER)
                .and_then(|value| value.to_str().ok()),
            Some("dashboard-123")
        );
    }

    #[test]
    fn dashboard_rate_limit_is_wired_to_required_route_families_and_audit() {
        let source = include_str!("dashboard.rs");

        for (function_name, bucket) in [
            ("async fn dashboard", "DashboardRateLimitBucket::Search"),
            (
                "async fn dashboard_loads_endpoint",
                "DashboardRateLimitBucket::Search",
            ),
            (
                "async fn dashboard_exceptions_endpoint",
                "DashboardRateLimitBucket::Search",
            ),
            (
                "async fn dashboard_tasks_endpoint",
                "DashboardRateLimitBucket::Search",
            ),
            (
                "async fn dashboard_activity_endpoint",
                "DashboardRateLimitBucket::Search",
            ),
            (
                "async fn dashboard_record_endpoint",
                "DashboardRateLimitBucket::Search",
            ),
            (
                "async fn dashboard_refresh_endpoint",
                "DashboardRateLimitBucket::Refresh",
            ),
            (
                "async fn dashboard_stream_endpoint",
                "DashboardRateLimitBucket::Stream",
            ),
            (
                "async fn dashboard_export_endpoint",
                "DashboardRateLimitBucket::Export",
            ),
            (
                "async fn dashboard_create_task_endpoint",
                "DashboardRateLimitBucket::Action",
            ),
            (
                "async fn dashboard_assign_endpoint",
                "DashboardRateLimitBucket::Action",
            ),
            (
                "async fn dashboard_status_endpoint",
                "DashboardRateLimitBucket::Action",
            ),
            (
                "async fn dashboard_bulk_endpoint",
                "DashboardRateLimitBucket::Bulk",
            ),
        ] {
            let section = source
                .split(function_name)
                .nth(1)
                .unwrap_or_else(|| panic!("{function_name} missing"));
            let section = section
                .split("\nasync fn ")
                .next()
                .expect("function body section");
            assert!(
                section.contains(&format!(
                    "dashboard_check_rate_limit(&state, &user, {bucket})"
                )),
                "{function_name} should check {bucket}"
            );
        }

        assert!(source.contains("async fn dashboard_record_rate_limit_event"));
        assert!(source.contains("\"rate_limited\""));
        assert!(source.contains("\"dashboard_rate_limit\""));
    }

    #[test]
    fn dashboard_cache_policy_defines_ttls_for_cacheable_sections() {
        let summary = dashboard_cache_policy(DashboardCacheSection::Summary);
        let health = dashboard_cache_policy(DashboardCacheSection::Health);
        let activity = dashboard_cache_policy(DashboardCacheSection::Activity);

        assert_eq!(summary.ttl_seconds, 15);
        assert_eq!(summary.scope, DashboardCacheScope::Company);
        assert_eq!(health.ttl_seconds, 30);
        assert_eq!(health.scope, DashboardCacheScope::UserPermission);
        assert_eq!(activity.ttl_seconds, 10);
        assert_eq!(activity.scope, DashboardCacheScope::Company);
    }

    #[test]
    fn dashboard_cache_policy_refuses_permission_filtered_shared_user_sections() {
        assert_eq!(
            dashboard_cache_section_for_route("GET /api/dashboard/tasks"),
            None
        );
        assert_eq!(
            dashboard_cache_section_for_route("GET /api/dashboard/loads"),
            None
        );
        assert_eq!(
            dashboard_cache_section_for_route("GET /api/dashboard/exceptions"),
            None
        );
        assert_eq!(
            dashboard_cache_section_for_route("GET /api/dashboard/preferences"),
            None
        );

        let admin_health_key = dashboard_cache_key(
            DashboardCacheSection::Health,
            "Saber Logistics",
            Some("admin@saber.test"),
            &["search.admin", "search.read"],
        );
        let operator_health_key = dashboard_cache_key(
            DashboardCacheSection::Health,
            "Saber Logistics",
            Some("ops@saber.test"),
            &["search.read"],
        );
        assert_ne!(admin_health_key, operator_health_key);
        assert!(admin_health_key.contains("user:admin@saber.test"));
        assert!(admin_health_key.contains("perm:search.admin,search.read"));
    }

    #[test]
    fn dashboard_cache_policy_invalidates_after_mutations() {
        assert_eq!(
            dashboard_cache_invalidation_for_route("POST /api/dashboard/actions/create-task"),
            vec![
                DashboardCacheSection::Summary,
                DashboardCacheSection::Activity
            ]
        );
        assert_eq!(
            dashboard_cache_invalidation_for_route("POST /api/dashboard/actions/status"),
            vec![
                DashboardCacheSection::Summary,
                DashboardCacheSection::Activity
            ]
        );
        assert_eq!(
            dashboard_cache_invalidation_for_route("POST /api/dashboard/bulk"),
            vec![
                DashboardCacheSection::Summary,
                DashboardCacheSection::Activity
            ]
        );
        assert_eq!(
            dashboard_cache_invalidation_for_route("POST /api/dashboard/refresh"),
            vec![
                DashboardCacheSection::Summary,
                DashboardCacheSection::Health,
                DashboardCacheSection::Activity
            ]
        );
        assert!(
            dashboard_cache_invalidation_for_route("PUT /api/dashboard/preferences").is_empty()
        );
    }

    #[test]
    fn dashboard_cache_policy_docs_cover_routes_ttls_and_invalidation() {
        let docs = include_str!("../../../docs/dashboard-cache-policy.md").to_ascii_lowercase();

        for required in [
            "get /api/dashboard/summary",
            "get /api/dashboard/health",
            "get /api/dashboard/activity",
            "15 seconds",
            "30 seconds",
            "10 seconds",
            "user-permission scoped",
            "post /api/dashboard/actions/create-task",
            "post /api/dashboard/actions/assign",
            "post /api/dashboard/actions/status",
            "post /api/dashboard/bulk",
            "post /api/dashboard/refresh",
            "put /api/dashboard/preferences",
            "not cached",
        ] {
            assert!(
                docs.contains(required),
                "missing cache policy note {required}"
            );
        }
    }

    #[test]
    fn dashboard_record_route_is_selected_record_get() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_RECORD_ROUTE, "/records/:record_kind/:record_id");
        assert!(source.contains(".route(DASHBOARD_RECORD_ROUTE, get(dashboard_record_endpoint))"));
        assert!(source.contains("DashboardRecordPath"));
        assert!(source.contains("dashboard_record_response_from_db"));
    }

    #[test]
    fn dashboard_record_kind_normalizes_supported_inspector_targets() {
        assert_eq!(dashboard_record_kind("load"), Some("load"));
        assert_eq!(dashboard_record_kind("loads"), Some("load"));
        assert_eq!(dashboard_record_kind("task"), Some("task"));
        assert_eq!(dashboard_record_kind("tasks"), Some("task"));
        assert_eq!(dashboard_record_kind("exception"), Some("exception"));
        assert_eq!(dashboard_record_kind("health"), Some("health"));
        assert_eq!(dashboard_record_kind("activity"), Some("activity"));
        assert_eq!(dashboard_record_kind("missing"), None);
    }

    #[test]
    fn dashboard_record_not_found_is_safe_machine_error() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_record_not_found"));
        assert!(source.contains("invalid_dashboard_record_kind"));
        assert!(source.contains("invalid_dashboard_record_id"));
        assert!(source.contains("StatusCode::NOT_FOUND"));
    }

    #[test]
    fn dashboard_action_routes_are_create_assign_and_status_posts() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_CREATE_TASK_ROUTE, "/actions/create-task");
        assert_eq!(DASHBOARD_ASSIGN_ROUTE, "/actions/assign");
        assert_eq!(DASHBOARD_STATUS_ROUTE, "/actions/status");
        assert!(source
            .contains(".route(DASHBOARD_CREATE_TASK_ROUTE, post(dashboard_create_task_endpoint))"));
        assert!(source.contains(".route(DASHBOARD_ASSIGN_ROUTE, post(dashboard_assign_endpoint))"));
        assert!(source.contains(".route(DASHBOARD_STATUS_ROUTE, post(dashboard_status_endpoint))"));
    }

    #[test]
    fn dashboard_bulk_route_is_post_and_returns_aggregate_counts() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_BULK_ROUTE, "/bulk");
        assert!(source.contains(".route(DASHBOARD_BULK_ROUTE, post(dashboard_bulk_endpoint))"));
        assert!(source.contains("DashboardBulkRequest"));
        assert!(source.contains("dashboard_bulk_update_status"));
        assert!(source.contains("DashboardBulkResponse"));
        assert!(source.contains("changed"));
        assert!(source.contains("skipped"));
    }

    #[test]
    fn dashboard_bulk_validates_selected_record_ids_server_side() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_bulk_record_ids"));
        assert!(source.contains("invalid_dashboard_bulk_selection"));
        assert!(source.contains("dashboard_record_uuid"));
        assert!(source.contains("dashboard_action_requires_permission"));
        assert!(source.contains("dashboard_action_scope_mismatch"));
    }

    #[test]
    fn dashboard_input_validation_rejects_malformed_paging_ids_and_sort() {
        assert_eq!(parse_dashboard_limit(Some("0")), Err("invalid_limit"));
        assert_eq!(parse_dashboard_limit(Some("101")), Err("invalid_limit"));
        assert_eq!(parse_dashboard_cursor(Some("-1")), Err("invalid_cursor"));
        assert_eq!(parse_dashboard_cursor(Some("5001")), Err("invalid_cursor"));
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                sort: Some("customer;drop".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_sort"
        );
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                selected_id: Some("not-a-uuid".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_selected_id"
        );
    }

    #[test]
    fn dashboard_input_validation_ignores_unknown_optional_filters_safely() {
        let query = normalize_dashboard_loads_query(DashboardLoadsQuery {
            customer: Some("not-a-uuid customer".to_string()),
            carrier: Some("not-a-uuid carrier".to_string()),
            ..DashboardLoadsQuery::default()
        })
        .unwrap();

        assert!(query.customer_id.is_none());
        assert_eq!(
            query.customer_pattern.as_deref(),
            Some("%not-a-uuid customer%")
        );
        assert!(query.carrier_id.is_none());
        assert_eq!(
            query.carrier_pattern.as_deref(),
            Some("%not-a-uuid carrier%")
        );
    }

    #[test]
    fn dashboard_input_validation_rejects_malformed_action_payloads() {
        assert_eq!(
            validate_dashboard_create_task_request(&DashboardCreateTaskRequest {
                title: "Dispatch follow up".to_string(),
                source_record_kind: Some("unknown".to_string()),
                source_record_id: Some(Uuid::new_v4().to_string()),
                assignee_email: None,
                due_at: None,
            })
            .unwrap_err(),
            "invalid_dashboard_record_kind"
        );
        assert_eq!(
            validate_dashboard_create_task_request(&DashboardCreateTaskRequest {
                title: "Dispatch follow up".to_string(),
                source_record_kind: Some("load".to_string()),
                source_record_id: None,
                assignee_email: None,
                due_at: None,
            })
            .unwrap_err(),
            "invalid_dashboard_action"
        );
        assert_eq!(
            validate_dashboard_assign_request(&DashboardAssignRequest {
                record_kind: "task".to_string(),
                record_id: Uuid::new_v4().to_string(),
                assignee_email: "not-an-email".to_string(),
            })
            .unwrap_err(),
            "invalid_dashboard_assignee"
        );
        assert_eq!(
            validate_dashboard_status_request(&DashboardStatusRequest {
                record_kind: "load".to_string(),
                record_id: Uuid::new_v4().to_string(),
                status: "   ".to_string(),
            })
            .unwrap_err(),
            "invalid_dashboard_action"
        );
        assert_eq!(
            validate_dashboard_bulk_request(&DashboardBulkRequest {
                action: "status".to_string(),
                record_kind: "load".to_string(),
                record_ids: vec![],
                status: Some("covered".to_string()),
                priority: None,
                assignee_email: None,
            })
            .unwrap_err(),
            "invalid_dashboard_bulk_selection"
        );
    }

    #[test]
    fn dashboard_task_lifecycle_state_machine_rejects_invalid_statuses_and_transitions() {
        assert_eq!(
            dashboard_task_lifecycle_statuses(),
            vec!["open", "in_progress", "blocked", "completed", "cancelled"]
        );
        assert!(dashboard_task_status_is_valid("in-progress"));
        assert!(dashboard_task_transition_allowed("open", "completed"));
        assert!(dashboard_task_transition_allowed("completed", "open"));
        assert!(!dashboard_task_transition_allowed("blocked", "completed"));
        assert!(!dashboard_task_transition_allowed("completed", "cancelled"));
        assert!(!dashboard_task_transition_allowed("open", "mystery"));

        assert_eq!(
            validate_dashboard_status_request(&DashboardStatusRequest {
                record_kind: "task".to_string(),
                record_id: Uuid::new_v4().to_string(),
                status: "mystery".to_string(),
            })
            .unwrap_err(),
            "invalid_task_status"
        );
        assert_eq!(
            validate_dashboard_bulk_request(&DashboardBulkRequest {
                action: "status".to_string(),
                record_kind: "task".to_string(),
                record_ids: vec![Uuid::new_v4().to_string()],
                status: Some("mystery".to_string()),
                priority: None,
                assignee_email: None,
            })
            .unwrap_err(),
            "invalid_task_status"
        );
    }

    #[test]
    fn dashboard_create_task_accepts_activity_and_health_sources() {
        assert!(
            validate_dashboard_create_task_request(&DashboardCreateTaskRequest {
                title: "Review activity".to_string(),
                source_record_kind: Some("activity".to_string()),
                source_record_id: Some(Uuid::new_v4().to_string()),
                assignee_email: None,
                due_at: None,
            })
            .is_ok()
        );

        assert!(
            validate_dashboard_create_task_request(&DashboardCreateTaskRequest {
                title: "Review provider".to_string(),
                source_record_kind: Some("health".to_string()),
                source_record_id: Some("loadboard".to_string()),
                assignee_email: None,
                due_at: None,
            })
            .is_ok()
        );
    }

    #[test]
    fn dashboard_query_layer_contract_covers_all_sections() {
        let routes = dashboard_query_layer_contract();
        let names: Vec<&str> = routes.iter().map(|route| route.name).collect();

        for expected in [
            "summary",
            "loads",
            "exceptions",
            "tasks",
            "health",
            "activity",
            "preferences",
        ] {
            assert!(
                names.contains(&expected),
                "missing dashboard query contract for {expected}"
            );
        }

        for route in routes {
            assert!(
                route.typed_row.is_some() || route.name == "health",
                "{} should hydrate from a typed row",
                route.name
            );
            assert!(
                route.company_scoped || matches!(route.name, "health" | "preferences"),
                "{} should be company-scoped",
                route.name
            );
            assert!(
                route.fixture_marker.starts_with("dashboard-fixture-"),
                "{} should name its local fixture marker",
                route.name
            );
        }
    }

    #[test]
    fn dashboard_local_postgres_fixture_covers_query_layer_domains() {
        let fixture = include_str!("../../fixtures/dashboard_query_seed.sql").to_ascii_lowercase();

        for route in dashboard_query_layer_contract() {
            assert!(
                fixture.contains(route.fixture_marker),
                "dashboard fixture missing marker {}",
                route.fixture_marker
            );
        }

        for table in [
            "loads",
            "load_events",
            "customers",
            "carriers",
            "locations",
            "tasks",
            "documents",
            "messages",
            "invoices",
            "dashboard_preferences",
        ] {
            assert!(
                fixture.contains(&format!("insert into {table}")),
                "dashboard fixture missing table {table}"
            );
        }

        assert!(fixture.contains("on conflict"));
        assert!(fixture.contains("analyze loads"));
        assert!(fixture.contains("analyze tasks"));
    }

    #[test]
    fn dashboard_export_route_supports_loads_and_exceptions_with_audit() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_EXPORT_ROUTE, "/export");
        assert!(source.contains(".route(DASHBOARD_EXPORT_ROUTE, get(dashboard_export_endpoint))"));
        assert!(source.contains("DashboardExportQuery"));
        assert!(source.contains("dashboard_export_section"));
        assert!(source.contains("dashboard_loads_export_csv"));
        assert!(source.contains("dashboard_exceptions_export_csv"));
        assert!(source.contains("write_search_audit"));
        assert!(source.contains("GET /api/dashboard/export"));
        assert!(source.contains("dashboard_export_forbidden"));
    }

    #[test]
    fn dashboard_export_controls_require_permission_audit_size_and_frequency_limits() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_EXPORT_PERMISSION, "search.export");
        assert!(dashboard_has_export_permission(&user(vec![
            "search.export"
        ])));
        assert!(dashboard_has_export_permission(&user(vec!["search.admin"])));
        assert!(!dashboard_has_export_permission(&user(vec!["search.read"])));

        for required in [
            "const DASHBOARD_EXPORT_MAX_ROWS",
            "DASHBOARD_EXPORT_MAX_ROWS.to_string()",
            "DashboardRateLimitBucket::Export",
            "dashboard_export_audit",
            "\"max_rows\"",
            "\"row_count\"",
            "\"frequency_bucket\"",
            "GET /api/dashboard/export",
        ] {
            assert!(
                source.contains(required),
                "missing dashboard export control {required}"
            );
        }
    }

    #[test]
    fn dashboard_task_export_controls_are_permissioned_capped_audited_and_allowlisted() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "DASHBOARD_TASK_EXPORT_COLUMNS",
            "dashboard_task_export_header()",
            "dashboard_task_export_audit_filters(",
            "DashboardRateLimitBucket::Export",
            "dashboard_require_export_permission(&user)",
            "DASHBOARD_EXPORT_MAX_ROWS.to_string()",
            "dashboard_tasks_export_csv",
            "dashboard_tasks_export_csv_chunks",
            "dashboard_streaming_csv_response",
            "dashboard_task_export_restricted_fields()",
            "restricted_fields_excluded",
            "search_audit_log",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                source.contains(snippet),
                "missing task export control snippet {snippet}"
            );
        }

        assert_eq!(
            dashboard_task_export_header(),
            "id,title,status,priority,owner,queue,due,source_kind,source_id,source,updated,sla,route\n"
        );
        for restricted in dashboard_task_export_restricted_fields() {
            assert!(
                !dashboard_task_export_header().contains(restricted),
                "restricted task export field leaked into header: {restricted}"
            );
        }

        let query = DashboardExportQuery {
            section: Some("tasks".to_string()),
            q: Some("STLoads token secret".to_string()),
            owner: Some("ops@saber.test".to_string()),
            queue: Some("dispatch".to_string()),
            source: Some("stloads".to_string()),
            related_type: Some("load".to_string()),
            related: Some("LD-1001".to_string()),
            sla: Some("blocked".to_string()),
            escalation: Some("escalated".to_string()),
            sort: Some("priority_desc".to_string()),
            ..DashboardExportQuery::default()
        };
        let filters = dashboard_task_export_audit_filters(&query, 42);

        assert_eq!(filters["section"], "tasks");
        assert_eq!(filters["queue"], "dispatch");
        assert_eq!(filters["source"], "stloads");
        assert_eq!(filters["related_type"], "load");
        assert_eq!(filters["related"], "LD-1001");
        assert_eq!(filters["sla"], "blocked");
        assert_eq!(filters["escalation"], "escalated");
        assert_eq!(filters["row_count"], 42);
        assert_eq!(filters["max_rows"], DASHBOARD_EXPORT_MAX_ROWS);
        assert_eq!(filters["restricted_fields_excluded"], true);
        assert_eq!(filters["query"], "[redacted]");
        assert!(route_docs.contains("Tasks CSV export:"));
        assert!(route_docs.contains("Stream behavior:"));
        assert!(route_docs.contains("docs/tasks-csv-export.md"));
    }

    #[test]
    fn dashboard_audit_event_captures_actor_company_route_records_and_correlation() {
        let user = user(vec!["search.read"]);
        let event = dashboard_audit_event(
            &user,
            "POST /api/dashboard/actions/create-task",
            "inspector_create_task",
            Some("task"),
            Some("task-1"),
            serde_json::json!({
                "source_record_kind": "load",
                "source_record_id": "load-1",
                "token": "secret"
            }),
            1,
            12,
            Some("req-123"),
            true,
        );

        assert_eq!(event.user_id, Some(user.id));
        assert_eq!(event.company_name, user.company_name);
        assert_eq!(event.route, "POST /api/dashboard/actions/create-task");
        assert_eq!(event.operation, "inspector_create_task");
        assert_eq!(event.result_type.as_deref(), Some("task"));
        assert_eq!(event.record_id.as_deref(), Some("task-1"));
        assert_eq!(event.correlation_id.as_deref(), Some("req-123"));
        assert_eq!(event.filters["source_record_kind"], "load");
        assert_eq!(event.filters["source_record_id"], "load-1");
        assert_eq!(event.filters["token"], "[redacted]");
    }

    #[test]
    fn dashboard_audit_logging_is_wired_to_mutation_and_sync_routes() {
        let source = include_str!("dashboard.rs");

        for route in [
            "PUT /api/dashboard/preferences",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/stream",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/actions/push-loadboard",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export",
        ] {
            assert!(source.contains(route), "missing audit route {route}");
        }

        for operation in [
            "preferences_update",
            "refresh",
            "stream_poll",
            "inspector_create_task",
            "inspector_assign",
            "inspector_status",
            "bulk_action",
            "export",
        ] {
            assert!(
                source.contains(operation),
                "missing audit operation {operation}"
            );
        }
    }

    #[test]
    fn dashboard_export_csv_escapes_operator_values() {
        assert_eq!(dashboard_csv_cell("plain"), "plain");
        assert_eq!(dashboard_csv_cell("ACME, Inc."), "\"ACME, Inc.\"");
        assert_eq!(dashboard_csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");
        assert_eq!(
            dashboard_csv_cell("He said \"go\""),
            "\"He said \"\"go\"\"\""
        );
    }

    #[test]
    fn dashboard_actions_validate_permissions_and_company_scope() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_action_requires_permission"));
        assert!(source.contains("dashboard_source_record_exists"));
        assert!(source.contains("dashboard_company_user_id"));
        assert!(source.contains("dashboard_company_scope(&user)"));
        assert!(source.contains("dashboard_action_forbidden"));
        assert!(source.contains("dashboard_action_scope_mismatch"));
    }

    #[test]
    fn dashboard_permission_policy_names_every_route_and_permission() {
        let routes = dashboard_permission_policy_routes();

        for route in [
            "GET /api/dashboard",
            "GET /api/dashboard/summary",
            "GET /api/dashboard/loads",
            "GET /api/dashboard/exceptions",
            "GET /api/dashboard/tasks",
            "GET /api/dashboard/health",
            "GET /api/dashboard/activity",
            "GET /api/dashboard/preferences",
            "PUT /api/dashboard/preferences",
            "GET /api/dashboard/layouts",
            "POST /api/dashboard/layouts",
            "PUT /api/dashboard/layouts/:layout_id",
            "DELETE /api/dashboard/layouts/:layout_id",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/stream",
            "GET /api/dashboard/records/:record_kind/:record_id",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export",
        ] {
            assert!(routes.iter().any(|entry| entry.route == route), "{route}");
        }

        assert!(routes.iter().any(|entry| entry.permission == SEARCH_READ));
        assert!(routes
            .iter()
            .any(|entry| entry.permission == DASHBOARD_ADMIN_PERMISSION));
        assert!(routes
            .iter()
            .any(|entry| entry.permission == DASHBOARD_EXPORT_PERMISSION));
        assert!(routes.iter().any(|entry| entry.permission == SEARCH_LOADS));
    }

    #[test]
    fn dashboard_permission_policy_enforces_view_admin_export_and_action_roles() {
        let operator = user(vec!["search.read"]);
        let loads = user(vec!["search.read", "search.loads"]);
        let admin = user(vec!["search.admin"]);
        let export = user(vec!["search.export"]);

        assert!(dashboard_require_view_permission(&operator).is_ok());
        assert!(dashboard_require_view_permission(&admin).is_err());
        assert!(dashboard_require_admin_permission(&admin).is_ok());
        assert!(dashboard_require_admin_permission(&operator).is_err());
        assert!(dashboard_require_export_permission(&export).is_ok());
        assert!(dashboard_require_export_permission(&admin).is_ok());
        assert!(dashboard_require_export_permission(&operator).is_err());

        assert!(dashboard_action_requires_permission(&operator, "create-task", "task").is_ok());
        assert!(dashboard_action_requires_permission(&loads, "status", "load").is_ok());
        assert!(dashboard_action_requires_permission(&loads, "push-loadboard", "load").is_ok());
        assert!(dashboard_action_requires_permission(&operator, "push-loadboard", "load").is_err());
        assert!(dashboard_action_requires_permission(&operator, "status", "load").is_err());
        assert!(dashboard_action_requires_permission(&admin, "assign", "task").is_ok());
        assert!(dashboard_action_requires_permission(&operator, "assign", "task").is_err());
        assert!(dashboard_action_requires_permission(&admin, "status", "exception").is_ok());
    }

    #[test]
    fn dashboard_assignment_workflow_covers_load_task_and_exception_records() {
        let source = include_str!("dashboard.rs");
        let migration =
            include_str!("../../migrations/0022_load_assignment.sql").to_ascii_lowercase();

        assert!(migration.contains("alter table loads"));
        assert!(migration.contains("assigned_user_id"));
        assert!(source.contains("dashboard_assign_record"));
        assert!(source.contains("match record_kind"));
        assert!(source.contains("\"load\""));
        assert!(source.contains("update loads"));
        assert!(source.contains("left join users load_owner"));
        assert!(source.contains("dashboard_load_record(db, company_name, record_id)"));
        assert!(source.contains("\"POST /api/dashboard/actions/assign\""));
        assert!(source.contains("inspector_assign"));
    }

    #[test]
    fn dashboard_loadboard_push_action_validates_eligibility_and_route_contract() {
        let source = include_str!("dashboard.rs");
        let mut load = DashboardLoad {
            id: Uuid::from_u128(11).to_string(),
            load_number: "SBR-1001".to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: "Acme".to_string(),
            origin: "Los Angeles, CA".to_string(),
            destination: "Phoenix, AZ".to_string(),
            pickup_at: None,
            delivery_at: None,
            carrier_id: None,
            carrier: None,
            owner: None,
            updated_at: Utc::now(),
            loadboard_source_id: None,
            push_status: None,
            loadboard_last_sync_at: None,
            loadboard_sync_error: None,
            loadboard_route_target: None,
            document_readiness: Vec::new(),
            accounting_readiness: Vec::new(),
            tracking_readiness: Vec::new(),
            message_indicators: Vec::new(),
            route_target: "/loads/00000000-0000-0000-0000-00000000000b".to_string(),
        };

        assert!(source.contains("POST /api/dashboard/actions/push-loadboard"));
        assert!(source.contains("POST /api/loadboard/stloads/push"));
        assert!(source.contains("dashboard_loadboard_push_rejected"));
        assert!(dashboard_loadboard_push_is_eligible(&load));

        load.push_status = Some("queued".to_string());
        assert!(!dashboard_loadboard_push_is_eligible(&load));
        load.push_status = Some("posted".to_string());
        assert!(!dashboard_loadboard_push_is_eligible(&load));
        load.push_status = Some("failed".to_string());
        assert!(dashboard_loadboard_push_is_eligible(&load));
        load.status = "delivered".to_string();
        assert!(!dashboard_loadboard_push_is_eligible(&load));
    }

    #[test]
    fn dashboard_action_status_targets_are_normalized() {
        assert_eq!(dashboard_action_record_kind("load"), Some("load"));
        assert_eq!(dashboard_action_record_kind("loads"), Some("load"));
        assert_eq!(dashboard_action_record_kind("task"), Some("task"));
        assert_eq!(
            dashboard_action_record_kind("exceptions"),
            Some("exception")
        );
        assert_eq!(dashboard_action_record_kind("health"), Some("health"));
        assert_eq!(dashboard_action_record_kind("activity"), Some("activity"));
        assert_eq!(dashboard_action_record_kind("unknown"), None);
    }

    #[test]
    fn dashboard_queries_are_company_scoped() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_company_scope(&user).unwrap_or_default()"));
        assert!(source.matches("company_name = $1").count() >= 5);
    }

    #[test]
    fn dashboard_company_scope_fails_closed_without_null_bypass() {
        let scoped = user(vec!["search.read"]);
        let unscoped = AuthUser {
            company_name: None,
            ..user(vec!["search.read"])
        };

        assert_eq!(dashboard_company_scope(&scoped).unwrap(), "Saber");
        assert!(dashboard_company_scope(&unscoped).is_err());
        let production_source = include_str!("dashboard.rs")
            .split("mod tests")
            .next()
            .expect("production dashboard source");
        assert!(!production_source.contains("($1::text is null or"));
        assert!(!production_source.contains("or tasks.company_name is null"));
        assert!(!production_source.contains("coalesce(tasks.company_name"));
    }

    #[test]
    fn dashboard_task_queries_and_mutations_reject_missing_company_scope() {
        let source = include_str!("dashboard.rs");

        for function in [
            "dashboard_tasks_endpoint",
            "dashboard_create_task_endpoint",
            "dashboard_assign_endpoint",
            "dashboard_status_endpoint",
            "dashboard_bulk_endpoint",
            "dashboard_export_endpoint",
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"))
                .split("\nasync fn ")
                .next()
                .expect("function body section");
            assert!(
                section.contains("dashboard_company_scope(&user)"),
                "{function} must require a non-empty company scope"
            );
            assert!(
                !section.contains("dashboard_company_scope(&user).unwrap_or_default()"),
                "{function} must not turn a missing company into an empty tenant"
            );
        }
    }

    #[test]
    fn dashboard_task_queries_and_mutations_are_company_scoped() {
        let source = include_str!("dashboard.rs");

        for function in [
            "dashboard_tasks",
            "dashboard_task_record",
            "dashboard_insert_task",
            "dashboard_assign_record",
            "dashboard_bulk_update_status",
            "dashboard_bulk_update_priority",
            "dashboard_update_record_status",
        ] {
            let section = source
                .split(&format!("async fn {function}("))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"))
                .split("\nasync fn ")
                .next()
                .expect("function body section");
            assert!(
                section.contains("company_name: &str"),
                "{function} must require a non-optional company scope"
            );
            assert!(
                section.contains("company_name = $1")
                    || section.contains("company_name,\r\n")
                    || section.contains("company_name,\n"),
                "{function} must scope task reads or writes by tenant"
            );
        }
    }

    #[test]
    fn dashboard_record_hydration_and_actions_require_company_scope() {
        let source = include_str!("dashboard.rs");

        for function in [
            "dashboard_load_record",
            "dashboard_task_record",
            "dashboard_exception_record",
            "dashboard_activity_record",
            "dashboard_source_record_exists",
            "dashboard_assign_record",
            "dashboard_update_record_status",
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"));
            assert!(
                section.contains("company_name: &str"),
                "{function} must require a non-optional company scope"
            );
        }
    }

    #[test]
    fn dashboard_csrf_header_accepts_only_dashboard_token() {
        let mut headers = HeaderMap::new();

        assert!(dashboard_require_csrf(&headers).is_err());
        headers.insert(
            DASHBOARD_CSRF_HEADER,
            HeaderValue::from_static("wrong-token"),
        );
        assert!(dashboard_require_csrf(&headers).is_err());
        headers.insert(
            DASHBOARD_CSRF_HEADER,
            HeaderValue::from_static(DASHBOARD_CSRF_TOKEN),
        );
        assert!(dashboard_require_csrf(&headers).is_ok());
    }

    #[test]
    fn dashboard_csrf_is_wired_to_mutations_and_export() {
        let source = include_str!("dashboard.rs");

        for function in [
            "put_dashboard_preferences_endpoint",
            "post_dashboard_layout_endpoint",
            "put_dashboard_layout_endpoint",
            "delete_dashboard_layout_endpoint",
            "dashboard_refresh_endpoint",
            "dashboard_create_task_endpoint",
            "dashboard_assign_endpoint",
            "dashboard_status_endpoint",
            "dashboard_bulk_endpoint",
            "dashboard_export_endpoint",
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"));
            assert!(
                section.contains("dashboard_require_csrf(&headers)"),
                "{function} must require CSRF"
            );
        }
    }

    #[test]
    fn dashboard_idempotency_is_wired_to_retryable_write_and_export_routes() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("const DASHBOARD_IDEMPOTENCY_HEADER: &str = \"idempotency-key\""));

        for function in [
            "dashboard_create_task_endpoint",
            "dashboard_assign_endpoint",
            "dashboard_status_endpoint",
            "dashboard_push_loadboard_endpoint",
            "dashboard_bulk_endpoint",
            "dashboard_export_endpoint",
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"));
            let section = section
                .split("\nasync fn ")
                .next()
                .expect("function body section");
            assert!(
                section.contains("dashboard_idempotency_claim("),
                "{function} must reserve an idempotency key before side effects"
            );
            assert!(
                section.contains("dashboard_store_idempotency"),
                "{function} must persist the successful response for retries"
            );
        }
    }

    #[test]
    fn dashboard_idempotency_rejects_missing_conflicting_and_in_progress_retries() {
        let source = include_str!("dashboard.rs");

        for code in [
            "dashboard_idempotency_required",
            "dashboard_idempotency_conflict",
            "dashboard_idempotency_in_progress",
            "dashboard_idempotency_store_failed",
            "x-sabertms-idempotency-replay",
        ] {
            assert!(source.contains(code), "missing idempotency code {code}");
        }
    }

    #[test]
    fn dashboard_csrf_is_not_required_for_read_endpoints() {
        let source = include_str!("dashboard.rs");

        for function in [
            "dashboard_summary_endpoint",
            "dashboard_loads_endpoint",
            "dashboard_exceptions_endpoint",
            "dashboard_tasks_endpoint",
            "dashboard_health_endpoint",
            "dashboard_activity_endpoint",
            "dashboard_preferences_endpoint",
            "dashboard_layouts_endpoint",
            "dashboard_record_endpoint",
            "dashboard_stream_endpoint",
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"));
            let section = section
                .split("\nasync fn ")
                .next()
                .expect("function body section");
            assert!(
                !section.contains("dashboard_require_csrf(&headers)"),
                "{function} should not require CSRF"
            );
        }
    }

    #[test]
    fn dashboard_summary_counts_are_backend_queries_not_static_placeholders() {
        let source = include_str!("dashboard.rs");
        let summary_query = source
            .split("async fn dashboard_summary(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_loads").next())
            .expect("summary query section");

        assert!(!summary_query.contains("0::bigint as late_pickups"));
        assert!(!summary_query.contains("0::bigint as late_deliveries"));
        assert!(!summary_query.contains("0::bigint as open_exceptions"));
        assert!(summary_query.contains("late pickup"));
        assert!(summary_query.contains("late delivery"));
        assert!(summary_query.contains("entity_type in ('load', 'exception', 'health')"));
    }

    #[test]
    fn dashboard_loads_query_supports_paging_sorting_filters_and_selected_hydration() {
        let source = include_str!("dashboard.rs");
        let loads_query = source
            .split("async fn dashboard_loads(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_exceptions").next())
            .expect("loads query section");

        assert!(source.contains("struct DashboardLoadsQuery"));
        assert!(source.contains("fn normalize_dashboard_loads_query"));
        assert!(loads_query.contains("limit $"));
        assert!(loads_query.contains("offset $"));
        assert!(loads_query.contains("case when $"));
        assert!(loads_query.contains("loads.status ilike"));
        assert!(loads_query.contains("customers.name ilike"));
        assert!(loads_query.contains("loads.customer_id = $"));
        assert!(loads_query.contains("customers.company_name = loads.company_name"));
        assert!(loads_query.contains("carrier_event.carrier ilike"));
        assert!(loads_query.contains("carrier_event.carrier_id = $"));
        assert!(loads_query.contains("schedule_event.pickup_at"));
        assert!(loads_query.contains("schedule_event.delivery_at"));
        assert!(loads_query.contains("query.date_field.as_str()"));
        assert!(loads_query.contains("$8::text = 'customer_desc'"));
        assert!(loads_query.contains("$8::text = 'origin_asc'"));
        assert!(loads_query.contains("$8::text = 'delivery_desc'"));
        assert!(loads_query.contains("$8::text = 'carrier_asc'"));
        assert!(loads_query.contains("loadboard_event.loadboard_source_id"));
        assert!(loads_query.contains("loadboard_event.push_status"));
        assert!(loads_query.contains("$15::text = 'internal'"));
        assert!(loads_query.contains("$15::text = 'stloads'"));
        assert!(loads_query.contains("$15::text = 'posted'"));
        assert!(loads_query.contains("query.loadboard_scope.map(DashboardLoadboardScope::as_str)"));
        assert!(loads_query.contains("loads.id = $"));
    }

    #[test]
    fn dashboard_paginated_queries_use_stable_tie_breakers() {
        let source = include_str!("dashboard.rs");

        let loads_query = source
            .split("async fn dashboard_loads(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_load_record").next())
            .expect("loads query section");
        let exceptions_query = source
            .split("async fn dashboard_exceptions(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_exception_record").next())
            .expect("exceptions query section");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");
        let activity_query = source
            .split("async fn dashboard_activity(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_activity_record").next())
            .expect("activity query section");

        assert!(loads_query.contains("loads.updated_at desc"));
        assert!(loads_query.contains("loads.id asc"));
        assert!(exceptions_query.contains("tasks.updated_at desc, tasks.id asc"));
        assert!(tasks_query
            .contains("tasks.due_at asc nulls last, tasks.updated_at desc, tasks.id asc"));
        assert!(activity_query.contains("activity.occurred_at desc, activity.id asc"));
    }

    #[test]
    fn dashboard_loads_query_normalizes_loadboard_scope_filters() {
        let internal = normalize_dashboard_loads_query(DashboardLoadsQuery {
            loadboard_scope: Some("internal".to_string()),
            ..DashboardLoadsQuery::default()
        })
        .unwrap();
        let stloads = normalize_dashboard_loads_query(DashboardLoadsQuery {
            loadboard_scope: Some("stloads-originated".to_string()),
            ..DashboardLoadsQuery::default()
        })
        .unwrap();
        let posted = normalize_dashboard_loads_query(DashboardLoadsQuery {
            loadboard_scope: Some("pushed-to-loadboard".to_string()),
            ..DashboardLoadsQuery::default()
        })
        .unwrap();

        assert_eq!(
            internal.loadboard_scope,
            Some(DashboardLoadboardScope::Internal)
        );
        assert_eq!(
            stloads.loadboard_scope,
            Some(DashboardLoadboardScope::Stloads)
        );
        assert_eq!(
            posted.loadboard_scope,
            Some(DashboardLoadboardScope::Posted)
        );
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                loadboard_scope: Some("invalid".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_loadboard_scope"
        );
    }

    #[test]
    fn dashboard_loadboard_integration_fields_are_in_contract_and_query() {
        let source = include_str!("dashboard.rs");
        let types = include_str!("dashboard_types.rs");
        let loads_query = source
            .split("async fn dashboard_loads(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_load_record").next())
            .expect("loads query section");

        for field in [
            "loadboard_source_id",
            "push_status",
            "loadboard_last_sync_at",
            "loadboard_sync_error",
            "loadboard_route_target",
        ] {
            assert!(types.contains(field), "missing contract field {field}");
            assert!(source.contains(field), "missing dashboard field {field}");
        }

        assert!(loads_query.contains("loadboard_event.last_sync_at"));
        assert!(loads_query.contains("loadboard_event.sync_error"));
        assert!(loads_query.contains("load_events.created_at as last_sync_at"));
        assert!(loads_query.contains("load_events.event_data->>'sync_error'"));
        assert!(loads_query.contains("load_events.event_data->>'error'"));
    }

    #[test]
    fn dashboard_document_readiness_covers_required_document_states() {
        let load_id = Uuid::from_u128(21);
        let document_id = Uuid::from_u128(22);
        let invoice_id = Uuid::from_u128(23);
        let rows = vec![
            DashboardDocumentRow {
                load_id,
                record_id: document_id,
                document_type: "proof_of_delivery".to_string(),
                status: "active".to_string(),
                source_kind: "document".to_string(),
            },
            DashboardDocumentRow {
                load_id,
                record_id: invoice_id,
                document_type: "invoice".to_string(),
                status: "draft".to_string(),
                source_kind: "invoice".to_string(),
            },
        ];

        let readiness = dashboard_document_readiness(load_id, &rows);

        assert_eq!(
            readiness
                .iter()
                .map(|item| (item.kind.as_str(), item.label.as_str(), item.state.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("pod", "POD", "ready"),
                ("rate_confirmation", "RC", "missing"),
                ("bol", "BOL", "missing"),
                ("invoice", "INV", "pending"),
                ("tender", "Tender", "missing"),
            ]
        );
        assert_eq!(
            readiness[0].route_target.as_deref(),
            Some(format!("/documents/{document_id}").as_str())
        );
        assert_eq!(
            readiness[3].route_target.as_deref(),
            Some(format!("/accounting/invoices/{invoice_id}").as_str())
        );
        assert!(readiness[1]
            .route_target
            .as_deref()
            .unwrap()
            .contains("exception=missing_document"));
    }

    #[test]
    fn dashboard_document_readiness_contract_is_documented_in_load_response() {
        let source = include_str!("dashboard.rs");
        let types = include_str!("dashboard_types.rs");

        for field in [
            "document_readiness",
            "kind",
            "label",
            "state",
            "route_target",
        ] {
            assert!(types.contains(field), "missing contract field {field}");
        }
        assert!(source.contains("dashboard_attach_document_readiness"));
        assert!(source.contains("documents.entity_type = 'load'"));
        assert!(source.contains("'invoice'::text as document_type"));
        assert!(source.contains("missing_document&selected_id="));
    }

    #[test]
    fn dashboard_accounting_readiness_covers_required_accounting_states() {
        let load_id = Uuid::from_u128(31);
        let invoice_id = Uuid::from_u128(32);
        let hold_task_id = Uuid::from_u128(33);
        let rows = vec![
            DashboardAccountingRow {
                load_id,
                record_id: invoice_id,
                source_kind: "invoice".to_string(),
                status: "sent".to_string(),
                total_amount: Some("2500.00".to_string()),
                title: None,
            },
            DashboardAccountingRow {
                load_id,
                record_id: hold_task_id,
                source_kind: "task".to_string(),
                status: "open".to_string(),
                total_amount: None,
                title: Some("Billing hold - missing accessorial approval".to_string()),
            },
        ];

        let readiness = dashboard_accounting_readiness(load_id, &rows);

        assert_eq!(
            readiness
                .iter()
                .map(|item| (item.kind.as_str(), item.label.as_str(), item.state.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("billing_hold", "Hold", "issue"),
                ("invoice_ready", "Ready", "ready"),
                ("invoice_sent", "Sent", "ready"),
                ("payment_issue", "Pay", "clear"),
                ("margin_review", "Margin", "clear"),
            ]
        );
        assert_eq!(
            readiness[0].route_target.as_deref(),
            Some(format!("/tasks/{hold_task_id}").as_str())
        );
        assert_eq!(
            readiness[2].route_target.as_deref(),
            Some(format!("/accounting/invoices/{invoice_id}").as_str())
        );
    }

    #[test]
    fn dashboard_accounting_readiness_contract_is_permission_filtered_and_documented() {
        let source = include_str!("dashboard.rs");
        let types = include_str!("dashboard_types.rs");

        assert!(types.contains("accounting_readiness"));
        assert!(types.contains("struct DashboardAccountingReadiness"));
        assert!(source.contains("dashboard_attach_accounting_readiness"));
        assert!(source.contains("search.accounting"));
        assert!(source.contains("load.accounting_readiness.clear()"));
        assert!(source.contains("lower(tasks.title) like '%billing hold%'"));
        assert!(source.contains("lower(tasks.title) like '%payment issue%'"));
        assert!(source.contains("lower(tasks.title) like '%margin review%'"));
    }

    #[test]
    fn dashboard_tracking_readiness_uses_event_timestamps_and_route_targets() {
        let load_id = Uuid::from_u128(41);
        let event_id = Uuid::from_u128(42);
        let now = DateTime::parse_from_rfc3339("2026-05-24T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let load = DashboardLoad {
            id: load_id.to_string(),
            load_number: "SBR-TRK".to_string(),
            status: "dispatched".to_string(),
            customer_id: None,
            customer: "Saber Retail".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_at: None,
            delivery_at: Some(
                DateTime::parse_from_rfc3339("2026-05-24T16:00:00Z")
                    .unwrap()
                    .with_timezone(&Utc),
            ),
            carrier_id: None,
            carrier: Some("Carrier".to_string()),
            owner: None,
            updated_at: now,
            route_target: format!("/loads/{load_id}"),
            loadboard_source_id: None,
            push_status: None,
            loadboard_last_sync_at: None,
            loadboard_sync_error: None,
            loadboard_route_target: None,
            document_readiness: Vec::new(),
            accounting_readiness: Vec::new(),
            tracking_readiness: Vec::new(),
            message_indicators: Vec::new(),
        };
        let rows = vec![DashboardTrackingEventRow {
            load_id,
            record_id: event_id,
            event_type: "carrier_tracking_update".to_string(),
            event_data: serde_json::json!({
                "location": "Texarkana, TX",
                "eta": "2026-05-24T18:00:00Z",
                "tracking_status": "delayed"
            }),
            occurred_at: now - Duration::hours(1),
        }];

        let readiness = dashboard_tracking_readiness(&load, &rows, now);

        assert_eq!(
            readiness
                .iter()
                .map(|item| (item.kind.as_str(), item.label.as_str(), item.state.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("tracking_stale", "Stale", "ok"),
                ("location_missing", "Loc", "ok"),
                ("eta_risk", "ETA", "risk"),
                ("carrier_update_needed", "Carrier", "ok"),
            ]
        );
        assert_eq!(
            readiness[2].route_target.as_deref(),
            Some(
                format!("/tracking?load_id={load_id}&event_id={event_id}&indicator=eta_risk")
                    .as_str()
            )
        );
    }

    #[test]
    fn dashboard_tracking_readiness_marks_missing_and_stale_without_events() {
        let load_id = Uuid::from_u128(43);
        let now = DateTime::parse_from_rfc3339("2026-05-24T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let load = DashboardLoad {
            id: load_id.to_string(),
            load_number: "SBR-MISS".to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: "Saber Retail".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_at: None,
            delivery_at: None,
            carrier_id: None,
            carrier: Some("Carrier".to_string()),
            owner: None,
            updated_at: now,
            route_target: format!("/loads/{load_id}"),
            loadboard_source_id: None,
            push_status: None,
            loadboard_last_sync_at: None,
            loadboard_sync_error: None,
            loadboard_route_target: None,
            document_readiness: Vec::new(),
            accounting_readiness: Vec::new(),
            tracking_readiness: Vec::new(),
            message_indicators: Vec::new(),
        };

        let readiness = dashboard_tracking_readiness(&load, &[], now);

        assert_eq!(
            readiness
                .iter()
                .map(|item| (item.kind.as_str(), item.state.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("tracking_stale", "stale"),
                ("location_missing", "missing"),
                ("eta_risk", "ok"),
                ("carrier_update_needed", "needed"),
            ]
        );
        assert!(readiness.iter().all(|item| item
            .route_target
            .as_deref()
            .unwrap()
            .contains("/tracking?load_id=")));
    }

    #[test]
    fn dashboard_tracking_readiness_contract_is_permission_filtered_and_documented() {
        let source = include_str!("dashboard.rs");
        let types = include_str!("dashboard_types.rs");

        assert!(types.contains("tracking_readiness"));
        assert!(types.contains("struct DashboardTrackingReadiness"));
        assert!(source.contains("dashboard_attach_tracking_readiness"));
        assert!(source.contains("load.tracking_readiness.clear()"));
        assert!(source.contains("load_events.event_data ?| array"));
        assert!(source.contains("/tracking?load_id="));
    }

    #[test]
    fn dashboard_message_indicators_count_unread_by_source_without_content() {
        let load_id = Uuid::from_u128(51);
        let customer_message_id = Uuid::from_u128(52);
        let carrier_message_id = Uuid::from_u128(53);
        let internal_message_id = Uuid::from_u128(54);
        let now = Utc::now();
        let rows = vec![
            DashboardMessageRow {
                load_id,
                record_id: customer_message_id,
                channel: "customer_email".to_string(),
                updated_at: now,
            },
            DashboardMessageRow {
                load_id,
                record_id: carrier_message_id,
                channel: "carrier_portal".to_string(),
                updated_at: now - Duration::minutes(1),
            },
            DashboardMessageRow {
                load_id,
                record_id: internal_message_id,
                channel: "ops_note".to_string(),
                updated_at: now - Duration::minutes(2),
            },
        ];

        let indicators = dashboard_message_indicators(&rows);

        assert_eq!(
            indicators
                .iter()
                .map(|item| (item.kind.as_str(), item.label.as_str(), item.unread_count))
                .collect::<Vec<_>>(),
            vec![
                ("customer", "Cust", 1),
                ("carrier", "Carr", 1),
                ("internal", "Int", 1)
            ]
        );
        assert_eq!(
            indicators[0].route_target.as_deref(),
            Some(format!("/messages/{customer_message_id}").as_str())
        );
        assert_eq!(
            indicators[1].route_target.as_deref(),
            Some(format!("/messages/{carrier_message_id}").as_str())
        );
        assert_eq!(
            indicators[2].route_target.as_deref(),
            Some(format!("/messages/{internal_message_id}").as_str())
        );
    }

    #[test]
    fn dashboard_message_indicators_contract_is_permission_filtered_and_documented() {
        let source = include_str!("dashboard.rs");
        let types = include_str!("dashboard_types.rs");
        let indicator_query = source
            .split("async fn dashboard_attach_message_indicators")
            .nth(1)
            .and_then(|body| body.split("fn dashboard_message_indicators").next())
            .expect("message indicator query section");

        assert!(types.contains("message_indicators"));
        assert!(types.contains("struct DashboardMessageIndicator"));
        assert!(source.contains("dashboard_attach_message_indicators"));
        assert!(source.contains("load.message_indicators.clear()"));
        assert!(indicator_query.contains("messages.entity_type = 'load'"));
        assert!(indicator_query.contains("lower(messages.status) in ('unread', 'new', 'open')"));
        assert!(!indicator_query.contains("messages.body"));
        assert!(!indicator_query.contains("messages.subject"));
    }

    #[test]
    fn dashboard_loadboard_route_target_links_pushed_loads_to_portal() {
        assert_eq!(
            dashboard_loadboard_route_target(
                "https://stloads.example",
                Some("stloads-9281"),
                Some("queued"),
            ),
            Some("https://stloads.example/loads/stloads-9281".to_string())
        );
        assert_eq!(
            dashboard_loadboard_route_target(
                "https://stloads.example/",
                Some("https://portal.example/loads/abc"),
                Some("posted"),
            ),
            Some("https://portal.example/loads/abc".to_string())
        );
        assert_eq!(
            dashboard_loadboard_route_target("https://stloads.example", None, Some("queued")),
            None
        );
        assert_eq!(
            dashboard_loadboard_route_target("https://stloads.example", Some("stloads-9281"), None),
            None
        );
    }

    #[test]
    fn dashboard_loads_query_normalizes_column_sort_tokens() {
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                sort: Some("customer_desc".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap()
            .sort,
            DashboardLoadsSort::CustomerDesc
        );
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                sort: Some("delivery_asc".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap()
            .sort,
            DashboardLoadsSort::DeliveryAsc
        );
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                sort: Some("invalid".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_sort"
        );
    }

    #[test]
    fn dashboard_loads_query_normalizes_pickup_and_delivery_date_windows() {
        let query = normalize_dashboard_loads_query(DashboardLoadsQuery {
            date_field: Some("delivery".to_string()),
            date_from: Some("2026-05-23".to_string()),
            date_to: Some("2026-05-24".to_string()),
            ..DashboardLoadsQuery::default()
        })
        .unwrap();

        assert_eq!(query.date_field, DashboardDateField::Delivery);
        assert_eq!(
            query.date_from.map(|date| date.to_rfc3339()),
            Some("2026-05-23T00:00:00+00:00".to_string())
        );
        assert_eq!(
            query.date_to.map(|date| date.to_rfc3339()),
            Some("2026-05-25T00:00:00+00:00".to_string())
        );
    }

    #[test]
    fn dashboard_loads_query_rejects_invalid_date_filters() {
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                date_from: Some("2026-99-99".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_date_from"
        );
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                date_field: Some("created".to_string()),
                date_from: Some("2026-05-23".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_date_field"
        );
        assert_eq!(
            normalize_dashboard_loads_query(DashboardLoadsQuery {
                date_from: Some("2026-05-24".to_string()),
                date_to: Some("2026-05-23".to_string()),
                ..DashboardLoadsQuery::default()
            })
            .unwrap_err(),
            "invalid_date_range"
        );
    }

    #[test]
    fn dashboard_exceptions_query_returns_owner_severity_route_data_and_filters() {
        let source = include_str!("dashboard.rs");
        let exceptions_query = source
            .split("async fn dashboard_exceptions(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_tasks").next())
            .expect("exceptions query section");

        assert!(source.contains("struct DashboardExceptionsQuery"));
        assert!(source.contains("fn normalize_dashboard_exceptions_query"));
        assert!(exceptions_query.contains("users.email as owner"));
        assert!(exceptions_query.contains("case"));
        assert!(exceptions_query.contains("missing document"));
        assert!(exceptions_query.contains("billing hold"));
        assert!(exceptions_query.contains("carrier issue"));
        assert!(exceptions_query.contains("late pickup"));
        assert!(exceptions_query.contains("late delivery"));
        assert!(exceptions_query.contains("tasks.status ilike"));
        assert!(exceptions_query.contains("limit $"));
        assert!(exceptions_query.contains("offset $"));
    }

    #[test]
    fn dashboard_tasks_query_defaults_to_signed_in_user_and_allows_admin_owner_filters() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_health").next())
            .expect("tasks query section");

        assert!(source.contains("struct DashboardTasksQuery"));
        assert!(source.contains("fn normalize_dashboard_tasks_query"));
        assert!(tasks_query.contains("tasks.assigned_user_id = $2"));
        assert!(tasks_query.contains("$3::bool"));
        assert!(tasks_query.contains("users.email ilike"));
        assert!(tasks_query.contains("tasks.status ilike"));
        assert!(tasks_query.contains("tasks.title ilike"));
        assert!(tasks_query.contains("limit $"));
        assert!(tasks_query.contains("offset $"));
    }

    #[test]
    fn dashboard_tasks_query_supports_saved_view_filters() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_health").next())
            .expect("tasks query section");

        assert!(source.contains("view: Option<String>"));
        assert!(source.contains("normalize_task_saved_view"));
        assert!(tasks_query.contains("tasks.assigned_user_id is null"));
        assert!(tasks_query.contains("tasks.due_at < now()"));
        assert!(tasks_query.contains("date_trunc('day', now())"));
        assert!(tasks_query.contains("tasks.entity_type = 'exception'"));
        assert!(tasks_query.contains("tasks.entity_type = 'load'"));
        assert!(tasks_query.contains("tasks.source = 'stloads'"));
    }

    #[test]
    fn dashboard_tasks_unassigned_queue_workflow_filters_and_assignment_routes() {
        let source = include_str!("dashboard.rs");
        let api_docs = include_str!("../../../apiroutes.md");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");

        let query = normalize_dashboard_tasks_query(DashboardTasksQuery {
            view: Some("unassigned_queue".to_string()),
            queue: Some("STLoads exceptions".to_string()),
            sort: Some("queue_asc".to_string()),
            ..Default::default()
        })
        .unwrap();

        assert_eq!(query.view, "unassigned");
        assert_eq!(
            query.queue_pattern,
            Some("%STLoads exceptions%".to_string())
        );
        assert_eq!(query.sort.as_str(), "queue_asc");
        assert!(tasks_query.contains("$9::text <> 'unassigned' or tasks.assigned_user_id is null"));
        assert!(tasks_query.contains("tasks.queue ilike $14"));
        assert!(source.contains("DASHBOARD_ASSIGN_ROUTE"));
        assert!(api_docs.contains("PATCH /api/tasks/:task_id/assignment (planned)"));
    }

    #[test]
    fn dashboard_task_stale_detection_uses_priority_type_thresholds_and_filters() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");
        let now = DateTime::parse_from_rfc3339("2026-05-25T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        assert_eq!(
            dashboard_task_stale_after_hours("load_follow_up", "critical"),
            4
        );
        assert_eq!(
            dashboard_task_stale_after_hours("stloads_sync_issue", "normal"),
            6
        );
        assert_eq!(
            dashboard_task_stale_after_hours("tracking_check", "normal"),
            6
        );
        assert_eq!(
            dashboard_task_stale_after_hours("load_follow_up", "low"),
            72
        );
        assert_eq!(
            dashboard_task_stale_after_hours("load_follow_up", "normal"),
            24
        );
        assert_eq!(
            dashboard_task_sla_state(
                "open",
                "stloads_sync_issue",
                "normal",
                Some(now + Duration::days(2)),
                now - Duration::hours(7),
                now,
            ),
            "stale"
        );
        assert_eq!(
            dashboard_task_sla_state(
                "open",
                "load_follow_up",
                "critical",
                Some(now + Duration::days(2)),
                now - Duration::hours(4),
                now,
            ),
            "stale"
        );
        assert_eq!(
            dashboard_task_sla_state(
                "open",
                "load_follow_up",
                "critical",
                Some(now - Duration::minutes(1)),
                now - Duration::hours(12),
                now,
            ),
            "overdue"
        );
        assert_eq!(
            normalize_task_sla_filter(Some("stale")).unwrap(),
            Some("stale")
        );
        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                sla: Some("stale".to_string()),
                ..Default::default()
            })
            .unwrap()
            .sla_filter,
            Some("stale".to_string())
        );
        assert!(tasks_query.contains("$17::text = 'stale'"));
        assert!(tasks_query.contains("tasks.updated_at <= now() -"));
    }

    #[test]
    fn dashboard_tasks_blocking_indicators_classify_categories_and_filter() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");

        assert_eq!(
            dashboard_task_blocker_category(
                "load_follow_up",
                "dashboard",
                "load",
                "Closeout",
                "Block load closeout",
            ),
            Some("load_close")
        );
        assert_eq!(
            dashboard_task_blocker_category(
                "billing_review",
                "dashboard",
                "invoice",
                "Billing",
                "Billing hold",
            ),
            Some("billing")
        );
        assert_eq!(
            dashboard_task_blocker_category(
                "document_request",
                "dashboard",
                "document",
                "Documents",
                "Missing POD",
            ),
            Some("documents")
        );
        assert_eq!(
            dashboard_task_blocker_category(
                "tracking_check",
                "dashboard",
                "load",
                "Tracking",
                "Tracking exception",
            ),
            Some("tracking")
        );
        assert_eq!(
            dashboard_task_blocker_category(
                "stloads_sync_issue",
                "stloads",
                "load",
                "STLoads",
                "STLoads publish failed",
            ),
            Some("stloads_sync")
        );
        assert_eq!(
            dashboard_task_blocker_reason("stloads_sync"),
            "STLoads sync blocked"
        );
        assert_eq!(
            normalize_task_sla_filter(Some("blocked")).unwrap(),
            Some("blocked")
        );
        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                sla: Some("blocked".to_string()),
                ..Default::default()
            })
            .unwrap()
            .sla_filter,
            Some("blocked".to_string())
        );
        assert!(tasks_query.contains("$17::text = 'blocked'"));
        assert!(tasks_query.contains("tasks.status = 'blocked'"));
        assert!(tasks_query.contains("stloads_sync_issue"));
    }

    #[test]
    fn dashboard_tasks_query_supports_command_bar_filters_and_export() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_health").next())
            .expect("tasks query section");

        for expected in [
            "priority: Option<String>",
            "due: Option<String>",
            "r#type: Option<String>",
            "related: Option<String>",
            "normalize_task_due_filter",
            "tasks.priority ilike",
            "tasks.entity_type ilike",
            "tasks.source_record_ref",
            "dashboard_tasks_export_csv",
            "\"tasks\" | \"task\" | \"my-work\" | \"my_work\"",
        ] {
            assert!(
                source.contains(expected) || tasks_query.contains(expected),
                "missing task command backend contract {expected}"
            );
        }
    }

    #[test]
    fn dashboard_task_due_date_rules_validate_timezone_and_boundaries() {
        let now = DateTime::parse_from_rfc3339("2026-05-25T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        assert_eq!(
            normalize_task_due_filter(Some("due-soon")).unwrap(),
            Some("due_soon")
        );
        assert_eq!(
            normalize_task_due_filter(Some("no due date")).unwrap(),
            Some("no_due_date")
        );
        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                due: Some("due_soon".to_string()),
                ..Default::default()
            })
            .unwrap()
            .due_filter,
            Some("due_soon".to_string())
        );
        assert_eq!(
            normalize_task_due_filter(Some("soonish")).unwrap_err(),
            "invalid_task_due_filter"
        );

        assert_eq!(dashboard_task_due_state("open", None, now), "no_due_date");
        assert_eq!(
            dashboard_task_due_state("open", Some(now - Duration::seconds(1)), now),
            "overdue"
        );
        assert_eq!(dashboard_task_due_state("open", Some(now), now), "due_soon");
        assert_eq!(
            dashboard_task_due_state("open", Some(now + Duration::hours(24)), now),
            "due_soon"
        );
        assert_eq!(
            dashboard_task_due_state(
                "open",
                Some(now + Duration::hours(24) + Duration::seconds(1)),
                now
            ),
            "open"
        );
        assert_eq!(
            dashboard_task_due_state("closed", Some(now - Duration::days(1)), now),
            "closed"
        );

        let due_at = validate_dashboard_task_due_at(Some("2026-05-25T08:00:00-05:00"))
            .unwrap()
            .unwrap();
        assert_eq!(due_at.to_rfc3339(), "2026-05-25T13:00:00+00:00");
        assert_eq!(
            validate_dashboard_task_due_at(Some("2026-05-25 08:00")).unwrap_err(),
            "invalid_task_due_date"
        );
    }

    #[test]
    fn dashboard_task_business_hours_sla_calendar_handles_weekends_holidays_timezone_and_recalculation(
    ) {
        let route_docs = include_str!("../../../apiroutes.md");
        let calendar_docs = include_str!("../../../docs/tasks-business-hours-sla-calendars.md");
        let company_calendar = DashboardTaskBusinessHoursCalendar {
            timezone_offset_minutes: -300,
            business_start_hour: 9,
            business_end_hour: 17,
            due_soon_business_minutes: 120,
            weekend_days: vec![6, 7],
            holidays: vec![NaiveDate::from_ymd_opt(2026, 5, 25).unwrap()],
            customer_id: None,
            version: 3,
        };
        let customer_calendar = DashboardTaskBusinessHoursCalendar {
            business_start_hour: 8,
            business_end_hour: 16,
            due_soon_business_minutes: 30,
            customer_id: Some(Uuid::from_u128(42)),
            version: 9,
            ..company_calendar.clone()
        };

        let friday_near_close = DateTime::parse_from_rfc3339("2026-05-22T20:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let tuesday_morning = DateTime::parse_from_rfc3339("2026-05-26T14:30:00Z")
            .unwrap()
            .with_timezone(&Utc);

        assert_eq!(
            dashboard_task_due_state_with_business_calendar(
                "open",
                Some(
                    DateTime::parse_from_rfc3339("2026-05-26T15:30:00Z")
                        .unwrap()
                        .with_timezone(&Utc)
                ),
                tuesday_morning,
                &company_calendar,
            ),
            "due_soon"
        );
        assert_eq!(
            dashboard_task_due_state_with_business_calendar(
                "open",
                Some(
                    DateTime::parse_from_rfc3339("2026-05-23T15:00:00Z")
                        .unwrap()
                        .with_timezone(&Utc)
                ),
                friday_near_close,
                &company_calendar,
            ),
            "due_soon",
            "weekend and Memorial Day holiday time should not consume business SLA minutes"
        );
        assert_eq!(
            dashboard_task_due_state_with_business_calendar(
                "open",
                Some(
                    DateTime::parse_from_rfc3339("2026-05-22T20:00:00Z")
                        .unwrap()
                        .with_timezone(&Utc)
                ),
                friday_near_close,
                &company_calendar,
            ),
            "overdue",
            "after-hours recalculation should mark past business deadlines overdue"
        );
        assert_eq!(
            dashboard_task_due_state_with_business_calendar(
                "open",
                Some(
                    DateTime::parse_from_rfc3339("2026-05-26T15:30:00Z")
                        .unwrap()
                        .with_timezone(&Utc)
                ),
                tuesday_morning,
                &customer_calendar,
            ),
            "open",
            "customer-specific calendars can tighten due-soon thresholds"
        );
        assert_eq!(
            dashboard_task_sla_calendar_recalculation_key(&company_calendar),
            "company:default:tz:-300:hours:9-17:weekend:6,7:holidays:2026-05-25:v3"
        );
        assert_eq!(
            dashboard_task_sla_calendar_recalculation_key(&customer_calendar),
            "customer:00000000-0000-0000-0000-00000000002a:tz:-300:hours:8-16:weekend:6,7:holidays:2026-05-25:v9"
        );
        assert_eq!(
            dashboard_task_due_state_with_business_calendar(
                "completed",
                None,
                tuesday_morning,
                &company_calendar
            ),
            "closed"
        );

        for expected in [
            "Tasks business-hours SLA calendars",
            "company operating hours",
            "weekends",
            "holidays",
            "timezone rules",
            "customer-specific SLA calendars",
            "Recalculate SLA state when calendar settings change",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "GET /api/tasks/service-level-widgets",
            "GET /api/dashboard/export?section=tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                calendar_docs.contains(expected),
                "missing task business-hours calendar doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks business-hours SLA calendars:"));
        assert!(route_docs.contains("docs/tasks-business-hours-sla-calendars.md"));
        assert!(route_docs.contains("company operating hours"));
        assert!(route_docs.contains("GET /api/tasks/service-level-widgets"));
    }

    #[test]
    fn dashboard_task_type_taxonomy_normalizes_filters_and_permission_gates() {
        assert_eq!(
            dashboard_task_type_taxonomy_tokens(),
            vec![
                "load_follow_up",
                "carrier_call",
                "customer_update",
                "tracking_check",
                "document_request",
                "billing_review",
                "rate_confirmation",
                "stloads_sync_issue",
                "exception_resolution",
                "claim_osd_follow_up",
                "internal_admin",
            ]
        );
        assert_eq!(
            normalize_dashboard_task_type_filter(Some("Load Follow-Up"))
                .unwrap()
                .as_deref(),
            Some("load_follow_up")
        );
        assert_eq!(
            normalize_dashboard_task_type_filter(Some("claim/OS&D follow-up"))
                .unwrap()
                .as_deref(),
            Some("claim_osd_follow_up")
        );
        assert_eq!(
            normalize_dashboard_task_type_filter(Some("unknown")).unwrap_err(),
            "invalid_task_type"
        );

        let operator = user(vec!["search.read"]);
        let documents = user(vec!["search.documents"]);
        let accounting = user(vec!["search.accounting"]);
        let loads = user(vec!["search.loads"]);
        let admin = user(vec!["search.admin"]);

        assert!(!dashboard_task_type_is_permitted(
            "document_request",
            &operator
        ));
        assert!(dashboard_task_type_is_permitted(
            "document_request",
            &documents
        ));
        assert!(dashboard_task_type_is_permitted(
            "billing_review",
            &accounting
        ));
        assert!(dashboard_task_type_is_permitted(
            "stloads_sync_issue",
            &loads
        ));
        assert!(!dashboard_task_type_is_permitted("internal_admin", &loads));
        assert!(dashboard_task_type_is_permitted("internal_admin", &admin));
    }

    #[test]
    fn dashboard_task_priority_rules_normalize_reject_sort_and_bulk_update() {
        assert_eq!(
            dashboard_task_priority_tokens(),
            vec!["critical", "high", "normal", "low"]
        );
        assert_eq!(
            normalize_dashboard_task_priority_filter(Some("urgent"))
                .unwrap()
                .as_deref(),
            Some("critical")
        );
        assert_eq!(
            normalize_dashboard_task_priority_filter(Some("medium"))
                .unwrap()
                .as_deref(),
            Some("normal")
        );
        assert_eq!(
            normalize_dashboard_task_priority_filter(Some("mystery")).unwrap_err(),
            "invalid_task_priority"
        );
        assert!(dashboard_task_priority_rank("critical") > dashboard_task_priority_rank("high"));
        assert!(dashboard_task_priority_rank("high") > dashboard_task_priority_rank("normal"));
        assert!(dashboard_task_priority_rank("normal") > dashboard_task_priority_rank("low"));

        let normalized = normalize_dashboard_tasks_query(DashboardTasksQuery {
            priority: Some("P1".to_string()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(normalized.priority_pattern.as_deref(), Some("high"));

        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                priority: Some("DROP".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "invalid_task_priority"
        );

        assert!(validate_dashboard_bulk_request(&DashboardBulkRequest {
            action: "priority".to_string(),
            record_kind: "task".to_string(),
            record_ids: vec![Uuid::new_v4().to_string()],
            priority: Some("urgent".to_string()),
            ..Default::default()
        })
        .is_ok());
        assert_eq!(
            validate_dashboard_bulk_request(&DashboardBulkRequest {
                action: "priority".to_string(),
                record_kind: "task".to_string(),
                record_ids: vec![Uuid::new_v4().to_string()],
                priority: Some("unknown".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "invalid_task_priority"
        );
    }

    #[test]
    fn dashboard_tasks_search_covers_task_id_related_records_source_and_owner() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");

        for expected in [
            "tasks.id::text ilike",
            "tasks.title ilike",
            "users.email ilike",
            "tasks.source ilike",
            "tasks.source_record_ref ilike",
            "customers.name ilike",
            "carrier_event.carrier ilike",
            "documents.file_name ilike",
            "invoices.invoice_number ilike",
            "loads.load_number ilike",
        ] {
            assert!(
                tasks_query.contains(expected),
                "missing task search field {expected}"
            );
        }
    }

    #[test]
    fn dashboard_tasks_invoice_search_matches_current_invoice_schema() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");
        let invoice_migration = include_str!("../../migrations/0005_search_indexes.sql");

        assert!(invoice_migration.contains("load_id uuid references loads(id)"));
        assert!(
            tasks_query.contains("tasks.entity_type = 'invoice' and invoices.id = tasks.entity_id")
        );
        assert!(tasks_query
            .contains("tasks.entity_type = 'load' and invoices.load_id = tasks.entity_id"));
        assert!(!tasks_query.contains("invoices.entity_type"));
        assert!(!tasks_query.contains("invoices.entity_id"));
    }

    #[test]
    fn dashboard_tasks_query_supports_advanced_filter_predicates() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");

        for expected in [
            "queue: Option<String>",
            "source: Option<String>",
            "related_type: Option<String>",
            "sla: Option<String>",
            "escalation: Option<String>",
            "queue_pattern",
            "source_pattern",
            "related_type_pattern",
            "sla_filter",
            "escalation_filter",
            "tasks.queue ilike $14",
            "tasks.source ilike $15",
            "tasks.entity_type ilike $16",
            "$17::text = 'overdue'",
            "$18::text = 'escalated'",
        ] {
            assert!(
                source.contains(expected) || tasks_query.contains(expected),
                "missing advanced task filter contract {expected}"
            );
        }
    }

    #[test]
    fn dashboard_tasks_query_normalizes_stable_sort_tokens() {
        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                sort: Some("priority_desc".to_string()),
                ..Default::default()
            })
            .unwrap()
            .sort,
            DashboardTasksSort::PriorityDesc
        );
        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                sort: Some("due_asc".to_string()),
                ..Default::default()
            })
            .unwrap()
            .sort
            .as_str(),
            "due_asc"
        );
        assert_eq!(
            normalize_dashboard_tasks_query(DashboardTasksQuery {
                sort: Some("customer;drop".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "invalid_sort"
        );
    }

    #[test]
    fn dashboard_tasks_query_supports_stable_sort_ordering() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");

        for expected in [
            "sort: Option<String>",
            "DashboardTasksSort",
            "case when $19::text = 'priority_desc'",
            "case when $19::text = 'due_asc'",
            "case when $19::text = 'status_asc'",
            "case when $19::text = 'owner_asc'",
            "case when $19::text = 'queue_asc'",
            "case when $19::text = 'related_asc'",
            "case when $19::text = 'source_asc'",
            "case when $19::text = 'updated_desc'",
            "case when $19::text = 'sla_desc'",
            "tasks.id asc",
        ] {
            assert!(
                source.contains(expected) || tasks_query.contains(expected),
                "missing task sort backend contract {expected}"
            );
        }
    }

    #[test]
    fn dashboard_tasks_query_supports_bounded_pagination_contract() {
        let query = normalize_dashboard_tasks_query(DashboardTasksQuery {
            limit: Some("25".to_string()),
            cursor: Some("75".to_string()),
            ..Default::default()
        })
        .unwrap();

        assert_eq!(query.limit, 25);
        assert_eq!(query.cursor, 75);

        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_task_record").next())
            .expect("tasks query section");

        for expected in [
            "let limit_plus_one = query.limit + 1",
            "limit $7",
            "offset $8",
            "tasks.truncate(query.limit as usize)",
            "Some((query.cursor + query.limit).to_string())",
            "response.next_cursor = next_cursor",
        ] {
            assert!(
                source.contains(expected) || tasks_query.contains(expected),
                "missing task pagination backend contract {expected}"
            );
        }
    }

    #[test]
    fn dashboard_health_route_requires_admin_and_reports_required_providers() {
        let source = include_str!("dashboard.rs");
        let health_route = source
            .split("async fn dashboard_health_endpoint")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_response_from_db").next())
            .expect("health route section");
        let health_query = source
            .split("async fn dashboard_health(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_activity").next())
            .expect("health query section");

        assert!(health_route.contains("dashboard_require_admin_permission(&user)"));
        assert!(source.contains("DASHBOARD_ADMIN_PERMISSION"));
        for provider in [
            "database",
            "loadboard",
            "search",
            "document",
            "auth",
            "queue",
        ] {
            assert!(health_query.contains(provider), "{provider}");
        }
        assert!(health_query.contains("select 1::bigint"));
    }

    #[test]
    fn dashboard_health_includes_admin_only_data_quality_checks() {
        let source = include_str!("dashboard.rs");
        let health_query = source
            .split("async fn dashboard_health(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_activity").next())
            .expect("health query section");

        assert!(health_query.contains("dashboard_data_quality_health_checks"));

        for provider in [
            "data-quality-loads",
            "data-quality-tasks",
            "data-quality-exceptions",
            "data-quality-documents",
            "data-quality-activity",
            "data-quality-company",
            "data-quality-load-fields",
        ] {
            assert!(source.contains(provider), "missing provider {provider}");
        }

        for check in [
            "orphaned_load_references",
            "orphaned_task_references",
            "orphaned_exception_references",
            "orphaned_document_references",
            "orphaned_activity_references",
            "invalid_statuses",
            "missing_company_ids",
            "load_data_quality_issues",
        ] {
            assert!(source.contains(check), "missing check {check}");
        }
    }

    #[test]
    fn dashboard_activity_query_covers_required_domains_and_backend_timestamps() {
        let source = include_str!("dashboard.rs");
        let activity_query = source
            .split("async fn dashboard_activity(")
            .nth(1)
            .and_then(|body| body.split("#[derive(Debug, FromRow)]").next())
            .expect("activity query section");

        assert!(source.contains("struct DashboardActivityQuery"));
        assert!(source.contains("fn normalize_dashboard_activity_query"));
        for table in ["load_events", "tasks", "documents", "messages", "invoices"] {
            assert!(activity_query.contains(table), "{table}");
        }
        for kind in [
            "load",
            "task",
            "document",
            "message",
            "accounting",
            "loadboard",
        ] {
            assert!(activity_query.contains(kind), "{kind}");
        }
        assert!(activity_query.contains("created_at as occurred_at"));
        assert!(activity_query.contains("updated_at as occurred_at"));
        assert!(activity_query.contains("limit $"));
        assert!(activity_query.contains("offset $"));
    }

    #[test]
    fn dashboard_preferences_are_user_scoped_and_upserted() {
        let source = include_str!("dashboard.rs");
        let migration = include_str!("../../migrations/0018_dashboard_preferences.sql");

        assert!(source.contains(
            "get(dashboard_preferences_endpoint).put(put_dashboard_preferences_endpoint)"
        ));
        assert!(source.contains("where user_id = $1"));
        assert!(source.contains("dashboard_company_scope(&user).unwrap_or_default()"));
        assert!(source.contains("on conflict (user_id) do update"));
        assert!(source.contains("DashboardPreferences"));
        assert!(migration.contains("create table if not exists dashboard_preferences"));
        assert!(migration.contains("user_id uuid not null unique references users(id)"));
        assert!(migration.contains("company_name text"));
        assert!(migration.contains("saved_layouts jsonb not null default '[]'::jsonb"));
    }

    #[test]
    fn dashboard_layout_routes_mutate_saved_layouts_inside_user_preferences() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("async fn dashboard_layouts_endpoint"));
        assert!(source.contains("async fn post_dashboard_layout_endpoint"));
        assert!(source.contains("async fn put_dashboard_layout_endpoint"));
        assert!(source.contains("async fn delete_dashboard_layout_endpoint"));
        assert!(source.contains("DashboardLayoutPath"));
        assert!(source.contains("upsert_dashboard_saved_layout"));
        assert!(source.contains("delete_dashboard_saved_layout"));
        assert!(source.contains("preferences.saved_layouts.retain"));
        assert!(source.contains("layout_id == \"default\" || layout_id == \"workspace\""));
    }

    #[test]
    fn dashboard_response_hides_admin_health_without_permission() {
        let mut response = empty_dashboard_response_for_user(&user(vec!["search.read"]));
        response
            .health
            .push(crate::api::dashboard_types::DashboardHealth {
                provider: "database".to_string(),
                state: "online".to_string(),
                latency_ms: None,
                last_checked_at: None,
                failure_reason: None,
            });

        let response = filter_dashboard_response_for_user(response, &user(vec!["search.read"]));

        assert!(response.health.is_empty());
    }

    #[test]
    fn dashboard_planning_completion_contract_is_documented() {
        let route_docs = include_str!("../../../apiroutes.md");
        let frontend = include_str!("../../../frontend/src/pages/dashboard.rs");

        for route in [
            "GET  /api/dashboard",
            "GET  /api/dashboard/summary",
            "GET  /api/dashboard/loads",
            "GET  /api/dashboard/exceptions",
            "GET  /api/dashboard/tasks",
            "GET  /api/dashboard/health",
            "GET  /api/dashboard/activity",
            "GET  /api/dashboard/preferences",
            "PUT  /api/dashboard/preferences",
            "GET  /api/dashboard/layouts",
            "POST /api/dashboard/layouts",
            "PUT  /api/dashboard/layouts/:layout_id",
            "DELETE /api/dashboard/layouts/:layout_id",
            "POST /api/dashboard/refresh",
            "GET  /api/dashboard/records/:record_kind/:record_id",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/actions/push-loadboard",
            "POST /api/dashboard/bulk",
            "GET  /api/dashboard/export",
            "GET  /api/dashboard/stream",
        ] {
            assert!(
                route_docs.contains(route),
                "missing Dashboard route documentation for {route}"
            );
        }

        for requirement in [
            "Dashboard completion contract",
            "summary grid, Load Console, Exceptions, My Work, Operational Health, Activity, saved layouts, preferences, refresh controls, bulk actions, selected-record inspector, export, and polling-safe stream",
            "Loads, Load Boards, Tracking, Tasks, EDI / Tenders, Documents, Doc Templates, and LTL Orders",
            "load, task, exception, health, activity, document, document template, tender, STLoads handoff, tracking record, and LTL order",
            "empty, loading, stale section, partial failure, health denied, and permission-restricted states",
            "admin-only health data",
            "export redaction",
            "company-scoped",
            "search_audit_log",
        ] {
            assert!(
                route_docs.contains(requirement),
                "missing Dashboard planning requirement: {requirement}"
            );
        }

        for ui_contract in [
            "Summary",
            "Load Console",
            "Exceptions",
            "My Work",
            "Operational Health",
            "Activity",
            "DASHBOARD_PREFERENCES_ROUTE",
            "DASHBOARD_CSRF_TOKEN",
            "dashboard_command_bar_state",
            "dashboard_visible_sections_for_query",
            "dashboard_section_count_badge",
            "dashboard_bulk_confirmation_label",
            "dashboard_export_url_for_query",
            "dashboard_download_text_file",
            "dashboard_data_route_for_query",
            "dashboard-inspector",
        ] {
            assert!(
                frontend.contains(ui_contract),
                "missing Dashboard frontend contract: {ui_contract}"
            );
        }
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
