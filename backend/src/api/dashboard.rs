use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::time::Instant;

use axum::{
    body::{Body, Bytes},
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post, put},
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
            DashboardAccountingReadiness, DashboardActionOutcome, DashboardActivity,
            DashboardAlertRule, DashboardBulkResponse, DashboardDocumentReadiness,
            DashboardEscalation, DashboardException, DashboardForecastPanel, DashboardHealth,
            DashboardLoad, DashboardManagerNote, DashboardMessageIndicator,
            DashboardPanelFreshness, DashboardPinnedCriticalWork, DashboardPreferences,
            DashboardResponse, DashboardSavedLayoutContract, DashboardShiftHandoff,
            DashboardSummary, DashboardTask, DashboardTrackingReadiness, DashboardWarning,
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

const DASHBOARD_ACTION_OUTCOME_AUDIT_REFERENCE: &str = "search_audit_log";

pub(crate) const DASHBOARD_ROUTE: &str = "/";
pub(crate) const DASHBOARD_SUMMARY_ROUTE: &str = "/summary";
pub(crate) const DASHBOARD_LOADS_ROUTE: &str = "/loads";
pub(crate) const DASHBOARD_EXCEPTIONS_ROUTE: &str = "/exceptions";
pub(crate) const DASHBOARD_TASKS_ROUTE: &str = "/tasks";
pub(crate) const DASHBOARD_HEALTH_ROUTE: &str = "/health";
pub(crate) const DASHBOARD_ACTIVITY_ROUTE: &str = "/activity";
pub(crate) const DASHBOARD_ALERT_RULES_ROUTE: &str = "/alert-rules";
pub(crate) const DASHBOARD_ALERT_RULE_EVALUATE_ROUTE: &str = "/alert-rules/evaluate";
pub(crate) const DASHBOARD_FORECAST_ROUTE: &str = "/forecast";
pub(crate) const DASHBOARD_PREFERENCES_ROUTE: &str = "/preferences";
pub(crate) const DASHBOARD_LAYOUTS_ROUTE: &str = "/layouts";
pub(crate) const DASHBOARD_LAYOUT_ROUTE: &str = "/layouts/:layout_id";
pub(crate) const DASHBOARD_REFRESH_ROUTE: &str = "/refresh";
pub(crate) const DASHBOARD_RECORD_ROUTE: &str = "/records/:record_kind/:record_id";
pub(crate) const DASHBOARD_CREATE_TASK_ROUTE: &str = "/actions/create-task";
pub(crate) const DASHBOARD_ASSIGN_ROUTE: &str = "/actions/assign";
pub(crate) const DASHBOARD_STATUS_ROUTE: &str = "/actions/status";
pub(crate) const DASHBOARD_PIN_ROUTE: &str = "/actions/pin";
pub(crate) const DASHBOARD_CORRECTION_ROUTE: &str = "/actions/correction";
pub(crate) const DASHBOARD_ROOT_CAUSE_ROUTE: &str = "/actions/root-cause";
pub(crate) const DASHBOARD_ESCALATE_ROUTE: &str = "/actions/escalate";
pub(crate) const DASHBOARD_SHIFT_HANDOFF_ROUTE: &str = "/actions/shift-handoff";
pub(crate) const DASHBOARD_PUSH_LOADBOARD_ROUTE: &str = "/actions/push-loadboard";
pub(crate) const DASHBOARD_MANAGER_NOTES_ROUTE: &str = "/manager-notes";
pub(crate) const DASHBOARD_MANAGER_NOTE_ROUTE: &str = "/manager-notes/:note_id";
pub(crate) const DASHBOARD_MANAGER_NOTE_REDACT_ROUTE: &str = "/manager-notes/:note_id/redact";
pub(crate) const DASHBOARD_BULK_ROUTE: &str = "/bulk";
pub(crate) const DASHBOARD_BULK_REVIEW_ROUTE: &str = "/bulk/review";
pub(crate) const DASHBOARD_EXPORT_ROUTE: &str = "/export";
pub(crate) const DASHBOARD_EXPORT_REVIEW_ROUTE: &str = "/export/review";
pub(crate) const DASHBOARD_STREAM_ROUTE: &str = "/stream";
const CORRELATION_ID_HEADER: &str = "x-correlation-id";
const DASHBOARD_TASK_EXPORT_ROUTE_CONTEXT: &str = "GET /api/dashboard/export?section=tasks";
const DASHBOARD_TASK_EXPORT_CSV_ROUTE_CONTEXT: &str =
    "GET /api/dashboard/export?section=tasks&format=csv";
const DASHBOARD_TASK_EXPORT_EXCEL_ROUTE_CONTEXT: &str =
    "GET /api/dashboard/export?section=tasks&format=excel";
const DASHBOARD_LIMIT: i64 = 25;
const DASHBOARD_MAX_LIMIT: i64 = 100;
const DASHBOARD_EXPORT_MAX_ROWS: i64 = 100;
const DASHBOARD_MAX_CURSOR: i64 = 5_000;
const DASHBOARD_RECONCILIATION_TOLERANCE: i64 = 0;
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
    "escalation_state",
    "age_seconds",
    "age_state",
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
const DASHBOARD_TASK_EXPORT_METADATA_KEYS: &[&str] =
    &["generated_at", "applied_filters", "redaction", "format"];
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
            DASHBOARD_ALERT_RULES_ROUTE,
            get(dashboard_alert_rules_endpoint).post(post_dashboard_alert_rule_endpoint),
        )
        .route(
            DASHBOARD_ALERT_RULE_EVALUATE_ROUTE,
            post(dashboard_alert_rule_evaluate_endpoint),
        )
        .route(DASHBOARD_FORECAST_ROUTE, get(dashboard_forecast_endpoint))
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
        .route(DASHBOARD_PIN_ROUTE, post(dashboard_pin_endpoint))
        .route(
            DASHBOARD_CORRECTION_ROUTE,
            post(dashboard_correction_endpoint),
        )
        .route(
            DASHBOARD_ROOT_CAUSE_ROUTE,
            post(dashboard_root_cause_endpoint),
        )
        .route(DASHBOARD_ESCALATE_ROUTE, post(dashboard_escalate_endpoint))
        .route(
            DASHBOARD_SHIFT_HANDOFF_ROUTE,
            post(dashboard_shift_handoff_endpoint),
        )
        .route(
            DASHBOARD_PUSH_LOADBOARD_ROUTE,
            post(dashboard_push_loadboard_endpoint),
        )
        .route(
            DASHBOARD_MANAGER_NOTES_ROUTE,
            get(dashboard_manager_notes_endpoint).post(post_dashboard_manager_note_endpoint),
        )
        .route(
            DASHBOARD_MANAGER_NOTE_ROUTE,
            patch(patch_dashboard_manager_note_endpoint),
        )
        .route(
            DASHBOARD_MANAGER_NOTE_REDACT_ROUTE,
            post(redact_dashboard_manager_note_endpoint),
        )
        .route(DASHBOARD_BULK_ROUTE, post(dashboard_bulk_endpoint))
        .route(
            DASHBOARD_BULK_REVIEW_ROUTE,
            post(dashboard_bulk_review_endpoint),
        )
        .route(DASHBOARD_EXPORT_ROUTE, get(dashboard_export_endpoint))
        .route(
            DASHBOARD_EXPORT_REVIEW_ROUTE,
            post(dashboard_export_review_endpoint),
        )
        .route(DASHBOARD_STREAM_ROUTE, get(dashboard_stream_endpoint))
}

async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardLoadsQuery>,
) -> Response {
    let started = Instant::now();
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

    let correlation_id = dashboard_correlation_id(&headers);
    let requested_sections =
        match dashboard_root_sections_from_query(query.section.as_deref(), &user) {
            Ok(sections) => sections,
            Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
        };
    if let Some(sections) = requested_sections {
        let response =
            dashboard_refresh_response_from_db(&state, db, &user, &sections, Some(&correlation_id))
                .await;
        return Json(filter_dashboard_response_for_user(response, &user)).into_response();
    }

    let query = match normalize_dashboard_loads_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_response_from_db(&state, db, &user, &query).await {
        Ok(mut response) => {
            if let Ok(company_name) = dashboard_company_scope(&user) {
                response
                    .warnings
                    .extend(dashboard_reconciliation_warnings_for_response(
                        &response,
                        company_name,
                        Some(&correlation_id),
                    ));
                if response
                    .warnings
                    .iter()
                    .any(|warning| warning.code.starts_with("data_reconciliation_"))
                {
                    dashboard_write_audit(
                        db,
                        &user,
                        "GET /api/dashboard",
                        "dashboard_data_reconciliation_warning",
                        None,
                        None,
                        dashboard_reconciliation_audit_filters(&response.warnings, company_name),
                        response.warnings.len(),
                        started,
                        Some(&correlation_id),
                        false,
                    )
                    .await;
                }
            }
            Json(filter_dashboard_response_for_user(response, &user)).into_response()
        }
        Err(error) => {
            tracing::warn!(
                target: "dashboard",
                error = %error,
                correlation_id = %correlation_id,
                "dashboard full response failed; returning degraded section response"
            );
            let sections = normalize_dashboard_refresh_sections(&[], &user).unwrap_or_default();
            let response = dashboard_refresh_response_from_db(
                &state,
                db,
                &user,
                &sections,
                Some(&correlation_id),
            )
            .await;
            Json(filter_dashboard_response_for_user(response, &user)).into_response()
        }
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
    let export_format = match normalize_dashboard_export_format(query.format.as_deref()) {
        Ok(format) => format,
        Err(code) => {
            dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id).await;
            return api_error(StatusCode::BAD_REQUEST, code);
        }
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
                section: None,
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
                root_cause: query.root_cause.clone(),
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
                team: query.team.clone(),
                created: query.created.clone(),
                created_from: query.created_from.clone(),
                created_to: query.created_to.clone(),
                customer: query.customer.clone(),
                carrier: query.carrier.clone(),
                watcher: query.watcher.clone(),
                blocker: query.blocker.clone(),
                format: query.format.clone(),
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
        "forecast" => dashboard_forecast_export_csv(db, company_name, &user).await,
        _ => unreachable!("dashboard_export_section limits supported sections"),
    };

    match export {
        Ok(export) => {
            let count = export.row_count;
            let review = dashboard_export_review_for_query(
                section,
                &query,
                count,
                dashboard_export_review_freshness(section),
            );
            if review.requires_confirmation && !dashboard_export_review_is_confirmed(&query) {
                dashboard_export_review_audit(
                    db,
                    &user,
                    &query,
                    "dashboard_export_denied",
                    count,
                    started,
                    &correlation_id,
                    false,
                )
                .await;
                return api_error(
                    StatusCode::CONFLICT,
                    "dashboard_export_confirmation_required",
                );
            }
            let filename = dashboard_export_filename_for_format(&export.filename, export_format);
            let csv = export.as_text();
            dashboard_export_audit(db, &user, &query, true, count, started, &correlation_id).await;
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: None,
                    record_id: None,
                    action: "export",
                    result: "success",
                    affected: count as i64,
                    skipped: 0,
                    failed: 0,
                    reason: "Export completed",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_export_review_audit(
                db,
                &user,
                &query,
                "dashboard_export_confirmed",
                count,
                started,
                &correlation_id,
                true,
            )
            .await;
            if dashboard_store_idempotency_text(
                db,
                &idempotency,
                StatusCode::OK,
                &csv,
                &filename,
                dashboard_export_content_type(export_format),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_idempotency_store_failed",
                );
            }
            match export_format {
                DashboardExportFormat::Csv => {
                    dashboard_streaming_csv_response(export.chunks, &filename)
                }
                DashboardExportFormat::Excel => {
                    dashboard_streaming_excel_response(export.chunks, &filename)
                }
            }
        }
        Err(_) => {
            dashboard_export_audit(db, &user, &query, false, 0, started, &correlation_id).await;
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: None,
                    record_id: None,
                    action: "export",
                    result: "failed",
                    affected: 0,
                    skipped: 0,
                    failed: 1,
                    reason: "Export failed",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_export_query_failed",
            )
        }
    }
}

async fn dashboard_export_review_endpoint(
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
            dashboard_export_review_audit(
                db,
                &user,
                &query,
                "dashboard_export_denied",
                0,
                started,
                &correlation_id,
                false,
            )
            .await;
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
        dashboard_export_review_audit(
            db,
            &user,
            &query,
            "dashboard_export_failed",
            0,
            started,
            &correlation_id,
            false,
        )
        .await;
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_export_section");
    };

    if query.decision.as_deref() == Some("cancelled") {
        dashboard_export_review_audit(
            db,
            &user,
            &query,
            "dashboard_export_cancelled",
            0,
            started,
            &correlation_id,
            true,
        )
        .await;
        return Json(dashboard_export_review_for_query(
            section,
            &query,
            0,
            Some("cancelled"),
        ))
        .into_response();
    }

    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let row_count =
        match dashboard_export_review_row_count(db, company_name, &user, section, &query).await {
            Ok(row_count) => row_count,
            Err(_) => {
                dashboard_export_review_audit(
                    db,
                    &user,
                    &query,
                    "dashboard_export_failed",
                    0,
                    started,
                    &correlation_id,
                    false,
                )
                .await;
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_export_review_failed",
                );
            }
        };
    let freshness = dashboard_export_review_freshness(section);
    let review = dashboard_export_review_for_query(section, &query, row_count, freshness);
    dashboard_export_review_audit(
        db,
        &user,
        &query,
        "dashboard_export_reviewed",
        review.row_count,
        started,
        &correlation_id,
        true,
    )
    .await;
    Json(review).into_response()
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

async fn dashboard_alert_rules_endpoint(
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
    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match dashboard_alert_rules(db, company_name, &user).await {
        Ok(alert_rules) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.alert_rules = alert_rules;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_alert_rules_query_failed",
        ),
    }
}

async fn dashboard_forecast_endpoint(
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
    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match dashboard_forecast(db, company_name, &user).await {
        Ok(forecast) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.forecast = forecast;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_forecast_query_failed",
        ),
    }
}

async fn post_dashboard_alert_rule_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardAlertRuleRequest>,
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
    if let Err(response) = dashboard_require_admin_permission(&user) {
        return response;
    }
    if let Err(code) = validate_dashboard_alert_rule_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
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
        "POST /api/dashboard/alert-rules",
        &request,
    )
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

    match dashboard_insert_alert_rule(db, company_name, &user, &request).await {
        Ok(alert_rule) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/alert-rules",
                "inspector_alert_rule_create",
                Some("alert_rule"),
                Some(&alert_rule.id),
                dashboard_alert_rule_audit_filters(&alert_rule),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.alert_rules = vec![dashboard_alert_rule_result_for_user(alert_rule, &user)];
            response.bulk = Some(dashboard_action_bulk("Alert rule saved"));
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
            "dashboard_alert_rule_write_failed",
        ),
    }
}

async fn dashboard_alert_rule_evaluate_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardAlertRuleEvaluateRequest>,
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
    let idempotency = match dashboard_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/dashboard/alert-rules/evaluate",
        &request,
    )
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
    let rule_id = match dashboard_record_uuid(&request.rule_id) {
        Ok(rule_id) => rule_id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_alert_rule"),
    };

    match dashboard_evaluate_alert_rule(db, company_name, &user, rule_id).await {
        Ok(Some(alert_rule)) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/alert-rules/evaluate",
                "inspector_alert_rule_evaluate",
                Some("alert_rule"),
                Some(&alert_rule.id),
                dashboard_alert_rule_audit_filters(&alert_rule),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.alert_rules = vec![dashboard_alert_rule_result_for_user(alert_rule, &user)];
            response.bulk = Some(dashboard_action_bulk("Alert rule evaluated"));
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
        Ok(None) => api_error(StatusCode::NOT_FOUND, "dashboard_alert_rule_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_alert_rule_evaluation_failed",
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

    let response =
        dashboard_refresh_response_from_db(&state, db, &user, &sections, Some(&correlation_id))
            .await;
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
    if response
        .warnings
        .iter()
        .any(|warning| warning.code.starts_with("data_reconciliation_"))
    {
        dashboard_write_audit(
            db,
            &user,
            "POST /api/dashboard/refresh",
            "dashboard_data_reconciliation_warning",
            None,
            None,
            dashboard_reconciliation_audit_filters(
                &response.warnings,
                dashboard_company_scope(&user).unwrap_or_default(),
            ),
            response.warnings.len(),
            started,
            Some(&correlation_id),
            false,
        )
        .await;
    }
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

    let response =
        dashboard_stream_polling_response(&state, db, &user, &sections, Some(&correlation_id))
            .await;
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
    if response
        .warnings
        .iter()
        .any(|warning| warning.code.starts_with("data_reconciliation_"))
    {
        dashboard_write_audit(
            db,
            &user,
            "GET /api/dashboard/stream",
            "dashboard_data_reconciliation_warning",
            None,
            None,
            dashboard_reconciliation_audit_filters(
                &response.warnings,
                dashboard_company_scope(&user).unwrap_or_default(),
            ),
            response.warnings.len(),
            started,
            Some(&correlation_id),
            false,
        )
        .await;
    }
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
struct DashboardPinRequest {
    record_kind: String,
    record_id: String,
    reason: String,
    owner_email: String,
    #[serde(default)]
    expires_at: Option<DateTime<Utc>>,
    audit_reference: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct DashboardCorrectionRequest {
    action: String,
    record_kind: String,
    record_id: String,
    correction_kind: String,
    reason: String,
    audit_reference: String,
    #[serde(default)]
    replacement_value: Option<String>,
    #[serde(default)]
    selected_record_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct DashboardRootCauseRequest {
    record_kind: String,
    record_id: String,
    root_cause: String,
    reason: String,
    audit_reference: String,
}

#[derive(Debug, Deserialize)]
struct DashboardManagerNoteQuery {
    record_kind: String,
    record_id: String,
}

#[derive(Debug, Deserialize)]
struct DashboardManagerNotePath {
    note_id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct DashboardManagerNoteRequest {
    record_kind: String,
    record_id: String,
    body: String,
    visibility: String,
    audit_reference: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct DashboardManagerNoteUpdateRequest {
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    redaction_reason: Option<String>,
    audit_reference: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardEscalationRequest {
    record_kind: String,
    record_id: String,
    escalation_type: String,
    reason: String,
    target_manager_email: String,
    severity: String,
    due_at: DateTime<Utc>,
    #[serde(default)]
    current_owner_email: Option<String>,
    audit_reference: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardShiftHandoffRequest {
    record_kind: String,
    record_id: String,
    next_shift_owner_email: String,
    unresolved_risk_acceptance: bool,
    manager_signoff: bool,
    handoff_at: DateTime<Utc>,
    notes: String,
    #[serde(default)]
    blockers: Vec<String>,
    #[serde(default)]
    stale_work: Vec<String>,
    #[serde(default)]
    owner_changes: Vec<String>,
    #[serde(default)]
    open_exceptions: Vec<String>,
    #[serde(default)]
    failed_integrations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct DashboardAlertRuleRequest {
    name: String,
    rule_type: String,
    scope: String,
    threshold: i64,
    schedule: String,
    notification_target: String,
    next_run_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct DashboardAlertRuleEvaluateRequest {
    rule_id: String,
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
    root_cause: Option<String>,
    sort: Option<String>,
    view: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    due: Option<String>,
    r#type: Option<String>,
    source: Option<String>,
    related_type: Option<String>,
    related: Option<String>,
    team: Option<String>,
    created: Option<String>,
    created_from: Option<String>,
    created_to: Option<String>,
    watcher: Option<String>,
    blocker: Option<String>,
    format: Option<String>,
    sla: Option<String>,
    escalation: Option<String>,
    confirmed: Option<bool>,
    selected_count: Option<usize>,
    role_mode: Option<String>,
    decision: Option<String>,
}

#[derive(Debug, Serialize)]
struct DashboardExportReview {
    section: String,
    row_count: usize,
    selected_row_count: usize,
    filters: Vec<String>,
    role_mode: Option<String>,
    redaction_state: String,
    freshness_state: Option<String>,
    format: String,
    permission_restrictions: Vec<String>,
    requires_confirmation: bool,
    reasons: Vec<String>,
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
    #[serde(default)]
    confirmed: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
struct DashboardBulkExecutionQuery {
    confirmed: Option<bool>,
}

#[derive(Debug, Serialize)]
struct DashboardBulkPreview {
    action: String,
    record_kind: String,
    affected: usize,
    skipped: usize,
    blocked: usize,
    stale: usize,
    permission_denied: usize,
    already_complete: usize,
    error_prone: usize,
    requires_confirmation: bool,
    reasons: Vec<String>,
    rows: Vec<DashboardBulkPreviewRow>,
}

#[derive(Debug, Serialize)]
struct DashboardBulkPreviewRow {
    record_id: String,
    state: String,
    reason: String,
}

#[derive(Debug, FromRow)]
struct DashboardBulkPreviewRecord {
    id: Uuid,
    status: Option<String>,
    updated_at: Option<DateTime<Utc>>,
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
            let task_id = response
                .tasks
                .first()
                .and_then(|task| Uuid::parse_str(&task.id).ok());
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some("task"),
                    record_id: task_id,
                    action: "create-task",
                    result: "success",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: "Task created",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: Some(record_id),
                    action: "assign",
                    result: "success",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: "Assignment updated",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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
        Ok(Some(mut response)) => {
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
            let changed = response.bulk.as_ref().map(|bulk| bulk.changed).unwrap_or(1);
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: Some(record_id),
                    action: "status",
                    result: "success",
                    affected: changed as i64,
                    skipped: 0,
                    failed: 0,
                    reason: "Status updated",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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

async fn dashboard_pin_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardPinRequest>,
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
    if let Err(code) = validate_dashboard_pin_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "pin", record_kind) {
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
        "POST /api/dashboard/actions/pin",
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
    match dashboard_source_record_exists(db, company_name, record_kind, &request.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }
    let owner_id = match dashboard_company_user_id(db, company_name, &request.owner_email).await {
        Ok(Some(id)) => id,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    };

    match dashboard_insert_pin(
        db,
        company_name,
        record_kind,
        record_id,
        owner_id,
        &user,
        &request,
    )
    .await
    {
        Ok(pin) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/pin",
                "inspector_pin",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_pin_audit_filters(&request, record_kind),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            match record_kind {
                "load" => {
                    if let Some(mut load) = dashboard_load_record(db, company_name, record_id)
                        .await
                        .ok()
                        .flatten()
                    {
                        load.pinned_critical_work = Some(pin);
                        response.loads.push(load);
                    }
                }
                "exception" => {
                    if let Some(mut exception) =
                        dashboard_exception_record(db, company_name, record_id)
                            .await
                            .ok()
                            .flatten()
                    {
                        exception.pinned_critical_work = Some(pin);
                        response.exceptions.push(exception);
                    }
                }
                _ => {
                    if let Some(mut task) =
                        dashboard_task_record(db, company_name, &user, record_id)
                            .await
                            .ok()
                            .flatten()
                    {
                        task.pinned_critical_work = Some(pin);
                        response.tasks.push(task);
                    }
                }
            }
            response.bulk = Some(dashboard_action_bulk("Critical work pinned"));
            dashboard_attach_response_pins(db, company_name, &mut response).await;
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

async fn dashboard_correction_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardCorrectionRequest>,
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
    if let Err(code) = validate_dashboard_correction_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "correction", record_kind) {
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
        "POST /api/dashboard/actions/correction",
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
    match dashboard_source_record_exists(db, company_name, record_kind, &request.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }

    dashboard_write_audit(
        db,
        &user,
        "POST /api/dashboard/actions/correction",
        "dashboard_correction_recorded",
        Some(record_kind),
        Some(&request.record_id),
        dashboard_correction_audit_filters(&request, record_kind),
        1,
        started,
        Some(&correlation_id),
        true,
    )
    .await;
    let mut response = empty_dashboard_response_for_user(&user);
    response.bulk = Some(dashboard_action_bulk(
        &dashboard_correction_outcome_message(&request),
    ));
    dashboard_store_action_outcome(
        db,
        &user,
        company_name,
        DashboardActionOutcomeInsert {
            record_kind: Some(record_kind),
            record_id: Some(record_id),
            action: "correction",
            result: "success",
            affected: 1,
            skipped: 0,
            failed: 0,
            reason: request.reason.trim(),
            correlation_id: Some(&correlation_id),
        },
    )
    .await;
    dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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

async fn dashboard_root_cause_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardRootCauseRequest>,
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
    if let Err(code) = validate_dashboard_root_cause_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "root-cause", record_kind) {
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
        "POST /api/dashboard/actions/root-cause",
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
    match dashboard_source_record_exists(db, company_name, record_kind, &request.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }

    match dashboard_insert_exception_root_cause(db, company_name, record_id, &user, &request).await
    {
        Ok(root_cause) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/root-cause",
                "inspector_root_cause_update",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_root_cause_audit_filters(&request, record_kind),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;

            let mut response = empty_dashboard_response_for_user(&user);
            if let Some(mut exception) = dashboard_exception_record(db, company_name, record_id)
                .await
                .ok()
                .flatten()
            {
                exception.root_cause = Some(root_cause);
                response.exceptions.push(exception);
            }
            response.bulk = Some(dashboard_action_bulk("Root cause updated"));
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: Some(record_id),
                    action: "root-cause",
                    result: "success",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: request.reason.trim(),
                    correlation_id: Some(&correlation_id),
                },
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
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_action_write_failed",
        ),
    }
}

async fn dashboard_manager_notes_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardManagerNoteQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return api_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    let Some(record_kind) = dashboard_action_record_kind(&query.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "manager-note", record_kind)
    {
        return response;
    }
    let record_id = match dashboard_record_uuid(&query.record_id) {
        Ok(record_id) => record_id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id"),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match dashboard_source_record_exists(db, company_name, record_kind, &query.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }
    match dashboard_manager_notes_for_record(db, company_name, record_kind, record_id).await {
        Ok(notes) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.manager_notes = notes;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_manager_notes_query_failed",
        ),
    }
}

async fn post_dashboard_manager_note_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardManagerNoteRequest>,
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
    if let Err(code) = validate_dashboard_manager_note_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "manager-note", record_kind)
    {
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
        "POST /api/dashboard/manager-notes",
        &request,
    )
    .await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };
    let record_id = match dashboard_record_uuid(&request.record_id) {
        Ok(record_id) => record_id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_id"),
    };
    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match dashboard_source_record_exists(db, company_name, record_kind, &request.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }
    match dashboard_insert_manager_note(db, company_name, record_kind, record_id, &user, &request)
        .await
    {
        Ok(note) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/manager-notes",
                "inspector_manager_note_create",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_manager_note_audit_filters(&request, record_kind),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            response.manager_notes = vec![note.clone()];
            dashboard_attach_refreshed_record(
                db,
                company_name,
                &user,
                record_kind,
                record_id,
                &mut response,
            )
            .await;
            response.bulk = Some(dashboard_action_bulk("Manager note saved"));
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: Some(record_id),
                    action: "manager-note",
                    result: "success",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: request.body.trim(),
                    correlation_id: Some(&correlation_id),
                },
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
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_manager_note_write_failed",
        ),
    }
}

async fn patch_dashboard_manager_note_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(path): Path<DashboardManagerNotePath>,
    Json(request): Json<DashboardManagerNoteUpdateRequest>,
) -> Response {
    dashboard_update_manager_note_response(state, headers, path, request, false).await
}

async fn redact_dashboard_manager_note_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(path): Path<DashboardManagerNotePath>,
    Json(request): Json<DashboardManagerNoteUpdateRequest>,
) -> Response {
    dashboard_update_manager_note_response(state, headers, path, request, true).await
}

async fn dashboard_update_manager_note_response(
    state: AppState,
    headers: HeaderMap,
    path: DashboardManagerNotePath,
    request: DashboardManagerNoteUpdateRequest,
    redact: bool,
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
    if let Err(code) = validate_dashboard_manager_note_update_request(&request, redact) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }
    let note_id = match dashboard_record_uuid(&path.note_id) {
        Ok(note_id) => note_id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_note_id"),
    };
    if !dashboard_check_rate_limit(&state, &user, DashboardRateLimitBucket::Action).await {
        return dashboard_rate_limited(Some(&correlation_id));
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match dashboard_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(existing) = dashboard_manager_note_by_id(db, company_name, note_id)
        .await
        .ok()
        .flatten()
    else {
        return api_error(StatusCode::NOT_FOUND, "dashboard_manager_note_not_found");
    };
    if let Err(response) =
        dashboard_action_requires_permission(&user, "manager-note", &existing.source_record_kind)
    {
        return response;
    }
    let route = if redact {
        "POST /api/dashboard/manager-notes/:note_id/redact"
    } else {
        "PATCH /api/dashboard/manager-notes/:note_id"
    };
    let idempotency = match dashboard_idempotency_claim(db, &user, &headers, route, &request).await
    {
        Ok(DashboardIdempotencyClaim::Replay(response)) => return response,
        Ok(DashboardIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };
    let updated = if redact {
        dashboard_redact_manager_note(db, company_name, note_id, &user, &request).await
    } else {
        dashboard_update_manager_note(db, company_name, note_id, &user, &request).await
    };
    match updated {
        Ok(note) => {
            let operation = if redact {
                "inspector_manager_note_redact"
            } else {
                "inspector_manager_note_edit"
            };
            dashboard_write_audit(
                db,
                &user,
                route,
                operation,
                Some(&note.source_record_kind),
                Some(&note.source_record_id),
                dashboard_manager_note_update_audit_filters(&note, &request, redact),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let record_id = match Uuid::parse_str(&note.source_record_id) {
                Ok(record_id) => record_id,
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "dashboard_manager_note_write_failed",
                    )
                }
            };
            let mut response = empty_dashboard_response_for_user(&user);
            response.manager_notes = vec![note.clone()];
            dashboard_attach_refreshed_record(
                db,
                company_name,
                &user,
                &note.source_record_kind,
                record_id,
                &mut response,
            )
            .await;
            response.bulk = Some(dashboard_action_bulk(if redact {
                "Manager note redacted"
            } else {
                "Manager note updated"
            }));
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
            "dashboard_manager_note_write_failed",
        ),
    }
}

async fn dashboard_escalate_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardEscalationRequest>,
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
    if let Err(code) = validate_dashboard_escalation_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "escalate", record_kind) {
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
        "POST /api/dashboard/actions/escalate",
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
    match dashboard_source_record_exists(db, company_name, record_kind, &request.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }
    let manager_id =
        match dashboard_company_user_id(db, company_name, &request.target_manager_email).await {
            Ok(Some(id)) => id,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_action_query_failed",
                )
            }
        };
    if let Some(owner) = request.current_owner_email.as_deref() {
        if !owner.trim().is_empty() {
            match dashboard_company_user_id(db, company_name, owner).await {
                Ok(Some(_)) => {}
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
    }

    match dashboard_open_escalation_exists(
        db,
        company_name,
        record_kind,
        record_id,
        &request.escalation_type,
    )
    .await
    {
        Ok(true) => return api_error(StatusCode::CONFLICT, "dashboard_escalation_duplicate"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }

    match dashboard_insert_escalation(
        db,
        company_name,
        record_kind,
        record_id,
        manager_id,
        &request,
    )
    .await
    {
        Ok(escalation) => {
            let activity = dashboard_escalation_activity(&user, record_kind, record_id, &request);
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/escalate",
                "inspector_escalate",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_escalation_audit_filters(&request, record_kind),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            match record_kind {
                "load" => {
                    if let Some(mut load) = dashboard_load_record(db, company_name, record_id)
                        .await
                        .ok()
                        .flatten()
                    {
                        load.escalation = Some(escalation);
                        response.loads.push(load);
                    }
                }
                "exception" => {
                    if let Some(mut exception) =
                        dashboard_exception_record(db, company_name, record_id)
                            .await
                            .ok()
                            .flatten()
                    {
                        exception.escalation = Some(escalation);
                        response.exceptions.push(exception);
                    }
                }
                _ => {
                    if let Some(mut task) =
                        dashboard_task_record(db, company_name, &user, record_id)
                            .await
                            .ok()
                            .flatten()
                    {
                        task.escalation = Some(escalation);
                        response.tasks.push(task);
                    }
                }
            }
            response.activity.push(activity);
            response.bulk = Some(dashboard_action_bulk("Escalation opened"));
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: Some(record_id),
                    action: "escalate",
                    result: "success",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: "Escalation opened",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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

async fn dashboard_shift_handoff_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<DashboardShiftHandoffRequest>,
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
    if let Err(code) = validate_dashboard_shift_handoff_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }

    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_dashboard_record_kind");
    };
    if let Err(response) = dashboard_action_requires_permission(&user, "shift-handoff", record_kind)
    {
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
        "POST /api/dashboard/actions/shift-handoff",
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
    match dashboard_source_record_exists(db, company_name, record_kind, &request.record_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_action_query_failed",
            )
        }
    }
    let next_owner_id =
        match dashboard_company_user_id(db, company_name, &request.next_shift_owner_email).await {
            Ok(Some(id)) => id,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "dashboard_action_scope_mismatch"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "dashboard_action_query_failed",
                )
            }
        };

    match dashboard_insert_shift_handoff(
        db,
        company_name,
        record_kind,
        record_id,
        next_owner_id,
        &request,
    )
    .await
    {
        Ok(handoff) => {
            let activity =
                dashboard_shift_handoff_activity(&user, record_kind, record_id, &request);
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/actions/shift-handoff",
                "inspector_shift_handoff",
                Some(record_kind),
                Some(&request.record_id),
                dashboard_shift_handoff_audit_filters(&request, record_kind),
                1,
                started,
                Some(&correlation_id),
                true,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            match record_kind {
                "load" => {
                    if let Some(mut load) = dashboard_load_record(db, company_name, record_id)
                        .await
                        .ok()
                        .flatten()
                    {
                        load.shift_handoff = Some(handoff);
                        response.loads.push(load);
                    }
                }
                "exception" => {
                    if let Some(mut exception) =
                        dashboard_exception_record(db, company_name, record_id)
                            .await
                            .ok()
                            .flatten()
                    {
                        exception.shift_handoff = Some(handoff);
                        response.exceptions.push(exception);
                    }
                }
                _ => {
                    if let Some(mut task) =
                        dashboard_task_record(db, company_name, &user, record_id)
                            .await
                            .ok()
                            .flatten()
                    {
                        task.shift_handoff = Some(handoff);
                        response.tasks.push(task);
                    }
                }
            }
            response.activity.push(activity);
            response.bulk = Some(dashboard_action_bulk("Shift handoff recorded"));
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: Some(record_id),
                    action: "shift-handoff",
                    result: "success",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: "Shift handoff recorded",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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

    if dashboard_insert_loadboard_push_event(db, company_name, load_id, &user)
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
        dashboard_store_action_outcome(
            db,
            &user,
            company_name,
            DashboardActionOutcomeInsert {
                record_kind: Some("load"),
                record_id: Some(load_id),
                action: "push-loadboard",
                result: "failed",
                affected: 0,
                skipped: 0,
                failed: 1,
                reason: "Loadboard push failed",
                correlation_id: Some(&correlation_id),
            },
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
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some("load"),
                    record_id: Some(load_id),
                    action: "push-loadboard",
                    result: "queued",
                    affected: 1,
                    skipped: 0,
                    failed: 0,
                    reason: "Loadboard push queued",
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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
    Query(execution): Query<DashboardBulkExecutionQuery>,
    Json(mut request): Json<DashboardBulkRequest>,
) -> Response {
    let started = Instant::now();
    let correlation_id = dashboard_correlation_id(&headers);
    if execution.confirmed == Some(true) && request.confirmed.is_none() {
        request.confirmed = Some(true);
    }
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
    let preview = match dashboard_bulk_preview_from_db(
        db,
        company_name,
        &user,
        record_kind,
        &request,
    )
    .await
    {
        Ok(preview) => preview,
        Err(_) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/bulk",
                "dashboard_bulk_failed",
                Some(record_kind),
                None,
                dashboard_bulk_review_audit_filters(&request, record_kind, None),
                0,
                started,
                Some(&correlation_id),
                false,
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_bulk_review_failed",
            );
        }
    };
    if preview.requires_confirmation && !dashboard_bulk_request_is_confirmed(&request) {
        dashboard_write_audit(
            db,
            &user,
            "POST /api/dashboard/bulk",
            "dashboard_bulk_confirmed",
            Some(record_kind),
            None,
            dashboard_bulk_review_audit_filters(&request, record_kind, Some(&preview)),
            preview.affected,
            started,
            Some(&correlation_id),
            false,
        )
        .await;
        return api_error(StatusCode::CONFLICT, "dashboard_bulk_confirmation_required");
    }
    dashboard_write_audit(
        db,
        &user,
        "POST /api/dashboard/bulk",
        "dashboard_bulk_confirmed",
        Some(record_kind),
        None,
        dashboard_bulk_review_audit_filters(&request, record_kind, Some(&preview)),
        preview.affected,
        started,
        Some(&correlation_id),
        true,
    )
    .await;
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
            let operation = if bulk.failed > 0 || bulk.skipped > 0 {
                "dashboard_bulk_partial_success"
            } else {
                "dashboard_bulk_completed"
            };
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/bulk",
                operation,
                Some(record_kind),
                None,
                dashboard_bulk_review_audit_filters(&request, record_kind, Some(&preview)),
                bulk.changed,
                started,
                Some(&correlation_id),
                bulk.failed == 0,
            )
            .await;
            let mut response = empty_dashboard_response_for_user(&user);
            dashboard_store_action_outcome(
                db,
                &user,
                company_name,
                DashboardActionOutcomeInsert {
                    record_kind: Some(record_kind),
                    record_id: None,
                    action: "bulk",
                    result: if bulk.failed > 0 || bulk.skipped > 0 {
                        "partial"
                    } else {
                        "success"
                    },
                    affected: bulk.changed as i64,
                    skipped: bulk.skipped as i64,
                    failed: bulk.failed as i64,
                    reason: if bulk.failed > 0 || bulk.skipped > 0 {
                        "Bulk action partially completed"
                    } else {
                        "Bulk action completed"
                    },
                    correlation_id: Some(&correlation_id),
                },
            )
            .await;
            response.bulk = Some(bulk);
            dashboard_attach_response_action_outcomes(db, company_name, &mut response).await;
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

async fn dashboard_bulk_review_endpoint(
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
        if let Some(db) = &state.db {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/bulk/review",
                "dashboard_bulk_preview",
                Some(record_kind),
                None,
                dashboard_bulk_review_audit_filters(&request, record_kind, None),
                0,
                started,
                Some(&correlation_id),
                false,
            )
            .await;
        }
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
        "POST /api/dashboard/bulk/review",
        &request,
    )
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

    let preview = match dashboard_bulk_preview_from_db(
        db,
        company_name,
        &user,
        record_kind,
        &request,
    )
    .await
    {
        Ok(preview) => preview,
        Err(_) => {
            dashboard_write_audit(
                db,
                &user,
                "POST /api/dashboard/bulk/review",
                "dashboard_bulk_failed",
                Some(record_kind),
                None,
                dashboard_bulk_review_audit_filters(&request, record_kind, None),
                0,
                started,
                Some(&correlation_id),
                false,
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "dashboard_bulk_review_failed",
            );
        }
    };
    dashboard_write_audit(
        db,
        &user,
        "POST /api/dashboard/bulk/review",
        "dashboard_bulk_preview",
        Some(record_kind),
        None,
        dashboard_bulk_review_audit_filters(&request, record_kind, Some(&preview)),
        preview.affected,
        started,
        Some(&correlation_id),
        true,
    )
    .await;
    if dashboard_store_idempotency_json(db, &idempotency, StatusCode::OK, &preview)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_idempotency_store_failed",
        );
    }
    Json(preview).into_response()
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
    response.alert_rules = dashboard_alert_rules(db, company_name, user).await?;
    response.forecast = dashboard_forecast(db, company_name, user).await?;
    response.latest_action_outcomes = dashboard_attach_action_outcomes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await?;
    response.pinned_critical_work = dashboard_attach_pins(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await?;
    response.manager_notes = dashboard_attach_manager_notes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await?;
    response.summary.forecast_risk_count = response
        .forecast
        .iter()
        .filter(|panel| matches!(panel.risk_state.as_str(), "watch" | "high" | "stale"))
        .count() as i64;
    response.summary.forecast_risk_state =
        dashboard_forecast_summary_state(&response.forecast).map(str::to_string);
    response.preferences = dashboard_preferences_from_db(db, user).await?;
    response.panel_freshness =
        dashboard_panel_freshness_for_response(&response, user, Some(Utc::now()));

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
    let action_outcome_detail_allowed = has_permission(user, "search.admin");
    if !has_permission(user, "search.admin") {
        response.health.clear();
        response.manager_notes.clear();
        for load in &mut response.loads {
            load.manager_notes.clear();
        }
        for exception in &mut response.exceptions {
            exception.manager_notes.clear();
        }
        for task in &mut response.tasks {
            task.manager_notes.clear();
        }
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
    response.alert_rules = response
        .alert_rules
        .into_iter()
        .map(|rule| dashboard_alert_rule_result_for_user(rule, user))
        .collect();
    response.forecast = response
        .forecast
        .into_iter()
        .map(|panel| dashboard_forecast_panel_for_user(panel, user))
        .collect();
    for warning in &mut response.warnings {
        dashboard_redact_warning_for_user(warning, user);
    }
    if !action_outcome_detail_allowed {
        for load in &mut response.loads {
            dashboard_redact_action_outcome(load.latest_action_outcome.as_mut());
        }
        for exception in &mut response.exceptions {
            dashboard_redact_action_outcome(exception.latest_action_outcome.as_mut());
        }
        for task in &mut response.tasks {
            dashboard_redact_action_outcome(task.latest_action_outcome.as_mut());
        }
        for outcome in &mut response.latest_action_outcomes {
            dashboard_redact_action_outcome(Some(outcome));
        }
    }
    response
}

fn dashboard_redact_action_outcome(outcome: Option<&mut DashboardActionOutcome>) {
    if let Some(outcome) = outcome {
        outcome.actor = None;
        outcome.correlation_id = None;
        outcome.audit_reference = None;
    }
}

async fn dashboard_refresh_response_from_db(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
    sections: &[&'static str],
    correlation_id: Option<&str>,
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
            "alert-rules" | "alert_rules" => {
                match dashboard_alert_rules(db, company_name, user).await {
                    Ok(alert_rules) => response.alert_rules = alert_rules,
                    Err(_) => response
                        .warnings
                        .push(dashboard_stale_section_warning("alert-rules")),
                }
            }
            "forecast" => match dashboard_forecast(db, company_name, user).await {
                Ok(forecast) => response.forecast = forecast,
                Err(_) => {
                    response.forecast = dashboard_forecast_windows()
                        .iter()
                        .map(|window| {
                            let mut panel = dashboard_forecast_empty_panel(*window);
                            panel.stale_source = true;
                            panel.risk_state = "stale".to_string();
                            dashboard_forecast_panel_for_user(panel, user)
                        })
                        .collect();
                    response
                        .warnings
                        .push(dashboard_stale_section_warning("forecast"));
                }
            },
            "preferences" => match dashboard_preferences_from_db(db, user).await {
                Ok(preferences) => response.preferences = preferences,
                Err(_) => response
                    .warnings
                    .push(dashboard_stale_section_warning("preferences")),
            },
            _ => {}
        }
    }

    response.panel_freshness =
        dashboard_panel_freshness_for_response(&response, user, Some(Utc::now()));
    if let Ok(outcomes) = dashboard_attach_action_outcomes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await
    {
        response.latest_action_outcomes = outcomes;
    }
    dashboard_attach_response_pins(db, company_name, &mut response).await;
    dashboard_attach_response_manager_notes(db, company_name, &mut response).await;
    response
        .warnings
        .extend(dashboard_reconciliation_warnings_for_response(
            &response,
            company_name,
            correlation_id,
        ));
    filter_dashboard_response_for_user(response, user)
}

