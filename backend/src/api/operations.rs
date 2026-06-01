use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Datelike, Timelike, Utc, Weekday};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::{
    api::{
        auth::{require_user, AuthUser},
        permissions::{has_permission, SEARCH_READ},
    },
    state::AppState,
};

pub(crate) const OPERATIONS_COMMAND_CENTER_ROUTE: &str = "/command-center";
pub(crate) const OPERATIONS_EXCEPTIONS_ROUTE: &str = "/exceptions";
pub(crate) const OPERATIONS_PREFERENCES_ROUTE: &str = "/preferences";
pub(crate) const OPERATIONS_SLA_RULES_ROUTE: &str = "/sla-rules";
const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;
const DEFAULT_SORT: &str = "priority_desc";

pub fn operations_routes() -> Router<AppState> {
    Router::new()
        .route(
            OPERATIONS_COMMAND_CENTER_ROUTE,
            get(operations_command_center),
        )
        .route(OPERATIONS_EXCEPTIONS_ROUTE, get(get_operations_exceptions))
        .route(
            OPERATIONS_EXCEPTIONS_ROUTE,
            post(create_operations_exception),
        )
        .route(
            "/exceptions/:exception_id",
            patch(update_operations_exception),
        )
        .route(
            "/exceptions/:exception_id/assign",
            post(assign_operations_exception),
        )
        .route(
            "/exceptions/:exception_id/escalate",
            post(escalate_operations_exception),
        )
        .route(
            "/exceptions/:exception_id/resolve",
            post(resolve_operations_exception),
        )
        .route(
            "/exceptions/:exception_id/reopen",
            post(reopen_operations_exception),
        )
        .route(
            OPERATIONS_PREFERENCES_ROUTE,
            get(get_operations_preferences).put(put_operations_preferences),
        )
        .route(
            OPERATIONS_SLA_RULES_ROUTE,
            get(get_operations_sla_rules).post(post_operations_sla_rule),
        )
}

#[derive(Debug, Default, Deserialize)]
struct OperationsCommandCenterQuery {
    limit: Option<i64>,
    cursor: Option<i64>,
    module: Option<String>,
    owner: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    severity: Option<String>,
    due_window: Option<String>,
    unresolved_blockers: Option<bool>,
    sort: Option<String>,
}

#[derive(Debug, Serialize)]
struct OperationsCommandCenterResponse {
    route: &'static str,
    modules: Vec<OperationsModuleSummary>,
    queue: Vec<OperationsCommandCenterItem>,
    filters: OperationsCommandCenterFilters,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
struct OperationsModuleSummary {
    module: &'static str,
    label: &'static str,
    count: usize,
    blockers: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterItem {
    id: String,
    module: String,
    label: String,
    source_route: String,
    record_id: String,
    title: String,
    status: String,
    urgency: String,
    sla_risk: String,
    customer_priority: String,
    revenue_impact: String,
    assigned_owner: String,
    due_time: Option<DateTime<Utc>>,
    blocking_state: String,
    customer: Option<String>,
    carrier: Option<String>,
    severity: String,
    next_action: String,
    responsible_role: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
    escalation_state: String,
    escalation_owner: Option<String>,
    escalation_reason_code: Option<String>,
    escalation_reason: Option<String>,
    escalation_due_time: Option<DateTime<Utc>>,
    escalation_threshold_minutes: Option<i64>,
    sla_timer_kind: String,
    sla_timer_state: String,
    sla_timer_due_time: Option<DateTime<Utc>>,
    sla_timer_minutes_remaining: Option<i64>,
    sla_timer_threshold_minutes: Option<i64>,
    sla_timer_business_calendar: String,
    sla_timer_customer_rule: String,
    sla_timer_reason_code: String,
}

#[derive(Debug, Default, Serialize)]
struct OperationsCommandCenterFilters {
    module: Option<String>,
    owner: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    severity: Option<String>,
    due_window: Option<String>,
    unresolved_blockers: Option<bool>,
    sort: String,
    limit: i64,
    cursor: i64,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsExceptionQuery {
    module: Option<String>,
    severity: Option<String>,
    owner: Option<String>,
    include_audit: Option<bool>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
struct OperationsExceptionResponse {
    route: &'static str,
    exceptions: Vec<OperationsException>,
    filters: OperationsExceptionFilters,
    next_cursor: Option<i64>,
}

#[derive(Debug, Default, Serialize)]
struct OperationsExceptionFilters {
    module: Option<String>,
    severity: Option<String>,
    owner: Option<String>,
    include_audit: bool,
    limit: i64,
    cursor: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsException {
    id: String,
    severity: String,
    owner: String,
    reason_code: String,
    reason: String,
    blocking_status: String,
    next_action: String,
    due_time: Option<DateTime<Utc>>,
    audit_trail: Vec<OperationsExceptionAuditEntry>,
    source_module: String,
    source_route: String,
    related_records: Vec<OperationsExceptionRelatedRecord>,
    responsible_role: String,
    assignment_state: String,
    blocked_state: String,
    reassignment_history: Vec<OperationsExceptionReassignmentEntry>,
    escalation_state: String,
    escalation_owner: Option<String>,
    escalation_reason_code: Option<String>,
    escalation_reason: Option<String>,
    escalation_due_time: Option<DateTime<Utc>>,
    escalation_threshold_minutes: Option<i64>,
    sla_timer_kind: String,
    sla_timer_state: String,
    sla_timer_due_time: Option<DateTime<Utc>>,
    sla_timer_minutes_remaining: Option<i64>,
    sla_timer_threshold_minutes: Option<i64>,
    sla_timer_business_calendar: String,
    sla_timer_customer_rule: String,
    sla_timer_reason_code: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsExceptionAuditEntry {
    action: String,
    actor: String,
    route: String,
    timestamp: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsExceptionReassignmentEntry {
    previous_owner: String,
    new_owner: String,
    actor: String,
    reason: String,
    source_route: String,
    correlation_id: Option<String>,
    timestamp: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsExceptionRelatedRecord {
    record_type: String,
    record_id: String,
    route: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationsUnownedEscalationDecision {
    state: String,
    owner: Option<String>,
    reason_code: Option<String>,
    reason: Option<String>,
    due_time: Option<DateTime<Utc>>,
    threshold_minutes: Option<i64>,
}

#[derive(Debug, Clone, Copy)]
struct OperationsUnownedEscalationRule {
    module: &'static str,
    fallback_owner: &'static str,
    supervisor_owner: &'static str,
    normal_threshold_minutes: i64,
    high_threshold_minutes: i64,
    critical_threshold_minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationsSlaTimerDecision {
    kind: String,
    state: String,
    due_time: Option<DateTime<Utc>>,
    minutes_remaining: Option<i64>,
    threshold_minutes: i64,
    business_calendar: String,
    customer_rule: String,
    reason_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsSlaRuleConfig {
    id: String,
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    service_type: Option<String>,
    module: String,
    priority: Option<String>,
    timer_kind: String,
    threshold_minutes: i64,
    business_calendar: String,
    active: bool,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsSlaRuleQuery {
    module: Option<String>,
    timer_kind: Option<String>,
    active: Option<bool>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
struct OperationsSlaRuleListResponse {
    route: &'static str,
    rules: Vec<OperationsSlaRuleConfig>,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsSlaRuleMutationRequest {
    id: Option<uuid::Uuid>,
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    service_type: Option<String>,
    module: String,
    priority: Option<String>,
    timer_kind: String,
    threshold_minutes: i64,
    business_calendar: Option<String>,
    active: Option<bool>,
    reason: String,
}

#[derive(Debug, Serialize)]
struct OperationsSlaRuleMutationResponse {
    route: &'static str,
    rule: OperationsSlaRuleConfig,
}

#[derive(Debug, FromRow)]
struct OperationsSlaRuleRecord {
    id: uuid::Uuid,
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    service_type: Option<String>,
    module: String,
    priority: Option<String>,
    timer_kind: String,
    threshold_minutes: i32,
    business_calendar: String,
    active: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsExceptionMutationRequest {
    source_module: Option<String>,
    source_route: Option<String>,
    related_record_type: Option<String>,
    related_record_id: Option<String>,
    severity: Option<String>,
    owner: Option<String>,
    reason_code: Option<String>,
    reason: Option<String>,
    blocking_status: Option<String>,
    next_action: Option<String>,
    due_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct OperationsExceptionActionRequest {
    owner: Option<String>,
    reason_code: Option<String>,
    reason: Option<String>,
    next_action: Option<String>,
    severity: Option<String>,
    due_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct OperationsExceptionMutationResponse {
    route: &'static str,
    operation: &'static str,
    exception: OperationsException,
}

#[derive(Debug, FromRow)]
struct OperationsExceptionRecord {
    id: uuid::Uuid,
    source_module: String,
    source_route: String,
    related_record_type: String,
    related_record_id: String,
    severity: String,
    owner: String,
    reason_code: String,
    reason: String,
    blocking_status: String,
    next_action: String,
    due_time: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct OperationsExceptionReassignmentRecord {
    previous_owner: String,
    new_owner: String,
    actor_email: String,
    reason: String,
    source_route: String,
    correlation_id: Option<String>,
    created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsUserPreferences {
    sort: String,
}

impl Default for OperationsUserPreferences {
    fn default() -> Self {
        Self {
            sort: DEFAULT_SORT.to_string(),
        }
    }
}

#[derive(Debug, FromRow)]
struct OperationsQueueRow {
    id: String,
    module: String,
    label: String,
    source_route: String,
    record_id: String,
    title: String,
    status: String,
    urgency: String,
    sla_risk: String,
    customer_priority: String,
    revenue_impact: String,
    assigned_owner: String,
    due_time: Option<DateTime<Utc>>,
    blocking_state: String,
    customer: Option<String>,
    carrier: Option<String>,
    severity: String,
    next_action: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OperationsOwnershipRule {
    module: &'static str,
    responsible_role: &'static str,
    fallback_owner: &'static str,
    safe_default_owner: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationsOwnershipDecision {
    responsible_role: String,
    owner: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
}

async fn operations_command_center(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsCommandCenterQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_command_center_from_db(db, company_name, user.id, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(StatusCode::INTERNAL_SERVER_ERROR, "operations_query_failed"),
    }
}

async fn get_operations_preferences(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_preferences_from_db(db, company_name, user.id).await {
        Ok(preferences) => Json(preferences).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_preferences_query_failed",
        ),
    }
}

async fn get_operations_sla_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsSlaRuleQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_sla_rules_response_from_db(db, company_name, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_sla_rules_query_failed",
        ),
    }
}

async fn post_operations_sla_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsSlaRuleMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_manage_operations_sla_rules(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_sla_rule_mutation_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_sla_rule_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match upsert_operations_sla_rule(db, company_name, &user, &headers, payload).await {
        Ok(rule) => Json(OperationsSlaRuleMutationResponse {
            route: "POST /api/operations/sla-rules",
            rule,
        })
        .into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_sla_rule_write_failed",
        ),
    }
}

async fn get_operations_exceptions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsExceptionQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let can_view_audit = has_permission(&user, "search.admin");
    match operations_exceptions_from_db(db, company_name, query, can_view_audit).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_exceptions_query_failed",
        ),
    }
}

async fn create_operations_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsExceptionMutationRequest>,
) -> Response {
    let (user, company_name, db) = match operations_mutation_context(&state, &headers).await {
        Ok(context) => context,
        Err(response) => return response,
    };
    if let Err(code) = validate_exception_mutation_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }

    match create_operations_exception_in_db(db, company_name, &user, &headers, payload).await {
        Ok(exception) => Json(OperationsExceptionMutationResponse {
            route: "POST /api/operations/exceptions",
            operation: "created",
            exception,
        })
        .into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_exception_create_failed",
        ),
    }
}

async fn update_operations_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exception_id): Path<uuid::Uuid>,
    Json(payload): Json<OperationsExceptionMutationRequest>,
) -> Response {
    let (user, company_name, db) = match operations_mutation_context(&state, &headers).await {
        Ok(context) => context,
        Err(response) => return response,
    };
    if let Err(code) = validate_exception_mutation_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }

    match update_operations_exception_in_db(
        db,
        company_name,
        &user,
        &headers,
        exception_id,
        payload,
    )
    .await
    {
        Ok(Some(exception)) => Json(OperationsExceptionMutationResponse {
            route: "PATCH /api/operations/exceptions/:exception_id",
            operation: "updated",
            exception,
        })
        .into_response(),
        Ok(None) => operations_error(StatusCode::NOT_FOUND, "operations_exception_not_found"),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_exception_update_failed",
        ),
    }
}

async fn assign_operations_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exception_id): Path<uuid::Uuid>,
    Json(payload): Json<OperationsExceptionActionRequest>,
) -> Response {
    mutate_operations_exception_action(
        state,
        headers,
        exception_id,
        payload,
        "assigned",
        "POST /api/operations/exceptions/:exception_id/assign",
    )
    .await
}

async fn escalate_operations_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exception_id): Path<uuid::Uuid>,
    Json(payload): Json<OperationsExceptionActionRequest>,
) -> Response {
    mutate_operations_exception_action(
        state,
        headers,
        exception_id,
        payload,
        "escalated",
        "POST /api/operations/exceptions/:exception_id/escalate",
    )
    .await
}

async fn resolve_operations_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exception_id): Path<uuid::Uuid>,
    Json(payload): Json<OperationsExceptionActionRequest>,
) -> Response {
    mutate_operations_exception_action(
        state,
        headers,
        exception_id,
        payload,
        "resolved",
        "POST /api/operations/exceptions/:exception_id/resolve",
    )
    .await
}

async fn reopen_operations_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exception_id): Path<uuid::Uuid>,
    Json(payload): Json<OperationsExceptionActionRequest>,
) -> Response {
    mutate_operations_exception_action(
        state,
        headers,
        exception_id,
        payload,
        "reopened",
        "POST /api/operations/exceptions/:exception_id/reopen",
    )
    .await
}