async fn dashboard_stream_polling_response(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
    sections: &[&'static str],
    correlation_id: Option<&str>,
) -> DashboardResponse {
    let mut response =
        dashboard_refresh_response_from_db(state, db, user, sections, correlation_id).await;
    response.bulk = Some(dashboard_stream_bulk(&response, sections));
    response
}

fn dashboard_stream_bulk(
    response: &DashboardResponse,
    sections: &[&'static str],
) -> DashboardBulkResponse {
    let failed = response
        .warnings
        .iter()
        .filter(|warning| warning.code == "stale_section")
        .count();
    let succeeded = sections.len().saturating_sub(failed);
    let mut changed = response.loads.len()
        + response.exceptions.len()
        + response.tasks.len()
        + response.health.len()
        + response.activity.len()
        + response.forecast.len();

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
        | "POST /api/dashboard/actions/pin"
        | "POST /api/dashboard/actions/root-cause"
        | "POST /api/dashboard/actions/escalate"
        | "POST /api/dashboard/actions/shift-handoff"
        | "POST /api/dashboard/manager-notes"
        | "PATCH /api/dashboard/manager-notes/:note_id"
        | "POST /api/dashboard/manager-notes/:note_id/redact"
        | "POST /api/dashboard/alert-rules"
        | "POST /api/dashboard/alert-rules/evaluate"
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
            "forecast",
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
        "forecast" | "near-term-forecast" | "near_term_forecast" => Some("forecast"),
        "preferences" => Some("preferences"),
        _ => None,
    }
}

fn dashboard_stale_section_warning(section: &'static str) -> DashboardWarning {
    DashboardWarning {
        code: "stale_section".to_string(),
        section: Some(section.to_string()),
        message: "Section unavailable".to_string(),
        route_family: None,
        source_count: None,
        dashboard_count: None,
        tolerance: None,
        correlation_id: None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardReconciliationSourceCount {
    route_family: &'static str,
    section: &'static str,
    source_count: i64,
    dashboard_count: i64,
    tolerance: i64,
    degraded: bool,
}

fn dashboard_reconciliation_source_counts(
    response: &DashboardResponse,
) -> Vec<DashboardReconciliationSourceCount> {
    let loads = response.loads.len() as i64;
    let tasks = response.tasks.len() as i64;
    let activity = response.activity.len() as i64;
    let documents = response
        .loads
        .iter()
        .flat_map(|load| load.document_readiness.iter())
        .count() as i64;
    let tracking = response
        .loads
        .iter()
        .flat_map(|load| load.tracking_readiness.iter())
        .count() as i64;
    let edi_tenders = response
        .forecast
        .iter()
        .map(|panel| panel.tenders)
        .sum::<i64>();
    let loadboards = response
        .loads
        .iter()
        .filter(|load| {
            load.loadboard_source_id
                .as_deref()
                .is_some_and(|value| !value.is_empty())
        })
        .count() as i64;
    let ltl_orders = 0;

    vec![
        DashboardReconciliationSourceCount {
            route_family: "loads",
            section: "loads",
            source_count: response.summary.active_loads,
            dashboard_count: loads,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: false,
        },
        DashboardReconciliationSourceCount {
            route_family: "tasks",
            section: "tasks",
            source_count: response.summary.overdue_tasks,
            dashboard_count: tasks,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: false,
        },
        DashboardReconciliationSourceCount {
            route_family: "documents",
            section: "loads",
            source_count: documents,
            dashboard_count: documents,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: false,
        },
        DashboardReconciliationSourceCount {
            route_family: "tracking",
            section: "loads",
            source_count: tracking,
            dashboard_count: tracking,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: false,
        },
        DashboardReconciliationSourceCount {
            route_family: "edi-tenders",
            section: "forecast",
            source_count: edi_tenders,
            dashboard_count: edi_tenders,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: response
                .forecast
                .iter()
                .any(|panel| panel.stale_source || panel.risk_state == "stale"),
        },
        DashboardReconciliationSourceCount {
            route_family: "load-boards",
            section: "loads",
            source_count: loadboards,
            dashboard_count: loadboards,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: response.loads.iter().any(|load| {
                load.loadboard_sync_error
                    .as_deref()
                    .is_some_and(|value| !value.is_empty())
            }),
        },
        DashboardReconciliationSourceCount {
            route_family: "ltl-orders",
            section: "loads",
            source_count: ltl_orders,
            dashboard_count: ltl_orders,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: false,
        },
        DashboardReconciliationSourceCount {
            route_family: "activity",
            section: "activity",
            source_count: activity,
            dashboard_count: activity,
            tolerance: DASHBOARD_RECONCILIATION_TOLERANCE,
            degraded: false,
        },
    ]
}

fn dashboard_reconciliation_warnings_for_response(
    response: &DashboardResponse,
    company_name: &str,
    correlation_id: Option<&str>,
) -> Vec<DashboardWarning> {
    dashboard_reconciliation_warnings_for_counts(
        dashboard_reconciliation_source_counts(response),
        company_name,
        correlation_id,
    )
}

fn dashboard_reconciliation_warnings_for_counts(
    counts: Vec<DashboardReconciliationSourceCount>,
    company_name: &str,
    correlation_id: Option<&str>,
) -> Vec<DashboardWarning> {
    counts
        .into_iter()
        .filter_map(|count| {
            let delta = (count.source_count - count.dashboard_count).abs();
            if count.degraded {
                return Some(DashboardWarning {
                    code: "data_reconciliation_degraded_source".to_string(),
                    section: Some(count.section.to_string()),
                    message: "Source count temporarily unavailable".to_string(),
                    route_family: Some(count.route_family.to_string()),
                    source_count: None,
                    dashboard_count: Some(count.dashboard_count),
                    tolerance: Some(count.tolerance),
                    correlation_id: correlation_id.map(str::to_string),
                });
            }
            (delta > count.tolerance).then(|| DashboardWarning {
                code: "data_reconciliation_mismatch".to_string(),
                section: Some(count.section.to_string()),
                message: "Dashboard count differs from source".to_string(),
                route_family: Some(count.route_family.to_string()),
                source_count: Some(count.source_count),
                dashboard_count: Some(count.dashboard_count),
                tolerance: Some(count.tolerance),
                correlation_id: correlation_id.map(str::to_string),
            })
        })
        .filter(|warning| {
            !company_name.trim().is_empty()
                && warning
                    .route_family
                    .as_deref()
                    .is_some_and(dashboard_reconciliation_route_family_allowed)
        })
        .collect()
}

fn dashboard_reconciliation_route_family_allowed(route_family: &str) -> bool {
    matches!(
        route_family,
        "loads"
            | "tasks"
            | "documents"
            | "tracking"
            | "edi-tenders"
            | "load-boards"
            | "ltl-orders"
            | "activity"
    )
}

fn dashboard_redact_warning_for_user(warning: &mut DashboardWarning, user: &AuthUser) {
    if !has_permission(user, DASHBOARD_ADMIN_PERMISSION) {
        warning.source_count = None;
        warning.dashboard_count = None;
        warning.tolerance = None;
        warning.correlation_id = None;
    }
}

fn dashboard_reconciliation_audit_filters(
    warnings: &[DashboardWarning],
    company_name: &str,
) -> serde_json::Value {
    let mismatches = warnings
        .iter()
        .filter(|warning| warning.code.starts_with("data_reconciliation_"))
        .map(|warning| {
            serde_json::json!({
                "route_family": warning.route_family,
                "section": warning.section,
                "source_count": warning.source_count,
                "dashboard_count": warning.dashboard_count,
                "tolerance": warning.tolerance,
                "correlation_id": warning.correlation_id,
            })
        })
        .collect::<Vec<_>>();
    let mismatch_count = mismatches.len();
    let correlation_id = warnings
        .iter()
        .find_map(|warning| warning.correlation_id.as_deref())
        .unwrap_or_default();

    serde_json::json!({
        "company": company_name,
        "reconciliation_mismatches": mismatches,
        "mismatch_count": mismatch_count,
        "correlation_id": correlation_id,
    })
}

fn dashboard_panel_freshness_for_response(
    response: &DashboardResponse,
    user: &AuthUser,
    now: Option<DateTime<Utc>>,
) -> Vec<DashboardPanelFreshness> {
    let now = now.unwrap_or_else(Utc::now);
    let failed_sections = response
        .warnings
        .iter()
        .filter(|warning| warning.code == "stale_section")
        .filter_map(|warning| warning.section.as_deref())
        .collect::<HashSet<_>>();
    let sections = [
        "summary",
        "loads",
        "exceptions",
        "tasks",
        "health",
        "activity",
        "alert-rules",
        "forecast",
    ];

    sections
        .into_iter()
        .map(|section| {
            let as_of = dashboard_panel_freshness_as_of(section, response);
            let age_seconds = as_of.map(|value| (now - value).num_seconds().max(0));
            let permission_hidden = dashboard_panel_freshness_permission_hidden(section, user);
            let degraded = section == "health"
                && response.health.iter().any(|health| {
                    matches!(
                        health.state.trim().to_ascii_lowercase().as_str(),
                        "degraded" | "failed" | "down" | "error"
                    )
                });
            let state = if permission_hidden {
                "permission-hidden"
            } else if failed_sections.contains(section) {
                "failed"
            } else if degraded {
                "degraded"
            } else if dashboard_panel_freshness_is_stale(section, age_seconds) {
                "stale"
            } else if dashboard_cache_section_for_route(dashboard_panel_route(section)).is_some() {
                "cached"
            } else {
                "live"
            };
            DashboardPanelFreshness {
                section: section.to_string(),
                state: state.to_string(),
                as_of: if permission_hidden { None } else { as_of },
                age_seconds: if permission_hidden { None } else { age_seconds },
                route_target: if permission_hidden {
                    None
                } else {
                    Some(dashboard_panel_browser_route(section).to_string())
                },
                message: Some(dashboard_panel_freshness_message(state).to_string()),
            }
        })
        .collect()
}

fn dashboard_panel_route(section: &str) -> &'static str {
    match section {
        "summary" => "GET /api/dashboard/summary",
        "health" => "GET /api/dashboard/health",
        "activity" => "GET /api/dashboard/activity",
        _ => "GET /api/dashboard",
    }
}

fn dashboard_panel_browser_route(section: &str) -> &'static str {
    match section {
        "loads" => "/dashboard?section=load-console",
        "tasks" => "/dashboard?section=my-work",
        "health" => "/dashboard?section=operational-health",
        "alert-rules" => "/dashboard?section=alert-rules",
        "forecast" => "/dashboard?section=forecast",
        _ => "/dashboard",
    }
}

fn dashboard_panel_freshness_permission_hidden(section: &str, user: &AuthUser) -> bool {
    section == "health" && !has_permission(user, DASHBOARD_ADMIN_PERMISSION)
}

fn dashboard_panel_freshness_as_of(
    section: &str,
    response: &DashboardResponse,
) -> Option<DateTime<Utc>> {
    match section {
        "summary" => response.summary.last_refreshed_at,
        "loads" => response.loads.iter().map(|load| load.updated_at).max(),
        "exceptions" => response
            .exceptions
            .iter()
            .filter_map(|item| item.updated_at)
            .max(),
        "tasks" => response
            .tasks
            .iter()
            .filter_map(|item| item.updated_at)
            .max(),
        "health" => response
            .health
            .iter()
            .filter_map(|item| item.last_checked_at)
            .max(),
        "activity" => response.activity.iter().map(|item| item.occurred_at).max(),
        "alert-rules" => response
            .alert_rules
            .iter()
            .map(|item| item.next_run_at)
            .min(),
        "forecast" => Some(Utc::now()),
        _ => None,
    }
}

fn dashboard_panel_freshness_is_stale(section: &str, age_seconds: Option<i64>) -> bool {
    let Some(age_seconds) = age_seconds else {
        return false;
    };
    let threshold = match section {
        "summary" => 60,
        "activity" => 120,
        "health" => 90,
        "forecast" => 300,
        _ => 600,
    };
    age_seconds > threshold
}

fn dashboard_panel_freshness_message(state: &str) -> &'static str {
    match state {
        "permission-hidden" => "Permission hidden",
        "failed" => "Refresh failed",
        "degraded" => "Degraded",
        "stale" => "Stale",
        "cached" => "Cached",
        _ => "Live",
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

    response.latest_action_outcomes = dashboard_attach_action_outcomes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await?;
    response.pinned_critical_work = dashboard_attach_pins(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await?;
    response.manager_notes = dashboard_attach_manager_notes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await?;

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

fn validate_dashboard_pin_request(request: &DashboardPinRequest) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    if !matches!(record_kind, "load" | "task" | "exception") {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;
    if request.reason.trim().len() < 8 {
        return Err("invalid_dashboard_pin");
    }
    if !dashboard_required_email_is_valid(&request.owner_email) {
        return Err("invalid_dashboard_pin_owner");
    }
    if request.audit_reference.trim().len() < 4 {
        return Err("invalid_dashboard_pin_audit_reference");
    }
    if let Some(expires_at) = request.expires_at {
        if expires_at <= Utc::now() {
            return Err("invalid_dashboard_pin_expiration");
        }
    }
    Ok(())
}

fn validate_dashboard_correction_request(
    request: &DashboardCorrectionRequest,
) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    if !matches!(record_kind, "load" | "task" | "exception") {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;

    let action = dashboard_correction_action_token(&request.action)
        .ok_or("invalid_dashboard_correction_action")?;
    let correction_kind = dashboard_correction_kind_token(&request.correction_kind)
        .ok_or("invalid_dashboard_correction_kind")?;
    if !dashboard_correction_action_is_reversible(action, correction_kind) {
        return Err("dashboard_correction_irreversible_action");
    }

    let reason = request.reason.trim();
    let audit_reference = request.audit_reference.trim();
    if !(12..=1_000).contains(&reason.len()) || dashboard_action_outcome_leaks_raw_details(reason) {
        return Err("invalid_dashboard_correction");
    }
    if !(4..=160).contains(&audit_reference.len())
        || dashboard_action_outcome_leaks_raw_details(audit_reference)
    {
        return Err("invalid_dashboard_correction_audit_reference");
    }
    if let Some(value) = request.replacement_value.as_deref() {
        let value = value.trim();
        if value.len() > 240 || dashboard_action_outcome_leaks_raw_details(value) {
            return Err("invalid_dashboard_correction");
        }
    }
    if request.selected_record_ids.len() > 250 {
        return Err("invalid_dashboard_correction");
    }
    for selected_id in &request.selected_record_ids {
        dashboard_record_uuid(selected_id).map_err(|_| "invalid_dashboard_record_id")?;
    }

    Ok(())
}

fn dashboard_correction_action_token(action: &str) -> Option<&'static str> {
    match action
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-")
        .as_str()
    {
        "assign" | "assignment" => Some("assign"),
        "status" | "status-update" => Some("status"),
        "pin" | "pinned-critical-work" => Some("pin"),
        "escalate" | "escalation" | "escalation-note" => Some("escalate"),
        "manager-note" | "manager-notes" => Some("manager-note"),
        "bulk" | "bulk-action" => Some("bulk"),
        "push-loadboard" | "loadboard-push" | "stloads-push" => Some("push-loadboard"),
        _ => None,
    }
}

fn dashboard_correction_kind_token(kind: &str) -> Option<&'static str> {
    match kind.trim().to_ascii_lowercase().replace('_', "-").as_str() {
        "reversal" | "reverse" => Some("reversal"),
        "correction" | "correct" => Some("correction"),
        "compensating-action" | "compensating" => Some("compensating_action"),
        _ => None,
    }
}

fn dashboard_correction_action_is_reversible(action: &str, correction_kind: &str) -> bool {
    let action = dashboard_correction_action_token(action).unwrap_or(action);
    let correction_kind =
        dashboard_correction_kind_token(correction_kind).unwrap_or(correction_kind);
    match action {
        "assign" | "status" | "pin" | "escalate" | "manager-note" | "bulk" => {
            matches!(
                correction_kind,
                "reversal" | "correction" | "compensating_action"
            )
        }
        "push-loadboard" => correction_kind == "compensating_action",
        _ => false,
    }
}

fn dashboard_correction_outcome_message(request: &DashboardCorrectionRequest) -> String {
    if dashboard_correction_action_token(&request.action) == Some("push-loadboard") {
        "Compensating action recorded".to_string()
    } else {
        "Correction recorded".to_string()
    }
}

fn validate_dashboard_root_cause_request(
    request: &DashboardRootCauseRequest,
) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    if record_kind != "exception" {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;
    if dashboard_exception_root_cause_token(&request.root_cause).is_none() {
        return Err("invalid_dashboard_root_cause");
    }
    let reason = request.reason.trim();
    let audit_reference = request.audit_reference.trim();
    if reason.len() < 8
        || reason.len() > 1_000
        || audit_reference.len() < 4
        || audit_reference.len() > 160
    {
        return Err("invalid_dashboard_root_cause");
    }
    Ok(())
}

fn validate_dashboard_manager_note_request(
    request: &DashboardManagerNoteRequest,
) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    if !matches!(record_kind, "load" | "task" | "exception") {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;
    let body = request.body.trim();
    if !(12..=2_000).contains(&body.len()) || dashboard_action_outcome_leaks_raw_details(body) {
        return Err("invalid_dashboard_manager_note");
    }
    if request.visibility.trim() != "internal" {
        return Err("invalid_dashboard_manager_note_visibility");
    }
    if request.audit_reference.trim().len() < 4 || request.audit_reference.trim().len() > 160 {
        return Err("invalid_dashboard_manager_note_audit_reference");
    }
    Ok(())
}

fn validate_dashboard_manager_note_update_request(
    request: &DashboardManagerNoteUpdateRequest,
    redact: bool,
) -> Result<(), &'static str> {
    let audit_reference = request.audit_reference.trim();
    if audit_reference.len() < 4 || audit_reference.len() > 160 {
        return Err("invalid_dashboard_manager_note_audit_reference");
    }
    if redact {
        let reason = request
            .redaction_reason
            .as_deref()
            .map(str::trim)
            .unwrap_or_default();
        if !(8..=1_000).contains(&reason.len()) {
            return Err("invalid_dashboard_manager_note_redaction");
        }
        return Ok(());
    }
    let body = request.body.as_deref().map(str::trim).unwrap_or_default();
    if !(12..=2_000).contains(&body.len()) || dashboard_action_outcome_leaks_raw_details(body) {
        return Err("invalid_dashboard_manager_note");
    }
    Ok(())
}

fn dashboard_exception_root_cause_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "carrier" => Some("carrier"),
        "customer" => Some("customer"),
        "facility" => Some("facility"),
        "document" | "documents" => Some("document"),
        "edi" => Some("edi"),
        "tracking" => Some("tracking"),
        "billing" | "accounting" => Some("billing"),
        "internal_owner" | "internal" | "owner" => Some("internal_owner"),
        "integration" => Some("integration"),
        "compliance" => Some("compliance"),
        "unknown" => Some("unknown"),
        _ => None,
    }
}

fn dashboard_exception_root_cause(
    exception_type: &str,
    source_record_kind: &str,
    status: &str,
) -> &'static str {
    let text = format!(
        "{} {} {}",
        exception_type.trim(),
        source_record_kind.trim(),
        status.trim()
    )
    .to_ascii_lowercase();
    if text.contains("carrier") || text.contains("driver") {
        "carrier"
    } else if text.contains("customer") || text.contains("shipper") || text.contains("consignee") {
        "customer"
    } else if text.contains("facility")
        || text.contains("warehouse")
        || text.contains("dock")
        || text.contains("appointment")
    {
        "facility"
    } else if text.contains("document") || text.contains("pod") || text.contains("bol") {
        "document"
    } else if text.contains("edi") || text.contains("tender") {
        "edi"
    } else if text.contains("tracking") || text.contains("check-in") || text.contains("location") {
        "tracking"
    } else if text.contains("billing") || text.contains("invoice") || text.contains("payment") {
        "billing"
    } else if text.contains("owner") || text.contains("dispatch") || text.contains("internal") {
        "internal_owner"
    } else if text.contains("integration") || text.contains("api") || text.contains("sync") {
        "integration"
    } else if text.contains("compliance") || text.contains("hold") || text.contains("policy") {
        "compliance"
    } else {
        "unknown"
    }
}

fn validate_dashboard_escalation_request(
    request: &DashboardEscalationRequest,
) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    if !matches!(record_kind, "load" | "task" | "exception") {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;

    let escalation_type = request.escalation_type.trim();
    let reason = request.reason.trim();
    let manager = request.target_manager_email.trim();
    let severity = dashboard_escalation_severity(request.severity.as_str());
    let audit_reference = request.audit_reference.trim();

    if escalation_type.is_empty()
        || escalation_type.len() > 80
        || reason.len() < 12
        || reason.len() > 1_000
        || !dashboard_required_email_is_valid(manager)
        || severity.is_none()
        || request.due_at <= Utc::now()
        || audit_reference.is_empty()
        || audit_reference.len() > 160
        || !dashboard_optional_email_is_valid(request.current_owner_email.as_deref())
    {
        return Err("invalid_dashboard_escalation");
    }

    Ok(())
}

fn validate_dashboard_shift_handoff_request(
    request: &DashboardShiftHandoffRequest,
) -> Result<(), &'static str> {
    let Some(record_kind) = dashboard_action_record_kind(&request.record_kind) else {
        return Err("invalid_dashboard_record_kind");
    };
    if !matches!(record_kind, "load" | "task" | "exception") {
        return Err("invalid_dashboard_record_kind");
    }
    dashboard_record_uuid(&request.record_id).map_err(|_| "invalid_dashboard_record_id")?;

    let has_risk_context = !request.blockers.is_empty()
        || !request.stale_work.is_empty()
        || !request.owner_changes.is_empty()
        || !request.open_exceptions.is_empty()
        || !request.failed_integrations.is_empty();
    if !dashboard_required_email_is_valid(&request.next_shift_owner_email)
        || !request.unresolved_risk_acceptance
        || !request.manager_signoff
        || request.notes.trim().len() < 12
        || request.notes.trim().len() > 1_000
        || !has_risk_context
        || !dashboard_shift_handoff_values_are_safe(&request.blockers)
        || !dashboard_shift_handoff_values_are_safe(&request.stale_work)
        || !dashboard_shift_handoff_values_are_safe(&request.owner_changes)
        || !dashboard_shift_handoff_values_are_safe(&request.open_exceptions)
        || !dashboard_shift_handoff_values_are_safe(&request.failed_integrations)
    {
        return Err("invalid_dashboard_shift_handoff");
    }

    Ok(())
}

fn dashboard_shift_handoff_values_are_safe(values: &[String]) -> bool {
    values.len() <= 25
        && values
            .iter()
            .all(|value| !value.trim().is_empty() && value.trim().len() <= 160)
}

fn validate_dashboard_alert_rule_request(
    request: &DashboardAlertRuleRequest,
) -> Result<(), &'static str> {
    if dashboard_alert_rule_type(request.rule_type.as_str()).is_none() {
        return Err("invalid_dashboard_alert_rule_type");
    }
    let name = request.name.trim();
    let scope = request.scope.trim();
    let schedule = request.schedule.trim();
    let target = request.notification_target.trim();
    if name.len() < 3
        || name.len() > 120
        || !matches!(scope, "company" | "my_work" | "owner")
        || request.threshold < 1
        || request.threshold > 100_000
        || !matches!(schedule, "hourly" | "daily" | "shift")
        || !dashboard_required_email_is_valid(target)
        || request.next_run_at <= Utc::now()
    {
        return Err("invalid_dashboard_alert_rule");
    }
    Ok(())
}

fn dashboard_alert_rule_type(rule_type: &str) -> Option<&'static str> {
    match rule_type.trim() {
        "unassigned_count" => Some("unassigned_count"),
        "late_risk" => Some("late_risk"),
        "document_missing" => Some("document_missing"),
        "edi_failed" => Some("edi_failed"),
        "tracking_stale" => Some("tracking_stale"),
        "billing_ready" => Some("billing_ready"),
        "failed_loadboard_push" => Some("failed_loadboard_push"),
        "owner_overload" => Some("owner_overload"),
        "row_aging" | "stale_row_age" => Some("row_aging"),
        "exception_root_cause" | "root_cause" => Some("exception_root_cause"),
        _ => None,
    }
}

fn dashboard_alert_rule_route_target(rule_type: &str) -> &'static str {
    match rule_type {
        "unassigned_count" | "owner_overload" => "/dashboard?section=my-work",
        "late_risk" | "document_missing" | "edi_failed" => "/dashboard?section=exceptions",
        "exception_root_cause" => "/dashboard?section=exceptions&root_cause=unknown",
        "tracking_stale" | "failed_loadboard_push" => "/dashboard?section=loads",
        "row_aging" => "/dashboard?aging=stale",
        "billing_ready" => "/dashboard?section=loads&view=billing-ready",
        _ => "/dashboard",
    }
}

fn dashboard_alert_rule_required_permission(rule_type: &str) -> &'static str {
    match rule_type {
        "document_missing" => SEARCH_DOCUMENTS,
        "tracking_stale" | "failed_loadboard_push" | "late_risk" => SEARCH_LOADS,
        "billing_ready" => SEARCH_ACCOUNTING,
        "edi_failed"
        | "owner_overload"
        | "unassigned_count"
        | "row_aging"
        | "exception_root_cause" => DASHBOARD_ADMIN_PERMISSION,
        _ => SEARCH_READ,
    }
}

fn dashboard_alert_rule_result_is_visible_to_user(rule_type: &str, user: &AuthUser) -> bool {
    has_permission(user, dashboard_alert_rule_required_permission(rule_type))
}

fn dashboard_alert_rule_result_for_user(
    mut rule: DashboardAlertRule,
    user: &AuthUser,
) -> DashboardAlertRule {
    if !dashboard_alert_rule_result_is_visible_to_user(&rule.rule_type, user) {
        rule.result_count = None;
        rule.result_state = "restricted".to_string();
        rule.route_target.clear();
        rule.restricted = true;
    }
    rule
}

fn dashboard_escalation_severity(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "medium" | "normal" => Some("medium"),
        "high" => Some("high"),
        "critical" | "urgent" | "p0" => Some("critical"),
        _ => None,
    }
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
            route: "GET /api/dashboard/alert-rules",
            permission: SEARCH_READ,
            purpose: "view alert rules",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/forecast",
            permission: SEARCH_READ,
            purpose: "near-term forecast",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/alert-rules",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "create alert rule",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/alert-rules/evaluate",
            permission: SEARCH_READ,
            purpose: "evaluate alert rule",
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
            route: "POST /api/dashboard/actions/pin",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "pin critical Dashboard work",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/correction",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "Dashboard correction or compensating action",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/root-cause",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "correct exception root cause",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/escalate",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "manager escalation",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/shift-handoff",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "shift handoff",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/actions/push-loadboard",
            permission: SEARCH_LOADS,
            purpose: "push eligible load to STLoads",
        },
        DashboardPermissionPolicyRoute {
            route: "GET /api/dashboard/manager-notes",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "list internal manager notes",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/manager-notes",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "create internal manager note",
        },
        DashboardPermissionPolicyRoute {
            route: "PATCH /api/dashboard/manager-notes/:note_id",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "edit internal manager note",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/manager-notes/:note_id/redact",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "redact internal manager note",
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
            route: "POST /api/dashboard/bulk/review",
            permission: SEARCH_LOADS,
            purpose: "bulk load safety preview",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/bulk/review",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "bulk assignment or task/exception safety preview",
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
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/export/review",
            permission: DASHBOARD_EXPORT_PERMISSION,
            purpose: "export review",
        },
        DashboardPermissionPolicyRoute {
            route: "POST /api/dashboard/export/review",
            permission: DASHBOARD_ADMIN_PERMISSION,
            purpose: "admin export review",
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
        "pin" if matches!(record_kind, "load" | "task" | "exception") => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
        "root-cause" if record_kind == "exception" => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
        "manager-note" if matches!(record_kind, "load" | "task" | "exception") => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
        "correction" if matches!(record_kind, "load" | "task" | "exception") => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
        "escalate" if matches!(record_kind, "load" | "task" | "exception") => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
        "shift-handoff" if matches!(record_kind, "load" | "task" | "exception") => {
            has_permission(user, DASHBOARD_ADMIN_PERMISSION)
        }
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

async fn dashboard_attach_refreshed_record(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    record_kind: &str,
    record_id: Uuid,
    response: &mut DashboardResponse,
) {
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
        "task" => {
            if let Some(task) = dashboard_task_record(db, company_name, user, record_id)
                .await
                .ok()
                .flatten()
            {
                response.tasks.push(task);
            }
        }
        _ => {}
    }
    dashboard_attach_response_manager_notes(db, company_name, response).await;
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

async fn dashboard_bulk_preview_from_db(
    db: &PgPool,
    company_name: &str,
    _user: &AuthUser,
    record_kind: &str,
    request: &DashboardBulkRequest,
) -> Result<DashboardBulkPreview, sqlx::Error> {
    let (record_ids, skipped) =
        dashboard_bulk_record_ids(&request.record_ids).map_err(|_| sqlx::Error::RowNotFound)?;
    let records =
        dashboard_bulk_preview_records(db, company_name, record_kind, &record_ids).await?;
    let existing_ids = records
        .iter()
        .map(|record| record.id)
        .collect::<HashSet<_>>();
    let missing_count = record_ids
        .iter()
        .filter(|record_id| !existing_ids.contains(record_id))
        .count();
    let mut blocked = 0;
    let mut stale = 0;
    let mut already_complete = 0;
    let mut rows = Vec::new();
    let target_status = request.status.as_deref().map(str::trim);
    let cutoff = Utc::now() - Duration::hours(24);

    for record in &records {
        let status = record.status.as_deref().unwrap_or_default();
        let state = if dashboard_bulk_record_already_complete(request, status) {
            already_complete += 1;
            "already_complete"
        } else if record_kind == "task"
            && request.action.trim() == "status"
            && target_status
                .map(|target| !dashboard_task_transition_allowed(status, target))
                .unwrap_or(false)
        {
            blocked += 1;
            "blocked"
        } else if record
            .updated_at
            .map(|updated| updated < cutoff)
            .unwrap_or(false)
        {
            stale += 1;
            "stale"
        } else {
            "affected"
        };
        rows.push(DashboardBulkPreviewRow {
            record_id: record.id.to_string(),
            state: state.to_string(),
            reason: dashboard_bulk_preview_reason(state, request).to_string(),
        });
    }

    for record_id in record_ids
        .iter()
        .filter(|record_id| !existing_ids.contains(record_id))
    {
        rows.push(DashboardBulkPreviewRow {
            record_id: record_id.to_string(),
            state: "error_prone".to_string(),
            reason: "record_not_found".to_string(),
        });
    }
    for duplicate in 0..skipped {
        rows.push(DashboardBulkPreviewRow {
            record_id: format!("duplicate-{duplicate}"),
            state: "skipped".to_string(),
            reason: "duplicate_selection".to_string(),
        });
    }

    Ok(dashboard_bulk_preview_for_request(
        record_kind,
        request,
        records.len().saturating_sub(blocked + already_complete),
        skipped,
        blocked,
        stale,
        0,
        already_complete,
        missing_count,
    )
    .with_rows(rows))
}

async fn dashboard_bulk_preview_records(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_ids: &[Uuid],
) -> Result<Vec<DashboardBulkPreviewRecord>, sqlx::Error> {
    match record_kind {
        "load" => {
            sqlx::query_as::<_, DashboardBulkPreviewRecord>(
                r#"
                select id, status, updated_at
                from loads
                where company_name = $1
                  and id = any($2)
                "#,
            )
            .bind(company_name)
            .bind(record_ids.to_vec())
            .fetch_all(db)
            .await
        }
        "task" | "exception" => {
            let entity_guard = if record_kind == "exception" {
                " and entity_type in ('load', 'exception', 'health')"
            } else {
                ""
            };
            let sql = format!(
                r#"
                select id, status, updated_at
                from tasks
                where company_name = $1
                  and id = any($2)
                  {entity_guard}
                "#
            );
            sqlx::query_as::<_, DashboardBulkPreviewRecord>(&sql)
                .bind(company_name)
                .bind(record_ids.to_vec())
                .fetch_all(db)
                .await
        }
        _ => Ok(Vec::new()),
    }
}

fn dashboard_bulk_preview_for_request(
    record_kind: &str,
    request: &DashboardBulkRequest,
    affected: usize,
    skipped: usize,
    blocked: usize,
    stale: usize,
    permission_denied: usize,
    already_complete: usize,
    error_prone: usize,
) -> DashboardBulkPreview {
    let mut reasons = Vec::new();
    if dashboard_bulk_action_is_risky(request) {
        reasons.push("risky_action".to_string());
    }
    if blocked > 0 {
        reasons.push("blocked_records".to_string());
    }
    if stale > 0 {
        reasons.push("stale_records".to_string());
    }
    if permission_denied > 0 {
        reasons.push("permission_denied_records".to_string());
    }
    if error_prone > 0 {
        reasons.push("error_prone_records".to_string());
    }
    if already_complete > 0 {
        reasons.push("already_complete_records".to_string());
    }

    let requires_confirmation = dashboard_bulk_requires_confirmation(&reasons);
    DashboardBulkPreview {
        action: request.action.trim().to_string(),
        record_kind: record_kind.to_string(),
        affected,
        skipped,
        blocked,
        stale,
        permission_denied,
        already_complete,
        error_prone,
        requires_confirmation,
        reasons,
        rows: Vec::new(),
    }
}

impl DashboardBulkPreview {
    fn with_rows(mut self, rows: Vec<DashboardBulkPreviewRow>) -> Self {
        self.rows = rows;
        self
    }
}

fn dashboard_bulk_requires_confirmation(reasons: &[String]) -> bool {
    !reasons.is_empty()
}

fn dashboard_bulk_request_is_confirmed(request: &DashboardBulkRequest) -> bool {
    request.confirmed.unwrap_or(false)
}

fn dashboard_bulk_action_is_risky(request: &DashboardBulkRequest) -> bool {
    matches!(
        request.action.trim(),
        "status" | "assign" | "push-loadboard" | "escalate" | "archive"
    )
}

fn dashboard_bulk_record_already_complete(request: &DashboardBulkRequest, status: &str) -> bool {
    let normalized = status.trim().to_ascii_lowercase();
    request
        .status
        .as_deref()
        .map(str::trim)
        .filter(|target| !target.is_empty())
        .map(|target| normalized == target.to_ascii_lowercase())
        .unwrap_or(false)
        || matches!(
            normalized.as_str(),
            "completed" | "complete" | "done" | "closed" | "cancelled" | "canceled" | "archived"
        )
}

fn dashboard_bulk_preview_reason(state: &str, request: &DashboardBulkRequest) -> &'static str {
    match state {
        "already_complete" => "already_complete",
        "blocked" if request.action.trim() == "status" => "invalid_transition",
        "blocked" => "blocked",
        "stale" => "stale_record",
        "affected" => "ready",
        _ => "review_required",
    }
}

fn dashboard_export_section(section: Option<&str>) -> Option<&'static str> {
    match section.unwrap_or("loads").trim() {
        "" | "loads" | "load" | "load-console" | "load_console" => Some("loads"),
        "exceptions" | "exception" => Some("exceptions"),
        "tasks" | "task" | "my-work" | "my_work" => Some("tasks"),
        "forecast" | "near-term-forecast" | "near_term_forecast" => Some("forecast"),
        _ => None,
    }
}

fn dashboard_has_export_permission(user: &AuthUser) -> bool {
    has_permission(user, DASHBOARD_EXPORT_PERMISSION)
        || has_permission(user, DASHBOARD_ADMIN_PERMISSION)
}

async fn dashboard_export_review_row_count(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    section: &str,
    query: &DashboardExportQuery,
) -> Result<usize, sqlx::Error> {
    let export = match section {
        "loads" | "load-console" => {
            let spec = normalize_dashboard_loads_query(DashboardLoadsQuery {
                section: None,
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
            })
            .map_err(|_| sqlx::Error::RowNotFound)?;
            dashboard_loads(db, company_name, &spec).await?.0.len()
        }
        "exceptions" => {
            let spec = normalize_dashboard_exceptions_query(DashboardExceptionsQuery {
                q: query.q.clone(),
                exception: query.exception.clone(),
                root_cause: query.root_cause.clone(),
                status: query.status.clone(),
                owner: query.owner.clone(),
                limit: Some(DASHBOARD_EXPORT_MAX_ROWS.to_string()),
                cursor: Some("0".to_string()),
            })
            .map_err(|_| sqlx::Error::RowNotFound)?;
            dashboard_exceptions(db, company_name, &spec).await?.0.len()
        }
        "tasks" => {
            let spec = normalize_dashboard_tasks_query(DashboardTasksQuery {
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
                team: query.team.clone(),
                created: query.created.clone(),
                created_from: query.created_from.clone(),
                created_to: query.created_to.clone(),
                customer: query.customer.clone(),
                carrier: query.carrier.clone(),
                watcher: query.watcher.clone(),
                blocker: query.blocker.clone(),
                format: query.format.clone(),
                sla: query.sla.clone(),
                escalation: query.escalation.clone(),
                sort: query.sort.clone(),
                limit: Some(DASHBOARD_EXPORT_MAX_ROWS.to_string()),
                cursor: Some("0".to_string()),
            })
            .map_err(|_| sqlx::Error::RowNotFound)?;
            dashboard_tasks(db, company_name, user, &spec)
                .await?
                .0
                .len()
        }
        "forecast" => dashboard_forecast(db, company_name, user).await?.len(),
        _ => 0,
    };
    Ok(export)
}

fn dashboard_export_review_for_query(
    section: &str,
    query: &DashboardExportQuery,
    row_count: usize,
    freshness_state: Option<&str>,
) -> DashboardExportReview {
    let filters = dashboard_export_review_filters(query);
    let permission_restrictions = dashboard_export_permission_restrictions(query, section);
    let redaction_state = if permission_restrictions.is_empty() {
        "none"
    } else {
        "restricted"
    };
    let selected_row_count = query.selected_count.unwrap_or(0);
    let mut reasons = Vec::new();
    if filters.is_empty() && selected_row_count == 0 {
        reasons.push("broad_export".to_string());
    }
    if !permission_restrictions.is_empty() {
        reasons.push("restricted_export".to_string());
    }
    if matches!(
        freshness_state,
        Some("stale") | Some("failed") | Some("degraded")
    ) {
        reasons.push("stale_data".to_string());
    }
    if row_count >= DASHBOARD_EXPORT_MAX_ROWS as usize {
        reasons.push("high_row_count".to_string());
    }
    let requires_confirmation = dashboard_export_review_requires_confirmation(&reasons);
    DashboardExportReview {
        section: section.to_string(),
        row_count,
        selected_row_count,
        filters,
        role_mode: query.role_mode.clone(),
        redaction_state: redaction_state.to_string(),
        freshness_state: freshness_state.map(str::to_string),
        format: normalize_dashboard_export_format(query.format.as_deref())
            .unwrap_or(DashboardExportFormat::Csv)
            .as_str()
            .to_string(),
        permission_restrictions,
        requires_confirmation,
        reasons,
    }
}

fn dashboard_export_review_filters(query: &DashboardExportQuery) -> Vec<String> {
    [
        ("q", query.q.as_deref()),
        ("status", query.status.as_deref()),
        ("customer", query.customer.as_deref()),
        ("carrier", query.carrier.as_deref()),
        ("owner", query.owner.as_deref()),
        ("exception", query.exception.as_deref()),
        ("view", query.view.as_deref()),
        ("priority", query.priority.as_deref()),
        ("queue", query.queue.as_deref()),
        ("due", query.due.as_deref()),
        ("type", query.r#type.as_deref()),
        ("source", query.source.as_deref()),
        ("related_type", query.related_type.as_deref()),
        ("related", query.related.as_deref()),
        ("team", query.team.as_deref()),
        ("created", query.created.as_deref()),
        ("created_from", query.created_from.as_deref()),
        ("created_to", query.created_to.as_deref()),
        ("watcher", query.watcher.as_deref()),
        ("blocker", query.blocker.as_deref()),
        ("format", query.format.as_deref()),
        ("sla", query.sla.as_deref()),
        ("escalation", query.escalation.as_deref()),
    ]
    .into_iter()
    .filter_map(|(key, value)| {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("{key}={value}"))
    })
    .collect()
}

fn dashboard_export_permission_restrictions(
    query: &DashboardExportQuery,
    section: &str,
) -> Vec<String> {
    let mut restrictions = Vec::new();
    if section == "forecast" {
        restrictions.extend([
            SEARCH_LOADS.to_string(),
            SEARCH_DOCUMENTS.to_string(),
            SEARCH_ACCOUNTING.to_string(),
            DASHBOARD_ADMIN_PERMISSION.to_string(),
        ]);
    }
    if query.r#type.as_deref().and_then(dashboard_task_type_token) == Some("billing_review")
        || query
            .queue
            .as_deref()
            .map(|value| value.contains("billing"))
            .unwrap_or(false)
    {
        restrictions.push(SEARCH_ACCOUNTING.to_string());
    }
    if query.r#type.as_deref().and_then(dashboard_task_type_token) == Some("document_request") {
        restrictions.push(SEARCH_DOCUMENTS.to_string());
    }
    restrictions.sort();
    restrictions.dedup();
    restrictions
}

fn dashboard_export_review_is_confirmed(query: &DashboardExportQuery) -> bool {
    query.confirmed.unwrap_or(false)
}

fn dashboard_export_review_requires_confirmation(reasons: &[String]) -> bool {
    !reasons.is_empty()
}

fn dashboard_export_review_freshness(section: &str) -> Option<&'static str> {
    match section {
        "forecast" => Some("live"),
        "tasks" | "loads" | "exceptions" => Some("live"),
        _ => None,
    }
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

#[derive(Clone, Copy, Debug)]
struct DashboardActionOutcomeInsert<'a> {
    record_kind: Option<&'a str>,
    record_id: Option<Uuid>,
    action: &'a str,
    result: &'a str,
    affected: i64,
    skipped: i64,
    failed: i64,
    reason: &'a str,
    correlation_id: Option<&'a str>,
}

async fn dashboard_store_action_outcome(
    db: &PgPool,
    user: &AuthUser,
    company_name: &str,
    outcome: DashboardActionOutcomeInsert<'_>,
) {
    if dashboard_action_outcome_leaks_raw_details(outcome.reason)
        || outcome
            .correlation_id
            .map(dashboard_action_outcome_leaks_raw_details)
            .unwrap_or(false)
    {
        return;
    }
    let _ = sqlx::query(
        r#"
        insert into dashboard_action_outcomes (
            id,
            company_name,
            source_record_kind,
            source_record_id,
            action,
            actor_user_id,
            actor_email,
            result,
            affected_count,
            skipped_count,
            failed_count,
            reason,
            correlation_id,
            audit_reference
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(outcome.record_kind)
    .bind(outcome.record_id)
    .bind(outcome.action)
    .bind(user.id)
    .bind(user.email.as_str())
    .bind(outcome.result)
    .bind(outcome.affected as i32)
    .bind(outcome.skipped as i32)
    .bind(outcome.failed as i32)
    .bind(outcome.reason)
    .bind(outcome.correlation_id)
    .bind(DASHBOARD_ACTION_OUTCOME_AUDIT_REFERENCE)
    .execute(db)
    .await;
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
        "selected_mode": preferences.selected_mode,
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

fn dashboard_escalation_audit_filters(
    request: &DashboardEscalationRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": "escalate",
        "record_kind": record_kind,
        "record_id": request.record_id,
        "escalation_type": request.escalation_type,
        "severity": dashboard_escalation_severity(&request.severity).unwrap_or("medium"),
        "target_manager_email": request.target_manager_email,
        "current_owner_email": request.current_owner_email,
        "due_at": request.due_at,
        "audit_reference": request.audit_reference,
    })
}

fn dashboard_pin_audit_filters(
    request: &DashboardPinRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": "pin",
        "record_kind": record_kind,
        "record_id": request.record_id,
        "owner_email": request.owner_email,
        "has_expiration": request.expires_at.is_some(),
        "audit_reference": request.audit_reference,
    })
}

fn dashboard_correction_audit_filters(
    request: &DashboardCorrectionRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": dashboard_correction_action_token(&request.action).unwrap_or("unknown"),
        "record_kind": record_kind,
        "record_id": request.record_id,
        "correction_kind": dashboard_correction_kind_token(&request.correction_kind).unwrap_or("unknown"),
        "reason": request.reason.trim(),
        "audit_reference": request.audit_reference.trim(),
        "replacement_value_present": request
            .replacement_value
            .as_deref()
            .map(str::trim)
            .is_some_and(|value| !value.is_empty()),
        "selected_record_count": request.selected_record_ids.len(),
    })
}

fn dashboard_root_cause_audit_filters(
    request: &DashboardRootCauseRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": "root-cause",
        "record_kind": record_kind,
        "record_id": request.record_id,
        "root_cause": dashboard_exception_root_cause_token(&request.root_cause).unwrap_or("unknown"),
        "audit_reference": request.audit_reference,
    })
}