async fn mutate_operations_exception_action(
    state: AppState,
    headers: HeaderMap,
    exception_id: uuid::Uuid,
    payload: OperationsExceptionActionRequest,
    operation: &'static str,
    route: &'static str,
) -> Response {
    let (user, company_name, db) = match operations_mutation_context(&state, &headers).await {
        Ok(context) => context,
        Err(response) => return response,
    };
    if let Err(code) = validate_exception_action_request(&payload, operation) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }

    match update_operations_exception_action_in_db(
        db,
        company_name,
        &user,
        &headers,
        exception_id,
        payload,
        operation,
    )
    .await
    {
        Ok(Some(exception)) => Json(OperationsExceptionMutationResponse {
            route,
            operation,
            exception,
        })
        .into_response(),
        Ok(None) => operations_error(StatusCode::NOT_FOUND, "operations_exception_not_found"),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_exception_action_failed",
        ),
    }
}

async fn put_operations_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(preferences): Json<OperationsUserPreferences>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let preferences = OperationsUserPreferences {
        sort: operations_sort_token(&preferences.sort).to_string(),
    };

    match upsert_operations_preferences(db, company_name, user.id, &preferences).await {
        Ok(()) => Json(preferences).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_preferences_write_failed",
        ),
    }
}

async fn operations_command_center_from_db(
    db: &PgPool,
    company_name: &str,
    user_id: uuid::Uuid,
    query: OperationsCommandCenterQuery,
) -> Result<OperationsCommandCenterResponse, sqlx::Error> {
    let saved_preferences = operations_preferences_from_db(db, company_name, user_id).await?;
    let filters = normalize_command_center_filters(query, &saved_preferences);
    let fetch_limit = (filters.limit + filters.cursor + 75).clamp(75, 250);
    let mut rows = Vec::new();

    rows.extend(load_work_items(db, company_name, fetch_limit).await?);
    rows.extend(task_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tender_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tracking_work_items(db, company_name, fetch_limit).await?);
    rows.extend(document_work_items(db, company_name, fetch_limit).await?);
    rows.extend(loadboard_work_items(db, company_name, fetch_limit).await?);
    rows.extend(ltl_work_items(db, company_name, fetch_limit).await?);
    let sla_rules = operations_sla_rules_from_db(db, company_name).await?;

    let mut queue: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let mut item = OperationsCommandCenterItem::from(row);
            apply_operations_ownership_with_sla_rules(&mut item, &sla_rules);
            item
        })
        .filter(|item| operations_filter_item(item, &filters))
        .collect();

    sort_operations_queue(&mut queue, &filters.sort);
    let total = queue.len() as i64;
    let start = filters.cursor.min(total) as usize;
    let end = (start + filters.limit as usize).min(queue.len());
    let page = queue[start..end].to_vec();
    let next_cursor = (end < queue.len()).then_some(end as i64);
    let modules = operations_module_summaries(&queue);

    Ok(OperationsCommandCenterResponse {
        route: "GET /api/operations/command-center",
        modules,
        queue: page,
        filters,
        next_cursor,
    })
}

async fn operations_exceptions_from_db(
    db: &PgPool,
    company_name: &str,
    query: OperationsExceptionQuery,
    can_view_audit: bool,
) -> Result<OperationsExceptionResponse, sqlx::Error> {
    let filters = normalize_exception_filters(query, can_view_audit);
    let fetch_limit = (filters.limit + filters.cursor + 75).clamp(75, 250);
    let mut rows = Vec::new();

    rows.extend(load_work_items(db, company_name, fetch_limit).await?);
    rows.extend(task_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tender_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tracking_work_items(db, company_name, fetch_limit).await?);
    rows.extend(document_work_items(db, company_name, fetch_limit).await?);
    rows.extend(loadboard_work_items(db, company_name, fetch_limit).await?);
    rows.extend(ltl_work_items(db, company_name, fetch_limit).await?);
    let sla_rules = operations_sla_rules_from_db(db, company_name).await?;

    let mut exceptions: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let mut item = OperationsCommandCenterItem::from(row);
            apply_operations_ownership_with_sla_rules(&mut item, &sla_rules);
            item
        })
        .filter_map(|item| normalize_operations_exception(&item))
        .filter(|exception| operations_exception_matches(exception, &filters))
        .map(|exception| permission_filter_operations_exception(exception, filters.include_audit))
        .collect();

    exceptions.sort_by(operations_exception_order);
    let total = exceptions.len() as i64;
    let start = filters.cursor.min(total) as usize;
    let end = (start + filters.limit as usize).min(exceptions.len());
    let page = exceptions[start..end].to_vec();
    let next_cursor = (end < exceptions.len()).then_some(end as i64);

    Ok(OperationsExceptionResponse {
        route: "GET /api/operations/exceptions",
        exceptions: page,
        filters,
        next_cursor,
    })
}

async fn create_operations_exception_in_db(
    db: PgPool,
    company_name: String,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsExceptionMutationRequest,
) -> Result<OperationsException, sqlx::Error> {
    let record = sqlx::query_as::<_, OperationsExceptionRecord>(
        r#"
        insert into operations_exceptions (
            company_name, source_module, source_route, related_record_type, related_record_id,
            severity, owner, reason_code, reason, blocking_status, next_action, due_time,
            created_by, updated_by, status, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $13, 'open', now(), now())
        returning id, source_module, source_route, related_record_type, related_record_id,
                  severity, owner, reason_code, reason, blocking_status, next_action, due_time
        "#,
    )
    .bind(&company_name)
    .bind(required_string(payload.source_module))
    .bind(required_string(payload.source_route))
    .bind(required_string(payload.related_record_type))
    .bind(required_string(payload.related_record_id))
    .bind(normalize_exception_severity_token(
        payload.severity.as_deref(),
    ))
    .bind(empty_to_unassigned(&required_string(payload.owner)))
    .bind(required_string(payload.reason_code))
    .bind(required_string(payload.reason))
    .bind(normalize_blocking_status_token(
        payload.blocking_status.as_deref(),
    ))
    .bind(required_string(payload.next_action))
    .bind(payload.due_time)
    .bind(user.id)
    .fetch_one(&db)
    .await?;

    insert_operations_exception_audit(&db, &company_name, record.id, user, headers, "created")
        .await?;
    Ok(operations_exception_from_record(record, true))
}

async fn update_operations_exception_in_db(
    db: PgPool,
    company_name: String,
    user: &AuthUser,
    headers: &HeaderMap,
    exception_id: uuid::Uuid,
    payload: OperationsExceptionMutationRequest,
) -> Result<Option<OperationsException>, sqlx::Error> {
    let previous_owner = operations_exception_owner(&db, &company_name, exception_id).await?;
    let requested_owner = empty_to_unassigned(&required_string(payload.owner.clone()));
    let reassignment_reason = required_string(payload.reason.clone());
    let record = sqlx::query_as::<_, OperationsExceptionRecord>(
        r#"
        update operations_exceptions
        set source_module = $3,
            source_route = $4,
            related_record_type = $5,
            related_record_id = $6,
            severity = $7,
            owner = $8,
            reason_code = $9,
            reason = $10,
            blocking_status = $11,
            next_action = $12,
            due_time = $13,
            updated_by = $14,
            updated_at = now()
        where company_name = $1 and id = $2
        returning id, source_module, source_route, related_record_type, related_record_id,
                  severity, owner, reason_code, reason, blocking_status, next_action, due_time
        "#,
    )
    .bind(&company_name)
    .bind(exception_id)
    .bind(required_string(payload.source_module))
    .bind(required_string(payload.source_route))
    .bind(required_string(payload.related_record_type))
    .bind(required_string(payload.related_record_id))
    .bind(normalize_exception_severity_token(
        payload.severity.as_deref(),
    ))
    .bind(empty_to_unassigned(&required_string(payload.owner)))
    .bind(required_string(payload.reason_code))
    .bind(required_string(payload.reason))
    .bind(normalize_blocking_status_token(
        payload.blocking_status.as_deref(),
    ))
    .bind(required_string(payload.next_action))
    .bind(payload.due_time)
    .bind(user.id)
    .fetch_optional(&db)
    .await?;

    if let Some(record) = record {
        insert_operations_exception_audit(&db, &company_name, record.id, user, headers, "updated")
            .await?;
        if previous_owner
            .as_deref()
            .map(|owner| owner != requested_owner)
            .unwrap_or(false)
        {
            record_operations_exception_reassignment(
                &db,
                &company_name,
                record.id,
                previous_owner.as_deref().unwrap_or("Unassigned"),
                &requested_owner,
                user,
                &reassignment_reason,
                "PATCH /api/operations/exceptions/:exception_id",
                headers,
            )
            .await?;
        }
        operations_exception_from_record_with_history(&db, &company_name, record, true)
            .await
            .map(Some)
    } else {
        Ok(None)
    }
}

async fn update_operations_exception_action_in_db(
    db: PgPool,
    company_name: String,
    user: &AuthUser,
    headers: &HeaderMap,
    exception_id: uuid::Uuid,
    payload: OperationsExceptionActionRequest,
    operation: &'static str,
) -> Result<Option<OperationsException>, sqlx::Error> {
    let (blocking_status, status) = match operation {
        "resolved" => ("resolved", "resolved"),
        "reopened" => ("open_blocker", "open"),
        _ => ("open_blocker", "open"),
    };
    let owner = empty_to_unassigned(payload.owner.as_deref().unwrap_or("Unassigned"));
    let next_action = payload
        .next_action
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(operation);
    let reason_code = required_string(payload.reason_code);
    let reason = required_string(payload.reason);
    let previous_owner = operations_exception_owner(&db, &company_name, exception_id).await?;

    let record = sqlx::query_as::<_, OperationsExceptionRecord>(
        r#"
        update operations_exceptions
        set owner = case when $3 = 'Unassigned' then owner else $3 end,
            reason_code = $4,
            reason = $5,
            blocking_status = $6,
            status = $7,
            next_action = $8,
            severity = coalesce($9, severity),
            due_time = coalesce($10, due_time),
            updated_by = $11,
            updated_at = now()
        where company_name = $1 and id = $2
        returning id, source_module, source_route, related_record_type, related_record_id,
                  severity, owner, reason_code, reason, blocking_status, next_action, due_time
        "#,
    )
    .bind(&company_name)
    .bind(exception_id)
    .bind(owner)
    .bind(reason_code)
    .bind(&reason)
    .bind(blocking_status)
    .bind(status)
    .bind(next_action)
    .bind(
        payload
            .severity
            .as_deref()
            .map(|value| normalize_exception_severity_token(Some(value))),
    )
    .bind(payload.due_time)
    .bind(user.id)
    .fetch_optional(&db)
    .await?;

    if let Some(record) = record {
        insert_operations_exception_audit(&db, &company_name, record.id, user, headers, operation)
            .await?;
        if previous_owner
            .as_deref()
            .map(|previous_owner| previous_owner != record.owner)
            .unwrap_or(false)
        {
            record_operations_exception_reassignment(
                &db,
                &company_name,
                record.id,
                previous_owner.as_deref().unwrap_or("Unassigned"),
                &record.owner,
                user,
                &reason,
                source_route_for_exception_operation(operation),
                headers,
            )
            .await?;
        }
        operations_exception_from_record_with_history(&db, &company_name, record, true)
            .await
            .map(Some)
    } else {
        Ok(None)
    }
}

async fn operations_exception_owner(
    db: &PgPool,
    company_name: &str,
    exception_id: uuid::Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        r#"
        select owner
        from operations_exceptions
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(exception_id)
    .fetch_optional(db)
    .await
}

async fn insert_operations_exception_audit(
    db: &PgPool,
    company_name: &str,
    exception_id: uuid::Uuid,
    user: &AuthUser,
    headers: &HeaderMap,
    operation: &'static str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into operations_exception_audit_events (
            company_name, exception_id, operation, actor_id, actor_email, route, correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, 'operations_exception_mutation', $6, now())
        "#,
    )
    .bind(company_name)
    .bind(exception_id)
    .bind(operation)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .execute(db)
    .await?;
    Ok(())
}

async fn record_operations_exception_reassignment(
    db: &PgPool,
    company_name: &str,
    exception_id: uuid::Uuid,
    previous_owner: &str,
    new_owner: &str,
    user: &AuthUser,
    reason: &str,
    source_route: &str,
    headers: &HeaderMap,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into operations_exception_reassignment_events (
            company_name, exception_id, previous_owner, new_owner, actor_id, actor_email,
            reason, source_route, correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())
        "#,
    )
    .bind(company_name)
    .bind(exception_id)
    .bind(previous_owner)
    .bind(new_owner)
    .bind(user.id)
    .bind(&user.email)
    .bind(reason)
    .bind(source_route)
    .bind(correlation_id(headers))
    .execute(db)
    .await?;
    Ok(())
}

fn source_route_for_exception_operation(operation: &str) -> &'static str {
    match operation {
        "assigned" => "POST /api/operations/exceptions/:exception_id/assign",
        "escalated" => "POST /api/operations/exceptions/:exception_id/escalate",
        "resolved" => "POST /api/operations/exceptions/:exception_id/resolve",
        "reopened" => "POST /api/operations/exceptions/:exception_id/reopen",
        _ => "PATCH /api/operations/exceptions/:exception_id",
    }
}