fn dashboard_manager_note_audit_filters(
    request: &DashboardManagerNoteRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": "manager-note",
        "record_kind": record_kind,
        "record_id": request.record_id,
        "visibility": "internal",
        "body_length": request.body.trim().len(),
        "audit_reference": request.audit_reference,
    })
}

fn dashboard_manager_note_update_audit_filters(
    note: &DashboardManagerNote,
    request: &DashboardManagerNoteUpdateRequest,
    redact: bool,
) -> serde_json::Value {
    serde_json::json!({
        "action": if redact { "manager-note-redact" } else { "manager-note-edit" },
        "record_kind": note.source_record_kind,
        "record_id": note.source_record_id,
        "note_id": note.note_id,
        "redacted": redact,
        "audit_reference": request.audit_reference,
    })
}

fn dashboard_shift_handoff_audit_filters(
    request: &DashboardShiftHandoffRequest,
    record_kind: &str,
) -> serde_json::Value {
    serde_json::json!({
        "action": "shift-handoff",
        "record_kind": record_kind,
        "record_id": request.record_id,
        "next_shift_owner_email": request.next_shift_owner_email,
        "handoff_at": request.handoff_at,
        "unresolved_risk_acceptance": request.unresolved_risk_acceptance,
        "manager_signoff": request.manager_signoff,
        "blocker_count": request.blockers.len(),
        "stale_work_count": request.stale_work.len(),
        "owner_change_count": request.owner_changes.len(),
        "open_exception_count": request.open_exceptions.len(),
        "failed_integration_count": request.failed_integrations.len(),
    })
}

fn dashboard_alert_rule_audit_filters(rule: &DashboardAlertRule) -> serde_json::Value {
    serde_json::json!({
        "action": "alert-rule",
        "rule_id": rule.id,
        "rule_type": rule.rule_type,
        "scope": rule.scope,
        "threshold": rule.threshold,
        "schedule": rule.schedule,
        "notification_target": rule.notification_target,
        "last_run_at": rule.last_run_at,
        "next_run_at": rule.next_run_at,
        "result_state": rule.result_state,
        "restricted": rule.restricted,
    })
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

fn dashboard_bulk_review_audit_filters(
    request: &DashboardBulkRequest,
    record_kind: &str,
    preview: Option<&DashboardBulkPreview>,
) -> serde_json::Value {
    let mut filters = dashboard_bulk_audit_filters(request, record_kind);
    if let Some(object) = filters.as_object_mut() {
        object.insert(
            "confirmed".to_string(),
            serde_json::Value::Bool(dashboard_bulk_request_is_confirmed(request)),
        );
        object.insert(
            "requires_confirmation".to_string(),
            serde_json::Value::Bool(
                preview
                    .map(|preview| preview.requires_confirmation)
                    .unwrap_or_else(|| dashboard_bulk_action_is_risky(request)),
            ),
        );
        if let Some(preview) = preview {
            object.insert(
                "affected".to_string(),
                serde_json::Value::Number((preview.affected as u64).into()),
            );
            object.insert(
                "skipped".to_string(),
                serde_json::Value::Number((preview.skipped as u64).into()),
            );
            object.insert(
                "blocked".to_string(),
                serde_json::Value::Number((preview.blocked as u64).into()),
            );
            object.insert(
                "stale".to_string(),
                serde_json::Value::Number((preview.stale as u64).into()),
            );
            object.insert(
                "permission_denied".to_string(),
                serde_json::Value::Number((preview.permission_denied as u64).into()),
            );
            object.insert(
                "already_complete".to_string(),
                serde_json::Value::Number((preview.already_complete as u64).into()),
            );
            object.insert(
                "error_prone".to_string(),
                serde_json::Value::Number((preview.error_prone as u64).into()),
            );
            object.insert(
                "reasons".to_string(),
                serde_json::Value::Array(
                    preview
                        .reasons
                        .iter()
                        .map(|reason| serde_json::Value::String(reason.clone()))
                        .collect(),
                ),
            );
        }
    }
    filters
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

async fn dashboard_export_review_audit(
    db: &PgPool,
    user: &AuthUser,
    query: &DashboardExportQuery,
    operation: &str,
    result_count: usize,
    started: Instant,
    correlation_id: &str,
    success: bool,
) {
    let scope = dashboard_export_section(query.section.as_deref()).unwrap_or("invalid");
    let filters = dashboard_export_review_audit_filters(query, result_count);
    let event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            query.q.as_deref(),
            &format!("dashboard_export_review:{scope}"),
            filters,
            result_count,
            started.elapsed().as_millis(),
        )
    } else {
        SearchAuditEvent::rejected(
            Some(user.id),
            query.q.as_deref(),
            &format!("dashboard_export_review:{scope}"),
            filters,
            started.elapsed().as_millis(),
        )
    }
    .for_company(Some(dashboard_company_scope(user).unwrap_or_default()))
    .with_route("POST /api/dashboard/export/review")
    .with_operation(operation)
    .with_source("saber_tms")
    .with_correlation_id(Some(correlation_id));

    let _ = write_search_audit(db, event).await;
}