async fn load_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            l.id::text as id,
            'loads' as module,
            'Loads' as label,
            '/loads/' || l.id::text as source_route,
            l.id::text as record_id,
            l.load_number as title,
            l.status as status,
            case when l.status in ('late', 'exception', 'failed') then 'critical'
                 when l.status in ('in_transit', 'pending_pickup') then 'high'
                 else 'normal' end as urgency,
            case when l.status in ('late', 'exception') then 'at_risk'
                 when l.status in ('pending_pickup', 'in_transit') then 'watch'
                 else 'normal' end as sla_risk,
            coalesce(c.service_level, 'standard') as customer_priority,
            coalesce(inv.total_amount::text, 'not posted') as revenue_impact,
            coalesce(u.display_name, u.email, 'Unassigned') as assigned_owner,
            l.updated_at as due_time,
            case when l.status in ('exception', 'failed') then 'blocked' else 'clear' end as blocking_state,
            c.name as customer,
            null::text as carrier,
            case when l.status in ('exception', 'failed') then 'critical' else 'normal' end as severity,
            case when l.status in ('exception', 'failed') then 'Review load blocker' else 'Review load status' end as next_action
        from loads l
        left join customers c on c.id = l.customer_id and c.company_name = l.company_name
        left join users u on u.id = l.assigned_user_id
        left join invoices inv on inv.load_id = l.id and inv.company_name = l.company_name
        where l.company_name = $1
        order by l.updated_at desc, l.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn task_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            t.id::text as id,
            'tasks' as module,
            'Tasks' as label,
            '/tasks/' || t.id::text as source_route,
            t.id::text as record_id,
            t.title as title,
            t.status as status,
            case when t.priority in ('critical', 'urgent') then 'critical'
                 when t.priority = 'high' then 'high'
                 else 'normal' end as urgency,
            case when t.due_at is not null and t.due_at < now() then 'overdue'
                 when t.due_at is not null and t.due_at < now() + interval '4 hours' then 'due_soon'
                 else 'normal' end as sla_risk,
            'standard' as customer_priority,
            'not posted' as revenue_impact,
            coalesce(u.display_name, u.email, 'Unassigned') as assigned_owner,
            t.due_at as due_time,
            case when t.status in ('blocked', 'waiting') then 'blocked' else 'clear' end as blocking_state,
            null::text as customer,
            null::text as carrier,
            case when t.priority in ('critical', 'urgent') then 'critical'
                 when t.priority = 'high' then 'high'
                 else 'normal' end as severity,
            'Work task' as next_action
        from tasks t
        left join users u on u.id = t.assigned_user_id
        where t.company_name = $1
          and t.status not in ('done', 'cancelled', 'archived')
        order by t.due_at asc nulls last, t.updated_at desc, t.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn tender_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            ct.id::text as id,
            'edi_tenders' as module,
            'EDI / Tenders' as label,
            '/edi' as source_route,
            ct.id::text as record_id,
            coalesce(ct.customer, 'Customer tender') || ' - ' || coalesce(ct.origin, '-') || ' to ' || coalesce(ct.destination, '-') as title,
            ct.state as status,
            case when ct.response_deadline_at is not null and ct.response_deadline_at < now() then 'critical'
                 when ct.response_deadline_at is not null and ct.response_deadline_at < now() + interval '2 hours' then 'high'
                 else 'normal' end as urgency,
            case when ct.response_deadline_at is not null and ct.response_deadline_at < now() then 'overdue'
                 when ct.response_deadline_at is not null and ct.response_deadline_at < now() + interval '2 hours' then 'due_soon'
                 else 'normal' end as sla_risk,
            'standard' as customer_priority,
            coalesce(ct.rate, 'not posted') as revenue_impact,
            coalesce(ct.owner, 'Unassigned') as assigned_owner,
            ct.response_deadline_at as due_time,
            case when ct.validation_state in ('validation_failed', 'failed', 'invalid')
                   or ct.edi_api_state in ('response_failed', 'failed', 'error')
                 then 'blocked' else 'clear' end as blocking_state,
            ct.customer as customer,
            null::text as carrier,
            case when ct.validation_state in ('validation_failed', 'failed', 'invalid')
                   or ct.edi_api_state in ('response_failed', 'failed', 'error')
                 then 'high' else 'normal' end as severity,
            'Review tender response' as next_action
        from customer_tenders ct
        where ct.company_name = $1
          and ct.state not in ('accepted', 'rejected', 'cancelled', 'closed')
        order by ct.response_deadline_at asc nulls last, ct.updated_at desc, ct.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn tracking_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            e.id::text as id,
            'tracking' as module,
            'Tracking' as label,
            '/tracking' as source_route,
            e.load_id::text as record_id,
            coalesce(l.load_number, 'Tracking event') || ' - ' || e.event_type as title,
            e.event_type as status,
            case when e.event_type ilike '%exception%' or e.event_type ilike '%late%' then 'critical'
                 else 'normal' end as urgency,
            case when e.event_type ilike '%exception%' or e.event_type ilike '%late%' then 'at_risk'
                 else 'watch' end as sla_risk,
            coalesce(c.service_level, 'standard') as customer_priority,
            'not posted' as revenue_impact,
            coalesce(u.display_name, u.email, 'Unassigned') as assigned_owner,
            e.created_at as due_time,
            case when e.event_type ilike '%exception%' or e.event_type ilike '%late%' then 'blocked' else 'clear' end as blocking_state,
            c.name as customer,
            null::text as carrier,
            case when e.event_type ilike '%exception%' or e.event_type ilike '%late%' then 'high'
                 else 'normal' end as severity,
            'Review tracking update' as next_action
        from load_events e
        join loads l on l.id = e.load_id
        left join customers c on c.id = l.customer_id and c.company_name = l.company_name
        left join users u on u.id = l.assigned_user_id
        where l.company_name = $1
          and e.event_type ilike 'tracking%'
        order by e.created_at desc, e.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn document_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            d.id::text as id,
            'documents' as module,
            'Documents' as label,
            '/documents/' || d.id::text as source_route,
            d.id::text as record_id,
            d.file_name as title,
            d.status as status,
            case when d.virus_scan_status in ('failed', 'infected') or d.status in ('rejected', 'needs_review') then 'high'
                 else 'normal' end as urgency,
            case when d.status in ('missing_data', 'needs_review') then 'at_risk' else 'normal' end as sla_risk,
            'standard' as customer_priority,
            'not posted' as revenue_impact,
            'Document owner' as assigned_owner,
            d.updated_at as due_time,
            case when d.virus_scan_status in ('failed', 'infected') or d.status in ('rejected', 'needs_review') then 'blocked'
                 else 'clear' end as blocking_state,
            null::text as customer,
            null::text as carrier,
            case when d.virus_scan_status in ('failed', 'infected') then 'critical'
                 when d.status in ('rejected', 'needs_review') then 'high'
                 else 'normal' end as severity,
            'Review document' as next_action
        from documents d
        where d.company_name = $1
          and d.status not in ('archived', 'deleted')
        order by d.updated_at desc, d.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn loadboard_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            l.id::text as id,
            'load_boards' as module,
            'Load Boards' as label,
            '/load-boards' as source_route,
            l.id::text as record_id,
            l.load_number as title,
            coalesce(l.stloads_state, 'not_synced') as status,
            case when l.stloads_state in ('failed', 'needs_action') then 'high' else 'normal' end as urgency,
            case when l.stloads_state in ('failed', 'needs_action') then 'at_risk' else 'normal' end as sla_risk,
            coalesce(c.service_level, 'standard') as customer_priority,
            'not posted' as revenue_impact,
            coalesce(u.display_name, u.email, 'Unassigned') as assigned_owner,
            l.updated_at as due_time,
            case when l.stloads_state in ('failed', 'needs_action') then 'blocked' else 'clear' end as blocking_state,
            c.name as customer,
            null::text as carrier,
            case when l.stloads_state in ('failed', 'needs_action') then 'high' else 'normal' end as severity,
            'Review load board sync' as next_action
        from loads l
        left join customers c on c.id = l.customer_id and c.company_name = l.company_name
        left join users u on u.id = l.assigned_user_id
        where l.company_name = $1
          and l.stloads_state is not null
        order by l.updated_at desc, l.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn ltl_work_items(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<OperationsQueueRow>, sqlx::Error> {
    sqlx::query_as::<_, OperationsQueueRow>(
        r#"
        select
            l.id::text as id,
            'ltl_orders' as module,
            'LTL Orders' as label,
            '/ltl-orders' as source_route,
            l.id::text as record_id,
            l.load_number as title,
            l.status as status,
            case when l.status in ('exception', 'failed') then 'high' else 'normal' end as urgency,
            case when l.status in ('exception', 'failed') then 'at_risk' else 'normal' end as sla_risk,
            coalesce(c.service_level, 'standard') as customer_priority,
            'not posted' as revenue_impact,
            coalesce(u.display_name, u.email, 'Unassigned') as assigned_owner,
            l.updated_at as due_time,
            case when l.status in ('exception', 'failed') then 'blocked' else 'clear' end as blocking_state,
            c.name as customer,
            null::text as carrier,
            case when l.status in ('exception', 'failed') then 'high' else 'normal' end as severity,
            'Review LTL order' as next_action
        from loads l
        left join customers c on c.id = l.customer_id and c.company_name = l.company_name
        left join users u on u.id = l.assigned_user_id
        where l.company_name = $1
          and (
              l.load_number ilike '%LTL%'
              or exists (
                  select 1
                  from load_events e
                  where e.load_id = l.id
                    and (
                        e.event_data->>'mode' = 'ltl'
                        or e.event_data ? 'ltl_demo'
                    )
              )
          )
        order by l.updated_at desc, l.id desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

fn normalize_command_center_filters(
    query: OperationsCommandCenterQuery,
    saved_preferences: &OperationsUserPreferences,
) -> OperationsCommandCenterFilters {
    OperationsCommandCenterFilters {
        module: normalized_filter(query.module),
        owner: normalized_filter(query.owner),
        customer: normalized_filter(query.customer),
        carrier: normalized_filter(query.carrier),
        severity: normalized_filter(query.severity),
        due_window: normalized_filter(query.due_window),
        unresolved_blockers: query.unresolved_blockers,
        sort: operations_sort_token(
            query
                .sort
                .as_deref()
                .unwrap_or(saved_preferences.sort.as_str()),
        )
        .to_string(),
        limit: query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT),
        cursor: query.cursor.unwrap_or(0).max(0),
    }
}

fn normalize_exception_filters(
    query: OperationsExceptionQuery,
    can_view_audit: bool,
) -> OperationsExceptionFilters {
    OperationsExceptionFilters {
        module: normalized_filter(query.module),
        severity: normalized_filter(query.severity),
        owner: normalized_filter(query.owner),
        include_audit: query.include_audit.unwrap_or(false) && can_view_audit,
        limit: query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT),
        cursor: query.cursor.unwrap_or(0).max(0),
    }
}

fn normalized_filter(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty())
}

fn operations_filter_item(
    item: &OperationsCommandCenterItem,
    filters: &OperationsCommandCenterFilters,
) -> bool {
    filter_matches(filters.module.as_deref(), &item.module)
        && filter_matches(filters.owner.as_deref(), &item.assigned_owner)
        && filter_matches_optional(filters.customer.as_deref(), item.customer.as_deref())
        && filter_matches_optional(filters.carrier.as_deref(), item.carrier.as_deref())
        && filter_matches(filters.severity.as_deref(), &item.severity)
        && due_window_matches(filters.due_window.as_deref(), item.due_time)
        && filters
            .unresolved_blockers
            .map(|required| !required || item.blocking_state == "blocked")
            .unwrap_or(true)
}

fn normalize_operations_exception(
    item: &OperationsCommandCenterItem,
) -> Option<OperationsException> {
    let blocking_status = normalized_exception_blocking_status(item);
    if blocking_status == "clear" && severity_rank(&item.severity) > 1 {
        return None;
    }
    let reason = normalized_exception_reason(item);
    Some(OperationsException {
        id: format!("{}:{}", item.module, item.record_id),
        severity: normalized_exception_severity(item),
        owner: empty_to_unassigned(&item.assigned_owner),
        reason,
        reason_code: item.status.clone(),
        blocking_status,
        next_action: item.next_action.clone(),
        due_time: item.due_time,
        audit_trail: vec![OperationsExceptionAuditEntry {
            action: "normalized".to_string(),
            actor: "system".to_string(),
            route: "GET /api/operations/exceptions".to_string(),
            timestamp: item.due_time,
        }],
        source_module: item.module.clone(),
        source_route: item.source_route.clone(),
        related_records: vec![OperationsExceptionRelatedRecord {
            record_type: item.module.clone(),
            record_id: item.record_id.clone(),
            route: item.source_route.clone(),
        }],
        responsible_role: item.responsible_role.clone(),
        assignment_state: item.assignment_state.clone(),
        blocked_state: item.blocked_state.clone(),
        reassignment_history: Vec::new(),
        escalation_state: item.escalation_state.clone(),
        escalation_owner: item.escalation_owner.clone(),
        escalation_reason_code: item.escalation_reason_code.clone(),
        escalation_reason: item.escalation_reason.clone(),
        escalation_due_time: item.escalation_due_time,
        escalation_threshold_minutes: item.escalation_threshold_minutes,
        sla_timer_kind: item.sla_timer_kind.clone(),
        sla_timer_state: item.sla_timer_state.clone(),
        sla_timer_due_time: item.sla_timer_due_time,
        sla_timer_minutes_remaining: item.sla_timer_minutes_remaining,
        sla_timer_threshold_minutes: item.sla_timer_threshold_minutes,
        sla_timer_business_calendar: item.sla_timer_business_calendar.clone(),
        sla_timer_customer_rule: item.sla_timer_customer_rule.clone(),
        sla_timer_reason_code: item.sla_timer_reason_code.clone(),
    })
}