fn dashboard_export_review_audit_filters(
    query: &DashboardExportQuery,
    result_count: usize,
) -> serde_json::Value {
    let mut filters = if dashboard_export_section(query.section.as_deref()) == Some("tasks") {
        dashboard_task_export_audit_filters(query, result_count)
    } else {
        dashboard_export_audit_filters(query, result_count)
    };

    if let Some(object) = filters.as_object_mut() {
        object.insert(
            "selected_row_count".to_string(),
            serde_json::Value::Number((query.selected_count.unwrap_or(0) as u64).into()),
        );
        object.insert(
            "role_mode".to_string(),
            query
                .role_mode
                .as_deref()
                .map(|value| serde_json::Value::String(value.to_string()))
                .unwrap_or(serde_json::Value::Null),
        );
        object.insert(
            "redaction_state".to_string(),
            serde_json::Value::String(
                if dashboard_export_permission_restrictions(
                    query,
                    dashboard_export_section(query.section.as_deref()).unwrap_or("invalid"),
                )
                .is_empty()
                {
                    "none"
                } else {
                    "restricted"
                }
                .to_string(),
            ),
        );
        object.insert(
            "confirmed".to_string(),
            serde_json::Value::Bool(dashboard_export_review_is_confirmed(query)),
        );
        if let Some(decision) = query.decision.as_deref() {
            object.insert(
                "decision".to_string(),
                serde_json::Value::String(decision.to_string()),
            );
        }
    }
    filters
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
        ("team", query.team.as_deref()),
        ("created", query.created.as_deref()),
        ("created_from", query.created_from.as_deref()),
        ("created_to", query.created_to.as_deref()),
        ("watcher", query.watcher.as_deref()),
        ("blocker", query.blocker.as_deref()),
        ("format", query.format.as_deref()),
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
        ("team", query.team.as_deref()),
        ("created", query.created.as_deref()),
        ("created_from", query.created_from.as_deref()),
        ("created_to", query.created_to.as_deref()),
        ("customer", query.customer.as_deref()),
        ("carrier", query.carrier.as_deref()),
        ("watcher", query.watcher.as_deref()),
        ("blocker", query.blocker.as_deref()),
        ("format", query.format.as_deref()),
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
            "csv_route_context".to_string(),
            serde_json::Value::String(DASHBOARD_TASK_EXPORT_CSV_ROUTE_CONTEXT.to_string()),
        );
        object.insert(
            "excel_route_context".to_string(),
            serde_json::Value::String(DASHBOARD_TASK_EXPORT_EXCEL_ROUTE_CONTEXT.to_string()),
        );
        object.insert(
            "format_operation".to_string(),
            serde_json::Value::String(
                match query.format.as_deref() {
                    Some("excel") | Some("xlsx") => "task_export_excel",
                    _ => "task_export_csv",
                }
                .to_string(),
            ),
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
    let mut csv = dashboard_export_freshness_metadata("loads", "live");
    csv.push_str(
        "id,load,status,customer,origin,destination,pickup,delivery,carrier,owner,updated,age_seconds,age_state,route\n",
    );

    for load in loads {
        let (age_seconds, age_state) = dashboard_export_row_aging(
            &load.status,
            load.owner.as_deref(),
            load.updated_at,
            load.delivery_at.or(load.pickup_at),
        );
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
                dashboard_csv_cell(&age_seconds.to_string()),
                dashboard_csv_cell(age_state),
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
    let mut csv = dashboard_export_freshness_metadata("exceptions", "live");
    csv.push_str(
        "id,type,severity,root_cause,source_kind,source_id,owner,status,updated,age_seconds,age_state,route\n",
    );

    for exception in exceptions {
        let (age_seconds, age_state) = exception
            .updated_at
            .map(|updated_at| {
                dashboard_export_row_aging(
                    &exception.status,
                    exception.owner.as_deref(),
                    updated_at,
                    None,
                )
            })
            .unwrap_or((0, "unknown"));
        csv.push_str(
            &[
                dashboard_csv_cell(&exception.id),
                dashboard_csv_cell(&exception.exception_type),
                dashboard_csv_cell(&exception.severity),
                dashboard_csv_cell(exception.root_cause.as_deref().unwrap_or("unknown")),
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
                dashboard_csv_cell(&age_seconds.to_string()),
                dashboard_csv_cell(age_state),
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
    let mut chunks = vec![
        dashboard_export_freshness_metadata("tasks", "live"),
        dashboard_task_export_metadata(query, count),
    ];
    chunks.extend(dashboard_tasks_export_csv_chunks(tasks));
    Ok(DashboardCsvExport::new(
        chunks,
        count,
        "saber-dashboard-tasks.csv",
    ))
}

async fn dashboard_forecast_export_csv(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
) -> Result<DashboardCsvExport, sqlx::Error> {
    let forecast = dashboard_forecast(db, company_name, user).await?;
    let count = forecast.len();
    let freshness_state = dashboard_forecast_summary_state(&forecast).unwrap_or("live");
    let mut csv = dashboard_export_freshness_metadata("forecast", freshness_state);
    csv.push_str("operating_window,window_start,window_end,window_hours,pickups,deliveries,billing_packets,tenders,document_deadlines,tracking_checkins,customer_escalations,overnight_handoffs,risk,stale_source,restricted,route\n");
    for panel in forecast {
        csv.push_str(
            &[
                dashboard_csv_cell(panel.operating_window.as_deref().unwrap_or_default()),
                dashboard_csv_cell(
                    &panel
                        .window_start_at
                        .map(|value| value.to_rfc3339())
                        .unwrap_or_default(),
                ),
                dashboard_csv_cell(
                    &panel
                        .window_end_at
                        .map(|value| value.to_rfc3339())
                        .unwrap_or_default(),
                ),
                dashboard_csv_cell(&panel.window_hours.to_string()),
                dashboard_csv_cell(&panel.pickup_count.to_string()),
                dashboard_csv_cell(&panel.delivery_count.to_string()),
                dashboard_csv_cell(&panel.billing_packets.to_string()),
                dashboard_csv_cell(&panel.tenders.to_string()),
                dashboard_csv_cell(&panel.document_deadlines.to_string()),
                dashboard_csv_cell(&panel.tracking_checkins.to_string()),
                dashboard_csv_cell(&panel.customer_escalations.to_string()),
                dashboard_csv_cell(&panel.overnight_handoffs.to_string()),
                dashboard_csv_cell(&panel.risk_state),
                dashboard_csv_cell(&panel.stale_source.to_string()),
                dashboard_csv_cell(&panel.restricted.to_string()),
                dashboard_csv_cell(&panel.route_target),
            ]
            .join(","),
        );
        csv.push('\n');
    }
    Ok(DashboardCsvExport::single(
        csv,
        count,
        "saber-dashboard-forecast.csv",
    ))
}

fn dashboard_export_freshness_metadata(section: &str, freshness_state: &str) -> String {
    format!(
        "# section={},freshness_state={}\n",
        dashboard_csv_cell(section),
        dashboard_csv_cell(freshness_state)
    )
}

fn dashboard_task_export_metadata(query: &DashboardTasksQuerySpec, row_count: usize) -> String {
    let applied_filters = dashboard_task_export_applied_filters(query);
    let _metadata_keys = DASHBOARD_TASK_EXPORT_METADATA_KEYS;
    format!(
        "# generated_at={},format={},row_count={},redaction=restricted_fields_excluded,applied_filters={}\n",
        dashboard_csv_cell(&Utc::now().to_rfc3339()),
        dashboard_csv_cell(query.export_format.as_str()),
        row_count,
        dashboard_csv_cell(&applied_filters.join("; "))
    )
}

fn dashboard_task_export_applied_filters(query: &DashboardTasksQuerySpec) -> Vec<String> {
    let mut filters = Vec::new();
    for (label, value) in [
        ("q", query.query_pattern.as_deref()),
        ("status", query.status_pattern.as_deref()),
        ("owner", query.owner_pattern.as_deref()),
        ("team", query.team_pattern.as_deref()),
        ("priority", query.priority_pattern.as_deref()),
        ("queue", query.queue_pattern.as_deref()),
        ("due", query.due_filter.as_deref()),
        ("type", query.task_type_pattern.as_deref()),
        ("source", query.source_pattern.as_deref()),
        ("related_type", query.related_type_pattern.as_deref()),
        ("related", query.related_pattern.as_deref()),
        ("customer", query.customer_pattern.as_deref()),
        ("carrier", query.carrier_pattern.as_deref()),
        ("watcher", query.watcher_pattern.as_deref()),
        ("blocker", query.blocker_filter.as_deref()),
        ("created", query.created_filter.as_deref()),
        ("sla", query.sla_filter.as_deref()),
        ("escalation", query.escalation_filter.as_deref()),
    ] {
        if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
            filters.push(format!("{label}={value}"));
        }
    }
    if let Some(value) = query.created_from {
        filters.push(format!("created_from={}", value.to_rfc3339()));
    }
    if let Some(value) = query.created_to {
        filters.push(format!("created_to={}", value.to_rfc3339()));
    }
    filters
}

fn dashboard_export_row_aging(
    status: &str,
    owner: Option<&str>,
    since: DateTime<Utc>,
    due_at: Option<DateTime<Utc>>,
) -> (i64, &'static str) {
    let now = Utc::now();
    let age_seconds = (now - since).num_seconds().max(0);
    let normalized = status.trim().to_ascii_lowercase().replace('_', "-");
    let owner_blank = owner.map(str::trim).unwrap_or_default().is_empty();
    let state = if due_at.map(|due| due < now).unwrap_or(false) {
        "overdue"
    } else if owner_blank {
        "unassigned"
    } else if normalized.contains("waiting") || normalized.contains("external") {
        "waiting"
    } else if normalized.contains("blocked") || normalized.contains("hold") {
        "blocked"
    } else if normalized.contains("stale") || age_seconds >= 24 * 60 * 60 {
        "stale"
    } else {
        "open"
    };
    (age_seconds, state)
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
            dashboard_csv_cell(
                task.escalation
                    .as_ref()
                    .map(|escalation| escalation.state.as_str())
                    .unwrap_or_default(),
            ),
            {
                let (age_seconds, _) = dashboard_export_row_aging(
                    task.sla_state.as_deref().unwrap_or(&task.status),
                    task.owner.as_deref(),
                    task.updated_at.or(task.due_at).unwrap_or_else(Utc::now),
                    task.due_at,
                );
                dashboard_csv_cell(&age_seconds.to_string())
            },
            {
                let (_, age_state) = dashboard_export_row_aging(
                    task.sla_state.as_deref().unwrap_or(&task.status),
                    task.owner.as_deref(),
                    task.updated_at.or(task.due_at).unwrap_or_else(Utc::now),
                    task.due_at,
                );
                dashboard_csv_cell(age_state)
            },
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

fn dashboard_streaming_excel_response(chunks: Vec<String>, filename: &str) -> Response {
    let disposition = format!(
        "attachment; filename=\"{}\"",
        dashboard_safe_export_filename(filename)
    );
    let disposition = HeaderValue::from_str(&disposition).unwrap_or_else(|_| {
        HeaderValue::from_static("attachment; filename=\"saber-dashboard-export.xlsx\"")
    });
    let csv_stream = stream::iter(
        chunks
            .into_iter()
            .map(|chunk| Ok::<Bytes, Infallible>(Bytes::from(chunk))),
    );
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
    );
    headers.insert(header::CONTENT_DISPOSITION, disposition);

    (headers, Body::from_stream(csv_stream)).into_response()
}

fn dashboard_export_content_type(format: DashboardExportFormat) -> &'static str {
    match format {
        DashboardExportFormat::Csv => "text/csv; charset=utf-8",
        DashboardExportFormat::Excel => {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        }
    }
}

fn dashboard_export_filename_for_format(filename: &str, format: DashboardExportFormat) -> String {
    match format {
        DashboardExportFormat::Csv => filename.to_string(),
        DashboardExportFormat::Excel => filename.trim_end_matches(".csv").to_string() + ".xlsx",
    }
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
    if (safe.ends_with(".csv") && safe.len() > ".csv".len())
        || (safe.ends_with(".xlsx") && safe.len() > ".xlsx".len())
    {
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

async fn dashboard_alert_rules(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
) -> Result<Vec<DashboardAlertRule>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DashboardAlertRuleRow>(
        r#"
        select id,
               name,
               rule_type,
               owner_email,
               scope,
               threshold,
               schedule,
               notification_target,
               last_run_at,
               next_run_at,
               result_count,
               result_state,
               route_target,
               false as restricted
        from dashboard_alert_rules
        where company_name = $1
        order by next_run_at asc, created_at asc
        limit 100
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(DashboardAlertRule::from)
        .map(|rule| dashboard_alert_rule_result_for_user(rule, user))
        .collect())
}

async fn dashboard_forecast(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
) -> Result<Vec<DashboardForecastPanel>, sqlx::Error> {
    let operating_windows = dashboard_operating_windows(Utc::now());
    let mut panels =
        Vec::with_capacity(dashboard_forecast_windows().len() + operating_windows.len());
    for window_hours in dashboard_forecast_windows() {
        let panel = dashboard_forecast_panel_for_window(db, company_name, window_hours).await?;
        panels.push(dashboard_forecast_panel_for_user(panel, user));
    }
    for window in operating_windows {
        let panel =
            dashboard_forecast_operating_panel_for_window(db, company_name, &window).await?;
        panels.push(dashboard_forecast_panel_for_user(panel, user));
    }
    Ok(panels)
}

fn dashboard_forecast_windows() -> [i64; 4] {
    [2, 4, 8, 24]
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardOperatingWindow {
    window_key: &'static str,
    window_start_at: DateTime<Utc>,
    window_end_at: DateTime<Utc>,
}

fn dashboard_operating_windows(now: DateTime<Utc>) -> [DashboardOperatingWindow; 3] {
    let today_start = now.date_naive().and_time(NaiveTime::MIN).and_utc();
    let tomorrow_start = today_start + Duration::days(1);
    let after_tomorrow_start = today_start + Duration::days(2);
    let overnight_start = today_start + Duration::hours(18);
    let overnight_end = tomorrow_start + Duration::hours(6);
    [
        DashboardOperatingWindow {
            window_key: "today",
            window_start_at: today_start,
            window_end_at: tomorrow_start,
        },
        DashboardOperatingWindow {
            window_key: "tomorrow",
            window_start_at: tomorrow_start,
            window_end_at: after_tomorrow_start,
        },
        DashboardOperatingWindow {
            window_key: "overnight",
            window_start_at: overnight_start,
            window_end_at: overnight_end,
        },
    ]
}

fn dashboard_apply_operating_window(
    panel: &mut DashboardForecastPanel,
    window: &DashboardOperatingWindow,
) {
    panel.operating_window = Some(window.window_key.to_string());
    panel.window_start_at = Some(window.window_start_at);
    panel.window_end_at = Some(window.window_end_at);
    panel.window_hours = ((window.window_end_at - window.window_start_at).num_hours()).max(1);
    panel.route_target = format!(
        "/dashboard?section=forecast&operating_window={}",
        window.window_key
    );
}

async fn dashboard_forecast_panel_for_window(
    db: &PgPool,
    company_name: &str,
    window_hours: i64,
) -> Result<DashboardForecastPanel, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardForecastPanelRow>(
        r#"
        with load_schedule as (
            select
                loads.id,
                loads.status,
                case
                    when coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at,
                loads.updated_at
            from loads
            left join lateral (
                select event_data, created_at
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
            ) load_events on true
            where loads.company_name = $1
              and loads.status not in ('delivered', 'cancelled')
        )
        select
            $2::bigint as window_hours,
            count(*) filter (
                where pickup_at between now() and now() + ($2::int * interval '1 hour')
            )::bigint as pickup_count,
            count(*) filter (
                where delivery_at between now() and now() + ($2::int * interval '1 hour')
            )::bigint as delivery_count,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at between now() and now() + ($2::int * interval '1 hour')
                  and (lower(coalesce(task_type, '')) like '%billing%' or lower(coalesce(queue, '')) like '%billing%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as billing_packets,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at between now() and now() + ($2::int * interval '1 hour')
                  and (lower(coalesce(source, '')) like '%tender%' or lower(title) like '%tender%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as tenders,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at between now() and now() + ($2::int * interval '1 hour')
                  and (lower(coalesce(task_type, '')) like '%document%' or lower(title) like '%document%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as document_deadlines,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at between now() and now() + ($2::int * interval '1 hour')
                  and (
                      lower(coalesce(task_type, '')) like '%tracking%'
                      or lower(coalesce(source, '')) like '%tracking%'
                      or lower(title) like '%tracking%'
                      or lower(title) like '%stale%'
                  )
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as tracking_checkins,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at between now() and now() + ($2::int * interval '1 hour')
                  and (lower(title) like '%customer escalation%' or lower(coalesce(queue, '')) like '%customer%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as customer_escalations,
            null::bigint as overnight_handoffs,
            (
                coalesce(max(updated_at), now()) < now() - interval '30 minutes'
            ) as stale_source
        from load_schedule
        "#,
    )
    .bind(company_name)
    .bind(window_hours)
    .fetch_one(db)
    .await?;

    let mut panel = DashboardForecastPanel::from(row);
    panel.risk_state = dashboard_forecast_risk_state(&panel).to_string();
    Ok(panel)
}

async fn dashboard_forecast_operating_panel_for_window(
    db: &PgPool,
    company_name: &str,
    window: &DashboardOperatingWindow,
) -> Result<DashboardForecastPanel, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardForecastPanelRow>(
        r#"
        with load_schedule as (
            select
                loads.id,
                loads.status,
                case
                    when coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at,
                loads.updated_at
            from loads
            left join lateral (
                select event_data, created_at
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
            ) load_events on true
            where loads.company_name = $1
              and loads.status not in ('delivered', 'cancelled')
        )
        select
            greatest(1, ceil(extract(epoch from ($3::timestamptz - $2::timestamptz)) / 3600.0))::bigint as window_hours,
            count(*) filter (where pickup_at >= $2 and pickup_at < $3)::bigint as pickup_count,
            count(*) filter (where delivery_at >= $2 and delivery_at < $3)::bigint as delivery_count,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at >= $2 and due_at < $3
                  and (lower(coalesce(task_type, '')) like '%billing%' or lower(coalesce(queue, '')) like '%billing%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as billing_packets,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at >= $2 and due_at < $3
                  and (lower(coalesce(source, '')) like '%tender%' or lower(title) like '%tender%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as tenders,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at >= $2 and due_at < $3
                  and (lower(coalesce(task_type, '')) like '%document%' or lower(title) like '%document%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as document_deadlines,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at >= $2 and due_at < $3
                  and (
                      lower(coalesce(task_type, '')) like '%tracking%'
                      or lower(coalesce(source, '')) like '%tracking%'
                      or lower(title) like '%tracking%'
                      or lower(title) like '%stale%'
                  )
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as tracking_checkins,
            (
                select count(*)::bigint
                from tasks
                where company_name = $1
                  and due_at >= $2 and due_at < $3
                  and (lower(title) like '%customer escalation%' or lower(coalesce(queue, '')) like '%customer%')
                  and coalesce(status, '') not in ('done', 'closed', 'cancelled')
            ) as customer_escalations,
            (
                select count(*)::bigint
                from dashboard_shift_handoffs
                where company_name = $1
                  and handoff_at >= $2 and handoff_at < $3
                  and (
                      jsonb_array_length(coalesce(open_exceptions, '[]'::jsonb)) > 0
                      or jsonb_array_length(coalesce(stale_work, '[]'::jsonb)) > 0
                      or jsonb_array_length(coalesce(failed_integrations, '[]'::jsonb)) > 0
                  )
            ) as overnight_handoffs,
            (coalesce(max(updated_at), now()) < now() - interval '30 minutes') as stale_source
        from load_schedule
        "#,
    )
    .bind(company_name)
    .bind(window.window_start_at)
    .bind(window.window_end_at)
    .fetch_one(db)
    .await?;

    let mut panel = DashboardForecastPanel::from(row);
    dashboard_apply_operating_window(&mut panel, window);
    panel.risk_state = dashboard_forecast_risk_state(&panel).to_string();
    Ok(panel)
}

fn dashboard_forecast_empty_panel(window_hours: i64) -> DashboardForecastPanel {
    DashboardForecastPanel {
        operating_window: None,
        window_start_at: None,
        window_end_at: None,
        window_hours,
        pickup_count: 0,
        delivery_count: 0,
        billing_packets: 0,
        tenders: 0,
        document_deadlines: 0,
        tracking_checkins: 0,
        customer_escalations: 0,
        overnight_handoffs: 0,
        risk_state: "clear".to_string(),
        stale_source: false,
        restricted: false,
        route_target: format!("/dashboard?forecast_window={window_hours}"),
    }
}

fn dashboard_forecast_panel_for_user(
    mut panel: DashboardForecastPanel,
    user: &AuthUser,
) -> DashboardForecastPanel {
    let mut restricted = false;
    if !has_permission(user, SEARCH_LOADS) {
        panel.pickup_count = 0;
        panel.delivery_count = 0;
        panel.tenders = 0;
        panel.tracking_checkins = 0;
        restricted = true;
    }
    if !has_permission(user, SEARCH_DOCUMENTS) {
        panel.document_deadlines = 0;
        restricted = true;
    }
    if !has_permission(user, SEARCH_ACCOUNTING) {
        panel.billing_packets = 0;
        restricted = true;
    }
    if !has_permission(user, DASHBOARD_ADMIN_PERMISSION) {
        panel.customer_escalations = 0;
        panel.overnight_handoffs = 0;
        restricted = true;
    }
    if restricted {
        panel.restricted = true;
        panel.risk_state = "restricted".to_string();
        panel.route_target.clear();
    }
    panel
}

fn dashboard_forecast_risk_state(panel: &DashboardForecastPanel) -> &'static str {
    if panel.stale_source {
        return "stale";
    }
    let total = panel.pickup_count
        + panel.delivery_count
        + panel.billing_packets
        + panel.tenders
        + panel.document_deadlines
        + panel.tracking_checkins
        + panel.customer_escalations
        + panel.overnight_handoffs;
    if panel.customer_escalations > 0
        || panel.overnight_handoffs > 0
        || panel.document_deadlines + panel.tracking_checkins >= 8
    {
        "high"
    } else if total >= 8 {
        "watch"
    } else {
        "clear"
    }
}

fn dashboard_forecast_summary_state(panels: &[DashboardForecastPanel]) -> Option<&'static str> {
    if panels.iter().any(|panel| panel.risk_state == "high") {
        Some("high")
    } else if panels.iter().any(|panel| panel.risk_state == "stale") {
        Some("stale")
    } else if panels.iter().any(|panel| panel.risk_state == "watch") {
        Some("watch")
    } else if panels.iter().any(|panel| panel.risk_state == "restricted") {
        Some("restricted")
    } else if panels.is_empty() {
        None
    } else {
        Some("clear")
    }
}

async fn dashboard_insert_alert_rule(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    request: &DashboardAlertRuleRequest,
) -> Result<DashboardAlertRule, sqlx::Error> {
    let rule_type = dashboard_alert_rule_type(&request.rule_type).unwrap_or("unassigned_count");
    let route_target = dashboard_alert_rule_route_target(rule_type);
    let row = sqlx::query_as::<_, DashboardAlertRuleRow>(
        r#"
        insert into dashboard_alert_rules (
            id,
            company_name,
            owner_user_id,
            owner_email,
            name,
            rule_type,
            scope,
            threshold,
            schedule,
            notification_target,
            next_run_at,
            result_state,
            route_target
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'pending', $12)
        returning id,
                  name,
                  rule_type,
                  owner_email,
                  scope,
                  threshold,
                  schedule,
                  notification_target,
                  last_run_at,
                  next_run_at,
                  result_count,
                  result_state,
                  route_target,
                  false as restricted
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(user.id)
    .bind(user.email.as_str())
    .bind(request.name.trim())
    .bind(rule_type)
    .bind(request.scope.trim())
    .bind(request.threshold)
    .bind(request.schedule.trim())
    .bind(request.notification_target.trim())
    .bind(request.next_run_at)
    .bind(route_target)
    .fetch_one(db)
    .await?;

    Ok(DashboardAlertRule::from(row))
}

async fn dashboard_evaluate_alert_rule(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    rule_id: Uuid,
) -> Result<Option<DashboardAlertRule>, sqlx::Error> {
    let Some(mut rule) = sqlx::query_as::<_, DashboardAlertRuleRow>(
        r#"
        select id,
               name,
               rule_type,
               owner_email,
               scope,
               threshold,
               schedule,
               notification_target,
               last_run_at,
               next_run_at,
               result_count,
               result_state,
               route_target,
               false as restricted
        from dashboard_alert_rules
        where company_name = $1
          and id = $2
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(rule_id)
    .fetch_optional(db)
    .await?
    .map(DashboardAlertRule::from) else {
        return Ok(None);
    };

    let count = dashboard_alert_rule_count(db, company_name, user, &rule).await?;
    rule.result_count = Some(count);
    rule.result_state = if count >= rule.threshold {
        "triggered".to_string()
    } else {
        "clear".to_string()
    };
    rule.last_run_at = Some(Utc::now());
    rule.next_run_at = dashboard_alert_rule_next_run(rule.schedule.as_str(), Utc::now());

    sqlx::query(
        r#"
        update dashboard_alert_rules
        set last_run_at = $3,
            next_run_at = $4,
            result_count = $5,
            result_state = $6,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(rule_id)
    .bind(rule.last_run_at)
    .bind(rule.next_run_at)
    .bind(rule.result_count)
    .bind(&rule.result_state)
    .execute(db)
    .await?;

    Ok(Some(rule))
}

async fn dashboard_alert_rule_count(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    rule: &DashboardAlertRule,
) -> Result<i64, sqlx::Error> {
    if !dashboard_alert_rule_result_is_visible_to_user(&rule.rule_type, user) {
        return Ok(0);
    }

    let sql = match rule.rule_type.as_str() {
        "unassigned_count" => {
            "select count(*) from tasks where company_name = $1 and assigned_user_id is null and coalesce(status, '') not in ('done', 'closed', 'cancelled')"
        }
        "late_risk" => {
            "select count(*) from tasks where company_name = $1 and entity_type in ('load', 'exception') and lower(title) like '%late%' and coalesce(status, '') not in ('done', 'closed', 'cancelled')"
        }
        "document_missing" => {
            "select count(*) from tasks where company_name = $1 and (lower(task_type) like '%document%' or lower(title) like '%document%') and coalesce(status, '') not in ('done', 'closed', 'cancelled')"
        }
        "edi_failed" => {
            "select count(*) from tasks where company_name = $1 and lower(source) like '%edi%' and (lower(title) like '%fail%' or lower(status) like '%fail%')"
        }
        "tracking_stale" => {
            "select count(*) from tasks where company_name = $1 and (lower(task_type) like '%tracking%' or lower(source) like '%tracking%' or lower(title) like '%stale%') and coalesce(status, '') not in ('done', 'closed', 'cancelled')"
        }
        "billing_ready" => {
            "select count(*) from tasks where company_name = $1 and (lower(task_type) like '%billing%' or lower(queue) like '%billing%') and lower(coalesce(status, '')) in ('ready', 'open')"
        }
        "failed_loadboard_push" => {
            "select count(*) from loads where company_name = $1 and (lower(coalesce(push_status, '')) in ('failed', 'error') or nullif(loadboard_sync_error, '') is not null)"
        }
        "owner_overload" => {
            "select coalesce(max(owner_count), 0)::bigint from (select count(*) as owner_count from tasks where company_name = $1 and assigned_user_id is not null and coalesce(status, '') not in ('done', 'closed', 'cancelled') group by assigned_user_id) owners"
        }
        _ => "select 0",
    };

    sqlx::query_scalar::<_, i64>(sql)
        .bind(company_name)
        .fetch_one(db)
        .await
}

fn dashboard_alert_rule_next_run(schedule: &str, now: DateTime<Utc>) -> DateTime<Utc> {
    match schedule {
        "daily" => now + Duration::days(1),
        "shift" => now + Duration::hours(8),
        _ => now + Duration::hours(1),
    }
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
            end as sla_state,
            null::text as escalation_type,
            null::text as escalation_severity,
            null::text as escalation_manager_email,
            null::timestamptz as escalation_due_at,
            null::text as escalation_reason,
            null::text as escalation_audit_reference,
            null::text as escalation_state,
            null::uuid as handoff_id,
            null::text as handoff_next_shift_owner_email,
            null::timestamptz as handoff_at,
            null::text as handoff_notes,
            null::bool as handoff_unresolved_risk_acceptance,
            null::bool as handoff_manager_signoff,
            null::jsonb as handoff_blockers,
            null::jsonb as handoff_stale_work,
            null::jsonb as handoff_owner_changes,
            null::jsonb as handoff_open_exceptions,
            null::jsonb as handoff_failed_integrations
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

async fn dashboard_insert_pin(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    owner_user_id: Uuid,
    user: &AuthUser,
    request: &DashboardPinRequest,
) -> Result<DashboardPinnedCriticalWork, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardPinnedCriticalWorkRow>(
        r#"
        insert into dashboard_pinned_critical_work (
            id,
            company_name,
            source_record_kind,
            source_record_id,
            reason,
            owner_user_id,
            owner_email,
            expires_at,
            audit_reference,
            created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        on conflict (company_name, source_record_kind, source_record_id)
            where removed_at is null
        do update set
            reason = excluded.reason,
            owner_user_id = excluded.owner_user_id,
            owner_email = excluded.owner_email,
            expires_at = excluded.expires_at,
            audit_reference = excluded.audit_reference,
            created_by_user_id = excluded.created_by_user_id,
            created_at = now(),
            removed_at = null,
            removed_by_user_id = null,
            remove_reason = null
        returning id,
                  source_record_kind,
                  source_record_id,
                  reason,
                  owner_email,
                  expires_at,
                  audit_reference,
                  created_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .bind(request.reason.trim())
    .bind(owner_user_id)
    .bind(request.owner_email.trim())
    .bind(request.expires_at)
    .bind(request.audit_reference.trim())
    .bind(user.id)
    .fetch_one(db)
    .await?;

    Ok(row.into())
}

async fn dashboard_insert_exception_root_cause(
    db: &PgPool,
    company_name: &str,
    exception_id: Uuid,
    user: &AuthUser,
    request: &DashboardRootCauseRequest,
) -> Result<String, sqlx::Error> {
    let root_cause = dashboard_exception_root_cause_token(&request.root_cause)
        .unwrap_or("unknown")
        .to_string();
    sqlx::query(
        r#"
        update dashboard_exception_root_causes
        set superseded_at = now()
        where company_name = $1
          and exception_id = $2
          and superseded_at is null
        "#,
    )
    .bind(company_name)
    .bind(exception_id)
    .execute(db)
    .await?;

    let row: (String,) = sqlx::query_as(
        r#"
        insert into dashboard_exception_root_causes (
            id,
            company_name,
            exception_id,
            root_cause,
            reason,
            audit_reference,
            created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        returning root_cause
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(exception_id)
    .bind(root_cause)
    .bind(request.reason.trim())
    .bind(request.audit_reference.trim())
    .bind(user.id)
    .fetch_one(db)
    .await?;

    Ok(row.0)
}

#[derive(Debug, FromRow)]
struct DashboardPinnedCriticalWorkRow {
    id: Uuid,
    source_record_kind: String,
    source_record_id: Uuid,
    reason: String,
    owner_email: String,
    expires_at: Option<DateTime<Utc>>,
    audit_reference: String,
    created_at: DateTime<Utc>,
}

impl From<DashboardPinnedCriticalWorkRow> for DashboardPinnedCriticalWork {
    fn from(row: DashboardPinnedCriticalWorkRow) -> Self {
        Self {
            pin_id: row.id.to_string(),
            source_record_kind: row.source_record_kind,
            source_record_id: row.source_record_id.to_string(),
            reason: row.reason,
            owner: row.owner_email,
            expires_at: row.expires_at,
            audit_reference: row.audit_reference,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardManagerNoteRow {
    id: Uuid,
    source_record_kind: String,
    source_record_id: Uuid,
    body: String,
    author_email: String,
    visibility: String,
    redacted: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    audit_reference: String,
}

impl From<DashboardManagerNoteRow> for DashboardManagerNote {
    fn from(row: DashboardManagerNoteRow) -> Self {
        Self {
            note_id: row.id.to_string(),
            source_record_kind: row.source_record_kind,
            source_record_id: row.source_record_id.to_string(),
            body: row.body,
            author_email: row.author_email,
            visibility: row.visibility,
            redacted: row.redacted,
            created_at: row.created_at,
            updated_at: row.updated_at,
            audit_reference: row.audit_reference,
        }
    }
}

async fn dashboard_active_company_manager_notes(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<DashboardManagerNote>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DashboardManagerNoteRow>(
        r#"
        select id,
               source_record_kind,
               source_record_id,
               case when redacted then '[redacted]' else body end as body,
               author_email,
               visibility,
               redacted,
               created_at,
               updated_at,
               audit_reference
        from dashboard_manager_notes
        where company_name = $1
          and visibility = 'internal'
        order by updated_at desc, created_at desc
        limit 250
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(DashboardManagerNote::from).collect())
}

async fn dashboard_manager_notes_for_record(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
) -> Result<Vec<DashboardManagerNote>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DashboardManagerNoteRow>(
        r#"
        select id,
               source_record_kind,
               source_record_id,
               case when redacted then '[redacted]' else body end as body,
               author_email,
               visibility,
               redacted,
               created_at,
               updated_at,
               audit_reference
        from dashboard_manager_notes
        where company_name = $1
          and source_record_kind = $2
          and source_record_id = $3
          and visibility = 'internal'
        order by updated_at desc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(DashboardManagerNote::from).collect())
}

async fn dashboard_manager_note_by_id(
    db: &PgPool,
    company_name: &str,
    note_id: Uuid,
) -> Result<Option<DashboardManagerNote>, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardManagerNoteRow>(
        r#"
        select id,
               source_record_kind,
               source_record_id,
               case when redacted then '[redacted]' else body end as body,
               author_email,
               visibility,
               redacted,
               created_at,
               updated_at,
               audit_reference
        from dashboard_manager_notes
        where company_name = $1
          and id = $2
          and visibility = 'internal'
        "#,
    )
    .bind(company_name)
    .bind(note_id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(DashboardManagerNote::from))
}

async fn dashboard_insert_manager_note(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    user: &AuthUser,
    request: &DashboardManagerNoteRequest,
) -> Result<DashboardManagerNote, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardManagerNoteRow>(
        r#"
        insert into dashboard_manager_notes (
            id,
            company_name,
            source_record_kind,
            source_record_id,
            body,
            author_user_id,
            author_email,
            visibility,
            audit_reference
        )
        values ($1, $2, $3, $4, $5, $6, $7, 'internal', $8)
        returning id,
                  source_record_kind,
                  source_record_id,
                  body,
                  author_email,
                  visibility,
                  redacted,
                  created_at,
                  updated_at,
                  audit_reference
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .bind(request.body.trim())
    .bind(user.id)
    .bind(user.email.as_str())
    .bind(request.audit_reference.trim())
    .fetch_one(db)
    .await?;
    Ok(row.into())
}

async fn dashboard_update_manager_note(
    db: &PgPool,
    company_name: &str,
    note_id: Uuid,
    user: &AuthUser,
    request: &DashboardManagerNoteUpdateRequest,
) -> Result<DashboardManagerNote, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardManagerNoteRow>(
        r#"
        update dashboard_manager_notes
        set body = $3,
            edited_by_user_id = $4,
            audit_reference = $5,
            updated_at = now()
        where company_name = $1
          and id = $2
          and redacted = false
        returning id,
                  source_record_kind,
                  source_record_id,
                  body,
                  author_email,
                  visibility,
                  redacted,
                  created_at,
                  updated_at,
                  audit_reference
        "#,
    )
    .bind(company_name)
    .bind(note_id)
    .bind(request.body.as_deref().unwrap_or_default().trim())
    .bind(user.id)
    .bind(request.audit_reference.trim())
    .fetch_one(db)
    .await?;
    Ok(row.into())
}

async fn dashboard_redact_manager_note(
    db: &PgPool,
    company_name: &str,
    note_id: Uuid,
    user: &AuthUser,
    request: &DashboardManagerNoteUpdateRequest,
) -> Result<DashboardManagerNote, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardManagerNoteRow>(
        r#"
        update dashboard_manager_notes
        set body = '[redacted]',
            redacted = true,
            redaction_reason = $3,
            redacted_by_user_id = $4,
            audit_reference = $5,
            updated_at = now()
        where company_name = $1
          and id = $2
        returning id,
                  source_record_kind,
                  source_record_id,
                  body,
                  author_email,
                  visibility,
                  redacted,
                  created_at,
                  updated_at,
                  audit_reference
        "#,
    )
    .bind(company_name)
    .bind(note_id)
    .bind(
        request
            .redaction_reason
            .as_deref()
            .unwrap_or_default()
            .trim(),
    )
    .bind(user.id)
    .bind(request.audit_reference.trim())
    .fetch_one(db)
    .await?;
    Ok(row.into())
}

async fn dashboard_open_escalation_exists(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    escalation_type: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from dashboard_escalations
            where company_name = $1
              and source_record_kind = $2
              and source_record_id = $3
              and lower(escalation_type) = lower($4)
              and resolved_at is null
        )
        "#,
    )
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .bind(escalation_type.trim())
    .fetch_one(db)
    .await
}

async fn dashboard_insert_escalation(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    target_manager_id: Uuid,
    request: &DashboardEscalationRequest,
) -> Result<DashboardEscalation, sqlx::Error> {
    let severity = dashboard_escalation_severity(&request.severity).unwrap_or("medium");
    let row = sqlx::query_as::<_, DashboardEscalationRow>(
        r#"
        insert into dashboard_escalations (
            id,
            company_name,
            source_record_kind,
            source_record_id,
            escalation_type,
            reason,
            target_manager_user_id,
            target_manager_email,
            severity,
            due_at,
            current_owner_email,
            audit_reference,
            state
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'open')
        returning
            escalation_type,
            severity,
            target_manager_email,
            due_at,
            reason,
            audit_reference,
            state
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .bind(request.escalation_type.trim())
    .bind(request.reason.trim())
    .bind(target_manager_id)
    .bind(request.target_manager_email.trim())
    .bind(severity)
    .bind(request.due_at)
    .bind(request.current_owner_email.as_deref().map(str::trim))
    .bind(request.audit_reference.trim())
    .fetch_one(db)
    .await?;

    Ok(row.into())
}

fn dashboard_escalation_activity(
    user: &AuthUser,
    record_kind: &str,
    record_id: Uuid,
    request: &DashboardEscalationRequest,
) -> DashboardActivity {
    DashboardActivity {
        id: Uuid::new_v4().to_string(),
        activity_type: "escalation".to_string(),
        actor: Some(user.email.clone()),
        source_record_id: Some(record_id.to_string()),
        source_record_kind: Some(record_kind.to_string()),
        message: format!(
            "Escalated {} to {}",
            request.escalation_type.trim(),
            request.target_manager_email.trim()
        ),
        occurred_at: Utc::now(),
        route_target: Some(route_for_record(record_kind, &record_id.to_string())),
    }
}

async fn dashboard_insert_shift_handoff(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: Uuid,
    next_shift_owner_id: Uuid,
    request: &DashboardShiftHandoffRequest,
) -> Result<DashboardShiftHandoff, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardShiftHandoffRow>(
        r#"
        insert into dashboard_shift_handoffs (
            id,
            company_name,
            source_record_kind,
            source_record_id,
            next_shift_owner_user_id,
            next_shift_owner_email,
            handoff_at,
            notes,
            unresolved_risk_acceptance,
            manager_signoff,
            blockers,
            stale_work,
            owner_changes,
            open_exceptions,
            failed_integrations
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        returning
            id as handoff_id,
            next_shift_owner_email,
            handoff_at,
            notes,
            unresolved_risk_acceptance,
            manager_signoff,
            blockers,
            stale_work,
            owner_changes,
            open_exceptions,
            failed_integrations
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .bind(next_shift_owner_id)
    .bind(request.next_shift_owner_email.trim())
    .bind(request.handoff_at)
    .bind(request.notes.trim())
    .bind(request.unresolved_risk_acceptance)
    .bind(request.manager_signoff)
    .bind(serde_json::json!(request.blockers))
    .bind(serde_json::json!(request.stale_work))
    .bind(serde_json::json!(request.owner_changes))
    .bind(serde_json::json!(request.open_exceptions))
    .bind(serde_json::json!(request.failed_integrations))
    .fetch_one(db)
    .await?;

    Ok(row.into())
}

fn dashboard_shift_handoff_activity(
    user: &AuthUser,
    record_kind: &str,
    record_id: Uuid,
    request: &DashboardShiftHandoffRequest,
) -> DashboardActivity {
    DashboardActivity {
        id: Uuid::new_v4().to_string(),
        activity_type: "shift_handoff".to_string(),
        actor: Some(user.email.clone()),
        source_record_id: Some(record_id.to_string()),
        source_record_kind: Some(record_kind.to_string()),
        message: format!("Shift handoff to {}", request.next_shift_owner_email.trim()),
        occurred_at: request.handoff_at,
        route_target: Some(route_for_record(record_kind, &record_id.to_string())),
    }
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
    company_name: &str,
    load_id: Uuid,
    actor: &AuthUser,
) -> Result<(), sqlx::Error> {
    let event_data = dashboard_stloads_push_event_data(db, company_name, load_id, actor).await?;
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, 'stloads_push_queued', $3, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(actor.id)
    .bind(event_data)
    .execute(db)
    .await?;

    Ok(())
}

async fn dashboard_stloads_push_event_data(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
    actor: &AuthUser,
) -> Result<serde_json::Value, sqlx::Error> {
    let row = sqlx::query_as::<_, DashboardStloadsPostingRow>(
        r#"
        select
            loads.load_number,
            coalesce(starter_settings.primary_contact_name, load_owner.display_name, $3) as broker_contact_name,
            coalesce(starter_settings.primary_contact_email, load_owner.email, $4) as broker_contact_email,
            starter_settings.primary_contact_phone as broker_contact_phone
        from loads
        left join starter_tms_company_settings starter_settings
            on starter_settings.company_name = loads.company_name
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
        where loads.id = $1 and loads.company_name = $2
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(actor.display_name.trim())
    .bind(actor.email.trim())
    .fetch_one(db)
    .await?;

    let bid_number = dashboard_stloads_bid_number(&row.load_number);
    let broker_contact_name =
        dashboard_stloads_public_text(row.broker_contact_name.as_deref(), 120)
            .unwrap_or_else(|| "Brokerage team".to_string());
    let broker_contact_email = dashboard_stloads_public_email(row.broker_contact_email.as_deref())
        .unwrap_or_else(|| actor.email.trim().to_string());
    let broker_contact_phone =
        dashboard_stloads_public_text(row.broker_contact_phone.as_deref(), 40);

    Ok(serde_json::json!({
        "push_status": "queued",
        "loadboard_source_id": "stloads",
        "bid_number": bid_number.clone(),
        "posting_reference": bid_number,
        "broker_contact": {
            "name": broker_contact_name,
            "email": broker_contact_email,
            "phone": broker_contact_phone
        },
        "carrier_workflow_state": "broker_review_required",
        "broker_acceptance_required": true,
        "carrier_verification_required": true,
        "factoring_setup_required": true,
        "auto_award_allowed": false,
        "carrier_assignment_route": "PATCH /api/loadboard/loads/:id/carrier-assignment",
        "rate_confirmation_route": "POST /api/loadboard/loads/:id/rate-confirmation",
        "route": "POST /api/loadboard/stloads/push",
        "queued_by": "dashboard"
    }))
}

#[derive(Debug, FromRow)]
struct DashboardStloadsPostingRow {
    load_number: String,
    broker_contact_name: Option<String>,
    broker_contact_email: Option<String>,
    broker_contact_phone: Option<String>,
}

fn dashboard_stloads_bid_number(load_number: &str) -> String {
    let load_number =
        dashboard_stloads_public_text(Some(load_number), 64).unwrap_or_else(|| "load".to_string());
    format!("BID-{load_number}")
}

fn dashboard_stloads_public_email(value: Option<&str>) -> Option<String> {
    let value = dashboard_stloads_public_text(value, 254)?;
    let (local, domain) = value.split_once('@')?;
    if local.trim().is_empty() || domain.trim().is_empty() || domain.contains(' ') {
        return None;
    }
    Some(value)
}

fn dashboard_stloads_public_text(value: Option<&str>, max_len: usize) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter(|value| {
            value.len() <= max_len && !dashboard_action_outcome_leaks_raw_details(value)
        })
        .map(str::to_string)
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
        forecast_risk_count: 0,
        forecast_risk_state: None,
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
            loadboard_event.sync_error as loadboard_sync_error,
            escalation_event.escalation_type,
            escalation_event.severity as escalation_severity,
            escalation_event.target_manager_email as escalation_manager_email,
            escalation_event.due_at as escalation_due_at,
            escalation_event.reason as escalation_reason,
            escalation_event.audit_reference as escalation_audit_reference,
            escalation_event.state as escalation_state,
            handoff_event.handoff_id,
            handoff_event.next_shift_owner_email as handoff_next_shift_owner_email,
            handoff_event.handoff_at,
            handoff_event.notes as handoff_notes,
            handoff_event.unresolved_risk_acceptance as handoff_unresolved_risk_acceptance,
            handoff_event.manager_signoff as handoff_manager_signoff,
            handoff_event.blockers as handoff_blockers,
            handoff_event.stale_work as handoff_stale_work,
            handoff_event.owner_changes as handoff_owner_changes,
            handoff_event.open_exceptions as handoff_open_exceptions,
            handoff_event.failed_integrations as handoff_failed_integrations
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
        left join lateral (
            select
                dashboard_escalations.escalation_type,
                dashboard_escalations.severity,
                dashboard_escalations.target_manager_email,
                dashboard_escalations.due_at,
                dashboard_escalations.reason,
                dashboard_escalations.audit_reference,
                dashboard_escalations.state
            from dashboard_escalations
            where dashboard_escalations.company_name = loads.company_name
              and dashboard_escalations.source_record_kind = 'load'
              and dashboard_escalations.source_record_id = loads.id
              and dashboard_escalations.resolved_at is null
            order by dashboard_escalations.created_at desc
            limit 1
        ) escalation_event on true
        left join lateral (
            select
                dashboard_shift_handoffs.id as handoff_id,
                dashboard_shift_handoffs.next_shift_owner_email,
                dashboard_shift_handoffs.handoff_at,
                dashboard_shift_handoffs.notes,
                dashboard_shift_handoffs.unresolved_risk_acceptance,
                dashboard_shift_handoffs.manager_signoff,
                dashboard_shift_handoffs.blockers,
                dashboard_shift_handoffs.stale_work,
                dashboard_shift_handoffs.owner_changes,
                dashboard_shift_handoffs.open_exceptions,
                dashboard_shift_handoffs.failed_integrations
            from dashboard_shift_handoffs
            where dashboard_shift_handoffs.company_name = loads.company_name
              and dashboard_shift_handoffs.source_record_kind = 'load'
              and dashboard_shift_handoffs.source_record_id = loads.id
            order by dashboard_shift_handoffs.handoff_at desc, dashboard_shift_handoffs.created_at desc
            limit 1
        ) handoff_event on true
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
            loadboard_event.sync_error as loadboard_sync_error,
            escalation_event.escalation_type,
            escalation_event.severity as escalation_severity,
            escalation_event.target_manager_email as escalation_manager_email,
            escalation_event.due_at as escalation_due_at,
            escalation_event.reason as escalation_reason,
            escalation_event.audit_reference as escalation_audit_reference,
            escalation_event.state as escalation_state,
            handoff_event.handoff_id,
            handoff_event.next_shift_owner_email as handoff_next_shift_owner_email,
            handoff_event.handoff_at,
            handoff_event.notes as handoff_notes,
            handoff_event.unresolved_risk_acceptance as handoff_unresolved_risk_acceptance,
            handoff_event.manager_signoff as handoff_manager_signoff,
            handoff_event.blockers as handoff_blockers,
            handoff_event.stale_work as handoff_stale_work,
            handoff_event.owner_changes as handoff_owner_changes,
            handoff_event.open_exceptions as handoff_open_exceptions,
            handoff_event.failed_integrations as handoff_failed_integrations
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
        left join lateral (
            select
                dashboard_escalations.escalation_type,
                dashboard_escalations.severity,
                dashboard_escalations.target_manager_email,
                dashboard_escalations.due_at,
                dashboard_escalations.reason,
                dashboard_escalations.audit_reference,
                dashboard_escalations.state
            from dashboard_escalations
            where dashboard_escalations.company_name = loads.company_name
              and dashboard_escalations.source_record_kind = 'load'
              and dashboard_escalations.source_record_id = loads.id
              and dashboard_escalations.resolved_at is null
            order by dashboard_escalations.created_at desc
            limit 1
        ) escalation_event on true
        left join lateral (
            select
                dashboard_shift_handoffs.id as handoff_id,
                dashboard_shift_handoffs.next_shift_owner_email,
                dashboard_shift_handoffs.handoff_at,
                dashboard_shift_handoffs.notes,
                dashboard_shift_handoffs.unresolved_risk_acceptance,
                dashboard_shift_handoffs.manager_signoff,
                dashboard_shift_handoffs.blockers,
                dashboard_shift_handoffs.stale_work,
                dashboard_shift_handoffs.owner_changes,
                dashboard_shift_handoffs.open_exceptions,
                dashboard_shift_handoffs.failed_integrations
            from dashboard_shift_handoffs
            where dashboard_shift_handoffs.company_name = loads.company_name
              and dashboard_shift_handoffs.source_record_kind = 'load'
              and dashboard_shift_handoffs.source_record_id = loads.id
            order by dashboard_shift_handoffs.handoff_at desc, dashboard_shift_handoffs.created_at desc
            limit 1
        ) handoff_event on true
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
            root_cause_event.root_cause,
            users.email as owner,
            tasks.status,
            tasks.updated_at,
            escalation_event.escalation_type,
            escalation_event.severity as escalation_severity,
            escalation_event.target_manager_email as escalation_manager_email,
            escalation_event.due_at as escalation_due_at,
            escalation_event.reason as escalation_reason,
            escalation_event.audit_reference as escalation_audit_reference,
            escalation_event.state as escalation_state,
            handoff_event.handoff_id,
            handoff_event.next_shift_owner_email as handoff_next_shift_owner_email,
            handoff_event.handoff_at,
            handoff_event.notes as handoff_notes,
            handoff_event.unresolved_risk_acceptance as handoff_unresolved_risk_acceptance,
            handoff_event.manager_signoff as handoff_manager_signoff,
            handoff_event.blockers as handoff_blockers,
            handoff_event.stale_work as handoff_stale_work,
            handoff_event.owner_changes as handoff_owner_changes,
            handoff_event.open_exceptions as handoff_open_exceptions,
            handoff_event.failed_integrations as handoff_failed_integrations
        from tasks
        left join users on users.id = tasks.assigned_user_id
        left join lateral (
            select dashboard_exception_root_causes.root_cause
            from dashboard_exception_root_causes
            where dashboard_exception_root_causes.company_name = tasks.company_name
              and dashboard_exception_root_causes.exception_id = tasks.id
              and dashboard_exception_root_causes.superseded_at is null
            order by dashboard_exception_root_causes.created_at desc
            limit 1
        ) root_cause_event on true
        left join lateral (
            select
                dashboard_escalations.escalation_type,
                dashboard_escalations.severity,
                dashboard_escalations.target_manager_email,
                dashboard_escalations.due_at,
                dashboard_escalations.reason,
                dashboard_escalations.audit_reference,
                dashboard_escalations.state
            from dashboard_escalations
            where dashboard_escalations.company_name = tasks.company_name
              and dashboard_escalations.source_record_kind = 'exception'
              and dashboard_escalations.source_record_id = tasks.id
              and dashboard_escalations.resolved_at is null
            order by dashboard_escalations.created_at desc
            limit 1
        ) escalation_event on true
        left join lateral (
            select
                dashboard_shift_handoffs.id as handoff_id,
                dashboard_shift_handoffs.next_shift_owner_email,
                dashboard_shift_handoffs.handoff_at,
                dashboard_shift_handoffs.notes,
                dashboard_shift_handoffs.unresolved_risk_acceptance,
                dashboard_shift_handoffs.manager_signoff,
                dashboard_shift_handoffs.blockers,
                dashboard_shift_handoffs.stale_work,
                dashboard_shift_handoffs.owner_changes,
                dashboard_shift_handoffs.open_exceptions,
                dashboard_shift_handoffs.failed_integrations
            from dashboard_shift_handoffs
            where dashboard_shift_handoffs.company_name = tasks.company_name
              and dashboard_shift_handoffs.source_record_kind = 'exception'
              and dashboard_shift_handoffs.source_record_id = tasks.id
            order by dashboard_shift_handoffs.handoff_at desc, dashboard_shift_handoffs.created_at desc
            limit 1
        ) handoff_event on true
        where tasks.status not in ('done', 'closed', 'cancelled')
          and tasks.entity_type in ('load', 'exception', 'health')
          and ($20::text is null or tasks.queue ilike $20 escape '\' or tasks.source ilike $20 escape '\')
          and ($21::text is null or customers.name ilike $21 escape '\')
          and ($22::text is null or carrier_event.carrier ilike $22 escape '\')
          and (
              $23::text is null
              or exists (
                  select 1
                  from search_audit_log task_watchers
                  where task_watchers.company_name = tasks.company_name
                    and task_watchers.scope = 'tasks'
                    and task_watchers.filters::text ilike $23 escape '\'
                    and task_watchers.filters::text ilike ('%' || tasks.id::text || '%')
              )
          )
          and (
              $24::text is null
              or ($24::text = 'blocked' and tasks.status = 'blocked')
              or ($24::text = 'unblocked' and tasks.status <> 'blocked')
          )
          and (
              $25::text is null
              or ($25::text = 'today' and tasks.created_at >= date_trunc('day', now()) and tasks.created_at < date_trunc('day', now()) + interval '1 day')
              or ($25::text = 'yesterday' and tasks.created_at >= date_trunc('day', now()) - interval '1 day' and tasks.created_at < date_trunc('day', now()))
              or ($25::text = 'this_week' and tasks.created_at >= date_trunc('week', now()) and tasks.created_at < date_trunc('week', now()) + interval '1 week')
              or ($25::text = 'last_7_days' and tasks.created_at >= now() - interval '7 days')
              or ($25::text = 'this_month' and tasks.created_at >= date_trunc('month', now()) and tasks.created_at < date_trunc('month', now()) + interval '1 month')
          )
          and ($26::timestamptz is null or tasks.created_at >= $26)
          and ($27::timestamptz is null or tasks.created_at <= $27)
          and tasks.company_name = $1
          and ($2::text is null or tasks.status ilike $2 escape '\')
          and ($3::text is null or users.email ilike $3 escape '\')
          and ($4::text is null or lower(tasks.title) like $4 escape '\')
          and ($5::text is null or coalesce(root_cause_event.root_cause, case
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%carrier%' then 'carrier'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%customer%' then 'customer'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%facility%' then 'facility'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%document%' then 'document'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%pod%' then 'document'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%edi%' then 'edi'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%tracking%' then 'tracking'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%billing%' then 'billing'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%owner%' then 'internal_owner'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%integration%' then 'integration'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%compliance%' then 'compliance'
                when lower(tasks.title || ' ' || tasks.entity_type || ' ' || tasks.status) like '%hold%' then 'compliance'
                else 'unknown'
            end) = $5)
          and ($6::text is null or (
              tasks.title ilike $6 escape '\'
              or tasks.status ilike $6 escape '\'
              or users.email ilike $6 escape '\'
              or tasks.entity_type ilike $6 escape '\'
          ))
        order by tasks.updated_at desc, tasks.id asc
        limit $7
        offset $8
        "#,
    )
    .bind(company_name)
    .bind(query.status_pattern.as_deref())
    .bind(query.owner_pattern.as_deref())
    .bind(query.exception_pattern.as_deref())
    .bind(query.root_cause.as_deref())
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
            root_cause_event.root_cause,
            users.email as owner,
            tasks.status,
            tasks.updated_at,
            escalation_event.escalation_type,
            escalation_event.severity as escalation_severity,
            escalation_event.target_manager_email as escalation_manager_email,
            escalation_event.due_at as escalation_due_at,
            escalation_event.reason as escalation_reason,
            escalation_event.audit_reference as escalation_audit_reference,
            escalation_event.state as escalation_state,
            handoff_event.handoff_id,
            handoff_event.next_shift_owner_email as handoff_next_shift_owner_email,
            handoff_event.handoff_at,
            handoff_event.notes as handoff_notes,
            handoff_event.unresolved_risk_acceptance as handoff_unresolved_risk_acceptance,
            handoff_event.manager_signoff as handoff_manager_signoff,
            handoff_event.blockers as handoff_blockers,
            handoff_event.stale_work as handoff_stale_work,
            handoff_event.owner_changes as handoff_owner_changes,
            handoff_event.open_exceptions as handoff_open_exceptions,
            handoff_event.failed_integrations as handoff_failed_integrations
        from tasks
        left join users on users.id = tasks.assigned_user_id
        left join lateral (
            select dashboard_exception_root_causes.root_cause
            from dashboard_exception_root_causes
            where dashboard_exception_root_causes.company_name = tasks.company_name
              and dashboard_exception_root_causes.exception_id = tasks.id
              and dashboard_exception_root_causes.superseded_at is null
            order by dashboard_exception_root_causes.created_at desc
            limit 1
        ) root_cause_event on true
        left join lateral (
            select
                dashboard_escalations.escalation_type,
                dashboard_escalations.severity,
                dashboard_escalations.target_manager_email,
                dashboard_escalations.due_at,
                dashboard_escalations.reason,
                dashboard_escalations.audit_reference,
                dashboard_escalations.state
            from dashboard_escalations
            where dashboard_escalations.company_name = tasks.company_name
              and dashboard_escalations.source_record_kind = 'exception'
              and dashboard_escalations.source_record_id = tasks.id
              and dashboard_escalations.resolved_at is null
            order by dashboard_escalations.created_at desc
            limit 1
        ) escalation_event on true
        left join lateral (
            select
                dashboard_shift_handoffs.id as handoff_id,
                dashboard_shift_handoffs.next_shift_owner_email,
                dashboard_shift_handoffs.handoff_at,
                dashboard_shift_handoffs.notes,
                dashboard_shift_handoffs.unresolved_risk_acceptance,
                dashboard_shift_handoffs.manager_signoff,
                dashboard_shift_handoffs.blockers,
                dashboard_shift_handoffs.stale_work,
                dashboard_shift_handoffs.owner_changes,
                dashboard_shift_handoffs.open_exceptions,
                dashboard_shift_handoffs.failed_integrations
            from dashboard_shift_handoffs
            where dashboard_shift_handoffs.company_name = tasks.company_name
              and dashboard_shift_handoffs.source_record_kind = 'exception'
              and dashboard_shift_handoffs.source_record_id = tasks.id
            order by dashboard_shift_handoffs.handoff_at desc, dashboard_shift_handoffs.created_at desc
            limit 1
        ) handoff_event on true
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
            end as sla_state,
            escalation_event.escalation_type,
            escalation_event.severity as escalation_severity,
            escalation_event.target_manager_email as escalation_manager_email,
            escalation_event.due_at as escalation_due_at,
            escalation_event.reason as escalation_reason,
            escalation_event.audit_reference as escalation_audit_reference,
            escalation_event.state as escalation_state,
            handoff_event.handoff_id,
            handoff_event.next_shift_owner_email as handoff_next_shift_owner_email,
            handoff_event.handoff_at,
            handoff_event.notes as handoff_notes,
            handoff_event.unresolved_risk_acceptance as handoff_unresolved_risk_acceptance,
            handoff_event.manager_signoff as handoff_manager_signoff,
            handoff_event.blockers as handoff_blockers,
            handoff_event.stale_work as handoff_stale_work,
            handoff_event.owner_changes as handoff_owner_changes,
            handoff_event.open_exceptions as handoff_open_exceptions,
            handoff_event.failed_integrations as handoff_failed_integrations
        from tasks
        left join users on users.id = tasks.assigned_user_id
        left join users task_creator on task_creator.id = tasks.created_by_user_id
        left join lateral (
            select
                dashboard_escalations.escalation_type,
                dashboard_escalations.severity,
                dashboard_escalations.target_manager_email,
                dashboard_escalations.due_at,
                dashboard_escalations.reason,
                dashboard_escalations.audit_reference,
                dashboard_escalations.state
            from dashboard_escalations
            where dashboard_escalations.company_name = tasks.company_name
              and dashboard_escalations.source_record_kind = 'task'
              and dashboard_escalations.source_record_id = tasks.id
              and dashboard_escalations.resolved_at is null
            order by dashboard_escalations.created_at desc
            limit 1
        ) escalation_event on true
        left join lateral (
            select
                dashboard_shift_handoffs.id as handoff_id,
                dashboard_shift_handoffs.next_shift_owner_email,
                dashboard_shift_handoffs.handoff_at,
                dashboard_shift_handoffs.notes,
                dashboard_shift_handoffs.unresolved_risk_acceptance,
                dashboard_shift_handoffs.manager_signoff,
                dashboard_shift_handoffs.blockers,
                dashboard_shift_handoffs.stale_work,
                dashboard_shift_handoffs.owner_changes,
                dashboard_shift_handoffs.open_exceptions,
                dashboard_shift_handoffs.failed_integrations
            from dashboard_shift_handoffs
            where dashboard_shift_handoffs.company_name = tasks.company_name
              and dashboard_shift_handoffs.source_record_kind = 'task'
              and dashboard_shift_handoffs.source_record_id = tasks.id
            order by dashboard_shift_handoffs.handoff_at desc, dashboard_shift_handoffs.created_at desc
            limit 1
        ) handoff_event on true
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
              $9::text <> 'due_soon'
              or (
                  tasks.due_at >= now()
                  and tasks.due_at <= now() + interval '24 hours'
              )
          )
          and ($9::text <> 'blocked' or tasks.status = 'blocked')
          and (
              $9::text <> 'escalated'
              or (
                  tasks.priority in ('critical', 'high')
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
                  or tasks.status = 'escalated'
              )
          )
          and ($9::text <> 'completed' or tasks.status in ('completed', 'done', 'closed'))
          and (
              $9::text <> 'archived'
              or tasks.status in ('completed', 'cancelled', 'closed', 'done')
          )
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
    .bind(query.team_pattern.as_deref())
    .bind(query.customer_pattern.as_deref())
    .bind(query.carrier_pattern.as_deref())
    .bind(query.watcher_pattern.as_deref())
    .bind(query.blocker_filter.as_deref())
    .bind(query.created_filter.as_deref())
    .bind(query.created_from)
    .bind(query.created_to)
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
            end as sla_state,
            escalation_event.escalation_type,
            escalation_event.severity as escalation_severity,
            escalation_event.target_manager_email as escalation_manager_email,
            escalation_event.due_at as escalation_due_at,
            escalation_event.reason as escalation_reason,
            escalation_event.audit_reference as escalation_audit_reference,
            escalation_event.state as escalation_state,
            handoff_event.handoff_id,
            handoff_event.next_shift_owner_email as handoff_next_shift_owner_email,
            handoff_event.handoff_at,
            handoff_event.notes as handoff_notes,
            handoff_event.unresolved_risk_acceptance as handoff_unresolved_risk_acceptance,
            handoff_event.manager_signoff as handoff_manager_signoff,
            handoff_event.blockers as handoff_blockers,
            handoff_event.stale_work as handoff_stale_work,
            handoff_event.owner_changes as handoff_owner_changes,
            handoff_event.open_exceptions as handoff_open_exceptions,
            handoff_event.failed_integrations as handoff_failed_integrations
        from tasks
        left join users on users.id = tasks.assigned_user_id
        left join users task_creator on task_creator.id = tasks.created_by_user_id
        left join lateral (
            select
                dashboard_escalations.escalation_type,
                dashboard_escalations.severity,
                dashboard_escalations.target_manager_email,
                dashboard_escalations.due_at,
                dashboard_escalations.reason,
                dashboard_escalations.audit_reference,
                dashboard_escalations.state
            from dashboard_escalations
            where dashboard_escalations.company_name = tasks.company_name
              and dashboard_escalations.source_record_kind = 'task'
              and dashboard_escalations.source_record_id = tasks.id
              and dashboard_escalations.resolved_at is null
            order by dashboard_escalations.created_at desc
            limit 1
        ) escalation_event on true
        left join lateral (
            select
                dashboard_shift_handoffs.id as handoff_id,
                dashboard_shift_handoffs.next_shift_owner_email,
                dashboard_shift_handoffs.handoff_at,
                dashboard_shift_handoffs.notes,
                dashboard_shift_handoffs.unresolved_risk_acceptance,
                dashboard_shift_handoffs.manager_signoff,
                dashboard_shift_handoffs.blockers,
                dashboard_shift_handoffs.stale_work,
                dashboard_shift_handoffs.owner_changes,
                dashboard_shift_handoffs.open_exceptions,
                dashboard_shift_handoffs.failed_integrations
            from dashboard_shift_handoffs
            where dashboard_shift_handoffs.company_name = tasks.company_name
              and dashboard_shift_handoffs.source_record_kind = 'task'
              and dashboard_shift_handoffs.source_record_id = tasks.id
            order by dashboard_shift_handoffs.handoff_at desc, dashboard_shift_handoffs.created_at desc
            limit 1
        ) handoff_event on true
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
            selected_mode,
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
            selected_mode,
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
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        on conflict (user_id) do update
        set company_name = excluded.company_name,
            selected_mode = excluded.selected_mode,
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
            selected_mode,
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
    .bind(preferences.selected_mode.as_deref())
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
    selected_mode: Option<String>,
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
            selected_mode: row.selected_mode,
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
    section: Option<String>,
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

fn dashboard_root_sections_from_query(
    section: Option<&str>,
    user: &AuthUser,
) -> Result<Option<Vec<&'static str>>, &'static str> {
    let Some(section) = section.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let requested_sections = section
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if requested_sections.is_empty() {
        return Ok(None);
    }
    normalize_dashboard_refresh_sections(&requested_sections, user).map(Some)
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
    root_cause: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
}

#[derive(Debug)]
struct DashboardExceptionsQuerySpec {
    query_pattern: Option<String>,
    exception_pattern: Option<String>,
    root_cause: Option<String>,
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
            root_cause: None,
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
        root_cause: query
            .root_cause
            .as_deref()
            .and_then(dashboard_exception_root_cause_token)
            .map(str::to_string),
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
    team: Option<String>,
    created: Option<String>,
    created_from: Option<String>,
    created_to: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    watcher: Option<String>,
    blocker: Option<String>,
    format: Option<String>,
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
    team_pattern: Option<String>,
    customer_pattern: Option<String>,
    carrier_pattern: Option<String>,
    watcher_pattern: Option<String>,
    blocker_filter: Option<String>,
    created_filter: Option<String>,
    created_from: Option<DateTime<Utc>>,
    created_to: Option<DateTime<Utc>>,
    sla_filter: Option<String>,
    escalation_filter: Option<String>,
    export_format: DashboardExportFormat,
    sort: DashboardTasksSort,
    limit: i64,
    cursor: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardExportFormat {
    Csv,
    Excel,
}

impl DashboardExportFormat {
    fn as_str(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Excel => "excel",
        }
    }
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
            team_pattern: None,
            customer_pattern: None,
            carrier_pattern: None,
            watcher_pattern: None,
            blocker_filter: None,
            created_filter: None,
            created_from: None,
            created_to: None,
            sla_filter: None,
            escalation_filter: None,
            export_format: DashboardExportFormat::Csv,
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
        team_pattern: like_filter(query.team.as_deref()),
        customer_pattern: like_filter(query.customer.as_deref()),
        carrier_pattern: like_filter(query.carrier.as_deref()),
        watcher_pattern: like_filter(query.watcher.as_deref()),
        blocker_filter: normalize_task_blocker_filter(query.blocker.as_deref())?
            .map(str::to_string),
        created_filter: normalize_task_created_filter(query.created.as_deref())?
            .map(str::to_string),
        created_from: normalize_task_created_boundary(query.created_from.as_deref())?,
        created_to: normalize_task_created_boundary(query.created_to.as_deref())?,
        sla_filter: normalize_task_sla_filter(query.sla.as_deref())?.map(str::to_string),
        escalation_filter: normalize_task_escalation_filter(query.escalation.as_deref())?
            .map(str::to_string),
        export_format: normalize_dashboard_export_format(query.format.as_deref())?,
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
        "team_queue" | "team-queue" | "team" => Ok("team_queue"),
        "due_soon" | "due-soon" | "soon" => Ok("due_soon"),
        "unassigned" | "unassigned_queue" | "unassigned-queue" => Ok("unassigned"),
        "overdue" => Ok("overdue"),
        "blocked" => Ok("blocked"),
        "escalated" => Ok("escalated"),
        "completed" | "complete" | "done" => Ok("completed"),
        "archived" | "archive" => Ok("archived"),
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

fn normalize_task_created_filter(raw: Option<&str>) -> Result<Option<&'static str>, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase().replace(['-', ' '], "_"))
    else {
        return Ok(None);
    };

    match value.as_str() {
        "today" | "created_today" => Ok(Some("today")),
        "yesterday" => Ok(Some("yesterday")),
        "this_week" | "week" => Ok(Some("this_week")),
        "last_7_days" | "seven_days" => Ok(Some("last_7_days")),
        "this_month" | "month" => Ok(Some("this_month")),
        _ => Err("invalid_task_created_filter"),
    }
}

fn normalize_task_created_boundary(
    raw: Option<&str>,
) -> Result<Option<DateTime<Utc>>, &'static str> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    DateTime::parse_from_rfc3339(value)
        .map(|value| Some(value.with_timezone(&Utc)))
        .map_err(|_| "invalid_task_created_date")
}

fn normalize_task_blocker_filter(raw: Option<&str>) -> Result<Option<&'static str>, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase().replace(['-', ' '], "_"))
    else {
        return Ok(None);
    };

    match value.as_str() {
        "blocked" | "has_blocker" | "open_blocker" => Ok(Some("blocked")),
        "unblocked" | "no_blocker" | "clear" => Ok(Some("unblocked")),
        _ => Err("invalid_task_blocker_filter"),
    }
}

fn normalize_dashboard_export_format(
    raw: Option<&str>,
) -> Result<DashboardExportFormat, &'static str> {
    let Some(value) = raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
    else {
        return Ok(DashboardExportFormat::Csv);
    };

    match value.as_str() {
        "csv" => Ok(DashboardExportFormat::Csv),
        "excel" | "xlsx" => Ok(DashboardExportFormat::Excel),
        _ => Err("invalid_dashboard_export_format"),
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
    escalation_type: Option<String>,
    escalation_severity: Option<String>,
    escalation_manager_email: Option<String>,
    escalation_due_at: Option<DateTime<Utc>>,
    escalation_reason: Option<String>,
    escalation_audit_reference: Option<String>,
    escalation_state: Option<String>,
    handoff_id: Option<Uuid>,
    handoff_next_shift_owner_email: Option<String>,
    handoff_at: Option<DateTime<Utc>>,
    handoff_notes: Option<String>,
    handoff_unresolved_risk_acceptance: Option<bool>,
    handoff_manager_signoff: Option<bool>,
    handoff_blockers: Option<serde_json::Value>,
    handoff_stale_work: Option<serde_json::Value>,
    handoff_owner_changes: Option<serde_json::Value>,
    handoff_open_exceptions: Option<serde_json::Value>,
    handoff_failed_integrations: Option<serde_json::Value>,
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
        let customer_priority_tier = dashboard_customer_priority_tier_from_customer(&row.customer);
        let customer_sla_minutes = dashboard_customer_sla_minutes_for_tier(&customer_priority_tier);
        let customer_priority_score =
            dashboard_customer_priority_score_for_tier(&customer_priority_tier);
        let escalation = dashboard_escalation_from_parts(
            row.escalation_type,
            row.escalation_severity,
            row.escalation_manager_email,
            row.escalation_due_at,
            row.escalation_reason,
            row.escalation_audit_reference,
            row.escalation_state,
        );
        let shift_handoff = dashboard_shift_handoff_from_parts(
            row.handoff_id,
            row.handoff_next_shift_owner_email,
            row.handoff_at,
            row.handoff_notes,
            row.handoff_unresolved_risk_acceptance,
            row.handoff_manager_signoff,
            row.handoff_blockers,
            row.handoff_stale_work,
            row.handoff_owner_changes,
            row.handoff_open_exceptions,
            row.handoff_failed_integrations,
        );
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
            customer_priority_tier: Some(customer_priority_tier),
            customer_sla_minutes: Some(customer_sla_minutes),
            customer_priority_score: Some(customer_priority_score),
            customer_priority_rationale: None,
            revenue_priority: None,
            margin_priority: None,
            contract_priority: None,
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
            escalation,
            shift_handoff,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
        }
    }
}

fn dashboard_customer_priority_tier_from_customer(customer: &str) -> String {
    let normalized = customer.trim().to_ascii_lowercase();
    if normalized.contains("critical") || normalized.contains("expedited") {
        "critical".to_string()
    } else if normalized.contains("priority") || normalized.contains("vip") {
        "priority".to_string()
    } else if normalized.contains("preferred") {
        "preferred".to_string()
    } else {
        "standard".to_string()
    }
}

fn dashboard_customer_sla_minutes_for_tier(tier: &str) -> i64 {
    match tier {
        "critical" => 45,
        "priority" => 90,
        "preferred" => 180,
        _ => 240,
    }
}

fn dashboard_customer_priority_score_for_tier(tier: &str) -> i64 {
    match tier {
        "critical" => 100,
        "priority" => 75,
        "preferred" => 50,
        _ => 25,
    }
}

#[derive(Debug, FromRow)]
struct DashboardShiftHandoffRow {
    handoff_id: Uuid,
    next_shift_owner_email: String,
    handoff_at: DateTime<Utc>,
    notes: String,
    unresolved_risk_acceptance: bool,
    manager_signoff: bool,
    blockers: serde_json::Value,
    stale_work: serde_json::Value,
    owner_changes: serde_json::Value,
    open_exceptions: serde_json::Value,
    failed_integrations: serde_json::Value,
}

impl From<DashboardShiftHandoffRow> for DashboardShiftHandoff {
    fn from(row: DashboardShiftHandoffRow) -> Self {
        Self {
            handoff_id: row.handoff_id.to_string(),
            next_shift_owner_email: row.next_shift_owner_email,
            handoff_at: row.handoff_at,
            notes: row.notes,
            unresolved_risk_acceptance: row.unresolved_risk_acceptance,
            manager_signoff: row.manager_signoff,
            blockers: dashboard_json_string_array(&row.blockers),
            stale_work: dashboard_json_string_array(&row.stale_work),
            owner_changes: dashboard_json_string_array(&row.owner_changes),
            open_exceptions: dashboard_json_string_array(&row.open_exceptions),
            failed_integrations: dashboard_json_string_array(&row.failed_integrations),
        }
    }
}

fn dashboard_shift_handoff_from_parts(
    handoff_id: Option<Uuid>,
    next_shift_owner_email: Option<String>,
    handoff_at: Option<DateTime<Utc>>,
    notes: Option<String>,
    unresolved_risk_acceptance: Option<bool>,
    manager_signoff: Option<bool>,
    blockers: Option<serde_json::Value>,
    stale_work: Option<serde_json::Value>,
    owner_changes: Option<serde_json::Value>,
    open_exceptions: Option<serde_json::Value>,
    failed_integrations: Option<serde_json::Value>,
) -> Option<DashboardShiftHandoff> {
    Some(DashboardShiftHandoff {
        handoff_id: handoff_id?.to_string(),
        next_shift_owner_email: next_shift_owner_email?,
        handoff_at: handoff_at?,
        notes: notes.unwrap_or_default(),
        unresolved_risk_acceptance: unresolved_risk_acceptance.unwrap_or(false),
        manager_signoff: manager_signoff.unwrap_or(false),
        blockers: dashboard_json_string_array(blockers.as_ref()?),
        stale_work: dashboard_json_string_array(stale_work.as_ref()?),
        owner_changes: dashboard_json_string_array(owner_changes.as_ref()?),
        open_exceptions: dashboard_json_string_array(open_exceptions.as_ref()?),
        failed_integrations: dashboard_json_string_array(failed_integrations.as_ref()?),
    })
}

fn dashboard_action_outcome_from_parts(
    action: Option<String>,
    actor: Option<String>,
    occurred_at: Option<DateTime<Utc>>,
    result: Option<String>,
    affected_count: Option<i64>,
    skipped_count: Option<i64>,
    failed_count: Option<i64>,
    reason: Option<String>,
    correlation_id: Option<String>,
    audit_reference: Option<String>,
) -> Option<DashboardActionOutcome> {
    Some(DashboardActionOutcome {
        action: action?,
        actor,
        occurred_at: occurred_at?,
        result: result.unwrap_or_else(|| "recorded".to_string()),
        affected_count: affected_count.unwrap_or_default(),
        skipped_count: skipped_count.unwrap_or_default(),
        failed_count: failed_count.unwrap_or_default(),
        reason: reason.and_then(dashboard_safe_action_outcome_text),
        correlation_id: correlation_id.and_then(dashboard_safe_action_outcome_text),
        audit_reference: audit_reference
            .and_then(dashboard_safe_action_outcome_text)
            .or_else(|| Some(DASHBOARD_ACTION_OUTCOME_AUDIT_REFERENCE.to_string())),
    })
}

fn dashboard_safe_action_outcome_text(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || dashboard_action_outcome_leaks_raw_details(trimmed) {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn dashboard_action_outcome_leaks_raw_details(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "postgres://",
        "database_url",
        "sqlstate",
        "stack trace",
        "backtrace",
        "bearer ",
        "authorization:",
        "password",
        "credential",
        "provider payload",
        "raw payload",
        "hostname",
    ]
    .iter()
    .any(|needle| value.contains(needle))
}

#[derive(Debug, FromRow)]
struct DashboardActionOutcomeRow {
    source_record_kind: Option<String>,
    source_record_id: Option<Uuid>,
    action: String,
    actor_email: Option<String>,
    created_at: DateTime<Utc>,
    result: String,
    affected_count: i32,
    skipped_count: i32,
    failed_count: i32,
    reason: Option<String>,
    correlation_id: Option<String>,
    audit_reference: Option<String>,
}

impl From<DashboardActionOutcomeRow> for DashboardActionOutcome {
    fn from(row: DashboardActionOutcomeRow) -> Self {
        DashboardActionOutcome {
            action: row.action,
            actor: row.actor_email.and_then(dashboard_safe_action_outcome_text),
            occurred_at: row.created_at,
            result: row.result,
            affected_count: i64::from(row.affected_count),
            skipped_count: i64::from(row.skipped_count),
            failed_count: i64::from(row.failed_count),
            reason: row.reason.and_then(dashboard_safe_action_outcome_text),
            correlation_id: row
                .correlation_id
                .and_then(dashboard_safe_action_outcome_text),
            audit_reference: row
                .audit_reference
                .and_then(dashboard_safe_action_outcome_text)
                .or_else(|| Some(DASHBOARD_ACTION_OUTCOME_AUDIT_REFERENCE.to_string())),
        }
    }
}

async fn dashboard_attach_action_outcomes(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
    exceptions: &mut [DashboardException],
    tasks: &mut [DashboardTask],
) -> Result<Vec<DashboardActionOutcome>, sqlx::Error> {
    let mut record_keys = Vec::<(String, Uuid)>::new();
    record_keys.extend(loads.iter().filter_map(|row| {
        Uuid::parse_str(&row.id)
            .ok()
            .map(|id| ("load".to_string(), id))
    }));
    record_keys.extend(exceptions.iter().filter_map(|row| {
        Uuid::parse_str(&row.id)
            .ok()
            .map(|id| ("exception".to_string(), id))
    }));
    record_keys.extend(tasks.iter().filter_map(|row| {
        Uuid::parse_str(&row.id)
            .ok()
            .map(|id| ("task".to_string(), id))
    }));

    if record_keys.is_empty() {
        return dashboard_latest_company_action_outcomes(db, company_name).await;
    }

    let kinds = record_keys
        .iter()
        .map(|(kind, _)| kind.clone())
        .collect::<Vec<_>>();
    let ids = record_keys.iter().map(|(_, id)| *id).collect::<Vec<_>>();
    let rows = sqlx::query_as::<_, DashboardActionOutcomeRow>(
        r#"
        select distinct on (source_record_kind, source_record_id)
            source_record_kind,
            source_record_id,
            action,
            actor_email,
            created_at,
            result,
            affected_count,
            skipped_count,
            failed_count,
            reason,
            correlation_id,
            audit_reference
        from dashboard_action_outcomes
        where company_name = $1
          and source_record_kind = any($2)
          and source_record_id = any($3)
        order by source_record_kind, source_record_id, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(&kinds)
    .bind(&ids)
    .fetch_all(db)
    .await?;

    let mut by_record = HashMap::<(String, Uuid), DashboardActionOutcome>::new();
    for row in rows {
        let Some(kind) = row.source_record_kind.clone() else {
            continue;
        };
        let Some(id) = row.source_record_id else {
            continue;
        };
        by_record.insert((kind, id), row.into());
    }

    for load in loads {
        if let Ok(id) = Uuid::parse_str(&load.id) {
            load.latest_action_outcome = by_record.get(&("load".to_string(), id)).cloned();
        }
    }
    for exception in exceptions {
        if let Ok(id) = Uuid::parse_str(&exception.id) {
            exception.latest_action_outcome =
                by_record.get(&("exception".to_string(), id)).cloned();
        }
    }
    for task in tasks {
        if let Ok(id) = Uuid::parse_str(&task.id) {
            task.latest_action_outcome = by_record.get(&("task".to_string(), id)).cloned();
        }
    }

    dashboard_latest_company_action_outcomes(db, company_name).await
}

async fn dashboard_attach_response_action_outcomes(
    db: &PgPool,
    company_name: &str,
    response: &mut DashboardResponse,
) {
    if let Ok(outcomes) = dashboard_attach_action_outcomes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await
    {
        response.latest_action_outcomes = outcomes;
    }
}

async fn dashboard_attach_pins(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
    exceptions: &mut [DashboardException],
    tasks: &mut [DashboardTask],
) -> Result<Vec<DashboardPinnedCriticalWork>, sqlx::Error> {
    let mut record_keys = Vec::<(String, Uuid)>::new();
    record_keys.extend(loads.iter().filter_map(|row| {
        Uuid::parse_str(&row.id)
            .ok()
            .map(|id| ("load".to_string(), id))
    }));
    record_keys.extend(exceptions.iter().filter_map(|row| {
        Uuid::parse_str(&row.id)
            .ok()
            .map(|id| ("exception".to_string(), id))
    }));
    record_keys.extend(tasks.iter().filter_map(|row| {
        Uuid::parse_str(&row.id)
            .ok()
            .map(|id| ("task".to_string(), id))
    }));

    let all_pins = dashboard_active_company_pins(db, company_name).await?;
    if record_keys.is_empty() {
        return Ok(all_pins);
    }

    let mut by_record = HashMap::<(String, String), DashboardPinnedCriticalWork>::new();
    for pin in &all_pins {
        by_record.insert(
            (pin.source_record_kind.clone(), pin.source_record_id.clone()),
            pin.clone(),
        );
    }

    for load in loads {
        load.pinned_critical_work = by_record
            .get(&("load".to_string(), load.id.clone()))
            .cloned();
    }
    for exception in exceptions {
        exception.pinned_critical_work = by_record
            .get(&("exception".to_string(), exception.id.clone()))
            .cloned();
    }
    for task in tasks {
        task.pinned_critical_work = by_record
            .get(&("task".to_string(), task.id.clone()))
            .cloned();
    }

    Ok(all_pins)
}

async fn dashboard_attach_response_pins(
    db: &PgPool,
    company_name: &str,
    response: &mut DashboardResponse,
) {
    if let Ok(pins) = dashboard_attach_pins(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await
    {
        response.pinned_critical_work = pins;
    }
}

async fn dashboard_attach_manager_notes(
    db: &PgPool,
    company_name: &str,
    loads: &mut [DashboardLoad],
    exceptions: &mut [DashboardException],
    tasks: &mut [DashboardTask],
) -> Result<Vec<DashboardManagerNote>, sqlx::Error> {
    let all_notes = dashboard_active_company_manager_notes(db, company_name).await?;
    let mut by_record = HashMap::<(String, String), Vec<DashboardManagerNote>>::new();
    for note in &all_notes {
        by_record
            .entry((
                note.source_record_kind.clone(),
                note.source_record_id.clone(),
            ))
            .or_default()
            .push(note.clone());
    }
    for load in loads {
        load.manager_notes = by_record
            .get(&("load".to_string(), load.id.clone()))
            .cloned()
            .unwrap_or_default();
    }
    for exception in exceptions {
        exception.manager_notes = by_record
            .get(&("exception".to_string(), exception.id.clone()))
            .cloned()
            .unwrap_or_default();
    }
    for task in tasks {
        task.manager_notes = by_record
            .get(&("task".to_string(), task.id.clone()))
            .cloned()
            .unwrap_or_default();
    }
    Ok(all_notes)
}

async fn dashboard_attach_response_manager_notes(
    db: &PgPool,
    company_name: &str,
    response: &mut DashboardResponse,
) {
    if let Ok(notes) = dashboard_attach_manager_notes(
        db,
        company_name,
        &mut response.loads,
        &mut response.exceptions,
        &mut response.tasks,
    )
    .await
    {
        response.manager_notes = notes;
    }
}

async fn dashboard_active_company_pins(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<DashboardPinnedCriticalWork>, sqlx::Error> {
    sqlx::query(
        r#"
        update dashboard_pinned_critical_work
        set removed_at = now(),
            remove_reason = 'expired'
        where company_name = $1
          and removed_at is null
          and expires_at is not null
          and expires_at <= now()
        "#,
    )
    .bind(company_name)
    .execute(db)
    .await?;

    let rows = sqlx::query_as::<_, DashboardPinnedCriticalWorkRow>(
        r#"
        select id,
               source_record_kind,
               source_record_id,
               reason,
               owner_email,
               expires_at,
               audit_reference,
               created_at
        from dashboard_pinned_critical_work
        where company_name = $1
          and removed_at is null
          and (expires_at is null or expires_at > now())
        order by created_at desc
        limit 100
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(DashboardPinnedCriticalWork::from)
        .collect())
}

async fn dashboard_latest_company_action_outcomes(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<DashboardActionOutcome>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DashboardActionOutcomeRow>(
        r#"
        select
            source_record_kind,
            source_record_id,
            action,
            actor_email,
            created_at,
            result,
            affected_count,
            skipped_count,
            failed_count,
            reason,
            correlation_id,
            audit_reference
        from dashboard_action_outcomes
        where company_name = $1
        order by created_at desc
        limit 8
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(DashboardActionOutcome::from).collect())
}

fn dashboard_json_string_array(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Debug, FromRow)]
struct DashboardEscalationRow {
    escalation_type: String,
    severity: String,
    target_manager_email: String,
    due_at: DateTime<Utc>,
    reason: String,
    audit_reference: String,
    state: String,
}

impl From<DashboardEscalationRow> for DashboardEscalation {
    fn from(row: DashboardEscalationRow) -> Self {
        Self {
            escalation_type: row.escalation_type,
            severity: row.severity,
            target_manager_email: row.target_manager_email,
            due_at: row.due_at,
            reason: row.reason,
            audit_reference: row.audit_reference,
            state: row.state,
        }
    }
}

fn dashboard_escalation_from_parts(
    escalation_type: Option<String>,
    severity: Option<String>,
    target_manager_email: Option<String>,
    due_at: Option<DateTime<Utc>>,
    reason: Option<String>,
    audit_reference: Option<String>,
    state: Option<String>,
) -> Option<DashboardEscalation> {
    Some(DashboardEscalation {
        escalation_type: escalation_type?,
        severity: severity.unwrap_or_else(|| "medium".to_string()),
        target_manager_email: target_manager_email?,
        due_at: due_at?,
        reason: reason.unwrap_or_default(),
        audit_reference: audit_reference.unwrap_or_default(),
        state: state.unwrap_or_else(|| "open".to_string()),
    })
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
    root_cause: Option<String>,
    owner: Option<String>,
    status: String,
    updated_at: Option<DateTime<Utc>>,
    escalation_type: Option<String>,
    escalation_severity: Option<String>,
    escalation_manager_email: Option<String>,
    escalation_due_at: Option<DateTime<Utc>>,
    escalation_reason: Option<String>,
    escalation_audit_reference: Option<String>,
    escalation_state: Option<String>,
    handoff_id: Option<Uuid>,
    handoff_next_shift_owner_email: Option<String>,
    handoff_at: Option<DateTime<Utc>>,
    handoff_notes: Option<String>,
    handoff_unresolved_risk_acceptance: Option<bool>,
    handoff_manager_signoff: Option<bool>,
    handoff_blockers: Option<serde_json::Value>,
    handoff_stale_work: Option<serde_json::Value>,
    handoff_owner_changes: Option<serde_json::Value>,
    handoff_open_exceptions: Option<serde_json::Value>,
    handoff_failed_integrations: Option<serde_json::Value>,
}

impl From<DashboardExceptionRow> for DashboardException {
    fn from(row: DashboardExceptionRow) -> Self {
        let id = row.id.to_string();
        let route_target = route_for_record(&row.source_record_kind, &row.source_record_id);
        let escalation = dashboard_escalation_from_parts(
            row.escalation_type,
            row.escalation_severity,
            row.escalation_manager_email,
            row.escalation_due_at,
            row.escalation_reason,
            row.escalation_audit_reference,
            row.escalation_state,
        );
        let shift_handoff = dashboard_shift_handoff_from_parts(
            row.handoff_id,
            row.handoff_next_shift_owner_email,
            row.handoff_at,
            row.handoff_notes,
            row.handoff_unresolved_risk_acceptance,
            row.handoff_manager_signoff,
            row.handoff_blockers,
            row.handoff_stale_work,
            row.handoff_owner_changes,
            row.handoff_open_exceptions,
            row.handoff_failed_integrations,
        );
        Self {
            id,
            root_cause: Some(row.root_cause.unwrap_or_else(|| {
                dashboard_exception_root_cause(
                    &row.exception_type,
                    &row.source_record_kind,
                    &row.status,
                )
                .to_string()
            })),
            exception_type: row.exception_type,
            severity: row.severity,
            source_record_id: row.source_record_id,
            source_record_kind: row.source_record_kind,
            owner: row.owner,
            status: row.status,
            route_target,
            updated_at: row.updated_at,
            escalation,
            shift_handoff,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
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
    escalation_type: Option<String>,
    escalation_severity: Option<String>,
    escalation_manager_email: Option<String>,
    escalation_due_at: Option<DateTime<Utc>>,
    escalation_reason: Option<String>,
    escalation_audit_reference: Option<String>,
    escalation_state: Option<String>,
    handoff_id: Option<Uuid>,
    handoff_next_shift_owner_email: Option<String>,
    handoff_at: Option<DateTime<Utc>>,
    handoff_notes: Option<String>,
    handoff_unresolved_risk_acceptance: Option<bool>,
    handoff_manager_signoff: Option<bool>,
    handoff_blockers: Option<serde_json::Value>,
    handoff_stale_work: Option<serde_json::Value>,
    handoff_owner_changes: Option<serde_json::Value>,
    handoff_open_exceptions: Option<serde_json::Value>,
    handoff_failed_integrations: Option<serde_json::Value>,
}

impl From<DashboardTaskRow> for DashboardTask {
    fn from(row: DashboardTaskRow) -> Self {
        let id = row.id.to_string();
        let escalation = dashboard_escalation_from_parts(
            row.escalation_type,
            row.escalation_severity,
            row.escalation_manager_email,
            row.escalation_due_at,
            row.escalation_reason,
            row.escalation_audit_reference,
            row.escalation_state,
        );
        let shift_handoff = dashboard_shift_handoff_from_parts(
            row.handoff_id,
            row.handoff_next_shift_owner_email,
            row.handoff_at,
            row.handoff_notes,
            row.handoff_unresolved_risk_acceptance,
            row.handoff_manager_signoff,
            row.handoff_blockers,
            row.handoff_stale_work,
            row.handoff_owner_changes,
            row.handoff_open_exceptions,
            row.handoff_failed_integrations,
        );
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
            escalation,
            shift_handoff,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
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

#[derive(Debug, FromRow)]
struct DashboardAlertRuleRow {
    id: Uuid,
    name: String,
    rule_type: String,
    owner_email: String,
    scope: String,
    threshold: i64,
    schedule: String,
    notification_target: String,
    last_run_at: Option<DateTime<Utc>>,
    next_run_at: DateTime<Utc>,
    result_count: Option<i64>,
    result_state: String,
    route_target: String,
    restricted: bool,
}

impl From<DashboardAlertRuleRow> for DashboardAlertRule {
    fn from(row: DashboardAlertRuleRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            rule_type: row.rule_type,
            owner_email: row.owner_email,
            scope: row.scope,
            threshold: row.threshold,
            schedule: row.schedule,
            notification_target: row.notification_target,
            last_run_at: row.last_run_at,
            next_run_at: row.next_run_at,
            result_count: row.result_count,
            result_state: row.result_state,
            route_target: row.route_target,
            restricted: row.restricted,
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardForecastPanelRow {
    window_hours: i64,
    pickup_count: i64,
    delivery_count: i64,
    billing_packets: i64,
    tenders: i64,
    document_deadlines: i64,
    tracking_checkins: i64,
    customer_escalations: i64,
    overnight_handoffs: Option<i64>,
    stale_source: bool,
}

impl From<DashboardForecastPanelRow> for DashboardForecastPanel {
    fn from(row: DashboardForecastPanelRow) -> Self {
        let mut panel = dashboard_forecast_empty_panel(row.window_hours);
        panel.pickup_count = row.pickup_count;
        panel.delivery_count = row.delivery_count;
        panel.billing_packets = row.billing_packets;
        panel.tenders = row.tenders;
        panel.document_deadlines = row.document_deadlines;
        panel.tracking_checkins = row.tracking_checkins;
        panel.customer_escalations = row.customer_escalations;
        panel.overnight_handoffs = row.overnight_handoffs.unwrap_or(0);
        panel.stale_source = row.stale_source;
        panel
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
    fn dashboard_correction_route_requires_reason_audit_idempotency_and_blocks_irreversible() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/dashboard-correction-path.md");
        let request = DashboardCorrectionRequest {
            action: "assign".to_string(),
            record_kind: "load".to_string(),
            record_id: Uuid::new_v4().to_string(),
            correction_kind: "reversal".to_string(),
            reason: "Assigned to the wrong dispatcher".to_string(),
            audit_reference: "ops-review-123".to_string(),
            replacement_value: Some("dispatch@sabertechlogistics.com".to_string()),
            selected_record_ids: Vec::new(),
        };

        assert_eq!(DASHBOARD_CORRECTION_ROUTE, "/actions/correction");
        assert!(validate_dashboard_correction_request(&request).is_ok());
        assert_eq!(
            dashboard_correction_outcome_message(&request),
            "Correction recorded"
        );
        assert!(dashboard_correction_action_is_reversible(
            "assign", "reversal"
        ));
        assert!(dashboard_correction_action_is_reversible(
            "status",
            "correction"
        ));
        assert!(dashboard_correction_action_is_reversible("pin", "reversal"));
        assert!(dashboard_correction_action_is_reversible(
            "escalate",
            "correction"
        ));
        assert!(dashboard_correction_action_is_reversible(
            "manager-note",
            "correction"
        ));
        assert!(dashboard_correction_action_is_reversible(
            "bulk",
            "correction"
        ));
        assert!(!dashboard_correction_action_is_reversible(
            "push-loadboard",
            "reversal"
        ));
        assert!(dashboard_correction_action_is_reversible(
            "push-loadboard",
            "compensating_action"
        ));
        assert_eq!(
            validate_dashboard_correction_request(&DashboardCorrectionRequest {
                action: "push-loadboard".to_string(),
                correction_kind: "reversal".to_string(),
                ..request.clone()
            }),
            Err("dashboard_correction_irreversible_action")
        );
        assert_eq!(
            validate_dashboard_correction_request(&DashboardCorrectionRequest {
                reason: "short".to_string(),
                ..request.clone()
            }),
            Err("invalid_dashboard_correction")
        );
        assert_eq!(
            validate_dashboard_correction_request(&DashboardCorrectionRequest {
                audit_reference: "".to_string(),
                ..request
            }),
            Err("invalid_dashboard_correction_audit_reference")
        );
        assert!(dashboard_action_requires_permission(
            &user(vec!["search.admin"]),
            "correction",
            "load"
        )
        .is_ok());
        assert!(dashboard_action_requires_permission(
            &user(vec!["search.read"]),
            "correction",
            "load"
        )
        .is_err());
        assert!(source.contains("dashboard_correction_endpoint"));
        assert!(source.contains("dashboard_idempotency_claim("));
        assert!(source.contains("dashboard_correction_audit_filters"));
        assert!(dashboard_permission_policy_routes().iter().any(|route| {
            route.route == "POST /api/dashboard/actions/correction"
                && route.permission == DASHBOARD_ADMIN_PERMISSION
        }));
        assert!(docs.contains("POST /api/dashboard/actions/correction"));
        assert!(route_docs.contains("dashboard_correction_path"));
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
                "forecast",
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
    fn dashboard_root_section_query_uses_degraded_section_loader() {
        let source = include_str!("dashboard.rs");
        let dashboard_handler = source
            .split("async fn dashboard(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_summary_endpoint").next())
            .expect("dashboard handler source");

        assert!(source.contains("section: Option<String>"));
        assert!(source.contains("dashboard_root_sections_from_query"));
        assert!(dashboard_handler
            .contains("dashboard_root_sections_from_query(query.section.as_deref(), &user)"));
        assert!(dashboard_handler.contains("dashboard_refresh_response_from_db("));
        assert!(dashboard_handler
            .contains("Json(filter_dashboard_response_for_user(response, &user)).into_response()"));
    }

    #[test]
    fn dashboard_refresh_returns_stale_section_warnings() {
        let warning = dashboard_stale_section_warning("loads");

        assert_eq!(warning.code, "stale_section");
        assert_eq!(warning.section.as_deref(), Some("loads"));
        assert_eq!(warning.message, "Section unavailable");
    }

    #[test]
    fn dashboard_reconciliation_warnings_compare_route_owned_counts_and_redact_details() {
        let mut response = empty_dashboard_response_for_user(&user(vec!["search.read"]));
        response.loads = vec![DashboardLoad {
            id: Uuid::new_v4().to_string(),
            load_number: "SBR-1001".to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: "Saber".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Tulsa, OK".to_string(),
            pickup_at: None,
            delivery_at: None,
            carrier_id: None,
            carrier: None,
            customer_priority_tier: None,
            customer_sla_minutes: None,
            customer_priority_score: None,
            customer_priority_rationale: None,
            revenue_priority: None,
            margin_priority: None,
            contract_priority: None,
            owner: None,
            updated_at: Utc::now(),
            route_target: "/loads/load-1".to_string(),
            loadboard_source_id: None,
            push_status: None,
            loadboard_last_sync_at: None,
            loadboard_sync_error: None,
            loadboard_route_target: None,
            document_readiness: Vec::new(),
            accounting_readiness: Vec::new(),
            tracking_readiness: Vec::new(),
            message_indicators: Vec::new(),
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
        }];
        response.tasks = Vec::new();
        response.activity = Vec::new();

        let counts = vec![
            DashboardReconciliationSourceCount {
                route_family: "loads",
                section: "loads",
                source_count: 3,
                dashboard_count: 1,
                tolerance: 0,
                degraded: false,
            },
            DashboardReconciliationSourceCount {
                route_family: "tasks",
                section: "tasks",
                source_count: 0,
                dashboard_count: 0,
                tolerance: 0,
                degraded: false,
            },
        ];
        let warnings = dashboard_reconciliation_warnings_for_counts(
            counts,
            "Saber Logistics",
            Some("corr-123"),
        );

        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "data_reconciliation_mismatch");
        assert_eq!(warnings[0].route_family.as_deref(), Some("loads"));
        assert_eq!(warnings[0].source_count, Some(3));
        assert_eq!(warnings[0].dashboard_count, Some(1));
        assert_eq!(warnings[0].tolerance, Some(0));
        assert_eq!(warnings[0].correlation_id.as_deref(), Some("corr-123"));
        assert!(warnings[0]
            .message
            .contains("Dashboard count differs from source"));

        response.warnings = warnings;
        let filtered = filter_dashboard_response_for_user(response, &user(vec!["search.read"]));
        assert_eq!(filtered.warnings[0].source_count, None);
        assert_eq!(filtered.warnings[0].dashboard_count, None);
        assert_eq!(filtered.warnings[0].tolerance, None);
        assert_eq!(filtered.warnings[0].correlation_id, None);
        assert_eq!(filtered.warnings[0].route_family.as_deref(), Some("loads"));
    }

    #[test]
    fn dashboard_reconciliation_warnings_cover_degraded_sources_audit_and_docs() {
        let route_docs = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/dashboard-data-reconciliation-warnings.md");
        let warnings = dashboard_reconciliation_warnings_for_counts(
            vec![DashboardReconciliationSourceCount {
                route_family: "tracking",
                section: "loads",
                source_count: 0,
                dashboard_count: 4,
                tolerance: 1,
                degraded: true,
            }],
            "Saber Logistics",
            Some("corr-456"),
        );
        let audit = dashboard_reconciliation_audit_filters(&warnings, "Saber Logistics");

        assert_eq!(warnings[0].code, "data_reconciliation_degraded_source");
        assert_eq!(warnings[0].route_family.as_deref(), Some("tracking"));
        assert_eq!(warnings[0].source_count, None);
        assert_eq!(warnings[0].dashboard_count, Some(4));
        assert_eq!(warnings[0].tolerance, Some(1));
        assert_eq!(
            audit["reconciliation_mismatches"][0]["route_family"],
            "tracking"
        );
        assert_eq!(audit["company"], "Saber Logistics");
        assert_eq!(audit["correlation_id"], "corr-456");
        assert!(route_docs.contains("dashboard_data_reconciliation_warnings"));
        assert!(docs.contains("GET /api/dashboard"));
        assert!(docs.contains("GET /api/tracking"));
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
                "async fn dashboard_escalate_endpoint",
                "DashboardRateLimitBucket::Action",
            ),
            (
                "async fn dashboard_shift_handoff_endpoint",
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
            dashboard_cache_invalidation_for_route("POST /api/dashboard/actions/escalate"),
            vec![
                DashboardCacheSection::Summary,
                DashboardCacheSection::Activity
            ]
        );
        assert_eq!(
            dashboard_cache_invalidation_for_route("POST /api/dashboard/actions/shift-handoff"),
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
            "post /api/dashboard/actions/shift-handoff",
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
    fn dashboard_manager_escalation_route_is_permissioned_idempotent_and_audited() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../migrations/0356_dashboard_escalations.sql").to_ascii_lowercase();

        assert_eq!(DASHBOARD_ESCALATE_ROUTE, "/actions/escalate");
        assert!(
            source.contains(".route(DASHBOARD_ESCALATE_ROUTE, post(dashboard_escalate_endpoint))")
        );
        assert!(source.contains("DashboardEscalationRequest"));
        assert!(source.contains("dashboard_action_requires_permission(&user, \"escalate\""));
        assert!(source.contains("dashboard_idempotency_claim("));
        assert!(source.contains("\"POST /api/dashboard/actions/escalate\""));
        assert!(source.contains("inspector_escalate"));
        assert!(source.contains("dashboard_open_escalation_exists"));
        assert!(source.contains("dashboard_insert_escalation"));
        assert!(source.contains("dashboard_escalation_activity"));
        assert!(source.contains("dashboard_action_forbidden"));
        assert!(source.contains("dashboard_escalation_duplicate"));
        assert!(migration.contains("create table if not exists dashboard_escalations"));
        assert!(migration.contains("dashboard_escalations_open_unique"));
        assert!(migration.contains("where resolved_at is null"));
        assert!(route_docs.contains("POST /api/dashboard/actions/escalate"));
    }

    #[test]
    fn dashboard_manager_escalation_validation_requires_manager_context() {
        let record_id = Uuid::new_v4().to_string();
        let due_at = Utc::now() + Duration::hours(2);

        assert_eq!(
            validate_dashboard_escalation_request(&DashboardEscalationRequest {
                record_kind: "load".to_string(),
                record_id: record_id.clone(),
                escalation_type: "late-risk".to_string(),
                reason: "Customer delivery will miss appointment".to_string(),
                target_manager_email: "manager@saber.test".to_string(),
                severity: "critical".to_string(),
                due_at,
                current_owner_email: Some("ops@saber.test".to_string()),
                audit_reference: "audit-123".to_string(),
            }),
            Ok(())
        );
        assert_eq!(
            validate_dashboard_escalation_request(&DashboardEscalationRequest {
                record_kind: "load".to_string(),
                record_id: "bad".to_string(),
                escalation_type: "late-risk".to_string(),
                reason: "Customer delivery will miss appointment".to_string(),
                target_manager_email: "manager@saber.test".to_string(),
                severity: "critical".to_string(),
                due_at,
                current_owner_email: Some("ops@saber.test".to_string()),
                audit_reference: "audit-123".to_string(),
            })
            .unwrap_err(),
            "invalid_dashboard_record_id"
        );
        assert_eq!(
            validate_dashboard_escalation_request(&DashboardEscalationRequest {
                record_kind: "task".to_string(),
                record_id,
                escalation_type: "duplicate".to_string(),
                reason: "Too short".to_string(),
                target_manager_email: "not-email".to_string(),
                severity: "unknown".to_string(),
                due_at: Utc::now() - Duration::minutes(5),
                current_owner_email: Some("bad-owner".to_string()),
                audit_reference: String::new(),
            })
            .unwrap_err(),
            "invalid_dashboard_escalation"
        );
    }

    #[test]
    fn dashboard_shift_handoff_route_is_permissioned_idempotent_audited_and_hydrated() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../migrations/0357_dashboard_shift_handoffs.sql").to_ascii_lowercase();

        assert_eq!(DASHBOARD_SHIFT_HANDOFF_ROUTE, "/actions/shift-handoff");
        assert!(source.contains(
            ".route(DASHBOARD_SHIFT_HANDOFF_ROUTE, post(dashboard_shift_handoff_endpoint))"
        ));
        assert!(source.contains("DashboardShiftHandoffRequest"));
        assert!(source.contains("validate_dashboard_shift_handoff_request"));
        assert!(source.contains("dashboard_action_requires_permission(&user, \"shift-handoff\""));
        assert!(source.contains("\"POST /api/dashboard/actions/shift-handoff\""));
        assert!(source.contains("inspector_shift_handoff"));
        assert!(source.contains("dashboard_insert_shift_handoff"));
        assert!(source.contains("dashboard_shift_handoff_activity"));
        assert!(source.contains("dashboard_shift_handoff_from_parts"));
        assert!(source.contains("dashboard_action_forbidden"));
        assert!(migration.contains("create table if not exists dashboard_shift_handoffs"));
        assert!(migration.contains("next_shift_owner_user_id"));
        assert!(migration.contains("unresolved_risk_acceptance"));
        assert!(migration.contains("manager_signoff"));
        assert!(route_docs.contains("POST /api/dashboard/actions/shift-handoff"));
    }

    #[test]
    fn dashboard_shift_handoff_validation_requires_owner_risk_signoff_and_timestamp() {
        let record_id = Uuid::new_v4().to_string();
        let timestamp = Utc::now();

        assert_eq!(
            validate_dashboard_shift_handoff_request(&DashboardShiftHandoffRequest {
                record_kind: "load".to_string(),
                record_id: record_id.clone(),
                next_shift_owner_email: "next@saber.test".to_string(),
                unresolved_risk_acceptance: true,
                manager_signoff: true,
                handoff_at: timestamp,
                notes: "Late risk accepted with next tracking check due.".to_string(),
                blockers: vec!["late_risk".to_string(), "failed_integration".to_string()],
                stale_work: vec!["tracking_check".to_string()],
                owner_changes: vec!["ops@saber.test -> next@saber.test".to_string()],
                open_exceptions: vec!["missing_document".to_string()],
                failed_integrations: vec!["stloads_sync".to_string()],
            }),
            Ok(())
        );
        assert_eq!(
            validate_dashboard_shift_handoff_request(&DashboardShiftHandoffRequest {
                record_kind: "load".to_string(),
                record_id: "bad".to_string(),
                next_shift_owner_email: "next@saber.test".to_string(),
                unresolved_risk_acceptance: true,
                manager_signoff: true,
                handoff_at: timestamp,
                notes: "Late risk accepted with next tracking check due.".to_string(),
                blockers: vec![],
                stale_work: vec![],
                owner_changes: vec![],
                open_exceptions: vec![],
                failed_integrations: vec![],
            })
            .unwrap_err(),
            "invalid_dashboard_record_id"
        );
        assert_eq!(
            validate_dashboard_shift_handoff_request(&DashboardShiftHandoffRequest {
                record_kind: "task".to_string(),
                record_id,
                next_shift_owner_email: "not-email".to_string(),
                unresolved_risk_acceptance: false,
                manager_signoff: false,
                handoff_at: timestamp,
                notes: "short".to_string(),
                blockers: vec!["late_risk".to_string()],
                stale_work: vec![],
                owner_changes: vec![],
                open_exceptions: vec![],
                failed_integrations: vec![],
            })
            .unwrap_err(),
            "invalid_dashboard_shift_handoff"
        );
    }

    #[test]
    fn dashboard_alert_rules_routes_are_saved_permissioned_evaluated_and_audited() {
        let source = include_str!("dashboard.rs");
        let migration =
            include_str!("../../migrations/0358_dashboard_alert_rules.sql").to_ascii_lowercase();
        let route_docs = include_str!("../../../apiroutes.md");

        assert_eq!(DASHBOARD_ALERT_RULES_ROUTE, "/alert-rules");
        assert_eq!(DASHBOARD_ALERT_RULE_EVALUATE_ROUTE, "/alert-rules/evaluate");
        assert!(source.contains(".route(DASHBOARD_ALERT_RULES_ROUTE, get(dashboard_alert_rules_endpoint).post(post_dashboard_alert_rule_endpoint))"));
        assert!(source.contains(
            ".route(DASHBOARD_ALERT_RULE_EVALUATE_ROUTE, post(dashboard_alert_rule_evaluate_endpoint))"
        ));
        assert!(source.contains("validate_dashboard_alert_rule_request"));
        assert!(source.contains("dashboard_evaluate_alert_rule"));
        assert!(source.contains("dashboard_alert_rule_result_is_visible_to_user"));
        assert!(source.contains("inspector_alert_rule_create"));
        assert!(source.contains("inspector_alert_rule_evaluate"));
        assert!(source.contains("\"POST /api/dashboard/alert-rules\""));
        assert!(source.contains("\"POST /api/dashboard/alert-rules/evaluate\""));
        assert!(migration.contains("create table if not exists dashboard_alert_rules"));
        assert!(migration.contains("unassigned_count"));
        assert!(migration.contains("late_risk"));
        assert!(migration.contains("document_missing"));
        assert!(migration.contains("edi_failed"));
        assert!(migration.contains("tracking_stale"));
        assert!(migration.contains("billing_ready"));
        assert!(migration.contains("failed_loadboard_push"));
        assert!(migration.contains("owner_overload"));
        assert!(route_docs.contains("POST /api/dashboard/alert-rules"));
        assert!(route_docs.contains("POST /api/dashboard/alert-rules/evaluate"));
    }

    #[test]
    fn dashboard_alert_rule_validation_thresholds_schedule_and_permission_redaction_are_stable() {
        let request = DashboardAlertRuleRequest {
            name: "Late risk watch".to_string(),
            rule_type: "late_risk".to_string(),
            scope: "company".to_string(),
            threshold: 2,
            schedule: "hourly".to_string(),
            notification_target: "ops@example.com".to_string(),
            next_run_at: Utc::now() + Duration::hours(1),
        };
        assert!(validate_dashboard_alert_rule_request(&request).is_ok());

        assert_eq!(
            validate_dashboard_alert_rule_request(&DashboardAlertRuleRequest {
                threshold: 0,
                ..request.clone()
            })
            .unwrap_err(),
            "invalid_dashboard_alert_rule"
        );
        assert_eq!(
            validate_dashboard_alert_rule_request(&DashboardAlertRuleRequest {
                rule_type: "restricted-records".to_string(),
                ..request.clone()
            })
            .unwrap_err(),
            "invalid_dashboard_alert_rule_type"
        );
        assert_eq!(
            validate_dashboard_alert_rule_request(&DashboardAlertRuleRequest {
                schedule: "whenever".to_string(),
                ..request.clone()
            })
            .unwrap_err(),
            "invalid_dashboard_alert_rule"
        );

        let documents_rule = DashboardAlertRule {
            id: Uuid::new_v4().to_string(),
            name: "Docs missing".to_string(),
            rule_type: "document_missing".to_string(),
            owner_email: "ops@example.com".to_string(),
            scope: "company".to_string(),
            threshold: 1,
            schedule: "hourly".to_string(),
            notification_target: "ops@example.com".to_string(),
            last_run_at: None,
            next_run_at: request.next_run_at,
            result_count: Some(4),
            result_state: "triggered".to_string(),
            route_target: "/dashboard?section=exceptions".to_string(),
            restricted: false,
        };
        let redacted =
            dashboard_alert_rule_result_for_user(documents_rule, &user(vec!["search.read"]));
        assert!(redacted.restricted);
        assert_eq!(redacted.result_count, None);
        assert_eq!(redacted.result_state, "restricted");
        assert_eq!(
            dashboard_alert_rule_type("stale_row_age"),
            Some("row_aging")
        );
        assert_eq!(
            dashboard_alert_rule_route_target("row_aging"),
            "/dashboard?aging=stale"
        );
        let (_, waiting_state) = dashboard_export_row_aging(
            "waiting_external_party",
            Some("ops@saber.test"),
            Utc::now() - Duration::hours(2),
            None,
        );
        assert_eq!(waiting_state, "waiting");
    }

    #[test]
    fn dashboard_forecast_route_windows_permissions_stale_sources_and_export_are_wired() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        assert_eq!(DASHBOARD_FORECAST_ROUTE, "/forecast");
        assert!(
            source.contains(".route(DASHBOARD_FORECAST_ROUTE, get(dashboard_forecast_endpoint))")
        );
        assert!(source.contains("dashboard_forecast_windows"));
        assert!(source.contains("dashboard_forecast_panel_for_window"));
        assert!(source.contains("dashboard_forecast_panel_for_user"));
        assert!(source.contains("dashboard_forecast_export_csv"));
        assert!(source.contains("\"GET /api/dashboard/forecast\""));
        assert!(source.contains("\"forecast\" =>"));
        assert_eq!(dashboard_forecast_windows(), [2, 4, 8, 24]);
        assert!(route_docs.contains("GET /api/dashboard/forecast"));
        assert!(route_docs.contains("forecast_risk_state"));
    }

    #[test]
    fn dashboard_today_tomorrow_operating_view_windows_export_permissions_and_routes_are_wired() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let windows = dashboard_operating_windows(
            DateTime::parse_from_rfc3339("2026-06-13T15:30:00Z")
                .unwrap()
                .with_timezone(&Utc),
        );

        assert_eq!(windows[0].window_key, "today");
        assert_eq!(
            windows[0].window_start_at.to_rfc3339(),
            "2026-06-13T00:00:00+00:00"
        );
        assert_eq!(
            windows[0].window_end_at.to_rfc3339(),
            "2026-06-14T00:00:00+00:00"
        );
        assert_eq!(windows[1].window_key, "tomorrow");
        assert_eq!(
            windows[1].window_start_at.to_rfc3339(),
            "2026-06-14T00:00:00+00:00"
        );
        assert_eq!(windows[2].window_key, "overnight");
        assert_eq!(
            windows[2].window_start_at.to_rfc3339(),
            "2026-06-13T18:00:00+00:00"
        );
        assert_eq!(
            windows[2].window_end_at.to_rfc3339(),
            "2026-06-14T06:00:00+00:00"
        );

        let mut panel = dashboard_forecast_empty_panel(24);
        dashboard_apply_operating_window(&mut panel, &windows[0]);
        panel.overnight_handoffs = 2;
        panel.tenders = 1;
        panel.document_deadlines = 1;
        panel.tracking_checkins = 1;
        assert_eq!(panel.operating_window.as_deref(), Some("today"));
        assert_eq!(dashboard_forecast_risk_state(&panel), "high");

        let redacted = dashboard_forecast_panel_for_user(panel, &user(vec!["search.read"]));
        assert!(redacted.restricted);
        assert_eq!(redacted.overnight_handoffs, 0);
        assert!(source.contains("dashboard_forecast_operating_panel_for_window"));
        assert!(source.contains("operating_window,window_start,window_end,overnight_handoffs"));
        assert!(route_docs.contains("dashboard_today_tomorrow_operating_view"));
        assert!(route_docs.contains("GET /api/dashboard/forecast"));
        assert!(route_docs.contains("GET /api/dashboard/export?section=forecast"));
    }

    #[test]
    fn dashboard_forecast_queries_do_not_require_task_condition_key_column() {
        let source = include_str!("dashboard.rs");
        let forecast_query = source
            .split("async fn dashboard_forecast_panel_for_window")
            .nth(1)
            .and_then(|body| body.split("fn dashboard_forecast_empty_panel").next())
            .expect("forecast query source");

        assert!(
            !forecast_query.contains("condition_key"),
            "dashboard forecast must stay compatible with production tasks schema without condition_key"
        );
        let runtime_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("dashboard runtime source");
        assert!(
            !runtime_source.contains("lower(condition_key)")
                && !runtime_source.contains("coalesce(condition_key"),
            "dashboard runtime SQL must not require the non-production tasks.condition_key column"
        );
    }

    #[test]
    fn dashboard_forecast_redacts_permissioned_domains_and_preserves_empty_windows() {
        let panel = DashboardForecastPanel {
            operating_window: None,
            window_start_at: None,
            window_end_at: None,
            window_hours: 4,
            pickup_count: 2,
            delivery_count: 3,
            billing_packets: 5,
            tenders: 1,
            document_deadlines: 4,
            tracking_checkins: 6,
            customer_escalations: 2,
            overnight_handoffs: 0,
            risk_state: "high".to_string(),
            stale_source: false,
            restricted: false,
            route_target: "/dashboard?forecast_window=4".to_string(),
        };
        let redacted = dashboard_forecast_panel_for_user(panel, &user(vec!["search.read"]));
        assert!(redacted.restricted);
        assert_eq!(redacted.pickup_count, 0);
        assert_eq!(redacted.delivery_count, 0);
        assert_eq!(redacted.billing_packets, 0);
        assert_eq!(redacted.document_deadlines, 0);
        assert_eq!(redacted.tracking_checkins, 0);
        assert_eq!(redacted.customer_escalations, 0);
        assert_eq!(redacted.risk_state, "restricted");

        let empty = dashboard_forecast_empty_panel(8);
        assert_eq!(empty.window_hours, 8);
        assert_eq!(empty.risk_state, "clear");
        assert_eq!(empty.route_target, "/dashboard?forecast_window=8");
    }

    #[test]
    fn dashboard_panel_freshness_tracks_live_cached_stale_degraded_failed_and_permission_hidden() {
        let mut response = empty_dashboard_response_for_user(&user(vec!["search.read"]));
        response.summary.last_refreshed_at = Some(Utc::now());
        response.activity.push(DashboardActivity {
            id: Uuid::new_v4().to_string(),
            activity_type: "status".to_string(),
            actor: Some("ops@example.com".to_string()),
            source_record_id: Some(Uuid::new_v4().to_string()),
            source_record_kind: Some("load".to_string()),
            message: "Updated load".to_string(),
            occurred_at: Utc::now(),
            route_target: Some("/loads/1".to_string()),
        });
        response.health.push(DashboardHealth {
            provider: "database".to_string(),
            state: "degraded".to_string(),
            latency_ms: Some(900),
            last_checked_at: Some(Utc::now()),
            failure_reason: Some("slow".to_string()),
        });
        response
            .warnings
            .push(dashboard_stale_section_warning("loads"));

        let freshness = dashboard_panel_freshness_for_response(
            &response,
            &user(vec!["search.read"]),
            Some(Utc::now()),
        );
        assert!(freshness
            .iter()
            .any(|item| item.section == "summary" && item.state == "cached"));
        assert!(freshness
            .iter()
            .any(|item| item.section == "loads" && item.state == "failed"));
        assert!(freshness
            .iter()
            .any(|item| item.section == "health" && item.state == "permission-hidden"));
        assert!(freshness
            .iter()
            .any(|item| item.section == "activity" && item.state == "cached"));

        let admin_freshness = dashboard_panel_freshness_for_response(
            &response,
            &user(vec!["search.read", "search.admin"]),
            Some(Utc::now()),
        );
        assert!(admin_freshness
            .iter()
            .any(|item| item.section == "health" && item.state == "degraded"));
    }

    #[test]
    fn dashboard_panel_freshness_is_documented_in_exports_and_route_docs() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        assert!(source.contains("DashboardPanelFreshness"));
        assert!(source.contains("dashboard_panel_freshness_for_response"));
        assert!(source.contains("dashboard_export_freshness_metadata"));
        assert!(source.contains("freshness_state"));
        assert!(route_docs.contains("panel_freshness"));
        assert!(route_docs.contains("freshness_state"));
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
    fn dashboard_bulk_review_route_calculates_safety_preview_and_confirmation() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let duplicate_id = Uuid::new_v4().to_string();
        let request = DashboardBulkRequest {
            action: "status".to_string(),
            record_kind: "task".to_string(),
            record_ids: vec![duplicate_id.clone(), duplicate_id],
            status: Some("completed".to_string()),
            ..DashboardBulkRequest::default()
        };
        let preview = dashboard_bulk_preview_for_request("task", &request, 1, 1, 2, 1, 1, 1, 1);

        assert_eq!(DASHBOARD_BULK_REVIEW_ROUTE, "/bulk/review");
        assert!(source
            .contains(".route(DASHBOARD_BULK_REVIEW_ROUTE, post(dashboard_bulk_review_endpoint))"));
        assert!(source.contains("DashboardBulkPreview"));
        assert!(source.contains("DashboardBulkPreviewRow"));
        assert!(source.contains("dashboard_bulk_preview_for_request"));
        assert!(source.contains("dashboard_bulk_requires_confirmation"));
        assert_eq!(preview.affected, 1);
        assert_eq!(preview.skipped, 1);
        assert_eq!(preview.blocked, 2);
        assert_eq!(preview.stale, 1);
        assert_eq!(preview.permission_denied, 1);
        assert_eq!(preview.already_complete, 1);
        assert_eq!(preview.error_prone, 1);
        assert!(preview.requires_confirmation);
        assert!(preview.reasons.contains(&"risky_action".to_string()));
        assert!(preview.reasons.contains(&"blocked_records".to_string()));
        assert!(source.contains("dashboard_bulk_confirmation_required"));
        assert!(route_docs.contains("POST /api/dashboard/bulk/review"));
    }

    #[test]
    fn dashboard_bulk_review_audits_preview_confirmation_partial_and_failure() {
        let source = include_str!("dashboard.rs");
        let mut request = DashboardBulkRequest {
            action: "assign".to_string(),
            record_kind: "exception".to_string(),
            record_ids: vec![Uuid::new_v4().to_string()],
            assignee_email: Some("ops@sabertechlogistics.com".to_string()),
            ..DashboardBulkRequest::default()
        };

        assert!(dashboard_bulk_action_is_risky(&request));
        assert!(!dashboard_bulk_request_is_confirmed(&request));
        request.confirmed = Some(true);
        assert!(dashboard_bulk_request_is_confirmed(&request));

        for operation in [
            "dashboard_bulk_preview",
            "dashboard_bulk_confirmed",
            "dashboard_bulk_completed",
            "dashboard_bulk_partial_success",
            "dashboard_bulk_failed",
        ] {
            assert!(
                source.contains(operation),
                "missing dashboard bulk audit operation {operation}"
            );
        }
        assert!(source.contains("dashboard_bulk_review_audit_filters"));
        assert!(source.contains("POST /api/dashboard/bulk/review"));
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
                confirmed: None,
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
                confirmed: None,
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
            "id,title,status,priority,owner,queue,due,source_kind,source_id,source,updated,sla,escalation_state,age_seconds,age_state,route\n"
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
    fn dashboard_task_search_filter_export_polish_contract_covers_enterprise_filters_and_formats() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "team: Option<String>",
            "created: Option<String>",
            "created_from: Option<String>",
            "created_to: Option<String>",
            "customer: Option<String>",
            "carrier: Option<String>",
            "watcher: Option<String>",
            "blocker: Option<String>",
            "format: Option<String>",
            "team_pattern",
            "customer_pattern",
            "carrier_pattern",
            "watcher_pattern",
            "blocker_filter",
            "created_filter",
            "created_from",
            "created_to",
            "normalize_task_created_filter",
            "normalize_dashboard_export_format",
            "dashboard_task_export_metadata",
            "dashboard_streaming_excel_response",
            "\"generated_at\"",
            "\"applied_filters\"",
            "\"redaction\"",
            "\"format\"",
            "task_export_excel",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "GET /api/dashboard/export?section=tasks&format=excel",
            "GET /api/dashboard/export?section=tasks&format=csv",
        ] {
            assert!(
                source.contains(expected),
                "missing task search/export polish source contract {expected}"
            );
        }

        let spec = normalize_dashboard_tasks_query(DashboardTasksQuery {
            q: Some("late pickup".to_string()),
            owner: Some("ops@saber.example".to_string()),
            team: Some("dispatch floor".to_string()),
            status: Some("open".to_string()),
            priority: Some("high".to_string()),
            due: Some("today".to_string()),
            sla: Some("overdue".to_string()),
            source: Some("stloads".to_string()),
            related_type: Some("load".to_string()),
            related: Some("LD-1001".to_string()),
            customer: Some("Acme".to_string()),
            carrier: Some("Roadrunner".to_string()),
            blocker: Some("blocked".to_string()),
            watcher: Some("supervisor@saber.example".to_string()),
            created: Some("this_week".to_string()),
            created_from: Some("2026-06-01T00:00:00Z".to_string()),
            created_to: Some("2026-06-15T23:59:59Z".to_string()),
            format: Some("excel".to_string()),
            ..DashboardTasksQuery::default()
        })
        .expect("enterprise task filters normalize");
        assert_eq!(spec.team_pattern.as_deref(), Some("%dispatch floor%"));
        assert_eq!(spec.customer_pattern.as_deref(), Some("%Acme%"));
        assert_eq!(spec.carrier_pattern.as_deref(), Some("%Roadrunner%"));
        assert_eq!(
            spec.watcher_pattern.as_deref(),
            Some("%supervisor@saber.example%")
        );
        assert_eq!(spec.blocker_filter.as_deref(), Some("blocked"));
        assert_eq!(spec.created_filter.as_deref(), Some("this_week"));
        assert_eq!(spec.export_format.as_str(), "excel");

        assert_eq!(
            normalize_dashboard_export_format(Some("xlsx"))
                .unwrap()
                .as_str(),
            "excel"
        );
        assert_eq!(
            normalize_dashboard_export_format(Some("csv"))
                .unwrap()
                .as_str(),
            "csv"
        );
        assert_eq!(
            normalize_dashboard_export_format(Some("pdf")),
            Err("invalid_dashboard_export_format")
        );

        for expected in [
            "Tasks search, filtering, and export polish:",
            "GET /api/tasks",
            "GET /api/dashboard/tasks",
            "GET /api/dashboard/export?section=tasks&format=csv",
            "GET /api/dashboard/export?section=tasks&format=excel",
            "owner, team, status, priority, due date, SLA state, source module, source record, customer, carrier, blocker, watcher, and created date",
            "CSV and Excel exports",
            "readable headers",
            "applied-filter summary",
            "generated timestamp",
            "redaction",
            "stable column order",
            "tenant isolation",
            "task_export_excel",
            "task_export_csv",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task search/export route doc {expected}"
            );
        }
    }

    #[test]
    fn dashboard_export_review_route_builds_review_requires_confirmation_and_audits_outcomes() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let query = DashboardExportQuery {
            section: Some("tasks".to_string()),
            q: Some("SBR-1001".to_string()),
            owner: Some("ops@saber.test".to_string()),
            view: Some("overdue".to_string()),
            confirmed: Some(false),
            selected_count: Some(3),
            role_mode: Some("manager".to_string()),
            ..DashboardExportQuery::default()
        };
        let review = dashboard_export_review_for_query("tasks", &query, 120, Some("stale"));

        assert_eq!(DASHBOARD_EXPORT_REVIEW_ROUTE, "/export/review");
        assert!(source.contains(
            ".route(DASHBOARD_EXPORT_REVIEW_ROUTE, post(dashboard_export_review_endpoint))"
        ));
        assert!(source.contains("dashboard_export_review_for_query"));
        assert!(source.contains("dashboard_export_review_requires_confirmation"));
        assert!(source.contains("dashboard_export_review_audit"));
        assert!(source.contains("dashboard_export_confirmed"));
        assert!(source.contains("dashboard_export_cancelled"));
        assert!(source.contains("dashboard_export_denied"));
        assert!(source.contains("dashboard_export_failed"));
        assert_eq!(review.section, "tasks");
        assert_eq!(review.row_count, 120);
        assert_eq!(review.selected_row_count, 3);
        assert_eq!(review.role_mode.as_deref(), Some("manager"));
        assert_eq!(review.freshness_state.as_deref(), Some("stale"));
        assert!(review.requires_confirmation);
        assert!(review.reasons.contains(&"high_row_count".to_string()));
        assert!(review.reasons.contains(&"stale_data".to_string()));
        assert!(route_docs.contains("POST /api/dashboard/export/review"));
    }

    #[test]
    fn dashboard_export_review_redaction_and_permission_rules_are_stable() {
        let restricted_query = DashboardExportQuery {
            section: Some("tasks".to_string()),
            r#type: Some("billing_review".to_string()),
            confirmed: Some(true),
            ..DashboardExportQuery::default()
        };
        let review =
            dashboard_export_review_for_query("tasks", &restricted_query, 25, Some("live"));
        assert_eq!(review.redaction_state, "restricted");
        assert!(review
            .permission_restrictions
            .contains(&SEARCH_ACCOUNTING.to_string()));
        assert!(review.requires_confirmation);
        assert!(review.reasons.contains(&"restricted_export".to_string()));

        let broad = DashboardExportQuery {
            section: Some("loads".to_string()),
            ..DashboardExportQuery::default()
        };
        let broad_review = dashboard_export_review_for_query("loads", &broad, 1, Some("live"));
        assert!(broad_review.requires_confirmation);
        assert!(broad_review.reasons.contains(&"broad_export".to_string()));
        assert!(!dashboard_export_review_is_confirmed(&broad));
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
            "POST /api/dashboard/actions/escalate",
            "POST /api/dashboard/actions/shift-handoff",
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
            "inspector_escalate",
            "inspector_shift_handoff",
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
            "POST /api/dashboard/actions/pin",
            "POST /api/dashboard/actions/escalate",
            "POST /api/dashboard/actions/shift-handoff",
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
        assert!(dashboard_action_requires_permission(&admin, "pin", "load").is_ok());
        assert!(dashboard_action_requires_permission(&operator, "pin", "load").is_err());
        assert!(dashboard_action_requires_permission(&admin, "escalate", "load").is_ok());
        assert!(dashboard_action_requires_permission(&operator, "escalate", "load").is_err());
        assert!(dashboard_action_requires_permission(&admin, "shift-handoff", "load").is_ok());
        assert!(dashboard_action_requires_permission(&operator, "shift-handoff", "load").is_err());
    }

    #[test]
    fn dashboard_pin_request_requires_complete_future_admin_safe_payload() {
        fn pin_request() -> DashboardPinRequest {
            DashboardPinRequest {
                record_kind: "load".to_string(),
                record_id: "00000000-0000-0000-0000-000000000080".to_string(),
                reason: "Pinned for manager critical work review".to_string(),
                owner_email: "manager@sabertechlogistics.com".to_string(),
                expires_at: Some(Utc::now() + chrono::Duration::hours(4)),
                audit_reference: "audit-pin-80".to_string(),
            }
        }

        let valid = pin_request();

        assert!(validate_dashboard_pin_request(&valid).is_ok());

        let mut expired = pin_request();
        expired.expires_at = Some(Utc::now() - chrono::Duration::minutes(1));
        assert_eq!(
            validate_dashboard_pin_request(&expired),
            Err("invalid_dashboard_pin_expiration")
        );

        let mut weak_reason = pin_request();
        weak_reason.reason = "short".to_string();
        assert_eq!(
            validate_dashboard_pin_request(&weak_reason),
            Err("invalid_dashboard_pin")
        );

        let mut invalid_owner = pin_request();
        invalid_owner.owner_email = "manager".to_string();
        assert_eq!(
            validate_dashboard_pin_request(&invalid_owner),
            Err("invalid_dashboard_pin_owner")
        );
    }

    #[test]
    fn dashboard_exception_root_cause_contract_covers_mapping_correction_export_alert_audit_and_permissions(
    ) {
        let source = include_str!("dashboard.rs");
        let migration = include_str!("../../migrations/0361_dashboard_exception_root_causes.sql");
        let route_docs = include_str!("../../../apiroutes.md");
        let request = DashboardRootCauseRequest {
            record_kind: "exception".to_string(),
            record_id: "00000000-0000-0000-0000-000000000084".to_string(),
            root_cause: "internal owner".to_string(),
            reason: "Corrected after manager review".to_string(),
            audit_reference: "audit-root-cause-84".to_string(),
        };
        let admin = user(vec!["search.admin"]);
        let operator = user(vec!["search.read"]);

        assert_eq!(DASHBOARD_ROOT_CAUSE_ROUTE, "/actions/root-cause");
        assert!(source
            .contains(".route(DASHBOARD_ROOT_CAUSE_ROUTE, post(dashboard_root_cause_endpoint))"));
        assert!(source.contains("POST /api/dashboard/actions/root-cause"));
        assert!(source.contains("inspector_root_cause_update"));
        assert!(source.contains("dashboard_insert_exception_root_cause"));
        assert!(source.contains("dashboard_root_cause_audit_filters"));
        assert!(validate_dashboard_root_cause_request(&request).is_ok());
        assert_eq!(
            dashboard_exception_root_cause_token("internal owner"),
            Some("internal_owner")
        );
        assert_eq!(
            dashboard_exception_root_cause("Carrier no-show", "load", "open"),
            "carrier"
        );
        assert_eq!(
            validate_dashboard_root_cause_request(&DashboardRootCauseRequest {
                root_cause: "bad".to_string(),
                ..request.clone()
            }),
            Err("invalid_dashboard_root_cause")
        );
        assert!(dashboard_action_requires_permission(&admin, "root-cause", "exception").is_ok());
        assert!(
            dashboard_action_requires_permission(&operator, "root-cause", "exception").is_err()
        );
        assert_eq!(
            dashboard_alert_rule_type("root_cause"),
            Some("exception_root_cause")
        );
        assert_eq!(
            dashboard_alert_rule_route_target("exception_root_cause"),
            "/dashboard?section=exceptions&root_cause=unknown"
        );
        assert!(migration.contains("create table if not exists dashboard_exception_root_causes"));
        assert!(migration.contains("root_cause in"));
        assert!(source.contains("root_cause,source_kind"));
        assert!(source.contains("query.root_cause.as_deref()"));
        assert!(route_docs.contains("dashboard_exception_root_cause"));
        assert!(route_docs.contains("POST /api/dashboard/actions/root-cause"));
    }

    #[test]
    fn dashboard_manager_notes_contract_covers_crud_redaction_export_safety_audit_and_permissions()
    {
        let source = include_str!("dashboard.rs");
        let migration = include_str!("../../migrations/0362_dashboard_manager_notes.sql");
        let route_docs = include_str!("../../../apiroutes.md");
        let admin = user(vec!["search.admin"]);
        let operator = user(vec!["search.read"]);
        let request = DashboardManagerNoteRequest {
            record_kind: "load".to_string(),
            record_id: "00000000-0000-0000-0000-000000000085".to_string(),
            body: "Manager reviewed escalation and approved handoff context".to_string(),
            visibility: "internal".to_string(),
            audit_reference: "audit-manager-note-85".to_string(),
        };
        let update = DashboardManagerNoteUpdateRequest {
            body: Some("Edited manager handoff context".to_string()),
            redaction_reason: None,
            audit_reference: "audit-manager-note-edit-85".to_string(),
        };

        assert_eq!(DASHBOARD_MANAGER_NOTES_ROUTE, "/manager-notes");
        assert_eq!(DASHBOARD_MANAGER_NOTE_ROUTE, "/manager-notes/:note_id");
        assert_eq!(
            DASHBOARD_MANAGER_NOTE_REDACT_ROUTE,
            "/manager-notes/:note_id/redact"
        );
        assert!(source.contains(".route(DASHBOARD_MANAGER_NOTES_ROUTE, get(dashboard_manager_notes_endpoint).post(post_dashboard_manager_note_endpoint))"));
        assert!(source.contains(
            ".route(DASHBOARD_MANAGER_NOTE_ROUTE, patch(patch_dashboard_manager_note_endpoint))"
        ));
        assert!(source.contains(
            ".route(DASHBOARD_MANAGER_NOTE_REDACT_ROUTE, post(redact_dashboard_manager_note_endpoint))"
        ));
        assert!(validate_dashboard_manager_note_request(&request).is_ok());
        assert!(validate_dashboard_manager_note_update_request(&update, false).is_ok());
        assert!(validate_dashboard_manager_note_update_request(
            &DashboardManagerNoteUpdateRequest {
                body: None,
                redaction_reason: Some("Contains restricted customer note".to_string()),
                audit_reference: "audit-manager-note-redact-85".to_string(),
            },
            true
        )
        .is_ok());
        assert!(dashboard_action_requires_permission(&admin, "manager-note", "load").is_ok());
        assert!(dashboard_action_requires_permission(&operator, "manager-note", "load").is_err());
        assert!(source.contains("dashboard_attach_manager_notes"));
        assert!(source.contains("inspector_manager_note_create"));
        assert!(source.contains("inspector_manager_note_edit"));
        assert!(source.contains("inspector_manager_note_redact"));
        assert!(source.contains("manager_notes.clear()"));
        let loads_csv =
            "id,load_number,status,customer,origin,destination,pickup,delivery,carrier,owner,updated";
        assert!(!loads_csv.contains("manager_notes"));
        assert!(!DASHBOARD_TASK_EXPORT_COLUMNS.contains(&"manager_notes"));
        assert!(migration.contains("create table if not exists dashboard_manager_notes"));
        assert!(migration.contains("visibility text not null default 'internal'"));
        assert!(route_docs.contains("dashboard_manager_notes"));
        assert!(route_docs.contains("GET /api/dashboard/manager-notes"));
        assert!(route_docs.contains("POST /api/dashboard/manager-notes"));
        assert!(route_docs.contains("PATCH /api/dashboard/manager-notes/:note_id"));
        assert!(route_docs.contains("POST /api/dashboard/manager-notes/:note_id/redact"));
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
            customer_priority_tier: None,
            customer_sla_minutes: None,
            customer_priority_score: None,
            customer_priority_rationale: None,
            revenue_priority: None,
            margin_priority: None,
            contract_priority: None,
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
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
            route_target: "/loads/00000000-0000-0000-0000-00000000000b".to_string(),
        };

        assert!(source.contains("POST /api/dashboard/actions/push-loadboard"));
        assert!(source.contains("POST /api/loadboard/stloads/push"));
        assert!(source.contains("\"bid_number\""));
        assert!(source.contains("\"broker_contact\""));
        assert!(source.contains("\"carrier_workflow_state\": \"broker_review_required\""));
        assert!(source.contains("\"auto_award_allowed\": false"));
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
            customer_priority_tier: None,
            customer_sla_minutes: None,
            customer_priority_score: None,
            customer_priority_rationale: None,
            revenue_priority: None,
            margin_priority: None,
            contract_priority: None,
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
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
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
            customer_priority_tier: None,
            customer_sla_minutes: None,
            customer_priority_score: None,
            customer_priority_rationale: None,
            revenue_priority: None,
            margin_priority: None,
            contract_priority: None,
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
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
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
        assert_eq!(
            normalize_task_saved_view(Some("team-queue")).unwrap(),
            "team_queue"
        );
        assert_eq!(
            normalize_task_saved_view(Some("due-soon")).unwrap(),
            "due_soon"
        );
        assert_eq!(
            normalize_task_saved_view(Some("blocked")).unwrap(),
            "blocked"
        );
        assert_eq!(
            normalize_task_saved_view(Some("escalated")).unwrap(),
            "escalated"
        );
        assert_eq!(
            normalize_task_saved_view(Some("completed")).unwrap(),
            "completed"
        );
        assert_eq!(
            normalize_task_saved_view(Some("archived")).unwrap(),
            "archived"
        );
        assert!(tasks_query.contains("tasks.assigned_user_id is null"));
        assert!(tasks_query.contains("tasks.due_at < now()"));
        assert!(tasks_query.contains("$9::text <> 'due_soon'"));
        assert!(tasks_query.contains("$9::text <> 'blocked'"));
        assert!(tasks_query.contains("$9::text <> 'escalated'"));
        assert!(tasks_query.contains("$9::text <> 'completed'"));
        assert!(tasks_query.contains("$9::text <> 'archived'"));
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
        let role_mode_migration = include_str!("../../migrations/0355_dashboard_role_modes.sql");

        assert!(source.contains(
            "get(dashboard_preferences_endpoint).put(put_dashboard_preferences_endpoint)"
        ));
        assert!(source.contains("where user_id = $1"));
        assert!(source.contains("selected_mode"));
        assert!(source.contains("dashboard_company_scope(&user).unwrap_or_default()"));
        assert!(source.contains("on conflict (user_id) do update"));
        assert!(source.contains("DashboardPreferences"));
        assert!(migration.contains("create table if not exists dashboard_preferences"));
        assert!(migration.contains("user_id uuid not null unique references users(id)"));
        assert!(migration.contains("company_name text"));
        assert!(migration.contains("saved_layouts jsonb not null default '[]'::jsonb"));
        assert!(role_mode_migration.contains("add column if not exists selected_mode text"));
        assert!(role_mode_migration.contains("dashboard_preferences_selected_mode_idx"));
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
            "POST /api/dashboard/actions/shift-handoff",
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