fn operations_exception_matches(
    exception: &OperationsException,
    filters: &OperationsExceptionFilters,
) -> bool {
    filter_matches(filters.module.as_deref(), &exception.source_module)
        && filter_matches(filters.severity.as_deref(), &exception.severity)
        && filter_matches(filters.owner.as_deref(), &exception.owner)
}

fn permission_filter_operations_exception(
    mut exception: OperationsException,
    include_audit: bool,
) -> OperationsException {
    if !include_audit {
        exception.audit_trail.clear();
        exception.reassignment_history.clear();
    }
    exception
}

fn operations_exception_order(
    left: &OperationsException,
    right: &OperationsException,
) -> std::cmp::Ordering {
    severity_rank(&left.severity)
        .cmp(&severity_rank(&right.severity))
        .then_with(|| {
            blocking_rank(&left.blocking_status).cmp(&blocking_rank(&right.blocking_status))
        })
        .then_with(|| due_sort_key(left.due_time).cmp(&due_sort_key(right.due_time)))
        .then_with(|| left.source_module.cmp(&right.source_module))
        .then_with(|| left.id.cmp(&right.id))
}

fn normalized_exception_blocking_status(item: &OperationsCommandCenterItem) -> String {
    match (
        item.blocking_state.as_str(),
        item.sla_risk.as_str(),
        item.status.as_str(),
    ) {
        ("blocked", _, _) => "open_blocker",
        (_, "overdue", _) => "open_blocker",
        (_, "at_risk", _) | (_, "due_soon", _) | (_, "watch", _) => "watch",
        (_, _, "blocked" | "waiting" | "failed" | "needs_review" | "exception") => "open_blocker",
        _ => "clear",
    }
    .to_string()
}

fn normalized_exception_severity(item: &OperationsCommandCenterItem) -> String {
    match (
        item.severity.as_str(),
        item.urgency.as_str(),
        item.sla_risk.as_str(),
    ) {
        ("critical", _, _) | (_, "critical", _) | (_, _, "overdue") => "critical",
        ("high", _, _) | (_, "high", _) | (_, _, "at_risk" | "due_soon") => "high",
        _ => "normal",
    }
    .to_string()
}

fn normalized_exception_reason(item: &OperationsCommandCenterItem) -> String {
    match item.module.as_str() {
        "loads" => "Load exception",
        "tasks" => "Task blocker",
        "edi_tenders" => "Tender response issue",
        "tracking" => "Tracking exception",
        "documents" => "Document issue",
        "load_boards" => "Load board sync issue",
        "ltl_orders" => "LTL order exception",
        _ => "Operations exception",
    }
    .to_string()
}

fn operations_ownership_rules() -> &'static [OperationsOwnershipRule] {
    &[
        OperationsOwnershipRule {
            module: "loads",
            responsible_role: "dispatcher",
            fallback_owner: "Dispatch queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "tasks",
            responsible_role: "manager",
            fallback_owner: "Operations queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "edi_tenders",
            responsible_role: "csr",
            fallback_owner: "CSR queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "tracking",
            responsible_role: "tracking",
            fallback_owner: "Tracking queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "documents",
            responsible_role: "document_owner",
            fallback_owner: "Document queue",
            safe_default_owner: Some("Document owner"),
        },
        OperationsOwnershipRule {
            module: "load_boards",
            responsible_role: "dispatcher",
            fallback_owner: "Dispatch queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "ltl_orders",
            responsible_role: "dispatcher",
            fallback_owner: "LTL queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "billing",
            responsible_role: "billing",
            fallback_owner: "Billing queue",
            safe_default_owner: None,
        },
        OperationsOwnershipRule {
            module: "admin",
            responsible_role: "admin",
            fallback_owner: "Admin queue",
            safe_default_owner: None,
        },
    ]
}

fn operations_ownership_rule(module: &str) -> OperationsOwnershipRule {
    operations_ownership_rules()
        .iter()
        .copied()
        .find(|rule| rule.module == module)
        .unwrap_or(OperationsOwnershipRule {
            module: "unknown",
            responsible_role: "manager",
            fallback_owner: "Operations queue",
            safe_default_owner: None,
        })
}

fn resolve_operations_ownership(item: &OperationsCommandCenterItem) -> OperationsOwnershipDecision {
    let rule = operations_ownership_rule(&item.module);
    let current_owner = empty_to_unassigned(&item.assigned_owner);
    let safe_default_owner = rule
        .safe_default_owner
        .map(empty_to_unassigned)
        .unwrap_or_else(|| "Unassigned".to_string());

    if current_owner != "Unassigned" {
        let assignment_source = if current_owner == safe_default_owner {
            "module_default"
        } else {
            "record_owner"
        };
        return OperationsOwnershipDecision {
            responsible_role: rule.responsible_role.to_string(),
            owner: current_owner,
            assignment_state: "assigned".to_string(),
            assignment_source: assignment_source.to_string(),
            blocked_state: "clear".to_string(),
        };
    }

    if let Some(default_owner) = rule.safe_default_owner {
        return OperationsOwnershipDecision {
            responsible_role: rule.responsible_role.to_string(),
            owner: default_owner.to_string(),
            assignment_state: "assigned".to_string(),
            assignment_source: "module_default".to_string(),
            blocked_state: "clear".to_string(),
        };
    }

    OperationsOwnershipDecision {
        responsible_role: rule.responsible_role.to_string(),
        owner: rule.fallback_owner.to_string(),
        assignment_state: "manual_assignment_required".to_string(),
        assignment_source: "fallback_queue".to_string(),
        blocked_state: "ownership_blocked".to_string(),
    }
}

fn apply_operations_ownership(item: &mut OperationsCommandCenterItem) {
    apply_operations_ownership_with_sla_rules(item, &[]);
}

fn apply_operations_ownership_with_sla_rules(
    item: &mut OperationsCommandCenterItem,
    sla_rules: &[OperationsSlaRuleConfig],
) {
    let ownership = resolve_operations_ownership(item);
    item.assigned_owner = ownership.owner.clone();
    item.responsible_role = ownership.responsible_role;
    item.assignment_state = ownership.assignment_state;
    item.assignment_source = ownership.assignment_source;
    item.blocked_state = ownership.blocked_state;
    if item.blocked_state == "ownership_blocked" && item.blocking_state == "clear" {
        item.blocking_state = "blocked".to_string();
    }
    apply_operations_sla_timer_with_rules(item, Utc::now(), sla_rules);
    apply_unowned_work_escalation(item, Utc::now());
}

fn empty_to_unassigned(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        "Unassigned".to_string()
    } else {
        value.to_string()
    }
}

fn apply_operations_sla_timer_with_rules(
    item: &mut OperationsCommandCenterItem,
    now: DateTime<Utc>,
    rules: &[OperationsSlaRuleConfig],
) {
    let timer = resolve_operations_sla_timer_with_rules(item, now, None, None, rules);
    item.sla_timer_kind = timer.kind;
    item.sla_timer_state = timer.state;
    item.sla_timer_due_time = timer.due_time;
    item.sla_timer_minutes_remaining = timer.minutes_remaining;
    item.sla_timer_threshold_minutes = Some(timer.threshold_minutes);
    item.sla_timer_business_calendar = timer.business_calendar;
    item.sla_timer_customer_rule = timer.customer_rule;
    item.sla_timer_reason_code = timer.reason_code;
}

fn resolve_operations_sla_timer(
    item: &OperationsCommandCenterItem,
    now: DateTime<Utc>,
) -> OperationsSlaTimerDecision {
    resolve_operations_sla_timer_with_rules(item, now, None, None, &[])
}

fn resolve_operations_sla_timer_with_rules(
    item: &OperationsCommandCenterItem,
    now: DateTime<Utc>,
    lane: Option<&str>,
    service_type: Option<&str>,
    rules: &[OperationsSlaRuleConfig],
) -> OperationsSlaTimerDecision {
    let kind = operations_sla_timer_kind(item);
    let customer_rule = operations_sla_customer_rule(&item.customer_priority);
    let configured_rule = select_operations_sla_rule(item, kind, lane, service_type, rules);
    let threshold_minutes = configured_rule
        .map(|rule| rule.threshold_minutes)
        .unwrap_or_else(|| operations_sla_threshold_minutes(kind, customer_rule));
    let business_calendar = configured_rule
        .map(|rule| rule.business_calendar.as_str())
        .unwrap_or("us_operations");
    let minutes_remaining = item.due_time.map(|due_time| (due_time - now).num_minutes());
    let (calendar_open, reason_code) = operations_business_calendar_state(now);

    let state = if item.due_time.is_none() {
        "unscheduled"
    } else if !calendar_open {
        "business_calendar_paused"
    } else {
        match minutes_remaining.unwrap_or_default() {
            minutes if minutes <= 0 => "overdue",
            minutes if minutes <= threshold_minutes => "due_soon",
            _ => "current",
        }
    };

    let reason_code = if item.due_time.is_none() {
        "due_time_missing"
    } else if !calendar_open {
        reason_code
    } else {
        match state {
            "overdue" => "deadline_passed",
            "due_soon" => "threshold_reached",
            _ => "within_sla",
        }
    };

    OperationsSlaTimerDecision {
        kind: kind.to_string(),
        state: state.to_string(),
        due_time: item.due_time,
        minutes_remaining,
        threshold_minutes,
        business_calendar: business_calendar.to_string(),
        customer_rule: customer_rule.to_string(),
        reason_code: reason_code.to_string(),
    }
}

fn select_operations_sla_rule<'a>(
    item: &OperationsCommandCenterItem,
    timer_kind: &str,
    lane: Option<&str>,
    service_type: Option<&str>,
    rules: &'a [OperationsSlaRuleConfig],
) -> Option<&'a OperationsSlaRuleConfig> {
    rules
        .iter()
        .filter(|rule| {
            rule.active
                && rule.module == item.module
                && rule.timer_kind == timer_kind
                && optional_rule_matches(rule.customer.as_deref(), item.customer.as_deref())
                && optional_rule_matches(rule.carrier.as_deref(), item.carrier.as_deref())
                && optional_rule_matches(rule.lane.as_deref(), lane)
                && optional_rule_matches(rule.service_type.as_deref(), service_type)
                && optional_rule_matches(
                    rule.priority.as_deref(),
                    Some(operations_sla_customer_rule(&item.customer_priority)),
                )
        })
        .max_by_key(|rule| operations_sla_rule_specificity(rule))
}

fn optional_rule_matches(rule_value: Option<&str>, candidate: Option<&str>) -> bool {
    let Some(rule_value) = normalized_rule_value(rule_value) else {
        return true;
    };
    normalized_rule_value(candidate)
        .map(|candidate| candidate == rule_value)
        .unwrap_or(false)
}

fn normalized_rule_value(value: Option<&str>) -> Option<String> {
    value
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty())
}

fn operations_sla_rule_specificity(rule: &OperationsSlaRuleConfig) -> i32 {
    [
        rule.customer.as_ref(),
        rule.carrier.as_ref(),
        rule.lane.as_ref(),
        rule.service_type.as_ref(),
        rule.priority.as_ref(),
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, value)| {
        value
            .as_ref()
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false)
    })
    .map(|(index, _)| match index {
        0 => 32,
        1 => 16,
        2 => 8,
        3 => 4,
        4 => 2,
        _ => 0,
    })
    .sum()
}

fn operations_sla_timer_kind(item: &OperationsCommandCenterItem) -> &'static str {
    match item.module.as_str() {
        "loads" if item.status == "pending_pickup" => "pickup_risk",
        "loads" if item.status == "in_transit" => "delivery_risk",
        "loads" => "load_lifecycle_deadline",
        "edi_tenders" => "tender_response_deadline",
        "documents" => "document_deadline",
        "billing" => "billing_packet_deadline",
        "tracking" if item.status.contains("check_call") || item.status.contains("carrier") => {
            "carrier_response_deadline"
        }
        "tracking" => "tracking_update_deadline",
        "tasks" => "task_deadline",
        "load_boards" => "loadboard_sync_deadline",
        "ltl_orders" => "ltl_order_deadline",
        _ => "operations_deadline",
    }
}

fn operations_sla_customer_rule(customer_priority: &str) -> &'static str {
    match customer_priority.trim().to_lowercase().as_str() {
        "vip" | "premium" | "priority" | "expedite" | "expedited" => "priority",
        "critical" => "critical",
        _ => "standard",
    }
}

fn operations_sla_threshold_minutes(kind: &str, customer_rule: &str) -> i64 {
    let base = match kind {
        "pickup_risk" => 120,
        "delivery_risk" => 240,
        "tender_response_deadline" => 120,
        "document_deadline" => 240,
        "billing_packet_deadline" => 480,
        "carrier_response_deadline" => 120,
        "tracking_update_deadline" => 180,
        "task_deadline" => 240,
        "loadboard_sync_deadline" => 60,
        "ltl_order_deadline" => 240,
        _ => 240,
    };

    match customer_rule {
        "critical" => (base / 2).max(30),
        "priority" => (base * 3 / 4).max(30),
        _ => base,
    }
}

fn operations_business_calendar_state(now: DateTime<Utc>) -> (bool, &'static str) {
    if operations_us_holiday(now) {
        (false, "holiday")
    } else if matches!(now.weekday(), Weekday::Sat | Weekday::Sun) {
        (false, "weekend")
    } else if !operations_business_hours_open(now) {
        (false, "outside_business_hours")
    } else {
        (true, "business_hours")
    }
}

fn operations_us_holiday(now: DateTime<Utc>) -> bool {
    matches!((now.month(), now.day()), (1, 1) | (7, 4) | (12, 25))
}

fn operations_unowned_escalation_rules() -> &'static [OperationsUnownedEscalationRule] {
    &[
        OperationsUnownedEscalationRule {
            module: "loads",
            fallback_owner: "Dispatch queue",
            supervisor_owner: "Dispatch supervisor",
            normal_threshold_minutes: 240,
            high_threshold_minutes: 120,
            critical_threshold_minutes: 60,
        },
        OperationsUnownedEscalationRule {
            module: "tasks",
            fallback_owner: "Operations queue",
            supervisor_owner: "Operations supervisor",
            normal_threshold_minutes: 240,
            high_threshold_minutes: 120,
            critical_threshold_minutes: 60,
        },
        OperationsUnownedEscalationRule {
            module: "edi_tenders",
            fallback_owner: "CSR queue",
            supervisor_owner: "CSR supervisor",
            normal_threshold_minutes: 120,
            high_threshold_minutes: 60,
            critical_threshold_minutes: 30,
        },
        OperationsUnownedEscalationRule {
            module: "tracking",
            fallback_owner: "Tracking queue",
            supervisor_owner: "Tracking supervisor",
            normal_threshold_minutes: 180,
            high_threshold_minutes: 90,
            critical_threshold_minutes: 60,
        },
        OperationsUnownedEscalationRule {
            module: "documents",
            fallback_owner: "Document queue",
            supervisor_owner: "Document supervisor",
            normal_threshold_minutes: 240,
            high_threshold_minutes: 120,
            critical_threshold_minutes: 60,
        },
        OperationsUnownedEscalationRule {
            module: "load_boards",
            fallback_owner: "Dispatch queue",
            supervisor_owner: "Dispatch supervisor",
            normal_threshold_minutes: 120,
            high_threshold_minutes: 60,
            critical_threshold_minutes: 30,
        },
        OperationsUnownedEscalationRule {
            module: "ltl_orders",
            fallback_owner: "LTL queue",
            supervisor_owner: "LTL supervisor",
            normal_threshold_minutes: 240,
            high_threshold_minutes: 120,
            critical_threshold_minutes: 60,
        },
        OperationsUnownedEscalationRule {
            module: "billing",
            fallback_owner: "Billing queue",
            supervisor_owner: "Billing supervisor",
            normal_threshold_minutes: 240,
            high_threshold_minutes: 120,
            critical_threshold_minutes: 60,
        },
    ]
}

fn operations_unowned_escalation_rule(module: &str) -> OperationsUnownedEscalationRule {
    operations_unowned_escalation_rules()
        .iter()
        .copied()
        .find(|rule| rule.module == module)
        .unwrap_or(OperationsUnownedEscalationRule {
            module: "unknown",
            fallback_owner: "Operations queue",
            supervisor_owner: "Operations supervisor",
            normal_threshold_minutes: 240,
            high_threshold_minutes: 120,
            critical_threshold_minutes: 60,
        })
}

fn apply_unowned_work_escalation(item: &mut OperationsCommandCenterItem, now: DateTime<Utc>) {
    let escalation = resolve_unowned_work_escalation(item, now);
    item.escalation_state = escalation.state;
    item.escalation_owner = escalation.owner;
    item.escalation_reason_code = escalation.reason_code;
    item.escalation_reason = escalation.reason;
    item.escalation_due_time = escalation.due_time;
    item.escalation_threshold_minutes = escalation.threshold_minutes;
}

fn resolve_unowned_work_escalation(
    item: &OperationsCommandCenterItem,
    now: DateTime<Utc>,
) -> OperationsUnownedEscalationDecision {
    let rule = operations_unowned_escalation_rule(&item.module);
    let threshold_minutes = unowned_escalation_threshold_minutes(item, rule);
    let threshold_due = item
        .due_time
        .map(|due_time| due_time + chrono::Duration::minutes(threshold_minutes));

    if item.blocked_state != "ownership_blocked"
        && item.assignment_state != "manual_assignment_required"
    {
        return unowned_escalation_decision("not_required", None, None, None, None, None);
    }

    if empty_to_unassigned(&item.assigned_owner) == rule.supervisor_owner {
        return unowned_escalation_decision(
            "duplicate_suppressed",
            Some(rule.supervisor_owner),
            Some("escalation_already_present"),
            Some("Supervisor escalation already exists for this unowned work."),
            threshold_due,
            Some(threshold_minutes),
        );
    }

    if item.due_time.is_none() {
        return unowned_escalation_decision(
            "waiting_for_threshold",
            Some(rule.fallback_owner),
            Some("threshold_clock_missing"),
            Some("Unowned work is visible in the team queue; escalation waits for a due time or activity timestamp."),
            threshold_due,
            Some(threshold_minutes),
        );
    }

    if !operations_business_hours_open(now) {
        return unowned_escalation_decision(
            "pending_business_hours",
            Some(rule.supervisor_owner),
            Some("outside_business_hours"),
            Some("Unowned work crossed the escalation threshold outside business hours."),
            threshold_due,
            Some(threshold_minutes),
        );
    }

    if threshold_due.map(|due| due <= now).unwrap_or(false) {
        return unowned_escalation_decision(
            "escalated",
            Some(rule.supervisor_owner),
            Some("unowned_threshold_exceeded"),
            Some("Unowned work exceeded the configured business-hours escalation threshold."),
            threshold_due,
            Some(threshold_minutes),
        );
    }

    unowned_escalation_decision(
        "waiting_for_threshold",
        Some(rule.fallback_owner),
        Some("threshold_not_reached"),
        Some("Unowned work is visible in the team queue and has not reached the escalation threshold."),
        threshold_due,
        Some(threshold_minutes),
    )
}

fn unowned_escalation_threshold_minutes(
    item: &OperationsCommandCenterItem,
    rule: OperationsUnownedEscalationRule,
) -> i64 {
    if item.urgency == "critical" || item.severity == "critical" || item.sla_risk == "overdue" {
        rule.critical_threshold_minutes
    } else if item.urgency == "high" || item.severity == "high" || item.sla_risk == "at_risk" {
        rule.high_threshold_minutes
    } else {
        rule.normal_threshold_minutes
    }
}

fn operations_business_hours_open(now: DateTime<Utc>) -> bool {
    !matches!(now.weekday(), Weekday::Sat | Weekday::Sun) && (13..=22).contains(&now.hour())
}

fn unowned_escalation_decision(
    state: &str,
    owner: Option<&str>,
    reason_code: Option<&str>,
    reason: Option<&str>,
    due_time: Option<DateTime<Utc>>,
    threshold_minutes: Option<i64>,
) -> OperationsUnownedEscalationDecision {
    OperationsUnownedEscalationDecision {
        state: state.to_string(),
        owner: owner.map(ToOwned::to_owned),
        reason_code: reason_code.map(ToOwned::to_owned),
        reason: reason.map(ToOwned::to_owned),
        due_time,
        threshold_minutes,
    }
}

fn filter_matches(filter: Option<&str>, value: &str) -> bool {
    filter
        .map(|filter| value.to_lowercase().contains(filter))
        .unwrap_or(true)
}

fn filter_matches_optional(filter: Option<&str>, value: Option<&str>) -> bool {
    match filter {
        Some(filter) => value
            .map(|value| value.to_lowercase().contains(filter))
            .unwrap_or(false),
        None => true,
    }
}

fn due_window_matches(filter: Option<&str>, due_time: Option<DateTime<Utc>>) -> bool {
    let Some(filter) = filter else {
        return true;
    };
    let Some(due_time) = due_time else {
        return filter == "no_due";
    };
    let now = Utc::now();
    match filter {
        "overdue" => due_time < now,
        "due_soon" => due_time >= now && due_time <= now + chrono::Duration::hours(4),
        "today" | "due_today" => due_time.date_naive() == now.date_naive(),
        "no_due" => false,
        _ => true,
    }
}

fn sort_operations_queue(queue: &mut [OperationsCommandCenterItem], sort: &str) {
    let sort = operations_sort_token(sort);
    queue.sort_by(|left, right| match sort {
        "due_asc" => due_sort_key(left.due_time)
            .cmp(&due_sort_key(right.due_time))
            .then_with(|| operations_queue_order(left, right)),
        "owner_asc" => sort_text(&left.assigned_owner)
            .cmp(&sort_text(&right.assigned_owner))
            .then_with(|| operations_queue_order(left, right)),
        "customer_priority_desc" => customer_priority_rank(&left.customer_priority)
            .cmp(&customer_priority_rank(&right.customer_priority))
            .then_with(|| operations_queue_order(left, right)),
        "revenue_desc" => revenue_sort_key(&right.revenue_impact)
            .cmp(&revenue_sort_key(&left.revenue_impact))
            .then_with(|| operations_queue_order(left, right)),
        "module_asc" => left
            .module
            .cmp(&right.module)
            .then_with(|| operations_queue_order(left, right)),
        _ => operations_queue_order(left, right),
    });
}

fn operations_sort_token(value: &str) -> &'static str {
    match value.trim().to_lowercase().as_str() {
        "due_asc" => "due_asc",
        "owner_asc" => "owner_asc",
        "customer_priority_desc" => "customer_priority_desc",
        "revenue_desc" => "revenue_desc",
        "module_asc" => "module_asc",
        _ => DEFAULT_SORT,
    }
}

fn operations_queue_order(
    left: &OperationsCommandCenterItem,
    right: &OperationsCommandCenterItem,
) -> std::cmp::Ordering {
    urgency_rank(&left.urgency)
        .cmp(&urgency_rank(&right.urgency))
        .then_with(|| sla_rank(&left.sla_risk).cmp(&sla_rank(&right.sla_risk)))
        .then_with(|| {
            customer_priority_rank(&left.customer_priority)
                .cmp(&customer_priority_rank(&right.customer_priority))
        })
        .then_with(|| {
            revenue_sort_key(&right.revenue_impact).cmp(&revenue_sort_key(&left.revenue_impact))
        })
        .then_with(|| sort_text(&left.assigned_owner).cmp(&sort_text(&right.assigned_owner)))
        .then_with(|| due_sort_key(left.due_time).cmp(&due_sort_key(right.due_time)))
        .then_with(|| left.module.cmp(&right.module))
        .then_with(|| left.record_id.cmp(&right.record_id))
}

fn urgency_rank(value: &str) -> i32 {
    match value {
        "critical" => 0,
        "high" => 1,
        "normal" => 2,
        _ => 3,
    }
}

fn sla_rank(value: &str) -> i32 {
    match value {
        "overdue" => 0,
        "at_risk" => 1,
        "due_soon" => 2,
        "watch" => 3,
        "normal" => 4,
        _ => 5,
    }
}

fn severity_rank(value: &str) -> i32 {
    match value {
        "critical" => 0,
        "high" => 1,
        "normal" => 2,
        _ => 3,
    }
}

fn blocking_rank(value: &str) -> i32 {
    match value {
        "open_blocker" => 0,
        "watch" => 1,
        "clear" => 2,
        _ => 3,
    }
}

fn due_sort_key(value: Option<DateTime<Utc>>) -> i64 {
    value.map(|value| value.timestamp()).unwrap_or(i64::MAX)
}

fn customer_priority_rank(value: &str) -> i32 {
    match value.trim().to_lowercase().as_str() {
        "critical" | "vip" | "expedite" | "priority" => 0,
        "high" | "premium" => 1,
        "standard" => 2,
        "low" => 3,
        _ => 4,
    }
}

fn revenue_sort_key(value: &str) -> i64 {
    let cleaned: String = value
        .chars()
        .filter(|ch| ch.is_ascii_digit() || matches!(ch, '.' | '-'))
        .collect();
    cleaned.parse::<f64>().unwrap_or(0.0).round() as i64
}

fn sort_text(value: &str) -> String {
    value.trim().to_lowercase()
}

async fn operations_preferences_from_db(
    db: &PgPool,
    company_name: &str,
    user_id: uuid::Uuid,
) -> Result<OperationsUserPreferences, sqlx::Error> {
    let preferences = sqlx::query_scalar::<_, serde_json::Value>(
        r#"
        select preferences
        from operations_user_preferences
        where company_name = $1 and user_id = $2
        "#,
    )
    .bind(company_name)
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(preferences
        .and_then(|value| serde_json::from_value::<OperationsUserPreferences>(value).ok())
        .map(|preferences| OperationsUserPreferences {
            sort: operations_sort_token(&preferences.sort).to_string(),
        })
        .unwrap_or_default())
}

async fn upsert_operations_preferences(
    db: &PgPool,
    company_name: &str,
    user_id: uuid::Uuid,
    preferences: &OperationsUserPreferences,
) -> Result<(), sqlx::Error> {
    let value = serde_json::to_value(preferences).unwrap_or_else(|_| serde_json::json!({}));
    sqlx::query(
        r#"
        insert into operations_user_preferences (company_name, user_id, preferences, updated_at)
        values ($1, $2, $3::jsonb, now())
        on conflict (company_name, user_id)
        do update set preferences = excluded.preferences, updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(user_id)
    .bind(value)
    .execute(db)
    .await?;

    Ok(())
}

async fn operations_sla_rules_response_from_db(
    db: &PgPool,
    company_name: &str,
    query: OperationsSlaRuleQuery,
) -> Result<OperationsSlaRuleListResponse, sqlx::Error> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = query.cursor.unwrap_or(0).max(0);
    let module = normalized_filter(query.module);
    let timer_kind = normalized_filter(query.timer_kind);
    let active = query.active;

    let rows = sqlx::query_as::<_, OperationsSlaRuleRecord>(
        r#"
        select id, customer, carrier, lane, service_type, module, priority, timer_kind,
               threshold_minutes, business_calendar, active
        from operations_sla_rules
        where company_name = $1
          and ($2::text is null or module = $2)
          and ($3::text is null or timer_kind = $3)
          and ($4::boolean is null or active = $4)
        order by updated_at desc, id desc
        limit $5 offset $6
        "#,
    )
    .bind(company_name)
    .bind(module)
    .bind(timer_kind)
    .bind(active)
    .bind(limit + 1)
    .bind(cursor)
    .fetch_all(db)
    .await?;

    let has_next = rows.len() as i64 > limit;
    let rules: Vec<_> = rows
        .into_iter()
        .take(limit as usize)
        .map(operations_sla_rule_config_from_record)
        .collect();

    Ok(OperationsSlaRuleListResponse {
        route: "GET /api/operations/sla-rules",
        next_cursor: has_next.then_some(cursor + limit),
        rules,
    })
}

async fn operations_sla_rules_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<OperationsSlaRuleConfig>, sqlx::Error> {
    let rows = sqlx::query_as::<_, OperationsSlaRuleRecord>(
        r#"
        select id, customer, carrier, lane, service_type, module, priority, timer_kind,
               threshold_minutes, business_calendar, active
        from operations_sla_rules
        where company_name = $1 and active = true
        order by updated_at desc, id desc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(operations_sla_rule_config_from_record)
        .collect())
}

async fn upsert_operations_sla_rule(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsSlaRuleMutationRequest,
) -> Result<OperationsSlaRuleConfig, sqlx::Error> {
    let rule_id = payload.id.unwrap_or_else(uuid::Uuid::new_v4);
    let before_rule = operations_sla_rule_by_id(db, company_name, rule_id).await?;
    let module = normalized_required_string(payload.module);
    let timer_kind = normalized_required_string(payload.timer_kind);
    let business_calendar = payload
        .business_calendar
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("us_operations")
        .to_string();
    let active = payload.active.unwrap_or(true);

    let record = sqlx::query_as::<_, OperationsSlaRuleRecord>(
        r#"
        insert into operations_sla_rules (
            id, company_name, customer, carrier, lane, service_type, module, priority,
            timer_kind, threshold_minutes, business_calendar, active, created_by, updated_by,
            created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $13, now(), now())
        on conflict (id)
        do update set
            customer = excluded.customer,
            carrier = excluded.carrier,
            lane = excluded.lane,
            service_type = excluded.service_type,
            module = excluded.module,
            priority = excluded.priority,
            timer_kind = excluded.timer_kind,
            threshold_minutes = excluded.threshold_minutes,
            business_calendar = excluded.business_calendar,
            active = excluded.active,
            updated_by = excluded.updated_by,
            updated_at = now()
        where operations_sla_rules.company_name = excluded.company_name
        returning id, customer, carrier, lane, service_type, module, priority, timer_kind,
                  threshold_minutes, business_calendar, active
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(normalized_optional_string(payload.customer))
    .bind(normalized_optional_string(payload.carrier))
    .bind(normalized_optional_string(payload.lane))
    .bind(normalized_optional_string(payload.service_type))
    .bind(module)
    .bind(
        payload
            .priority
            .as_deref()
            .map(operations_sla_customer_rule)
            .map(ToOwned::to_owned),
    )
    .bind(timer_kind)
    .bind(payload.threshold_minutes as i32)
    .bind(business_calendar)
    .bind(active)
    .bind(user.id)
    .fetch_one(db)
    .await?;

    let rule = operations_sla_rule_config_from_record(record);
    record_operations_sla_rule_audit(
        db,
        company_name,
        user,
        headers,
        &rule,
        before_rule.as_ref(),
        &payload.reason,
    )
    .await?;
    Ok(rule)
}

async fn operations_sla_rule_by_id(
    db: &PgPool,
    company_name: &str,
    rule_id: uuid::Uuid,
) -> Result<Option<OperationsSlaRuleConfig>, sqlx::Error> {
    let row = sqlx::query_as::<_, OperationsSlaRuleRecord>(
        r#"
        select id, customer, carrier, lane, service_type, module, priority, timer_kind,
               threshold_minutes, business_calendar, active
        from operations_sla_rules
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(rule_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(operations_sla_rule_config_from_record))
}

async fn record_operations_sla_rule_audit(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    rule: &OperationsSlaRuleConfig,
    before_rule: Option<&OperationsSlaRuleConfig>,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into operations_sla_rule_audit_events (
            company_name, rule_id, actor_id, actor_email, operation, route, reason,
            before_rule, after_rule, correlation_id, created_at
        )
        values ($1, $2, $3, $4, 'upserted', 'POST /api/operations/sla-rules', $5,
                $6::jsonb, $7::jsonb, $8, now())
        "#,
    )
    .bind(company_name)
    .bind(uuid::Uuid::parse_str(&rule.id).unwrap_or_default())
    .bind(user.id)
    .bind(&user.email)
    .bind(reason.trim())
    .bind(before_rule.and_then(|rule| serde_json::to_value(rule).ok()))
    .bind(serde_json::to_value(rule).ok())
    .bind(correlation_id(headers))
    .execute(db)
    .await?;
    Ok(())
}

fn operations_sla_rule_config_from_record(
    record: OperationsSlaRuleRecord,
) -> OperationsSlaRuleConfig {
    OperationsSlaRuleConfig {
        id: record.id.to_string(),
        customer: record.customer,
        carrier: record.carrier,
        lane: record.lane,
        service_type: record.service_type,
        module: record.module,
        priority: record.priority,
        timer_kind: record.timer_kind,
        threshold_minutes: record.threshold_minutes as i64,
        business_calendar: record.business_calendar,
        active: record.active,
    }
}

fn operations_module_summaries(
    queue: &[OperationsCommandCenterItem],
) -> Vec<OperationsModuleSummary> {
    operations_modules()
        .into_iter()
        .map(|(module, label)| {
            let items = queue.iter().filter(|item| item.module == module);
            let count = items.clone().count();
            let blockers = items
                .filter(|item| item.blocking_state == "blocked")
                .count();
            OperationsModuleSummary {
                module,
                label,
                count,
                blockers,
            }
        })
        .collect()
}

fn operations_modules() -> [(&'static str, &'static str); 7] {
    [
        ("loads", "Loads"),
        ("tasks", "Tasks"),
        ("edi_tenders", "EDI / Tenders"),
        ("tracking", "Tracking"),
        ("documents", "Documents"),
        ("load_boards", "Load Boards"),
        ("ltl_orders", "LTL Orders"),
    ]
}

fn operations_company_scope(user: &AuthUser) -> Result<&str, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .ok_or_else(|| operations_error(StatusCode::FORBIDDEN, "company_scope_required"))
}

fn operations_error(status: StatusCode, code: &'static str) -> Response {
    (status, Json(serde_json::json!({ "error": code }))).into_response()
}

async fn operations_mutation_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(AuthUser, String, PgPool), Response> {
    let user = require_user(state, headers)
        .await
        .map_err(|_| operations_error(StatusCode::UNAUTHORIZED, "authentication_required"))?;
    if !can_mutate_operations_exception(&user) {
        return Err(operations_error(
            StatusCode::FORBIDDEN,
            "operations_exception_mutation_not_permitted",
        ));
    }
    let company_name = operations_company_scope(&user)?.to_string();
    let db = state.db.clone().ok_or_else(|| {
        operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured")
    })?;
    Ok((user, company_name, db))
}

fn can_mutate_operations_exception(user: &AuthUser) -> bool {
    has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_manage_operations_sla_rules(user: &AuthUser) -> bool {
    has_permission(user, "operations.sla_rules.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn validate_operations_sla_rule_request(
    payload: &OperationsSlaRuleMutationRequest,
) -> Result<(), &'static str> {
    required_raw_str(&payload.module, "operations_sla_rule_module_required")?;
    required_raw_str(
        &payload.timer_kind,
        "operations_sla_rule_timer_kind_required",
    )?;
    required_raw_str(&payload.reason, "operations_sla_rule_reason_required")?;
    if payload.threshold_minutes <= 0 || payload.threshold_minutes > 10_080 {
        return Err("operations_sla_rule_threshold_invalid");
    }
    if !operations_modules()
        .iter()
        .any(|(module, _)| *module == payload.module.trim())
        && payload.module.trim() != "billing"
    {
        return Err("operations_sla_rule_module_invalid");
    }
    if !matches!(
        payload.timer_kind.trim(),
        "pickup_risk"
            | "delivery_risk"
            | "tender_response_deadline"
            | "document_deadline"
            | "billing_packet_deadline"
            | "carrier_response_deadline"
            | "tracking_update_deadline"
            | "task_deadline"
            | "loadboard_sync_deadline"
            | "ltl_order_deadline"
            | "load_lifecycle_deadline"
            | "operations_deadline"
    ) {
        return Err("operations_sla_rule_timer_kind_invalid");
    }
    if let Some(calendar) = payload.business_calendar.as_deref() {
        if !matches!(calendar.trim(), "" | "us_operations") {
            return Err("operations_sla_rule_business_calendar_invalid");
        }
    }
    Ok(())
}

fn validate_exception_mutation_request(
    payload: &OperationsExceptionMutationRequest,
) -> Result<(), &'static str> {
    required_option(
        &payload.source_module,
        "operations_exception_source_module_required",
    )?;
    required_option(
        &payload.source_route,
        "operations_exception_source_route_required",
    )?;
    required_option(
        &payload.related_record_type,
        "operations_exception_related_record_type_required",
    )?;
    required_option(
        &payload.related_record_id,
        "operations_exception_related_record_id_required",
    )?;
    required_option(
        &payload.reason_code,
        "operations_exception_reason_code_required",
    )?;
    required_option(&payload.reason, "operations_exception_reason_required")?;
    required_option(
        &payload.next_action,
        "operations_exception_next_action_required",
    )?;
    Ok(())
}

fn validate_exception_action_request(
    payload: &OperationsExceptionActionRequest,
    operation: &str,
) -> Result<(), &'static str> {
    required_option(
        &payload.reason_code,
        "operations_exception_reason_code_required",
    )?;
    required_option(&payload.reason, "operations_exception_reason_required")?;
    if matches!(operation, "assigned" | "escalated") {
        required_option(&payload.owner, "operations_exception_owner_required")?;
    }
    Ok(())
}

fn required_option(value: &Option<String>, code: &'static str) -> Result<(), &'static str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|_| ())
        .ok_or(code)
}

fn required_raw_str(value: &str, code: &'static str) -> Result<(), &'static str> {
    (!value.trim().is_empty()).then_some(()).ok_or(code)
}

fn normalized_required_string(value: String) -> String {
    value.trim().to_lowercase()
}

fn normalized_optional_string(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn required_string(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
}

fn normalize_exception_severity_token(value: Option<&str>) -> &'static str {
    match value.unwrap_or("normal").trim().to_lowercase().as_str() {
        "critical" => "critical",
        "high" => "high",
        _ => "normal",
    }
}

fn normalize_blocking_status_token(value: Option<&str>) -> &'static str {
    match value
        .unwrap_or("open_blocker")
        .trim()
        .to_lowercase()
        .as_str()
    {
        "resolved" => "resolved",
        "watch" => "watch",
        "clear" => "clear",
        _ => "open_blocker",
    }
}

fn correlation_id(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn operations_exception_from_record(
    record: OperationsExceptionRecord,
    include_audit_marker: bool,
) -> OperationsException {
    let responsible_role = operations_ownership_rule(&record.source_module)
        .responsible_role
        .to_string();
    let audit_trail = include_audit_marker
        .then(|| {
            vec![OperationsExceptionAuditEntry {
                action: "mutation_recorded".to_string(),
                actor: "system".to_string(),
                route: "operations_exception_mutation".to_string(),
                timestamp: None,
            }]
        })
        .unwrap_or_default();
    OperationsException {
        id: record.id.to_string(),
        severity: record.severity,
        owner: record.owner,
        reason: record.reason,
        reason_code: record.reason_code,
        blocking_status: record.blocking_status,
        next_action: record.next_action,
        due_time: record.due_time,
        audit_trail,
        source_module: record.source_module,
        source_route: record.source_route.clone(),
        related_records: vec![OperationsExceptionRelatedRecord {
            record_type: record.related_record_type,
            record_id: record.related_record_id,
            route: record.source_route,
        }],
        responsible_role,
        assignment_state: "assigned".to_string(),
        blocked_state: "clear".to_string(),
        reassignment_history: Vec::new(),
        escalation_state: "not_required".to_string(),
        escalation_owner: None,
        escalation_reason_code: None,
        escalation_reason: None,
        escalation_due_time: None,
        escalation_threshold_minutes: None,
        sla_timer_kind: "operations_deadline".to_string(),
        sla_timer_state: "unscheduled".to_string(),
        sla_timer_due_time: None,
        sla_timer_minutes_remaining: None,
        sla_timer_threshold_minutes: None,
        sla_timer_business_calendar: "us_operations".to_string(),
        sla_timer_customer_rule: "standard".to_string(),
        sla_timer_reason_code: "due_time_missing".to_string(),
    }
}

async fn operations_exception_from_record_with_history(
    db: &PgPool,
    company_name: &str,
    record: OperationsExceptionRecord,
    include_audit_marker: bool,
) -> Result<OperationsException, sqlx::Error> {
    let exception_id = record.id;
    let mut exception = operations_exception_from_record(record, include_audit_marker);
    exception.reassignment_history =
        operations_exception_reassignment_history(db, company_name, exception_id).await?;
    Ok(exception)
}

async fn operations_exception_reassignment_history(
    db: &PgPool,
    company_name: &str,
    exception_id: uuid::Uuid,
) -> Result<Vec<OperationsExceptionReassignmentEntry>, sqlx::Error> {
    let rows = sqlx::query_as::<_, OperationsExceptionReassignmentRecord>(
        r#"
        select previous_owner, new_owner, actor_email, reason, source_route, correlation_id, created_at
        from operations_exception_reassignment_events
        where company_name = $1 and exception_id = $2
        order by created_at desc, id desc
        limit 50
        "#,
    )
    .bind(company_name)
    .bind(exception_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| OperationsExceptionReassignmentEntry {
            previous_owner: row.previous_owner,
            new_owner: row.new_owner,
            actor: row.actor_email,
            reason: row.reason,
            source_route: row.source_route,
            correlation_id: row.correlation_id,
            timestamp: row.created_at,
        })
        .collect())
}

impl From<OperationsQueueRow> for OperationsCommandCenterItem {
    fn from(row: OperationsQueueRow) -> Self {
        Self {
            id: row.id,
            module: row.module,
            label: row.label,
            source_route: row.source_route,
            record_id: row.record_id,
            title: row.title,
            status: row.status,
            urgency: row.urgency,
            sla_risk: row.sla_risk,
            customer_priority: row.customer_priority,
            revenue_impact: row.revenue_impact,
            assigned_owner: row.assigned_owner,
            due_time: row.due_time,
            blocking_state: row.blocking_state,
            customer: row.customer,
            carrier: row.carrier,
            severity: row.severity,
            next_action: row.next_action,
            responsible_role: String::new(),
            assignment_state: String::new(),
            assignment_source: String::new(),
            blocked_state: String::new(),
            escalation_state: String::new(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: String::new(),
            sla_timer_state: String::new(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: String::new(),
            sla_timer_customer_rule: String::new(),
            sla_timer_reason_code: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_center_contract_covers_operations_modules_and_fields() {
        let modules: Vec<_> = operations_modules()
            .into_iter()
            .map(|(module, _)| module)
            .collect();

        for module in [
            "loads",
            "tasks",
            "edi_tenders",
            "tracking",
            "documents",
            "load_boards",
            "ltl_orders",
        ] {
            assert!(modules.contains(&module), "missing module {module}");
        }

        let source = include_str!("operations.rs");
        for required in [
            "urgency",
            "sla_risk",
            "customer_priority",
            "revenue_impact",
            "assigned_owner",
            "due_time",
            "blocking_state",
            "module",
            "owner",
            "customer",
            "carrier",
            "severity",
            "due_window",
            "unresolved_blockers",
        ] {
            assert!(
                source.contains(required),
                "missing command center field {required}"
            );
        }
    }

    #[test]
    fn command_center_filters_match_requested_scope() {
        let item = OperationsCommandCenterItem {
            id: "1".to_string(),
            module: "tasks".to_string(),
            label: "Tasks".to_string(),
            source_route: "/tasks/1".to_string(),
            record_id: "1".to_string(),
            title: "Call carrier".to_string(),
            status: "blocked".to_string(),
            urgency: "high".to_string(),
            sla_risk: "at_risk".to_string(),
            customer_priority: "priority".to_string(),
            revenue_impact: "4200.00".to_string(),
            assigned_owner: "Dispatcher One".to_string(),
            due_time: None,
            blocking_state: "blocked".to_string(),
            customer: Some("Atlas".to_string()),
            carrier: Some("Blue Ridge".to_string()),
            severity: "high".to_string(),
            next_action: "Work task".to_string(),
            responsible_role: "manager".to_string(),
            assignment_state: "assigned".to_string(),
            assignment_source: "record_owner".to_string(),
            blocked_state: "clear".to_string(),
            escalation_state: "not_required".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: "task_deadline".to_string(),
            sla_timer_state: "unscheduled".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: "us_operations".to_string(),
            sla_timer_customer_rule: "standard".to_string(),
            sla_timer_reason_code: "due_time_missing".to_string(),
        };
        let filters = OperationsCommandCenterFilters {
            module: Some("task".to_string()),
            owner: Some("dispatcher".to_string()),
            customer: Some("atlas".to_string()),
            carrier: Some("blue".to_string()),
            severity: Some("high".to_string()),
            unresolved_blockers: Some(true),
            ..Default::default()
        };

        assert!(operations_filter_item(&item, &filters));
    }

    #[test]
    fn command_center_orders_critical_blockers_before_normal_work() {
        let normal = OperationsCommandCenterItem {
            id: "2".to_string(),
            module: "loads".to_string(),
            label: "Loads".to_string(),
            source_route: "/loads/2".to_string(),
            record_id: "2".to_string(),
            title: "Normal load".to_string(),
            status: "covered".to_string(),
            urgency: "normal".to_string(),
            sla_risk: "normal".to_string(),
            customer_priority: "standard".to_string(),
            revenue_impact: "not posted".to_string(),
            assigned_owner: "Unassigned".to_string(),
            due_time: None,
            blocking_state: "clear".to_string(),
            customer: None,
            carrier: None,
            severity: "normal".to_string(),
            next_action: "Review".to_string(),
            responsible_role: "dispatcher".to_string(),
            assignment_state: "manual_assignment_required".to_string(),
            assignment_source: "fallback_queue".to_string(),
            blocked_state: "ownership_blocked".to_string(),
            escalation_state: "not_required".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: "load_lifecycle_deadline".to_string(),
            sla_timer_state: "unscheduled".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: "us_operations".to_string(),
            sla_timer_customer_rule: "standard".to_string(),
            sla_timer_reason_code: "due_time_missing".to_string(),
        };
        let mut critical = normal.clone();
        critical.id = "1".to_string();
        critical.record_id = "1".to_string();
        critical.urgency = "critical".to_string();
        critical.sla_risk = "overdue".to_string();
        critical.blocking_state = "blocked".to_string();

        assert_eq!(
            operations_queue_order(&critical, &normal),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn command_center_supports_operator_selected_sort_tokens_with_stable_tie_breakers() {
        let mut rows = vec![
            command_center_test_item("3", "loads", "normal", "normal", "standard", "900", "Zoe"),
            command_center_test_item("1", "tasks", "high", "due_soon", "priority", "1200", "Amy"),
            command_center_test_item(
                "2",
                "documents",
                "high",
                "due_soon",
                "priority",
                "2400",
                "Amy",
            ),
        ];

        sort_operations_queue(&mut rows, "owner_asc");
        assert_eq!(
            rows.iter()
                .map(|row| row.record_id.as_str())
                .collect::<Vec<_>>(),
            vec!["2", "1", "3"],
            "owner sort should tie-break deterministically by urgency, SLA, module, and record"
        );

        sort_operations_queue(&mut rows, "revenue_desc");
        assert_eq!(
            rows.iter()
                .map(|row| row.record_id.as_str())
                .collect::<Vec<_>>(),
            vec!["2", "1", "3"],
            "revenue sort should put higher value work first"
        );
    }

    #[test]
    fn operations_preferences_are_user_and_company_scoped() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0138_operations_user_preferences.sql");

        assert!(source.contains("get(get_operations_preferences).put(put_operations_preferences)"));
        assert!(source.contains("operations_user_preferences"));
        assert!(source.contains("company_name"));
        assert!(source.contains("user_id"));
        assert!(migration.contains("create table if not exists operations_user_preferences"));
        assert!(migration.contains("company_name text not null"));
        assert!(migration.contains("user_id uuid not null"));
        assert!(migration.contains("unique (company_name, user_id)"));
    }

    #[test]
    fn operations_exception_contract_normalizes_module_problem_states() {
        let item = command_center_test_item(
            "42",
            "tracking",
            "critical",
            "overdue",
            "priority",
            "5000",
            "Dispatcher One",
        );

        let exception = normalize_operations_exception(&item).expect("blocked work normalizes");

        assert_eq!(exception.source_module, "tracking");
        assert_eq!(exception.related_records[0].record_id, "42");
        assert_eq!(exception.severity, "critical");
        assert_eq!(exception.owner, "Dispatcher One");
        assert_eq!(exception.blocking_status, "open_blocker");
        assert_eq!(exception.next_action, "Review");
        assert_eq!(exception.source_route, "/tracking/42");
    }

    #[test]
    fn operations_exception_model_contains_required_shared_fields() {
        let source = include_str!("operations.rs");
        for required in [
            "OperationsException",
            "severity",
            "owner",
            "reason_code",
            "reason",
            "blocking_status",
            "next_action",
            "due_time",
            "audit_trail",
            "source_module",
            "related_records",
            "GET /api/operations/exceptions",
        ] {
            assert!(
                source.contains(required),
                "missing exception field {required}"
            );
        }
    }

    #[test]
    fn operations_exception_visibility_filters_audit_fields_without_permission() {
        let exception = OperationsException {
            id: "tracking:42".to_string(),
            severity: "critical".to_string(),
            owner: "Dispatcher One".to_string(),
            reason_code: "late_delivery".to_string(),
            reason: "Tracking exception".to_string(),
            blocking_status: "open_blocker".to_string(),
            next_action: "Review".to_string(),
            due_time: None,
            source_module: "tracking".to_string(),
            source_route: "/tracking/42".to_string(),
            related_records: vec![OperationsExceptionRelatedRecord {
                record_type: "tracking".to_string(),
                record_id: "42".to_string(),
                route: "/tracking/42".to_string(),
            }],
            audit_trail: vec![OperationsExceptionAuditEntry {
                action: "normalized".to_string(),
                actor: "system".to_string(),
                route: "GET /api/operations/exceptions".to_string(),
                timestamp: None,
            }],
            responsible_role: "tracking".to_string(),
            assignment_state: "assigned".to_string(),
            blocked_state: "clear".to_string(),
            reassignment_history: Vec::new(),
            escalation_state: "not_required".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: "tracking_update_deadline".to_string(),
            sla_timer_state: "unscheduled".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: "us_operations".to_string(),
            sla_timer_customer_rule: "standard".to_string(),
            sla_timer_reason_code: "due_time_missing".to_string(),
        };

        assert!(
            permission_filter_operations_exception(exception.clone(), false)
                .audit_trail
                .is_empty()
        );
        assert_eq!(
            permission_filter_operations_exception(exception, true)
                .audit_trail
                .len(),
            1
        );
    }

    #[test]
    fn operations_exception_mutation_routes_cover_required_lifecycle_actions() {
        let source = include_str!("operations.rs");
        for required in [
            "post(create_operations_exception)",
            "patch(update_operations_exception)",
            "post(assign_operations_exception)",
            "post(escalate_operations_exception)",
            "post(resolve_operations_exception)",
            "post(reopen_operations_exception)",
            "operations_exception_audit_events",
            "operations_exception_mutation_not_permitted",
        ] {
            assert!(
                source.contains(required),
                "missing operations exception mutation contract {required}"
            );
        }
    }

    #[test]
    fn operations_exception_mutation_storage_is_company_scoped_and_audited() {
        let migration = include_str!("../../migrations/0139_operations_exceptions.sql");

        for required in [
            "create table if not exists operations_exceptions",
            "company_name text not null",
            "source_module text not null",
            "reason_code text not null",
            "created_by uuid not null",
            "create table if not exists operations_exception_audit_events",
            "operation text not null",
            "correlation_id text",
            "operations_exceptions_company_id_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing operations exception migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_exception_mutation_payload_requires_reason_actor_and_scope() {
        let payload = OperationsExceptionMutationRequest {
            source_module: Some("tracking".to_string()),
            source_route: Some("/tracking/42".to_string()),
            related_record_type: Some("load".to_string()),
            related_record_id: Some("42".to_string()),
            severity: Some("critical".to_string()),
            owner: Some("Dispatcher One".to_string()),
            reason_code: Some("late_delivery".to_string()),
            reason: Some("Late delivery risk".to_string()),
            blocking_status: Some("open_blocker".to_string()),
            next_action: Some("Call carrier".to_string()),
            due_time: None,
        };

        assert!(validate_exception_mutation_request(&payload).is_ok());

        let mut missing_reason = payload;
        missing_reason.reason_code = None;
        assert_eq!(
            validate_exception_mutation_request(&missing_reason),
            Err("operations_exception_reason_code_required")
        );
    }

    #[test]
    fn operations_ownership_rules_cover_required_roles_and_fallbacks() {
        let source = include_str!("operations.rs");
        for required in [
            "OperationsOwnershipRule",
            "dispatcher",
            "csr",
            "billing",
            "tracking",
            "document_owner",
            "manager",
            "admin",
            "manual_assignment_required",
            "ownership_blocked",
        ] {
            assert!(
                source.contains(required),
                "missing operations ownership contract {required}"
            );
        }

        let dispatcher_work = command_center_test_item(
            "42",
            "loads",
            "high",
            "watch",
            "priority",
            "5000",
            "Dispatcher One",
        );
        let ownership = resolve_operations_ownership(&dispatcher_work);
        assert_eq!(ownership.responsible_role, "dispatcher");
        assert_eq!(ownership.owner, "Dispatcher One");
        assert_eq!(ownership.assignment_state, "assigned");
        assert_eq!(ownership.assignment_source, "record_owner");

        let unassigned_tracking =
            command_center_test_item("77", "tracking", "critical", "overdue", "priority", "0", "");
        let ownership = resolve_operations_ownership(&unassigned_tracking);
        assert_eq!(ownership.responsible_role, "tracking");
        assert_eq!(ownership.owner, "Tracking queue");
        assert_eq!(ownership.assignment_state, "manual_assignment_required");
        assert_eq!(ownership.blocked_state, "ownership_blocked");
    }

    #[test]
    fn operations_command_center_and_exceptions_expose_ownership_state() {
        let mut item = command_center_test_item(
            "88",
            "documents",
            "high",
            "at_risk",
            "standard",
            "0",
            "Document owner",
        );
        apply_operations_ownership(&mut item);

        assert_eq!(item.responsible_role, "document_owner");
        assert_eq!(item.assignment_state, "assigned");
        assert_eq!(item.assignment_source, "module_default");
        assert_eq!(item.blocked_state, "clear");

        let exception = normalize_operations_exception(&item).expect("exception normalizes");
        assert_eq!(exception.responsible_role, "document_owner");
        assert_eq!(exception.assignment_state, "assigned");
        assert_eq!(exception.blocked_state, "clear");
    }

    #[test]
    fn unowned_work_escalates_after_business_hour_threshold() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut item = command_center_test_item(
            "99", "tracking", "critical", "overdue", "priority", "8000", "",
        );
        item.due_time = Some(now - chrono::Duration::hours(2));
        apply_operations_ownership(&mut item);

        let escalation = resolve_unowned_work_escalation(&item, now);

        assert_eq!(escalation.state, "escalated");
        assert_eq!(escalation.owner.as_deref(), Some("Tracking supervisor"));
        assert_eq!(
            escalation.reason_code.as_deref(),
            Some("unowned_threshold_exceeded")
        );
        assert_eq!(escalation.threshold_minutes, Some(60));
    }

    #[test]
    fn unowned_work_waits_for_business_hours_before_escalating() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T03:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut item =
            command_center_test_item("100", "loads", "high", "at_risk", "standard", "3000", "");
        item.due_time = Some(now - chrono::Duration::hours(6));
        apply_operations_ownership(&mut item);

        let escalation = resolve_unowned_work_escalation(&item, now);

        assert_eq!(escalation.state, "pending_business_hours");
        assert_eq!(escalation.owner.as_deref(), Some("Dispatch supervisor"));
        assert_eq!(
            escalation.reason_code.as_deref(),
            Some("outside_business_hours")
        );
    }

    #[test]
    fn unowned_work_escalation_suppresses_duplicate_supervisor_escalations() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut item = command_center_test_item(
            "101",
            "load_boards",
            "critical",
            "overdue",
            "priority",
            "4000",
            "Dispatch supervisor",
        );
        item.assignment_state = "manual_assignment_required".to_string();
        item.assignment_source = "fallback_queue".to_string();
        item.blocked_state = "ownership_blocked".to_string();
        item.due_time = Some(now - chrono::Duration::hours(3));

        let escalation = resolve_unowned_work_escalation(&item, now);

        assert_eq!(escalation.state, "duplicate_suppressed");
        assert_eq!(escalation.owner.as_deref(), Some("Dispatch supervisor"));
        assert_eq!(
            escalation.reason_code.as_deref(),
            Some("escalation_already_present")
        );
    }

    #[test]
    fn operations_sla_timer_engine_covers_required_deadline_families() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        for (module, status, expected_kind) in [
            ("loads", "pending_pickup", "pickup_risk"),
            ("loads", "in_transit", "delivery_risk"),
            ("edi_tenders", "incoming", "tender_response_deadline"),
            ("documents", "needs_review", "document_deadline"),
            ("billing", "invoice_ready", "billing_packet_deadline"),
            (
                "tracking",
                "tracking_check_call",
                "carrier_response_deadline",
            ),
            ("tracking", "tracking_stale", "tracking_update_deadline"),
        ] {
            let mut item =
                command_center_test_item("sla-1", module, "high", "watch", "standard", "0", "Ops");
            item.status = status.to_string();
            item.due_time = Some(now + chrono::Duration::minutes(45));

            let timer = resolve_operations_sla_timer(&item, now);

            assert_eq!(
                timer.kind, expected_kind,
                "wrong SLA kind for {module}/{status}"
            );
            assert_eq!(timer.state, "due_soon");
            assert_eq!(timer.due_time, item.due_time);
        }
    }

    #[test]
    fn operations_sla_timer_engine_applies_customer_priority_rules() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut item = command_center_test_item(
            "sla-2",
            "tracking",
            "normal",
            "normal",
            "priority",
            "0",
            "Tracking One",
        );
        item.status = "tracking_check_call".to_string();
        item.due_time = Some(now + chrono::Duration::minutes(70));

        let timer = resolve_operations_sla_timer(&item, now);

        assert_eq!(timer.kind, "carrier_response_deadline");
        assert_eq!(timer.customer_rule, "priority");
        assert_eq!(timer.threshold_minutes, 90);
        assert_eq!(timer.state, "due_soon");
    }

    #[test]
    fn operations_sla_timer_engine_is_timezone_and_business_calendar_safe() {
        let holiday = DateTime::parse_from_rfc3339("2026-01-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut item = command_center_test_item(
            "sla-3",
            "edi_tenders",
            "high",
            "due_soon",
            "standard",
            "0",
            "CSR",
        );
        item.status = "incoming".to_string();
        item.due_time = Some(holiday - chrono::Duration::minutes(30));

        let timer = resolve_operations_sla_timer(&item, holiday);

        assert_eq!(timer.state, "business_calendar_paused");
        assert_eq!(timer.business_calendar, "us_operations");
        assert_eq!(timer.reason_code, "holiday");
        assert_eq!(timer.minutes_remaining, Some(-30));
    }

    #[test]
    fn operations_sla_timer_engine_marks_active_business_hour_overdue_states() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut item = command_center_test_item(
            "sla-4",
            "loads",
            "critical",
            "overdue",
            "priority",
            "9000",
            "Dispatch One",
        );
        item.status = "in_transit".to_string();
        item.due_time = Some(now - chrono::Duration::minutes(5));

        let timer = resolve_operations_sla_timer(&item, now);

        assert_eq!(timer.kind, "delivery_risk");
        assert_eq!(timer.state, "overdue");
        assert_eq!(timer.reason_code, "deadline_passed");
        assert_eq!(timer.minutes_remaining, Some(-5));
    }

    #[test]
    fn operations_sla_rule_configuration_storage_routes_and_audit_are_defined() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0141_operations_sla_rules.sql");

        for required in [
            "OPERATIONS_SLA_RULES_ROUTE",
            "get(get_operations_sla_rules).post(post_operations_sla_rule)",
            "operations_sla_rules_from_db",
            "upsert_operations_sla_rule",
            "record_operations_sla_rule_audit",
            "operations_sla_rule_mutation_not_permitted",
        ] {
            assert!(
                source.contains(required),
                "missing SLA rule route/config contract {required}"
            );
        }

        for required in [
            "create table if not exists operations_sla_rules",
            "company_name text not null",
            "customer text",
            "carrier text",
            "lane text",
            "service_type text",
            "module text not null",
            "priority text",
            "timer_kind text not null",
            "threshold_minutes integer not null",
            "business_calendar text not null",
            "create table if not exists operations_sla_rule_audit_events",
            "operations_sla_rules_company_match_idx",
            "operations_sla_rule_audit_events_company_rule_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing SLA rule migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_sla_rule_precedence_prefers_specific_customer_carrier_lane_rule() {
        let rules = vec![
            operations_sla_rule_test_config(
                "default",
                None,
                None,
                None,
                None,
                "tracking",
                None,
                "tracking_update_deadline",
                240,
            ),
            operations_sla_rule_test_config(
                "customer",
                Some("Atlas Foods"),
                None,
                None,
                None,
                "tracking",
                None,
                "tracking_update_deadline",
                180,
            ),
            operations_sla_rule_test_config(
                "carrier_lane",
                Some("Atlas Foods"),
                Some("Blue Ridge"),
                Some("DAL-ATL"),
                Some("reefer"),
                "tracking",
                Some("priority"),
                "tracking_update_deadline",
                45,
            ),
        ];
        let mut item = command_center_test_item(
            "sla-rule-1",
            "tracking",
            "high",
            "watch",
            "priority",
            "0",
            "Tracking One",
        );
        item.customer = Some("Atlas Foods".to_string());
        item.carrier = Some("Blue Ridge".to_string());
        item.status = "tracking_stale".to_string();

        let rule = select_operations_sla_rule(
            &item,
            "tracking_update_deadline",
            Some("DAL-ATL"),
            Some("reefer"),
            &rules,
        )
        .expect("specific SLA rule should match");

        assert_eq!(rule.id, "carrier_lane");
        assert_eq!(rule.threshold_minutes, 45);
    }

    #[test]
    fn operations_sla_rule_configuration_falls_back_to_default_timer_when_no_rule_matches() {
        let now = DateTime::parse_from_rfc3339("2026-06-01T16:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let item = command_center_test_item(
            "sla-rule-2",
            "documents",
            "normal",
            "normal",
            "standard",
            "0",
            "Document owner",
        );

        let timer = resolve_operations_sla_timer_with_rules(&item, now, None, None, &[]);

        assert_eq!(timer.kind, "document_deadline");
        assert_eq!(timer.threshold_minutes, 240);
        assert_eq!(timer.customer_rule, "standard");
    }

    #[test]
    fn operations_sla_rule_mutations_require_admin_permission() {
        let source = include_str!("operations.rs");

        for required in [
            "can_manage_operations_sla_rules",
            "operations.sla_rules.write",
            "operations.admin",
            "search.admin",
            "operations_sla_rule_mutation_not_permitted",
        ] {
            assert!(
                source.contains(required),
                "missing SLA permission fragment {required}"
            );
        }
    }

    #[test]
    fn operations_reassignment_history_is_durable_audited_and_route_owned() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0140_operations_exception_reassignment_history.sql");

        for required in [
            "OperationsExceptionReassignmentEntry",
            "reassignment_history",
            "record_operations_exception_reassignment",
            "previous_owner",
            "new_owner",
            "actor_email",
            "reason",
            "source_route",
            "correlation_id",
            "POST /api/operations/exceptions/:exception_id/assign",
            "PATCH /api/operations/exceptions/:exception_id",
        ] {
            assert!(
                source.contains(required),
                "missing reassignment history contract {required}"
            );
        }

        for required in [
            "create table if not exists operations_exception_reassignment_events",
            "previous_owner text not null",
            "new_owner text not null",
            "actor_id uuid not null",
            "reason text not null",
            "source_route text not null",
            "correlation_id text",
            "operations_exception_reassignment_events_company_exception_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing reassignment migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_reassignment_history_visibility_is_permission_filtered() {
        let exception = OperationsException {
            id: "tracking:42".to_string(),
            severity: "critical".to_string(),
            owner: "Dispatcher Two".to_string(),
            reason_code: "owner_change".to_string(),
            reason: "Ownership changed".to_string(),
            blocking_status: "open_blocker".to_string(),
            next_action: "Continue follow-up".to_string(),
            due_time: None,
            source_module: "tracking".to_string(),
            source_route: "/tracking/42".to_string(),
            related_records: vec![OperationsExceptionRelatedRecord {
                record_type: "tracking".to_string(),
                record_id: "42".to_string(),
                route: "/tracking/42".to_string(),
            }],
            audit_trail: vec![OperationsExceptionAuditEntry {
                action: "assigned".to_string(),
                actor: "ops@saber.test".to_string(),
                route: "POST /api/operations/exceptions/:exception_id/assign".to_string(),
                timestamp: None,
            }],
            responsible_role: "tracking".to_string(),
            assignment_state: "assigned".to_string(),
            blocked_state: "clear".to_string(),
            reassignment_history: vec![OperationsExceptionReassignmentEntry {
                previous_owner: "Dispatcher One".to_string(),
                new_owner: "Dispatcher Two".to_string(),
                actor: "ops@saber.test".to_string(),
                reason: "Shift change".to_string(),
                source_route: "POST /api/operations/exceptions/:exception_id/assign".to_string(),
                correlation_id: Some("corr-1".to_string()),
                timestamp: None,
            }],
            escalation_state: "not_required".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: "tracking_update_deadline".to_string(),
            sla_timer_state: "unscheduled".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: "us_operations".to_string(),
            sla_timer_customer_rule: "standard".to_string(),
            sla_timer_reason_code: "due_time_missing".to_string(),
        };

        assert!(
            permission_filter_operations_exception(exception.clone(), false)
                .reassignment_history
                .is_empty()
        );
        assert_eq!(
            permission_filter_operations_exception(exception, true)
                .reassignment_history
                .len(),
            1
        );
    }

    fn command_center_test_item(
        id: &str,
        module: &str,
        urgency: &str,
        sla_risk: &str,
        priority: &str,
        revenue: &str,
        owner: &str,
    ) -> OperationsCommandCenterItem {
        OperationsCommandCenterItem {
            id: id.to_string(),
            module: module.to_string(),
            label: module.to_string(),
            source_route: format!("/{module}/{id}"),
            record_id: id.to_string(),
            title: format!("{module} {id}"),
            status: "open".to_string(),
            urgency: urgency.to_string(),
            sla_risk: sla_risk.to_string(),
            customer_priority: priority.to_string(),
            revenue_impact: revenue.to_string(),
            assigned_owner: owner.to_string(),
            due_time: None,
            blocking_state: "clear".to_string(),
            customer: None,
            carrier: None,
            severity: urgency.to_string(),
            next_action: "Review".to_string(),
            responsible_role: String::new(),
            assignment_state: String::new(),
            assignment_source: String::new(),
            blocked_state: String::new(),
            escalation_state: "not_required".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: "operations_deadline".to_string(),
            sla_timer_state: "unscheduled".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: "us_operations".to_string(),
            sla_timer_customer_rule: "standard".to_string(),
            sla_timer_reason_code: "due_time_missing".to_string(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn operations_sla_rule_test_config(
        id: &str,
        customer: Option<&str>,
        carrier: Option<&str>,
        lane: Option<&str>,
        service_type: Option<&str>,
        module: &str,
        priority: Option<&str>,
        timer_kind: &str,
        threshold_minutes: i64,
    ) -> OperationsSlaRuleConfig {
        OperationsSlaRuleConfig {
            id: id.to_string(),
            customer: customer.map(ToOwned::to_owned),
            carrier: carrier.map(ToOwned::to_owned),
            lane: lane.map(ToOwned::to_owned),
            service_type: service_type.map(ToOwned::to_owned),
            module: module.to_string(),
            priority: priority.map(ToOwned::to_owned),
            timer_kind: timer_kind.to_string(),
            threshold_minutes,
            business_calendar: "us_operations".to_string(),
            active: true,
        }
    }
}
