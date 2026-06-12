use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Datelike, Timelike, Utc, Weekday};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use std::collections::BTreeSet;

use crate::{
    api::{
        auth::{require_user, AuthUser},
        permissions::{has_permission, SEARCH_READ},
    },
    state::AppState,
};

pub(crate) const OPERATIONS_COMMAND_CENTER_ROUTE: &str = "/command-center";
pub(crate) const OPERATIONS_COMMAND_CENTER_ASSIGN_OWNER_ROUTE: &str =
    "/command-center/:item_id/assign-owner";
pub(crate) const OPERATIONS_COMMAND_CENTER_MARK_REVIEWED_ROUTE: &str =
    "/command-center/:item_id/mark-reviewed";
pub(crate) const OPERATIONS_COMMAND_CENTER_ESCALATE_ROUTE: &str =
    "/command-center/:item_id/escalate";
pub(crate) const OPERATIONS_COMMAND_CENTER_SNOOZE_ROUTE: &str = "/command-center/:item_id/snooze";
pub(crate) const OPERATIONS_COMMAND_CENTER_REQUEST_UPDATE_ROUTE: &str =
    "/command-center/:item_id/request-update";
pub(crate) const OPERATIONS_COMMAND_CENTER_RESOLVE_EXCEPTION_ROUTE: &str =
    "/command-center/:item_id/resolve-exception";
pub(crate) const OPERATIONS_COMMAND_CENTER_RETRY_HANDOFF_ROUTE: &str =
    "/command-center/:item_id/retry-handoff";
pub(crate) const OPERATIONS_COMMAND_CENTER_CREATE_LINKED_TASK_ROUTE: &str =
    "/command-center/:item_id/create-linked-task";
pub(crate) const OPERATIONS_COMMAND_CENTER_SELECTED_ACTIVITY_ROUTE: &str =
    "/command-center/:item_id/activity";
pub(crate) const OPERATIONS_COMMAND_CENTER_SELECTED_AUDIT_ROUTE: &str =
    "/command-center/:item_id/audit";
pub(crate) const OPERATIONS_COMMAND_CENTER_SELECTED_AUDIT_EXPORT_ROUTE: &str =
    "/command-center/:item_id/audit/export";
pub(crate) const OPERATIONS_COMMAND_CENTER_SELECTED_RELATED_RECORDS_ROUTE: &str =
    "/command-center/:item_id/related-records";
pub(crate) const OPERATIONS_COMMAND_CENTER_SELECTED_PERMITTED_ACTIONS_ROUTE: &str =
    "/command-center/:item_id/permitted-actions";
pub(crate) const OPERATIONS_COMMAND_CENTER_SELECTED_SOURCE_SUMMARY_ROUTE: &str =
    "/command-center/:item_id/source-summary";
pub(crate) const OPERATIONS_EXCEPTIONS_ROUTE: &str = "/exceptions";
pub(crate) const OPERATIONS_PREFERENCES_ROUTE: &str = "/preferences";
pub(crate) const OPERATIONS_SLA_RULES_ROUTE: &str = "/sla-rules";
pub(crate) const OPERATIONS_REASON_CODES_ROUTE: &str = "/reason-codes";
pub(crate) const OPERATIONS_HANDOFFS_ROUTE: &str = "/handoffs";
pub(crate) const OPERATIONS_SUPERVISOR_REVIEWS_ROUTE: &str = "/supervisor-reviews";
pub(crate) const OPERATIONS_DATA_QUALITY_ROUTE: &str = "/data-quality";
pub(crate) const OPERATIONS_EXPORTS_ROUTE: &str = "/exports";
pub(crate) const OPERATIONS_RETENTION_POLICY_ROUTE: &str = "/retention-policy";
pub(crate) const OPERATIONS_LEGAL_HOLDS_ROUTE: &str = "/legal-holds";
pub(crate) const OPERATIONS_ACTIVITY_ROUTE: &str = "/activity";
pub(crate) const OPERATIONS_VISIBILITY_CONTRACT_ROUTE: &str = "/visibility-contract";
pub(crate) const OPERATIONS_BULK_REVIEW_ROUTE: &str = "/bulk-review";
pub(crate) const OPERATIONS_AUDIT_ROUTE: &str = "/audit";
pub(crate) const OPERATIONS_SAVED_VIEWS_ROUTE: &str = "/saved-views";
pub(crate) const OPERATIONS_OBSERVABILITY_ROUTE: &str = "/observability";
const OPERATIONS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const OPERATIONS_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const OPERATIONS_CSRF_HEADER: &str = "x-sabertms-csrf";
const OPERATIONS_COMMAND_CENTER_ASSIGN_OWNER_CSRF: &str =
    "operations.command_center.assign_owner.v1";
const OPERATIONS_COMMAND_CENTER_MARK_REVIEWED_CSRF: &str =
    "operations.command_center.mark_reviewed.v1";
const OPERATIONS_COMMAND_CENTER_ESCALATE_CSRF: &str = "operations.command_center.escalate.v1";
const OPERATIONS_COMMAND_CENTER_SNOOZE_CSRF: &str = "operations.command_center.snooze.v1";
const OPERATIONS_COMMAND_CENTER_REQUEST_UPDATE_CSRF: &str =
    "operations.command_center.request_update.v1";
const OPERATIONS_COMMAND_CENTER_RESOLVE_EXCEPTION_CSRF: &str =
    "operations.command_center.resolve_exception.v1";
const OPERATIONS_COMMAND_CENTER_RETRY_HANDOFF_CSRF: &str =
    "operations.command_center.retry_handoff.v1";
const OPERATIONS_COMMAND_CENTER_CREATE_LINKED_TASK_CSRF: &str =
    "operations.command_center.create_linked_task.v1";
const OPERATIONS_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;
const DEFAULT_SORT: &str = "priority_desc";
const OPERATIONS_EXPORT_DEFAULT_ROWS: i64 = 100;
const OPERATIONS_EXPORT_MAX_ROWS: i64 = 500;
const OPERATIONS_EXPORTS_PER_HOUR: i64 = 10;
const OPERATIONS_EXPORT_DOWNLOAD_TTL_HOURS: i64 = 24;
const OPERATIONS_EXPORT_RETENTION_CLASS: &str = "operations_export_metadata_3_years";
const OPERATIONS_EXPORT_FULL_REDACTION_PROFILE: &str = "operations_full_internal";
const OPERATIONS_EXPORT_REDACTED_PROFILE: &str = "operations_standard_redacted";
const OPERATIONS_FREEZE_MODE_ERROR: &str = "operations_freeze_mode_active";
const OPERATIONS_FREEZE_MESSAGE: &str =
    "Operational freeze mode is active. Risky changes are paused; safe review work remains available.";
const OPERATIONS_FREEZE_BLOCKED_ACTIONS: &[(&str, &str)] = &[
    ("operations", "bulk_actions"),
    ("operations", "destructive_deletes"),
    ("load_boards", "automated_stloads_publish"),
    ("load_boards", "webhook_retry"),
    ("edi_tenders", "auto_tender_decision"),
    ("documents", "ocr_retry"),
    ("loads", "auto_dispatch"),
    ("loads", "auto_close"),
];
const OPERATIONS_FREEZE_SAFE_ACTIONS: &[(&str, &str)] = &[
    ("operations", "read_only_review"),
    ("operations", "audit_reads"),
    ("tracking", "manual_check_call"),
    ("tasks", "create_task"),
    ("documents", "safe_upload"),
    ("edi_tenders", "manual_review"),
    ("load_boards", "review_posting_status"),
];
const OPERATIONS_ACTIVITY_RECORD_TYPES: &[&str] = &[
    "load",
    "carrier",
    "task",
    "edi_tender",
    "tracking",
    "document",
    "invoice",
    "exception",
];

pub fn operations_routes() -> Router<AppState> {
    Router::new()
        .route(
            OPERATIONS_COMMAND_CENTER_ROUTE,
            get(operations_command_center),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_ASSIGN_OWNER_ROUTE,
            post(post_operations_command_center_assign_owner),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_MARK_REVIEWED_ROUTE,
            post(post_operations_command_center_mark_reviewed),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_ESCALATE_ROUTE,
            post(post_operations_command_center_escalate),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SNOOZE_ROUTE,
            post(post_operations_command_center_snooze),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_REQUEST_UPDATE_ROUTE,
            post(post_operations_command_center_request_update),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_RESOLVE_EXCEPTION_ROUTE,
            post(post_operations_command_center_resolve_exception),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_RETRY_HANDOFF_ROUTE,
            post(post_operations_command_center_retry_handoff),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_CREATE_LINKED_TASK_ROUTE,
            post(post_operations_command_center_create_linked_task),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SELECTED_ACTIVITY_ROUTE,
            get(get_operations_command_center_selected_activity),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SELECTED_AUDIT_ROUTE,
            get(get_operations_command_center_selected_audit),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SELECTED_AUDIT_EXPORT_ROUTE,
            get(get_operations_command_center_selected_audit_export),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SELECTED_RELATED_RECORDS_ROUTE,
            get(get_operations_command_center_selected_related_records),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SELECTED_PERMITTED_ACTIONS_ROUTE,
            get(get_operations_command_center_selected_permitted_actions),
        )
        .route(
            OPERATIONS_COMMAND_CENTER_SELECTED_SOURCE_SUMMARY_ROUTE,
            get(get_operations_command_center_selected_source_summary),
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
            "/exceptions/:exception_id/suppress",
            post(suppress_operations_exception),
        )
        .route(
            "/exceptions/:exception_id/close",
            post(close_operations_exception),
        )
        .route(
            OPERATIONS_PREFERENCES_ROUTE,
            get(get_operations_preferences).put(put_operations_preferences),
        )
        .route(
            OPERATIONS_SAVED_VIEWS_ROUTE,
            get(get_operations_saved_views).put(put_operations_saved_view),
        )
        .route(
            "/saved-views/:view_id",
            delete(delete_operations_saved_view),
        )
        .route(
            OPERATIONS_SLA_RULES_ROUTE,
            get(get_operations_sla_rules).post(post_operations_sla_rule),
        )
        .route(
            OPERATIONS_REASON_CODES_ROUTE,
            get(get_operations_reason_codes).post(post_operations_reason_code),
        )
        .route(
            OPERATIONS_HANDOFFS_ROUTE,
            get(get_operations_handoffs).post(post_operations_handoff),
        )
        .route(
            OPERATIONS_SUPERVISOR_REVIEWS_ROUTE,
            get(get_operations_supervisor_reviews).post(post_operations_supervisor_review),
        )
        .route(
            "/supervisor-reviews/:review_id/decision",
            post(post_operations_supervisor_review_decision),
        )
        .route(
            OPERATIONS_DATA_QUALITY_ROUTE,
            get(get_operations_data_quality),
        )
        .route(
            "/data-quality/:issue_id/correction",
            post(post_operations_data_quality_correction),
        )
        .route(OPERATIONS_EXPORTS_ROUTE, post(post_operations_export))
        .route(
            "/exports/:export_id/download",
            get(get_operations_export_download),
        )
        .route(
            OPERATIONS_RETENTION_POLICY_ROUTE,
            get(get_operations_retention_policy),
        )
        .route(
            OPERATIONS_LEGAL_HOLDS_ROUTE,
            post(post_operations_legal_hold),
        )
        .route(OPERATIONS_ACTIVITY_ROUTE, get(get_operations_activity))
        .route(
            OPERATIONS_VISIBILITY_CONTRACT_ROUTE,
            get(get_operations_visibility_contract),
        )
        .route(
            OPERATIONS_OBSERVABILITY_ROUTE,
            get(get_operations_observability),
        )
        .route(
            OPERATIONS_BULK_REVIEW_ROUTE,
            post(post_operations_bulk_review),
        )
        .route(OPERATIONS_AUDIT_ROUTE, get(get_operations_audit))
}

#[derive(Debug, Clone, Default, Deserialize)]
struct OperationsCommandCenterQuery {
    limit: Option<i64>,
    cursor: Option<i64>,
    q: Option<String>,
    module: Option<String>,
    owner: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    severity: Option<String>,
    due_window: Option<String>,
    responsible_role: Option<String>,
    assignment_state: Option<String>,
    assignment_source: Option<String>,
    blocked_state: Option<String>,
    snooze_state: Option<String>,
    unresolved_blockers: Option<bool>,
    sort: Option<String>,
}

#[derive(Debug, Serialize)]
struct OperationsCommandCenterResponse {
    route: &'static str,
    modules: Vec<OperationsModuleSummary>,
    queue: Vec<OperationsCommandCenterItem>,
    filters: OperationsCommandCenterFilters,
    freshness: OperationsFreshnessSummary,
    feature_degradation: OperationsFeatureDegradationPolicy,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
struct OperationsModuleSummary {
    module: &'static str,
    label: &'static str,
    count: usize,
    blockers: usize,
    freshness: OperationsSourceFreshness,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsFreshnessSummary {
    overall_state: String,
    generated_at: DateTime<Utc>,
    stale_sources: Vec<String>,
    degraded_sources: Vec<String>,
    failed_sources: Vec<String>,
    sources: Vec<OperationsSourceFreshness>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsSourceFreshness {
    source: String,
    state: String,
    last_seen_at: Option<DateTime<Utc>>,
    age_minutes: Option<i64>,
    threshold_minutes: i64,
    usable_stale_data: bool,
    recovered: bool,
    message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsFeatureDegradationPolicy {
    overall_state: String,
    unaffected_modules: Vec<String>,
    degraded_modules: Vec<OperationsModuleDegradationPolicy>,
    disabled_actions: Vec<OperationsDisabledAction>,
    message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsModuleDegradationPolicy {
    module: String,
    state: String,
    usable_reads: bool,
    safe_actions_enabled: Vec<String>,
    unsafe_actions_disabled: Vec<String>,
    message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsDisabledAction {
    module: String,
    action: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsObservabilityContractResponse {
    route: &'static str,
    routes: Vec<OperationsObservedRoute>,
    metrics: Vec<OperationsMetricDefinition>,
    structured_log_fields: Vec<&'static str>,
    alerts: Vec<OperationsAlertDefinition>,
    degradation_policy: OperationsFeatureDegradationPolicy,
    customer_safe_degradation_copy: OperationsCustomerSafeDegradationCopyContract,
    redaction_policy: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCustomerSafeDegradationCopyContract {
    route: &'static str,
    surfaces: Vec<&'static str>,
    states: Vec<OperationsCustomerSafeDegradationCopy>,
    prohibited_terms: Vec<&'static str>,
    enforcement: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCustomerSafeDegradationCopy {
    state: &'static str,
    operator_message: &'static str,
    customer_message: &'static str,
    notification_message: &'static str,
    export_message: &'static str,
    incident_status_template: &'static str,
    retry_window_copy: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsObservedRoute {
    method: &'static str,
    path: &'static str,
    operation: &'static str,
    metrics: Vec<&'static str>,
    alerts: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsMetricDefinition {
    name: &'static str,
    kind: &'static str,
    labels: Vec<&'static str>,
    description: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsAlertDefinition {
    name: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response_steps: Vec<&'static str>,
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
    #[serde(skip)]
    search_text: String,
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
    review_state: String,
    reviewed_by: Option<String>,
    reviewed_at: Option<DateTime<Utc>>,
    review_reason: Option<String>,
    review_source_hash: String,
    snooze_state: String,
    snoozed_by: Option<String>,
    snoozed_until: Option<DateTime<Utc>>,
    snooze_reason: Option<String>,
    update_request_state: String,
    last_update_requested_party: Option<String>,
    last_update_request_channel: Option<String>,
    last_update_request_due_time: Option<DateTime<Utc>>,
    last_update_request_template: Option<String>,
    last_update_requested_by: Option<String>,
    last_update_requested_at: Option<DateTime<Utc>>,
    resolution_state: String,
    resolved_by: Option<String>,
    resolved_at: Option<DateTime<Utc>>,
    resolution_reason: Option<String>,
    resolution_note: Option<String>,
    resolution_evidence_link: Option<String>,
    handoff_retry_state: String,
    handoff_retry_eligible: bool,
    handoff_retry_blocked_reason: Option<String>,
    handoff_retry_skipped_reason: Option<String>,
    handoff_retry_requested_by: Option<String>,
    handoff_retry_requested_at: Option<DateTime<Utc>>,
    handoff_retry_locked_until: Option<DateTime<Utc>>,
    linked_task_state: String,
    linked_task_id: Option<String>,
    linked_task_route: Option<String>,
    linked_task_owner: Option<String>,
    linked_task_due_time: Option<DateTime<Utc>>,
    linked_task_reason: Option<String>,
    linked_task_created_by: Option<String>,
    linked_task_created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterOwnerAssignment {
    item_id: String,
    assigned_owner: String,
    previous_owner: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterReview {
    item_id: String,
    reviewed_by: String,
    reason: String,
    source_hash: String,
    reviewed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterEscalation {
    item_id: String,
    manager_queue: String,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterSnooze {
    item_id: String,
    snooze_state: String,
    snoozed_by: String,
    reason: String,
    snoozed_until: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterUpdateRequest {
    item_id: String,
    requested_party: String,
    channel: String,
    due_time: DateTime<Utc>,
    message_template: String,
    requested_by: String,
    requested_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterResolution {
    item_id: String,
    resolution_state: String,
    resolved_by: String,
    reason: String,
    resolution_note: String,
    evidence_link: Option<String>,
    resolved_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterHandoffRetry {
    item_id: String,
    retry_state: String,
    retry_eligible: bool,
    skipped_reason: Option<String>,
    blocked_reason: Option<String>,
    retry_requested_by: String,
    retry_locked_until: Option<DateTime<Utc>>,
    requested_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, FromRow)]
struct OperationsCommandCenterLinkedTask {
    item_id: String,
    task_id: String,
    task_route: String,
    task_owner: String,
    due_time: Option<DateTime<Utc>>,
    severity: String,
    next_action: String,
    reason: String,
    created_by: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterAssignOwnerRequest {
    owner: String,
    reason: String,
    expected_owner: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterAssignOwnerResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    previous_owner: String,
    assigned_owner: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
    audit_operation: &'static str,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterMarkReviewedRequest {
    reason: String,
    expected_source_hash: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterMarkReviewedResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    review_state: String,
    reviewed_by: String,
    reviewed_at: DateTime<Utc>,
    reason: String,
    source_hash: String,
    audit_operation: &'static str,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterEscalateRequest {
    manager_queue: String,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterEscalationResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    escalation_state: String,
    escalation_owner: Option<String>,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: DateTime<Utc>,
    audit_operation: &'static str,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterSnoozeRequest {
    snoozed_until: DateTime<Utc>,
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterSnoozeResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    snooze_state: String,
    snoozed_by: String,
    snoozed_until: DateTime<Utc>,
    reason: String,
    manager_visible: bool,
    audit_operation: &'static str,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterRequestUpdateRequest {
    channel: String,
    requested_party: String,
    due_time: DateTime<Utc>,
    message_template: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterRequestUpdateResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    update_request_state: String,
    requested_party: String,
    channel: String,
    due_time: DateTime<Utc>,
    message_template: String,
    requested_by: String,
    requested_at: DateTime<Utc>,
    audit_operation: &'static str,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterResolveExceptionRequest {
    reason: String,
    resolution_note: String,
    evidence_link: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterResolveExceptionResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    resolution_state: String,
    resolved_by: String,
    resolved_at: DateTime<Utc>,
    reason: String,
    resolution_note: String,
    evidence_link: Option<String>,
    status: String,
    blocking_state: String,
    blocked_state: String,
    next_action: String,
    audit_operation: &'static str,
    activity_recorded: bool,
    source_module_synced: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterRetryHandoffRequest {
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterRetryHandoffResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    retry_state: String,
    retry_eligible: bool,
    skipped_reason: Option<String>,
    blocked_reason: Option<String>,
    retry_requested_by: String,
    retry_requested_at: DateTime<Utc>,
    retry_locked_until: Option<DateTime<Utc>>,
    status: String,
    next_action: String,
    audit_operation: &'static str,
    activity_recorded: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsCommandCenterCreateLinkedTaskRequest {
    reason: String,
    owner: Option<String>,
    due_time: Option<DateTime<Utc>>,
    severity: Option<String>,
    next_action: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterCreateLinkedTaskResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    task_id: String,
    task_route: String,
    task_state: String,
    task_owner: String,
    due_time: Option<DateTime<Utc>>,
    severity: String,
    next_action: String,
    reason: String,
    created_by: String,
    created_at: DateTime<Utc>,
    audit_operation: &'static str,
    activity_recorded: bool,
    duplicate_prevention_key: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct OperationsCommandCenterSelectedActivityResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    activity: Vec<OperationsActivityEvent>,
    next_cursor: Option<i64>,
    next_page_path: Option<String>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct OperationsCommandCenterSelectedAuditResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    audit: Vec<OperationsAuditEvent>,
    next_cursor: Option<i64>,
    next_page_path: Option<String>,
    export_route: Option<String>,
    export_permitted: bool,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterRelatedRecordsResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    related_records: Vec<OperationsCommandCenterRelatedRecord>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterRelatedRecord {
    group: String,
    record_type: String,
    record_id: String,
    label: String,
    browser_route: String,
    source: String,
    visibility: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterPermittedActionsResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    actions: Vec<OperationsCommandCenterPermittedAction>,
    stale_selection: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterPermittedAction {
    action_key: String,
    label: String,
    state: String,
    method: String,
    route: String,
    route_kind: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsCommandCenterSourceSummaryResponse {
    route: &'static str,
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    title: String,
    status: String,
    owner: String,
    due_time: Option<DateTime<Utc>>,
    severity: String,
    next_action: String,
    customer: Option<String>,
    carrier: Option<String>,
    linked_task_id: Option<String>,
    linked_task_route: Option<String>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Debug, Default, Serialize)]
struct OperationsCommandCenterFilters {
    search: Option<String>,
    module: Option<String>,
    owner: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    severity: Option<String>,
    due_window: Option<String>,
    responsible_role: Option<String>,
    assignment_state: Option<String>,
    assignment_source: Option<String>,
    blocked_state: Option<String>,
    snooze_state: Option<String>,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsReasonCodeConfig {
    code: String,
    label: String,
    module: String,
    action: String,
    next_action: String,
    severity: String,
    sla_impact: String,
    company_specific: bool,
    approval_state: String,
    active: bool,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsReasonCodeQuery {
    module: Option<String>,
    action: Option<String>,
    active: Option<bool>,
}

#[derive(Debug, Serialize)]
struct OperationsReasonCodeResponse {
    route: &'static str,
    reason_codes: Vec<OperationsReasonCodeConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsReasonCodeMutationRequest {
    code: String,
    label: String,
    module: String,
    action: String,
    next_action: String,
    severity: String,
    sla_impact: String,
    approval_state: Option<String>,
    active: Option<bool>,
    reason: String,
}

#[derive(Debug, Serialize)]
struct OperationsReasonCodeMutationResponse {
    route: &'static str,
    reason_code: OperationsReasonCodeConfig,
}

#[derive(Debug, FromRow)]
struct OperationsReasonCodeRecord {
    code: String,
    label: String,
    module: String,
    action: String,
    next_action: String,
    severity: String,
    sla_impact: String,
    company_specific: bool,
    approval_state: String,
    active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct OperationsHandoffRelatedRecord {
    record_type: String,
    record_id: String,
    route: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsHandoff {
    id: String,
    shift_name: String,
    from_owner: String,
    to_owner: String,
    note: String,
    unresolved_blockers: Vec<String>,
    next_actions: Vec<String>,
    related_records: Vec<OperationsHandoffRelatedRecord>,
    created_by: String,
    created_at: DateTime<Utc>,
    redaction_state: String,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsHandoffQuery {
    record_type: Option<String>,
    record_id: Option<String>,
    owner: Option<String>,
    include_restricted: Option<bool>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
struct OperationsHandoffResponse {
    route: &'static str,
    handoffs: Vec<OperationsHandoff>,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsHandoffMutationRequest {
    shift_name: String,
    from_owner: String,
    to_owner: String,
    note: String,
    unresolved_blockers: Vec<String>,
    next_actions: Vec<String>,
    related_records: Vec<OperationsHandoffRelatedRecord>,
    reason: String,
}

#[derive(Debug, Serialize)]
struct OperationsHandoffMutationResponse {
    route: &'static str,
    handoff: OperationsHandoff,
}

#[derive(Debug, FromRow)]
struct OperationsHandoffRecord {
    id: uuid::Uuid,
    shift_name: String,
    from_owner: String,
    to_owner: String,
    note: String,
    unresolved_blockers: Vec<String>,
    next_actions: Vec<String>,
    created_by_email: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct OperationsHandoffRelatedRecordRow {
    record_type: String,
    record_id: String,
    route: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct OperationsSupervisorReview {
    id: String,
    review_type: String,
    source_module: String,
    source_route: String,
    related_record_type: String,
    related_record_id: String,
    severity: String,
    status: String,
    owner: String,
    reason: String,
    requested_action: String,
    risk_factors: Vec<String>,
    decision: Option<String>,
    decision_reason: Option<String>,
    assigned_owner: Option<String>,
    reviewer: Option<String>,
    created_by: String,
    created_at: DateTime<Utc>,
    decided_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsSupervisorReviewQuery {
    review_type: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    severity: Option<String>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
struct OperationsSupervisorReviewResponse {
    route: &'static str,
    reviews: Vec<OperationsSupervisorReview>,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsSupervisorReviewMutationRequest {
    review_type: String,
    source_module: String,
    source_route: String,
    related_record_type: String,
    related_record_id: String,
    severity: String,
    owner: Option<String>,
    reason: String,
    requested_action: String,
    risk_factors: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsSupervisorReviewDecisionRequest {
    action: String,
    reason: String,
    assigned_owner: Option<String>,
}

#[derive(Debug, Serialize)]
struct OperationsSupervisorReviewMutationResponse {
    route: &'static str,
    review: OperationsSupervisorReview,
}

#[derive(Debug, FromRow)]
struct OperationsSupervisorReviewRecord {
    id: uuid::Uuid,
    review_type: String,
    source_module: String,
    source_route: String,
    related_record_type: String,
    related_record_id: String,
    severity: String,
    status: String,
    owner: String,
    reason: String,
    requested_action: String,
    risk_factors: Vec<String>,
    decision: Option<String>,
    decision_reason: Option<String>,
    assigned_owner: Option<String>,
    reviewer_email: Option<String>,
    created_by_email: String,
    created_at: DateTime<Utc>,
    decided_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsDataQualityQuery {
    module: Option<String>,
    issue_type: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
struct OperationsDataQualityResponse {
    route: &'static str,
    issues: Vec<OperationsDataQualityIssue>,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsDataQualityIssue {
    id: String,
    issue_type: String,
    module: String,
    record_type: String,
    record_id: String,
    source_route: String,
    correction_route: String,
    owner: String,
    severity: String,
    message: String,
    correction_status: String,
    reason: Option<String>,
    detected_at: DateTime<Utc>,
    tenant_scope: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsDataQualityCorrectionRequest {
    status: String,
    owner: Option<String>,
    reason: String,
}

#[derive(Debug, Serialize)]
struct OperationsDataQualityCorrectionResponse {
    route: &'static str,
    issue_id: String,
    status: String,
    owner: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
struct OperationsExportRequest {
    dataset: String,
    format: String,
    #[serde(default)]
    filters: serde_json::Value,
    #[serde(default)]
    selected_record_ids: Vec<String>,
    limit: Option<i64>,
    reason: String,
}

#[derive(Debug, Clone, Serialize)]
struct OperationsExportResponse {
    route: &'static str,
    export_id: String,
    dataset: String,
    format: String,
    row_count: usize,
    limit: i64,
    redaction_state: String,
    redaction_profile: String,
    retention_class: String,
    download_expires_at: DateTime<Utc>,
    download_url: String,
    filename: String,
    content_type: String,
    filter_metadata: serde_json::Value,
    rows: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationsExportFileMetadata {
    filename: String,
    content_type: &'static str,
}

#[derive(Debug, FromRow)]
struct OperationsExportDownloadRecord {
    export_id: uuid::Uuid,
    dataset: String,
    format: String,
    filters: serde_json::Value,
    redaction_profile: String,
    retention_class: String,
    download_expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsRetentionPolicyResponse {
    route: &'static str,
    retention_classes: Vec<OperationsRetentionClass>,
    legal_hold_policy: OperationsLegalHoldPolicy,
    destructive_delete_policy: OperationsDestructiveDeletePolicy,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsRetentionClass {
    record_type: &'static str,
    retention_days: i64,
    purge_action: &'static str,
    legal_hold_preserves_record: bool,
    notes: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsLegalHoldPolicy {
    route: &'static str,
    supported_states: Vec<&'static str>,
    supported_hold_types: Vec<&'static str>,
    release_requires_reason: bool,
    preserves_records: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsDestructiveDeletePolicy {
    requires_permission: &'static str,
    blocks_legal_hold_records: bool,
    requires_reason: bool,
    audit_operation: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsDestructiveDeleteDecision {
    state: String,
    reason_code: String,
    next_action: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsLegalHoldRequest {
    record_type: String,
    record_id: String,
    hold_state: String,
    hold_type: String,
    reason: String,
    release_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsLegalHoldResponse {
    route: &'static str,
    hold_id: String,
    record_type: String,
    record_id: String,
    hold_state: String,
    hold_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationsDataQualityCorrectionStatus {
    issue_id: String,
    status: String,
    owner: String,
    reason: String,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct OperationsDataQualityCorrectionRecord {
    issue_id: String,
    status: String,
    owner: String,
    reason: String,
    updated_at: DateTime<Utc>,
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

#[derive(Debug, Default, Deserialize)]
struct OperationsActivityQuery {
    module: Option<String>,
    record_type: Option<String>,
    record_id: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
struct OperationsActivityResponse {
    route: &'static str,
    activity: Vec<OperationsActivityEvent>,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct OperationsActivityEvent {
    id: String,
    module: String,
    event_type: String,
    actor: String,
    route: String,
    source_route: String,
    record_type: String,
    record_id: String,
    title: String,
    message: String,
    occurred_at: DateTime<Utc>,
    correlation_id: Option<String>,
    restricted_payload: serde_json::Value,
    redaction_state: String,
}

#[derive(Debug, FromRow)]
struct OperationsActivityEventRow {
    id: uuid::Uuid,
    module: String,
    event_type: String,
    actor: String,
    route: String,
    source_route: String,
    record_type: String,
    record_id: String,
    title: String,
    message: String,
    occurred_at: DateTime<Utc>,
    correlation_id: Option<String>,
    restricted_payload: serde_json::Value,
}

#[derive(Debug, Default, Deserialize)]
struct OperationsAuditQuery {
    limit: Option<i64>,
    cursor: Option<i64>,
    record_type: Option<String>,
    record_id: Option<String>,
    route: Option<String>,
}

#[derive(Debug)]
struct OperationsAuditFilters {
    limit: i64,
    cursor: Option<i64>,
    record_type: Option<String>,
    record_id: Option<String>,
    route: Option<String>,
    include_restricted: bool,
}

#[derive(Debug, Serialize)]
struct OperationsAuditResponse {
    route: &'static str,
    audit: Vec<OperationsAuditEvent>,
    next_cursor: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct OperationsAuditEvent {
    id: String,
    actor: String,
    operation: String,
    route: String,
    record_type: String,
    record_id: String,
    old_values: serde_json::Value,
    new_values: serde_json::Value,
    reason: Option<String>,
    correlation_id: Option<String>,
    occurred_at: DateTime<Utc>,
    redaction_state: String,
}

#[derive(Debug, FromRow)]
struct OperationsAuditEventRow {
    id: uuid::Uuid,
    actor: String,
    operation: String,
    route: String,
    record_type: String,
    record_id: String,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
    reason: Option<String>,
    correlation_id: Option<String>,
    occurred_at: DateTime<Utc>,
}

#[derive(Debug)]
struct OperationsIdempotencyReservation {
    id: uuid::Uuid,
}

#[derive(Debug)]
enum OperationsIdempotencyClaim {
    Reserved(OperationsIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, FromRow)]
struct OperationsIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<serde_json::Value>,
    http_status: Option<i32>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsErrorBody {
    error: &'static str,
    message: &'static str,
    next_action: &'static str,
    retryable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OperationsErrorCopyContract {
    scenario: &'static str,
    code: &'static str,
    message: &'static str,
    next_action: &'static str,
    retryable: bool,
    admin_evidence: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsVisibilityContractResponse {
    route: &'static str,
    surfaces: Vec<&'static str>,
    customer_visible: Vec<&'static str>,
    carrier_visible: Vec<&'static str>,
    internal_only: Vec<&'static str>,
    accounting_only: Vec<&'static str>,
    admin_only: Vec<&'static str>,
    allowed_fields: Vec<&'static str>,
    denied_fields: Vec<&'static str>,
    redaction_policy: &'static str,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
struct OperationsBulkReviewRequest {
    action: String,
    record_ids: Vec<String>,
    confirm: bool,
    reason: Option<String>,
    idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsBulkReviewResponse {
    route: &'static str,
    action: String,
    confirmed: bool,
    reason: Option<String>,
    idempotency_key: String,
    audit_envelope_id: String,
    affected_count: i32,
    skipped_count: i32,
    blocked_count: i32,
    per_record_results: Vec<OperationsBulkReviewRecordResult>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct OperationsBulkReviewRecordResult {
    record_id: String,
    record_type: String,
    state: String,
    reason: String,
    next_action: String,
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

#[derive(Debug, Deserialize, Serialize)]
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
    #[serde(default)]
    default_view_id: Option<String>,
}

impl Default for OperationsUserPreferences {
    fn default() -> Self {
        Self {
            sort: DEFAULT_SORT.to_string(),
            default_view_id: Some("all_operations-default".to_string()),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct OperationsSavedViewsQuery {
    role: Option<String>,
    include_shared: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
struct OperationsSavedView {
    view_id: String,
    role: String,
    label: String,
    scope: String,
    module: String,
    filters: serde_json::Value,
    sort: String,
    columns: Vec<String>,
    density: String,
    inspector_state: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct OperationsSavedViewsResponse {
    route: &'static str,
    default_views: Vec<OperationsSavedView>,
    custom_views: Vec<OperationsSavedView>,
    reset_route: &'static str,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
struct OperationsSavedViewMutationRequest {
    view_id: String,
    role: String,
    label: String,
    scope: String,
    module: String,
    filters: serde_json::Value,
    sort: String,
    columns: Vec<String>,
    density: String,
    inspector_state: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct OperationsSavedViewMutationResponse {
    route: &'static str,
    view: OperationsSavedView,
}

#[derive(Debug, Serialize)]
struct OperationsSavedViewDeleteResponse {
    route: &'static str,
    view_id: String,
    deleted: bool,
}

#[derive(Debug)]
enum OperationsSavedViewDeleteResult {
    Deleted(OperationsSavedViewDeleteResponse),
    NotFound,
    NotPermitted,
}

#[derive(Debug, FromRow)]
struct OperationsSavedViewRecord {
    view_id: String,
    role: String,
    label: String,
    scope: String,
    module: String,
    filters: serde_json::Value,
    sort: String,
    columns: serde_json::Value,
    density: String,
    inspector_state: serde_json::Value,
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
    search_text: String,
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
    let preflight_filters =
        normalize_command_center_filters(query.clone(), &OperationsUserPreferences::default());
    if operations_search_is_too_broad(&preflight_filters) {
        return operations_error(StatusCode::BAD_REQUEST, "operations_search_too_broad");
    }

    match operations_command_center_from_db(db, company_name, &user, query).await {
        Ok(mut response) => {
            if operations_freeze_mode_enabled(&state) {
                apply_operations_freeze_degradation(&mut response.feature_degradation);
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(StatusCode::INTERNAL_SERVER_ERROR, "operations_query_failed"),
    }
}

async fn post_operations_command_center_assign_owner(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterAssignOwnerRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_assign_operations_command_center_owner(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_owner_assignment_not_permitted",
        );
    }
    if !operations_command_center_assign_owner_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_owner_assignment_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_assign_owner_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/assign-owner";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match assign_operations_command_center_owner_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterAssignOwnerError::Stale) => operations_error(
            StatusCode::CONFLICT,
            "operations_command_center_owner_assignment_stale",
        ),
        Err(OperationsCommandCenterAssignOwnerError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_owner_assignment_failed",
        ),
    }
}

async fn post_operations_command_center_mark_reviewed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterMarkReviewedRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_mark_operations_command_center_reviewed(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_review_not_permitted",
        );
    }
    if !operations_command_center_mark_reviewed_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_review_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_mark_reviewed_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/mark-reviewed";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match mark_operations_command_center_reviewed_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterMarkReviewedError::Blocked) => operations_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "operations_command_center_review_blocked",
        ),
        Err(OperationsCommandCenterMarkReviewedError::Stale) => operations_error(
            StatusCode::CONFLICT,
            "operations_command_center_review_stale",
        ),
        Err(OperationsCommandCenterMarkReviewedError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_review_failed",
        ),
    }
}

async fn post_operations_command_center_escalate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterEscalateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_escalate_operations_command_center_item(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_escalation_not_permitted",
        );
    }
    if !operations_command_center_escalate_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_escalation_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_escalation_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/escalate";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match escalate_operations_command_center_item_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterEscalationError::Duplicate) => operations_error(
            StatusCode::CONFLICT,
            "operations_command_center_escalation_duplicate",
        ),
        Err(OperationsCommandCenterEscalationError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_escalation_failed",
        ),
    }
}

async fn post_operations_command_center_snooze(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterSnoozeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_snooze_operations_command_center_item(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_snooze_not_permitted",
        );
    }
    if !operations_command_center_snooze_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_snooze_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_snooze_request(&payload, Utc::now()) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/snooze";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match snooze_operations_command_center_item_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterSnoozeError::Blocked) => operations_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "operations_command_center_snooze_blocked",
        ),
        Err(OperationsCommandCenterSnoozeError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_snooze_failed",
        ),
    }
}

async fn post_operations_command_center_request_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterRequestUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_request_update_operations_command_center_item(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_request_update_not_permitted",
        );
    }
    if !operations_command_center_request_update_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_request_update_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) =
        validate_operations_command_center_request_update_request(&payload, Utc::now())
    {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/request-update";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match request_update_operations_command_center_item_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterRequestUpdateError::Duplicate) => operations_error(
            StatusCode::TOO_MANY_REQUESTS,
            "operations_command_center_request_update_rate_limited",
        ),
        Err(OperationsCommandCenterRequestUpdateError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_request_update_failed",
        ),
    }
}

async fn post_operations_command_center_resolve_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterResolveExceptionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_resolve_operations_command_center_exception(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_resolution_not_permitted",
        );
    }
    if !operations_command_center_resolve_exception_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_resolution_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_resolution_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/resolve-exception";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match resolve_operations_command_center_exception_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterResolutionError::BlockersOpen) => operations_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "operations_command_center_resolution_blockers_open",
        ),
        Err(OperationsCommandCenterResolutionError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_resolution_failed",
        ),
    }
}

async fn post_operations_command_center_retry_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<String>,
    Json(payload): Json<OperationsCommandCenterRetryHandoffRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_retry_operations_command_center_handoff(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_retry_handoff_not_permitted",
        );
    }
    if !operations_command_center_retry_handoff_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_retry_handoff_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_retry_handoff_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/retry-handoff";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match retry_operations_command_center_handoff_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterRetryHandoffError::Locked) => operations_error(
            StatusCode::CONFLICT,
            "operations_command_center_retry_handoff_locked",
        ),
        Err(OperationsCommandCenterRetryHandoffError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_retry_handoff_failed",
        ),
    }
}

async fn post_operations_command_center_create_linked_task(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<OperationsCommandCenterCreateLinkedTaskRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_create_operations_command_center_linked_task(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_linked_task_not_permitted",
        );
    }
    if !operations_command_center_create_linked_task_csrf(&headers) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_linked_task_csrf_required",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_command_center_create_linked_task_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/command-center/:item_id/create-linked-task";
    let idempotency_payload = serde_json::json!({
        "item_id": item_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match create_operations_command_center_linked_task_in_db(
        db,
        company_name,
        &user,
        &headers,
        item_id,
        payload,
    )
    .await
    {
        Ok(Some(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_item_not_found",
        ),
        Err(OperationsCommandCenterCreateLinkedTaskError::DuplicateOpenTask) => operations_error(
            StatusCode::CONFLICT,
            "operations_command_center_linked_task_duplicate_open",
        ),
        Err(OperationsCommandCenterCreateLinkedTaskError::Db(_)) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_linked_task_failed",
        ),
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

async fn get_operations_saved_views(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsSavedViewsQuery>,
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

    match operations_saved_views_from_db(db, company_name, &user, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_saved_views_query_failed",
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

    let route = "POST /api/operations/sla-rules";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match upsert_operations_sla_rule(db, company_name, &user, &headers, payload).await {
        Ok(rule) => {
            let response = OperationsSlaRuleMutationResponse { route, rule };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_sla_rule_write_failed",
        ),
    }
}

async fn get_operations_reason_codes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsReasonCodeQuery>,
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

    match operations_reason_codes_response_from_db(db, company_name, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_reason_codes_query_failed",
        ),
    }
}

async fn post_operations_reason_code(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsReasonCodeMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_manage_operations_reason_codes(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_reason_code_mutation_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_reason_code_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/reason-codes";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match upsert_operations_reason_code(db, company_name, &user, &headers, payload).await {
        Ok(reason_code) => {
            let response = OperationsReasonCodeMutationResponse { route, reason_code };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_reason_code_write_failed",
        ),
    }
}

async fn get_operations_handoffs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsHandoffQuery>,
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

    match operations_handoffs_from_db(db, company_name, &user, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_handoffs_query_failed",
        ),
    }
}

async fn post_operations_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsHandoffMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_create_operations_handoff(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_handoff_create_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_handoff_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/handoffs";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match create_operations_handoff_in_db(db, company_name, &user, &headers, payload).await {
        Ok(handoff) => {
            let response = OperationsHandoffMutationResponse { route, handoff };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_handoff_create_failed",
        ),
    }
}

async fn get_operations_supervisor_reviews(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsSupervisorReviewQuery>,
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

    match operations_supervisor_reviews_from_db(db, company_name, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_supervisor_reviews_query_failed",
        ),
    }
}

async fn post_operations_supervisor_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsSupervisorReviewMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_create_operations_supervisor_review(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_supervisor_review_create_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_supervisor_review_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/supervisor-reviews";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match create_operations_supervisor_review_in_db(db, company_name, &user, &headers, payload)
        .await
    {
        Ok(review) => {
            let response = OperationsSupervisorReviewMutationResponse { route, review };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_supervisor_review_create_failed",
        ),
    }
}

async fn post_operations_supervisor_review_decision(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(review_id): Path<uuid::Uuid>,
    Json(payload): Json<OperationsSupervisorReviewDecisionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_decide_operations_supervisor_review(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_supervisor_review_decision_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_supervisor_review_decision(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/supervisor-reviews/:review_id/decision";
    let idempotency_payload = serde_json::json!({
        "review_id": review_id,
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match decide_operations_supervisor_review_in_db(
        db,
        company_name,
        &user,
        &headers,
        review_id,
        payload,
    )
    .await
    {
        Ok(Some(review)) => {
            let response = OperationsSupervisorReviewMutationResponse { route, review };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_supervisor_review_not_found",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_supervisor_review_decision_failed",
        ),
    }
}

async fn get_operations_data_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsDataQualityQuery>,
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

    match operations_data_quality_from_db(db, company_name, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_data_quality_query_failed",
        ),
    }
}

async fn post_operations_data_quality_correction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(issue_id): Path<String>,
    Json(payload): Json<OperationsDataQualityCorrectionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_manage_operations_data_quality(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_data_quality_correction_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if issue_id.trim().is_empty() {
        return operations_error(
            StatusCode::BAD_REQUEST,
            "operations_data_quality_issue_id_required",
        );
    }
    if let Err(code) = validate_operations_data_quality_correction(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/data-quality/:issue_id/correction";
    let idempotency_payload = serde_json::json!({
        "issue_id": issue_id.trim(),
        "request": &payload
    });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match upsert_operations_data_quality_correction(
        db,
        company_name,
        &user,
        &headers,
        issue_id.trim(),
        payload,
    )
    .await
    {
        Ok(status) => {
            let response = OperationsDataQualityCorrectionResponse {
                route,
                issue_id: status.issue_id,
                status: status.status,
                owner: status.owner,
            };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_data_quality_correction_failed",
        ),
    }
}

async fn post_operations_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsExportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_export_operations(&user) {
        return operations_error(StatusCode::FORBIDDEN, "operations_export_not_permitted");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_export_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/exports";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    if operations_export_recent_count(db, &company_name, user.id)
        .await
        .map_or(true, |count| count >= OPERATIONS_EXPORTS_PER_HOUR)
    {
        return operations_error(
            StatusCode::TOO_MANY_REQUESTS,
            "operations_export_rate_limited",
        );
    }

    match operations_export_response_from_db(db, &company_name, &user, &headers, payload).await {
        Ok(response) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_export_failed",
        ),
    }
}

async fn get_operations_export_download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(export_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_export_operations(&user) {
        return operations_error(StatusCode::FORBIDDEN, "operations_export_not_permitted");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Ok(export_uuid) = uuid::Uuid::parse_str(export_id.trim()) else {
        return operations_error(StatusCode::BAD_REQUEST, "operations_export_id_invalid");
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_export_download_response_from_db(db, &company_name, &user, export_uuid).await {
        Ok(Some(response)) => response,
        Ok(None) => operations_error(StatusCode::NOT_FOUND, "operations_export_not_found"),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_export_download_failed",
        ),
    }
}

async fn get_operations_retention_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    if let Err(response) = operations_company_scope(&user) {
        return response;
    }

    Json(operations_retention_policy_response()).into_response()
}

async fn post_operations_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsLegalHoldRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !can_manage_operations_legal_hold(&user) {
        return operations_error(StatusCode::FORBIDDEN, "operations_legal_hold_not_permitted");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    if let Err(code) = validate_operations_legal_hold_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = "POST /api/operations/legal-holds";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match upsert_operations_legal_hold(db, &company_name, &user, &headers, payload).await {
        Ok(response) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_legal_hold_write_failed",
        ),
    }
}

async fn get_operations_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsActivityQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_activity_from_db(db, &company_name, &user, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_activity_query_failed",
        ),
    }
}

async fn get_operations_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OperationsAuditQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_audit_events_from_db(db, &company_name, &user, query).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_audit_query_failed",
        ),
    }
}

async fn get_operations_visibility_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    if let Err(response) = operations_company_scope(&user) {
        return response;
    }

    Json(operations_visibility_contract_for_user(&user)).into_response()
}

async fn get_operations_observability(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    if let Err(response) = operations_company_scope(&user) {
        return response;
    }

    Json(operations_observability_contract()).into_response()
}

async fn post_operations_bulk_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsBulkReviewRequest>,
) -> Response {
    let (user, company_name, db) = match operations_mutation_context(&state, &headers).await {
        Ok(context) => context,
        Err(response) => return response,
    };
    if let Err(response) = operations_freeze_guard(&state) {
        return response;
    }
    if let Err(code) = validate_operations_bulk_review_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }

    let route = "POST /api/operations/bulk-review";
    let idempotency =
        match operations_idempotency_claim(&db, &user, &headers, route, &payload).await {
            Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
            Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    let plan = operations_bulk_review_plan(&payload, can_mutate_operations_exception(&user));
    match record_operations_bulk_review_audit(&db, &company_name, &user, &headers, plan).await {
        Ok(response) => {
            if operations_store_idempotency_json(&db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_bulk_review_write_failed",
        ),
    }
}

async fn get_operations_command_center_selected_activity(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<OperationsActivityQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_command_center_selected_activity_from_db(
        db,
        &company_name,
        &user,
        item_id,
        query,
    )
    .await
    {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_selected_row_stale",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_selected_activity_failed",
        ),
    }
}

async fn get_operations_command_center_selected_audit(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<OperationsAuditQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_command_center_selected_audit_from_db(db, &company_name, &user, item_id, query)
        .await
    {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_selected_row_stale",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_selected_audit_failed",
        ),
    }
}

async fn get_operations_command_center_selected_audit_export(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
    Query(mut query): Query<OperationsAuditQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    if !can_export_operations_command_center_audit(&user) {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_command_center_audit_export_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    query.limit = Some(query.limit.unwrap_or(100).clamp(1, 100));
    match operations_command_center_selected_audit_from_db(db, &company_name, &user, item_id, query)
        .await
    {
        Ok(Some(response)) => {
            let mut response =
                operations_command_center_audit_export_csv(&response).into_response();
            response.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            );
            response.headers_mut().insert(
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"command-center-audit.csv\""),
            );
            response
        }
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_selected_row_stale",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_audit_export_failed",
        ),
    }
}

async fn get_operations_command_center_selected_related_records(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_command_center_selected_related_records_from_db(
        db,
        &company_name,
        &user,
        item_id,
    )
    .await
    {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_selected_row_stale",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_related_records_failed",
        ),
    }
}

async fn get_operations_command_center_selected_permitted_actions(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_command_center_selected_permitted_actions_from_db(
        db,
        &company_name,
        &user,
        item_id,
    )
    .await
    {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_selected_row_stale",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_permitted_actions_failed",
        ),
    }
}

async fn get_operations_command_center_selected_source_summary(
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name.to_string(),
        Err(response) => return response,
    };
    let Some(db) = state.db.as_ref() else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match operations_command_center_selected_source_summary_from_db(
        db,
        &company_name,
        &user,
        item_id,
    )
    .await
    {
        Ok(Some(response)) => Json(response).into_response(),
        Ok(None) => operations_error(
            StatusCode::NOT_FOUND,
            "operations_command_center_selected_row_stale",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_command_center_source_summary_failed",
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

    let route = "POST /api/operations/exceptions";
    let idempotency =
        match operations_idempotency_claim(&db, &user, &headers, route, &payload).await {
            Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
            Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    match operations_reason_codes_from_db(&db, &company_name).await {
        Ok(reason_codes) => {
            let module = required_string(payload.source_module.clone());
            let reason_code = required_string(payload.reason_code.clone());
            if let Err(code) =
                validate_operations_reason_code(&reason_codes, &module, "created", &reason_code)
            {
                return operations_error(StatusCode::BAD_REQUEST, code);
            }
        }
        Err(_) => {
            return operations_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "operations_reason_codes_query_failed",
            );
        }
    }

    match operations_duplicate_active_exception_exists(&db, &company_name, &payload).await {
        Ok(true) => {
            return operations_error(
                StatusCode::CONFLICT,
                "operations_exception_duplicate_active",
            );
        }
        Ok(false) => {}
        Err(_) => {
            return operations_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "operations_exception_duplicate_check_failed",
            );
        }
    }

    match create_operations_exception_in_db(db, company_name, &user, &headers, payload).await {
        Ok(exception) => {
            let response = OperationsExceptionMutationResponse {
                route,
                operation: "created",
                exception,
            };
            let Some(db) = state.db.as_ref() else {
                return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
            };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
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

    let route = "PATCH /api/operations/exceptions/:exception_id";
    let idempotency_payload =
        serde_json::json!({ "exception_id": exception_id, "request": &payload });
    let idempotency =
        match operations_idempotency_claim(&db, &user, &headers, route, &idempotency_payload).await
        {
            Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
            Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    match operations_reason_codes_from_db(&db, &company_name).await {
        Ok(reason_codes) => {
            let module = required_string(payload.source_module.clone());
            let reason_code = required_string(payload.reason_code.clone());
            if let Err(code) =
                validate_operations_reason_code(&reason_codes, &module, "updated", &reason_code)
            {
                return operations_error(StatusCode::BAD_REQUEST, code);
            }
        }
        Err(_) => {
            return operations_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "operations_reason_codes_query_failed",
            );
        }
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
        Ok(Some(exception)) => {
            let response = OperationsExceptionMutationResponse {
                route,
                operation: "updated",
                exception,
            };
            let Some(db) = state.db.as_ref() else {
                return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
            };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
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

async fn suppress_operations_exception(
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
        "suppressed",
        "POST /api/operations/exceptions/:exception_id/suppress",
    )
    .await
}

async fn close_operations_exception(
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
        "closed",
        "POST /api/operations/exceptions/:exception_id/close",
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
    match operations_exception_lifecycle_context(&db, &company_name, exception_id).await {
        Ok(Some((current_status, source_module))) => {
            if let Err(code) = validate_exception_lifecycle_transition(&current_status, operation) {
                return operations_error(StatusCode::CONFLICT, code);
            }
            match operations_reason_codes_from_db(&db, &company_name).await {
                Ok(reason_codes) => {
                    let reason_code = required_string(payload.reason_code.clone());
                    if let Err(code) = validate_operations_reason_code(
                        &reason_codes,
                        &source_module,
                        operation,
                        &reason_code,
                    ) {
                        return operations_error(StatusCode::BAD_REQUEST, code);
                    }
                }
                Err(_) => {
                    return operations_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "operations_reason_codes_query_failed",
                    );
                }
            }
        }
        Ok(None) => {
            return operations_error(StatusCode::NOT_FOUND, "operations_exception_not_found")
        }
        Err(_) => {
            return operations_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "operations_exception_status_query_failed",
            );
        }
    }

    let idempotency_route_family = "POST /api/operations/exceptions/:exception_id";
    let idempotency_payload = serde_json::json!({
        "exception_id": exception_id,
        "operation": operation,
        "route_family": idempotency_route_family,
        "request": &payload
    });
    let idempotency =
        match operations_idempotency_claim(&db, &user, &headers, route, &idempotency_payload).await
        {
            Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
            Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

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
        Ok(Some(exception)) => {
            let response = OperationsExceptionMutationResponse {
                route,
                operation,
                exception,
            };
            let Some(db) = state.db.as_ref() else {
                return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
            };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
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
        default_view_id: operations_saved_view_preference_id(
            preferences.default_view_id.as_deref(),
        )
        .or_else(|| Some("all_operations-default".to_string())),
    };

    match upsert_operations_preferences(db, company_name, user.id, &preferences).await {
        Ok(()) => Json(preferences).into_response(),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_preferences_write_failed",
        ),
    }
}

async fn put_operations_saved_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<OperationsSavedViewMutationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    if let Err(code) = validate_operations_saved_view_request(&payload) {
        return operations_error(StatusCode::BAD_REQUEST, code);
    }
    if payload.scope.trim().eq_ignore_ascii_case("company")
        && !can_manage_operations_shared_saved_views(&user)
    {
        return operations_error(
            StatusCode::FORBIDDEN,
            "operations_saved_view_shared_not_permitted",
        );
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let route = "PUT /api/operations/saved-views";
    let idempotency = match operations_idempotency_claim(db, &user, &headers, route, &payload).await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match upsert_operations_saved_view(db, company_name, &user, &headers, payload).await {
        Ok(view) => {
            let response = OperationsSavedViewMutationResponse { route, view };
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_saved_view_write_failed",
        ),
    }
}

async fn delete_operations_saved_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(view_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(_) => return operations_error(StatusCode::UNAUTHORIZED, "authentication_required"),
    };
    if !has_permission(&user, SEARCH_READ) {
        return operations_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let view_id = view_id.trim().to_string();
    if view_id.is_empty() {
        return operations_error(StatusCode::BAD_REQUEST, "operations_saved_view_id_required");
    }
    let company_name = match operations_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return operations_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let route = "DELETE /api/operations/saved-views/:view_id";
    let idempotency_payload = serde_json::json!({ "view_id": view_id });
    let idempotency = match operations_idempotency_claim(
        db,
        &user,
        &headers,
        route,
        &idempotency_payload,
    )
    .await
    {
        Ok(OperationsIdempotencyClaim::Replay(response)) => return response,
        Ok(OperationsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match delete_operations_saved_view_from_db(db, company_name, &user, &headers, &view_id).await {
        Ok(OperationsSavedViewDeleteResult::Deleted(response)) => {
            if operations_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
                .await
                .is_err()
            {
                return operations_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "operations_idempotency_store_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(OperationsSavedViewDeleteResult::NotFound) => {
            operations_error(StatusCode::NOT_FOUND, "operations_saved_view_not_found")
        }
        Ok(OperationsSavedViewDeleteResult::NotPermitted) => operations_error(
            StatusCode::FORBIDDEN,
            "operations_saved_view_shared_not_permitted",
        ),
        Err(_) => operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_saved_view_delete_failed",
        ),
    }
}

async fn operations_command_center_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: OperationsCommandCenterQuery,
) -> Result<OperationsCommandCenterResponse, sqlx::Error> {
    let saved_preferences = operations_preferences_from_db(db, company_name, user.id).await?;
    let visibility = operations_visibility_contract_for_user(user);
    let mut filters = normalize_command_center_filters(query, &saved_preferences);
    apply_command_center_user_aliases(&mut filters, user);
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
    let owner_assignments =
        operations_command_center_owner_assignments_from_db(db, company_name).await?;
    let reviews = operations_command_center_reviews_from_db(db, company_name).await?;
    let escalations = operations_command_center_escalations_from_db(db, company_name).await?;
    let snoozes = operations_command_center_snoozes_from_db(db, company_name).await?;
    let update_requests =
        operations_command_center_update_requests_from_db(db, company_name).await?;
    let resolutions = operations_command_center_resolutions_from_db(db, company_name).await?;
    let handoff_retries =
        operations_command_center_handoff_retries_from_db(db, company_name).await?;
    let linked_tasks = operations_command_center_linked_tasks_from_db(db, company_name).await?;
    let now = Utc::now();

    let mut queue: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let mut item = OperationsCommandCenterItem::from(row);
            apply_operations_ownership_with_sla_rules(&mut item, &sla_rules);
            apply_operations_command_center_owner_assignment(&mut item, &owner_assignments);
            apply_operations_command_center_escalation(&mut item, &escalations);
            let snooze = snoozes
                .get(item.id.as_str())
                .or_else(|| snoozes.get(item.record_id.as_str()));
            apply_operations_command_center_snooze(&mut item, snooze, now);
            let update_request = update_requests
                .get(item.id.as_str())
                .or_else(|| update_requests.get(item.record_id.as_str()));
            apply_operations_command_center_update_request(&mut item, update_request);
            let resolution = resolutions
                .get(item.id.as_str())
                .or_else(|| resolutions.get(item.record_id.as_str()));
            apply_operations_command_center_resolution(&mut item, resolution);
            let handoff_retry = handoff_retries
                .get(item.id.as_str())
                .or_else(|| handoff_retries.get(item.record_id.as_str()));
            apply_operations_command_center_handoff_retry(&mut item, handoff_retry);
            let linked_task = linked_tasks
                .get(item.id.as_str())
                .or_else(|| linked_tasks.get(item.record_id.as_str()));
            apply_operations_command_center_linked_task(&mut item, linked_task);
            item.review_source_hash = operations_command_center_review_source_hash(&item);
            apply_operations_command_center_review(&mut item, &reviews);
            item
        })
        .map(|item| permission_filter_operations_command_center_item(item, &visibility))
        .filter(|item| operations_filter_item(item, &filters))
        .collect();

    sort_operations_queue(&mut queue, &filters.sort);
    let total = queue.len() as i64;
    let start = filters.cursor.min(total) as usize;
    let end = (start + filters.limit as usize).min(queue.len());
    let page = queue[start..end].to_vec();
    let next_cursor = (end < queue.len()).then_some(end as i64);
    let generated_at = Utc::now();
    let freshness = operations_freshness_summary(&queue, generated_at);
    let modules = operations_module_summaries(&queue, generated_at);
    let feature_degradation = operations_feature_degradation_policy(&freshness);

    Ok(OperationsCommandCenterResponse {
        route: "GET /api/operations/command-center",
        modules,
        queue: page,
        filters,
        freshness,
        feature_degradation,
        next_cursor,
    })
}

#[derive(Debug)]
enum OperationsCommandCenterAssignOwnerError {
    Stale,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterAssignOwnerError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterMarkReviewedError {
    Blocked,
    Stale,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterMarkReviewedError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterEscalationError {
    Duplicate,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterEscalationError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterSnoozeError {
    Blocked,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterSnoozeError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterRequestUpdateError {
    Duplicate,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterRequestUpdateError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterResolutionError {
    BlockersOpen,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterResolutionError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterRetryHandoffError {
    Locked,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterRetryHandoffError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

#[derive(Debug)]
enum OperationsCommandCenterCreateLinkedTaskError {
    DuplicateOpenTask,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for OperationsCommandCenterCreateLinkedTaskError {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

async fn operations_command_center_owner_assignments_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterOwnerAssignment>, sqlx::Error>
{
    let assignments = sqlx::query_as::<_, OperationsCommandCenterOwnerAssignment>(
        r#"
        select item_id, assigned_owner, previous_owner, reason
        from operations_command_center_owner_assignments
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(assignments
        .into_iter()
        .map(|assignment| (assignment.item_id.clone(), assignment))
        .collect())
}

fn apply_operations_command_center_owner_assignment(
    item: &mut OperationsCommandCenterItem,
    assignments: &std::collections::HashMap<String, OperationsCommandCenterOwnerAssignment>,
) {
    if let Some(assignment) = assignments
        .get(item.id.as_str())
        .or_else(|| assignments.get(item.record_id.as_str()))
    {
        item.assigned_owner = assignment.assigned_owner.clone();
        item.assignment_state = "assigned".to_string();
        item.assignment_source = "command_center_override".to_string();
        item.blocked_state = "clear".to_string();
        item.search_text = format!(
            "{} {} {} {}",
            item.search_text,
            assignment.assigned_owner,
            assignment.previous_owner,
            assignment.reason
        );
    }
}

async fn operations_command_center_reviews_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterReview>, sqlx::Error> {
    let reviews = sqlx::query_as::<_, OperationsCommandCenterReview>(
        r#"
        select item_id, reviewed_by, reason, source_hash, reviewed_at
        from operations_command_center_reviews
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(reviews
        .into_iter()
        .map(|review| (review.item_id.clone(), review))
        .collect())
}

fn apply_operations_command_center_review(
    item: &mut OperationsCommandCenterItem,
    reviews: &std::collections::HashMap<String, OperationsCommandCenterReview>,
) {
    if let Some(review) = reviews
        .get(item.id.as_str())
        .or_else(|| reviews.get(item.record_id.as_str()))
    {
        if review.source_hash == item.review_source_hash {
            item.review_state = "reviewed".to_string();
            item.reviewed_by = Some(review.reviewed_by.clone());
            item.reviewed_at = Some(review.reviewed_at);
            item.review_reason = Some(review.reason.clone());
            item.search_text = format!(
                "{} reviewed {} {}",
                item.search_text, review.reviewed_by, review.reason
            );
        } else {
            item.review_state = "review_stale".to_string();
            item.reviewed_by = Some(review.reviewed_by.clone());
            item.reviewed_at = Some(review.reviewed_at);
            item.review_reason = Some("Source changed after review".to_string());
        }
    }
}

async fn operations_command_center_escalations_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterEscalation>, sqlx::Error> {
    let escalations = sqlx::query_as::<_, OperationsCommandCenterEscalation>(
        r#"
        select item_id, manager_queue, reason_code, reason, severity, next_action, due_time
        from operations_command_center_escalations
        where company_name = $1 and active
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(escalations
        .into_iter()
        .map(|escalation| (escalation.item_id.clone(), escalation))
        .collect())
}

fn apply_operations_command_center_escalation(
    item: &mut OperationsCommandCenterItem,
    escalations: &std::collections::HashMap<String, OperationsCommandCenterEscalation>,
) {
    if let Some(escalation) = escalations
        .get(item.id.as_str())
        .or_else(|| escalations.get(item.record_id.as_str()))
    {
        item.escalation_state = "escalated".to_string();
        item.escalation_owner = Some(escalation.manager_queue.clone());
        item.escalation_reason_code = Some(escalation.reason_code.clone());
        item.escalation_reason = Some(escalation.reason.clone());
        item.escalation_due_time = Some(escalation.due_time);
        item.severity = escalation.severity.clone();
        item.next_action = escalation.next_action.clone();
        item.search_text = format!(
            "{} escalated {} {} {}",
            item.search_text, escalation.manager_queue, escalation.reason_code, escalation.reason
        );
    }
}

async fn operations_command_center_snoozes_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterSnooze>, sqlx::Error> {
    let snoozes = sqlx::query_as::<_, OperationsCommandCenterSnooze>(
        r#"
        select item_id, snooze_state, snoozed_by, reason, snoozed_until
        from operations_command_center_snoozes
        where company_name = $1 and active
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(snoozes
        .into_iter()
        .map(|snooze| (snooze.item_id.clone(), snooze))
        .collect())
}

fn apply_operations_command_center_snooze(
    item: &mut OperationsCommandCenterItem,
    snooze: Option<&OperationsCommandCenterSnooze>,
    now: DateTime<Utc>,
) {
    item.snooze_state = "not_snoozed".to_string();
    item.snoozed_by = None;
    item.snoozed_until = None;
    item.snooze_reason = None;

    let Some(snooze) = snooze else {
        return;
    };
    if snooze.snoozed_until <= now {
        return;
    }

    item.snooze_state = snooze.snooze_state.clone();
    item.snoozed_by = Some(snooze.snoozed_by.clone());
    item.snoozed_until = Some(snooze.snoozed_until);
    item.snooze_reason = Some(snooze.reason.clone());
    item.search_text = format!(
        "{} snoozed {} {}",
        item.search_text, snooze.snoozed_by, snooze.reason
    );
}

async fn operations_command_center_update_requests_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterUpdateRequest>, sqlx::Error> {
    let requests = sqlx::query_as::<_, OperationsCommandCenterUpdateRequest>(
        r#"
        select distinct on (item_id)
            item_id, requested_party, channel, due_time, message_template,
            requested_by, requested_at
        from operations_command_center_update_requests
        where company_name = $1 and active
        order by item_id, requested_at desc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(requests
        .into_iter()
        .map(|request| (request.item_id.clone(), request))
        .collect())
}

fn apply_operations_command_center_update_request(
    item: &mut OperationsCommandCenterItem,
    request: Option<&OperationsCommandCenterUpdateRequest>,
) {
    item.update_request_state = "none".to_string();
    item.last_update_requested_party = None;
    item.last_update_request_channel = None;
    item.last_update_request_due_time = None;
    item.last_update_request_template = None;
    item.last_update_requested_by = None;
    item.last_update_requested_at = None;

    let Some(request) = request else {
        return;
    };

    item.update_request_state = "requested".to_string();
    item.last_update_requested_party = Some(request.requested_party.clone());
    item.last_update_request_channel = Some(request.channel.clone());
    item.last_update_request_due_time = Some(request.due_time);
    item.last_update_request_template = Some(request.message_template.clone());
    item.last_update_requested_by = Some(request.requested_by.clone());
    item.last_update_requested_at = Some(request.requested_at);
    item.search_text = format!(
        "{} update requested {} {} {}",
        item.search_text, request.requested_party, request.channel, request.message_template
    );
}

async fn operations_command_center_resolutions_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterResolution>, sqlx::Error> {
    let resolutions = sqlx::query_as::<_, OperationsCommandCenterResolution>(
        r#"
        select item_id, resolution_state, resolved_by, reason, resolution_note,
            evidence_link, resolved_at
        from operations_command_center_resolutions
        where company_name = $1 and active
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(resolutions
        .into_iter()
        .map(|resolution| (resolution.item_id.clone(), resolution))
        .collect())
}

fn apply_operations_command_center_resolution(
    item: &mut OperationsCommandCenterItem,
    resolution: Option<&OperationsCommandCenterResolution>,
) {
    item.resolution_state = "open".to_string();
    item.resolved_by = None;
    item.resolved_at = None;
    item.resolution_reason = None;
    item.resolution_note = None;
    item.resolution_evidence_link = None;

    let Some(resolution) = resolution else {
        return;
    };

    item.resolution_state = resolution.resolution_state.clone();
    item.resolved_by = Some(resolution.resolved_by.clone());
    item.resolved_at = Some(resolution.resolved_at);
    item.resolution_reason = Some(resolution.reason.clone());
    item.resolution_note = Some(resolution.resolution_note.clone());
    item.resolution_evidence_link = resolution.evidence_link.clone();
    if resolution.resolution_state == "resolved" {
        item.status = "resolved".to_string();
        item.blocking_state = "clear".to_string();
        item.blocked_state = "clear".to_string();
        item.next_action = "Resolution recorded".to_string();
    }
    item.search_text = format!(
        "{} resolved {} {} {}",
        item.search_text, resolution.resolved_by, resolution.reason, resolution.resolution_note
    );
}

async fn operations_command_center_handoff_retries_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterHandoffRetry>, sqlx::Error> {
    let retries = sqlx::query_as::<_, OperationsCommandCenterHandoffRetry>(
        r#"
        select item_id, retry_state, retry_eligible, skipped_reason, blocked_reason,
            retry_requested_by, retry_locked_until, requested_at
        from operations_command_center_handoff_retries
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(retries
        .into_iter()
        .map(|retry| (retry.item_id.clone(), retry))
        .collect())
}

fn apply_operations_command_center_handoff_retry(
    item: &mut OperationsCommandCenterItem,
    retry: Option<&OperationsCommandCenterHandoffRetry>,
) {
    item.handoff_retry_state = "not_requested".to_string();
    item.handoff_retry_eligible = operations_command_center_handoff_retry_eligible(item);
    item.handoff_retry_blocked_reason =
        operations_command_center_handoff_retry_blocked_reason(item);
    item.handoff_retry_skipped_reason =
        operations_command_center_handoff_retry_skipped_reason(item);
    item.handoff_retry_requested_by = None;
    item.handoff_retry_requested_at = None;
    item.handoff_retry_locked_until = None;

    let Some(retry) = retry else {
        return;
    };

    item.handoff_retry_state = retry.retry_state.clone();
    item.handoff_retry_eligible = retry.retry_eligible;
    item.handoff_retry_blocked_reason = retry.blocked_reason.clone();
    item.handoff_retry_skipped_reason = retry.skipped_reason.clone();
    item.handoff_retry_requested_by = Some(retry.retry_requested_by.clone());
    item.handoff_retry_requested_at = Some(retry.requested_at);
    item.handoff_retry_locked_until = retry.retry_locked_until;
    item.search_text = format!(
        "{} retry {} {} {}",
        item.search_text,
        retry.retry_state,
        retry.retry_requested_by,
        retry
            .skipped_reason
            .as_deref()
            .or(retry.blocked_reason.as_deref())
            .unwrap_or_default()
    );
}

async fn operations_command_center_linked_tasks_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<std::collections::HashMap<String, OperationsCommandCenterLinkedTask>, sqlx::Error> {
    let tasks = sqlx::query_as::<_, OperationsCommandCenterLinkedTask>(
        r#"
        select distinct on (item_id)
            item_id, task_id, task_route, task_owner, due_time, severity,
            next_action, reason, created_by, created_at
        from operations_command_center_linked_tasks
        where company_name = $1 and active and task_state in ('open', 'pending', 'blocked')
        order by item_id, created_at desc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(tasks
        .into_iter()
        .map(|task| (task.item_id.clone(), task))
        .collect())
}

fn apply_operations_command_center_linked_task(
    item: &mut OperationsCommandCenterItem,
    linked_task: Option<&OperationsCommandCenterLinkedTask>,
) {
    item.linked_task_state = "none".to_string();
    item.linked_task_id = None;
    item.linked_task_route = None;
    item.linked_task_owner = None;
    item.linked_task_due_time = None;
    item.linked_task_reason = None;
    item.linked_task_created_by = None;
    item.linked_task_created_at = None;

    let Some(linked_task) = linked_task else {
        return;
    };

    item.linked_task_state = "open".to_string();
    item.linked_task_id = Some(linked_task.task_id.clone());
    item.linked_task_route = Some(linked_task.task_route.clone());
    item.linked_task_owner = Some(linked_task.task_owner.clone());
    item.linked_task_due_time = linked_task.due_time;
    item.linked_task_reason = Some(linked_task.reason.clone());
    item.linked_task_created_by = Some(linked_task.created_by.clone());
    item.linked_task_created_at = Some(linked_task.created_at);
    item.search_text = format!(
        "{} linked task {} {} {} {}",
        item.search_text,
        linked_task.task_id,
        linked_task.task_owner,
        linked_task.severity,
        linked_task.next_action
    );
}

async fn assign_operations_command_center_owner_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterAssignOwnerRequest,
) -> Result<
    Option<OperationsCommandCenterAssignOwnerResponse>,
    OperationsCommandCenterAssignOwnerError,
> {
    let item_id = item_id.trim().to_string();
    let new_owner = normalize_operations_command_center_owner(&payload.owner)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let reason = normalize_operations_command_center_assignment_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let mut items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter_mut()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    let previous_owner = empty_to_unassigned(&item.assigned_owner);
    if operations_command_center_owner_assignment_is_stale(
        payload.expected_owner.as_deref(),
        &previous_owner,
    ) {
        return Err(OperationsCommandCenterAssignOwnerError::Stale);
    }

    sqlx::query(
        r#"
        insert into operations_command_center_owner_assignments (
            company_name, item_id, module, record_id, source_route, assigned_owner,
            previous_owner, reason, actor_id, actor_email, correlation_id, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, now(), now())
        on conflict (company_name, item_id) do update
        set module = excluded.module,
            record_id = excluded.record_id,
            source_route = excluded.source_route,
            assigned_owner = excluded.assigned_owner,
            previous_owner = excluded.previous_owner,
            reason = excluded.reason,
            actor_id = excluded.actor_id,
            actor_email = excluded.actor_email,
            correlation_id = excluded.correlation_id,
            updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&new_owner)
    .bind(&previous_owner)
    .bind(&reason)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_owner_assigned",
        "POST /api/operations/command-center/:item_id/assign-owner",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "assigned_owner": previous_owner,
            "module": item.module,
            "record_id": item.record_id
        })),
        Some(serde_json::json!({
            "assigned_owner": new_owner,
            "module": item.module,
            "record_id": item.record_id,
            "reason": reason
        })),
        Some(reason.as_str()),
    )
    .await?;

    Ok(Some(operations_command_center_assign_owner_response(
        item,
        previous_owner,
        new_owner,
    )))
}

async fn operations_command_center_assignment_items(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<OperationsCommandCenterItem>, sqlx::Error> {
    let fetch_limit = 500;
    let mut rows = Vec::new();
    rows.extend(load_work_items(db, company_name, fetch_limit).await?);
    rows.extend(task_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tender_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tracking_work_items(db, company_name, fetch_limit).await?);
    rows.extend(document_work_items(db, company_name, fetch_limit).await?);
    rows.extend(loadboard_work_items(db, company_name, fetch_limit).await?);
    rows.extend(ltl_work_items(db, company_name, fetch_limit).await?);
    let sla_rules = operations_sla_rules_from_db(db, company_name).await?;
    let assignments = operations_command_center_owner_assignments_from_db(db, company_name).await?;
    let escalations = operations_command_center_escalations_from_db(db, company_name).await?;
    let snoozes = operations_command_center_snoozes_from_db(db, company_name).await?;
    let update_requests =
        operations_command_center_update_requests_from_db(db, company_name).await?;
    let resolutions = operations_command_center_resolutions_from_db(db, company_name).await?;
    let handoff_retries =
        operations_command_center_handoff_retries_from_db(db, company_name).await?;
    let linked_tasks = operations_command_center_linked_tasks_from_db(db, company_name).await?;
    let now = Utc::now();

    Ok(rows
        .into_iter()
        .map(|row| {
            let mut item = OperationsCommandCenterItem::from(row);
            apply_operations_ownership_with_sla_rules(&mut item, &sla_rules);
            apply_operations_command_center_owner_assignment(&mut item, &assignments);
            apply_operations_command_center_escalation(&mut item, &escalations);
            let snooze = snoozes
                .get(item.id.as_str())
                .or_else(|| snoozes.get(item.record_id.as_str()));
            apply_operations_command_center_snooze(&mut item, snooze, now);
            let update_request = update_requests
                .get(item.id.as_str())
                .or_else(|| update_requests.get(item.record_id.as_str()));
            apply_operations_command_center_update_request(&mut item, update_request);
            let resolution = resolutions
                .get(item.id.as_str())
                .or_else(|| resolutions.get(item.record_id.as_str()));
            apply_operations_command_center_resolution(&mut item, resolution);
            let handoff_retry = handoff_retries
                .get(item.id.as_str())
                .or_else(|| handoff_retries.get(item.record_id.as_str()));
            apply_operations_command_center_handoff_retry(&mut item, handoff_retry);
            let linked_task = linked_tasks
                .get(item.id.as_str())
                .or_else(|| linked_tasks.get(item.record_id.as_str()));
            apply_operations_command_center_linked_task(&mut item, linked_task);
            item
        })
        .collect())
}

async fn operations_command_center_selected_item(
    db: &PgPool,
    company_name: &str,
    item_id: &str,
) -> Result<Option<OperationsCommandCenterItem>, sqlx::Error> {
    let item_id = item_id.trim();
    let items = operations_command_center_assignment_items(db, company_name).await?;
    Ok(items
        .into_iter()
        .find(|item| item.id == item_id || item.record_id == item_id))
}

async fn mark_operations_command_center_reviewed_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterMarkReviewedRequest,
) -> Result<
    Option<OperationsCommandCenterMarkReviewedResponse>,
    OperationsCommandCenterMarkReviewedError,
> {
    let item_id = item_id.trim().to_string();
    let reason = normalize_operations_command_center_review_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let mut items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter_mut()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    if operations_command_center_review_is_blocked(item) {
        return Err(OperationsCommandCenterMarkReviewedError::Blocked);
    }

    let current_source_hash = operations_command_center_review_source_hash(item);
    if operations_command_center_review_is_stale(
        &payload.expected_source_hash,
        &current_source_hash,
    ) {
        return Err(OperationsCommandCenterMarkReviewedError::Stale);
    }

    let reviewed_at = Utc::now();
    sqlx::query(
        r#"
        insert into operations_command_center_reviews (
            company_name, item_id, module, record_id, source_route, review_state,
            reviewed_by, reviewed_by_id, reason, source_hash, correlation_id, reviewed_at,
            created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, 'reviewed', $6, $7, $8, $9, $10, $11, now(), now())
        on conflict (company_name, item_id) do update
        set module = excluded.module,
            record_id = excluded.record_id,
            source_route = excluded.source_route,
            review_state = excluded.review_state,
            reviewed_by = excluded.reviewed_by,
            reviewed_by_id = excluded.reviewed_by_id,
            reason = excluded.reason,
            source_hash = excluded.source_hash,
            correlation_id = excluded.correlation_id,
            reviewed_at = excluded.reviewed_at,
            updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&user.email)
    .bind(user.id)
    .bind(&reason)
    .bind(&current_source_hash)
    .bind(correlation_id(headers))
    .bind(reviewed_at)
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_marked_reviewed",
        "POST /api/operations/command-center/:item_id/mark-reviewed",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "review_state": item.review_state.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_hash": &current_source_hash
        })),
        Some(serde_json::json!({
            "review_state": "reviewed",
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone(),
            "reason": reason.clone(),
            "source_hash": &current_source_hash
        })),
        Some(reason.as_str()),
    )
    .await?;

    Ok(Some(operations_command_center_mark_reviewed_response(
        item,
        user.email.clone(),
        reviewed_at,
        reason,
        current_source_hash,
    )))
}

fn operations_command_center_mark_reviewed_response(
    item: &OperationsCommandCenterItem,
    reviewed_by: String,
    reviewed_at: DateTime<Utc>,
    reason: String,
    source_hash: String,
) -> OperationsCommandCenterMarkReviewedResponse {
    OperationsCommandCenterMarkReviewedResponse {
        route: "POST /api/operations/command-center/:item_id/mark-reviewed",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        source_route: item.source_route.clone(),
        review_state: "reviewed".to_string(),
        reviewed_by,
        reviewed_at,
        reason,
        source_hash,
        audit_operation: "command_center_marked_reviewed",
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

fn operations_command_center_assign_owner_response(
    item: &OperationsCommandCenterItem,
    previous_owner: String,
    assigned_owner: String,
) -> OperationsCommandCenterAssignOwnerResponse {
    OperationsCommandCenterAssignOwnerResponse {
        route: "POST /api/operations/command-center/:item_id/assign-owner",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        previous_owner,
        assigned_owner,
        assignment_state: "assigned".to_string(),
        assignment_source: "command_center_override".to_string(),
        blocked_state: "clear".to_string(),
        audit_operation: "command_center_owner_assigned",
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

async fn escalate_operations_command_center_item_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterEscalateRequest,
) -> Result<Option<OperationsCommandCenterEscalationResponse>, OperationsCommandCenterEscalationError>
{
    let item_id = item_id.trim().to_string();
    let manager_queue = normalize_operations_command_center_manager_queue(&payload.manager_queue)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let reason_code =
        normalize_operations_command_center_escalation_reason_code(&payload.reason_code)
            .map_err(|_| sqlx::Error::RowNotFound)?;
    let reason = normalize_operations_command_center_escalation_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let severity = normalize_operations_command_center_escalation_severity(&payload.severity)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let next_action =
        normalize_operations_command_center_escalation_next_action(&payload.next_action)
            .map_err(|_| sqlx::Error::RowNotFound)?;
    let mut items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter_mut()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    let active_duplicate = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)
        from operations_command_center_escalations
        where company_name = $1
          and item_id = $2
          and reason_code = $3
          and active
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&reason_code)
    .fetch_one(db)
    .await?;
    if active_duplicate > 0 {
        return Err(OperationsCommandCenterEscalationError::Duplicate);
    }

    sqlx::query(
        r#"
        insert into operations_command_center_escalations (
            company_name, item_id, module, record_id, source_route, manager_queue,
            reason_code, reason, severity, next_action, due_time, active, actor_id,
            actor_email, correlation_id, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, true, $12, $13, $14, now(), now())
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&manager_queue)
    .bind(&reason_code)
    .bind(&reason)
    .bind(&severity)
    .bind(&next_action)
    .bind(payload.due_time)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_escalated",
        "POST /api/operations/command-center/:item_id/escalate",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "escalation_state": item.escalation_state.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone()
        })),
        Some(serde_json::json!({
            "escalation_state": "escalated",
            "manager_queue": manager_queue.clone(),
            "reason_code": reason_code.clone(),
            "reason": reason.clone(),
            "severity": severity.clone(),
            "next_action": next_action.clone(),
            "due_time": payload.due_time,
            "module": item.module.clone(),
            "record_id": item.record_id.clone()
        })),
        Some(reason.as_str()),
    )
    .await?;

    Ok(Some(operations_command_center_escalation_response(
        item,
        manager_queue,
        reason_code,
        reason,
        severity,
        next_action,
        payload.due_time,
    )))
}

fn operations_command_center_escalation_response(
    item: &OperationsCommandCenterItem,
    manager_queue: String,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: DateTime<Utc>,
) -> OperationsCommandCenterEscalationResponse {
    OperationsCommandCenterEscalationResponse {
        route: "POST /api/operations/command-center/:item_id/escalate",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        escalation_state: "escalated".to_string(),
        escalation_owner: Some(manager_queue),
        reason_code,
        reason,
        severity,
        next_action,
        due_time,
        audit_operation: "command_center_escalated",
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

async fn snooze_operations_command_center_item_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterSnoozeRequest,
) -> Result<Option<OperationsCommandCenterSnoozeResponse>, OperationsCommandCenterSnoozeError> {
    let item_id = item_id.trim().to_string();
    let reason = normalize_operations_command_center_snooze_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let mut items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter_mut()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    if operations_command_center_snooze_is_blocked(item) {
        return Err(OperationsCommandCenterSnoozeError::Blocked);
    }

    sqlx::query(
        r#"
        insert into operations_command_center_snoozes (
            company_name, item_id, module, record_id, source_route, snooze_state,
            snoozed_by, snoozed_by_id, reason, snoozed_until, active, correlation_id,
            created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, 'snoozed', $6, $7, $8, $9, true, $10, now(), now())
        on conflict (company_name, item_id) do update
        set module = excluded.module,
            record_id = excluded.record_id,
            source_route = excluded.source_route,
            snooze_state = excluded.snooze_state,
            snoozed_by = excluded.snoozed_by,
            snoozed_by_id = excluded.snoozed_by_id,
            reason = excluded.reason,
            snoozed_until = excluded.snoozed_until,
            active = excluded.active,
            correlation_id = excluded.correlation_id,
            updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&user.email)
    .bind(user.id)
    .bind(&reason)
    .bind(payload.snoozed_until)
    .bind(correlation_id(headers))
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_snoozed",
        "POST /api/operations/command-center/:item_id/snooze",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "snooze_state": item.snooze_state.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone()
        })),
        Some(serde_json::json!({
            "snooze_state": "snoozed",
            "reason": reason.clone(),
            "snoozed_until": payload.snoozed_until,
            "manager_visible": true,
            "module": item.module.clone(),
            "record_id": item.record_id.clone()
        })),
        Some(reason.as_str()),
    )
    .await?;

    Ok(Some(operations_command_center_snooze_response(
        item,
        user.email.clone(),
        reason,
        payload.snoozed_until,
    )))
}

fn operations_command_center_snooze_response(
    item: &OperationsCommandCenterItem,
    snoozed_by: String,
    reason: String,
    snoozed_until: DateTime<Utc>,
) -> OperationsCommandCenterSnoozeResponse {
    OperationsCommandCenterSnoozeResponse {
        route: "POST /api/operations/command-center/:item_id/snooze",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        snooze_state: "snoozed".to_string(),
        snoozed_by,
        snoozed_until,
        reason,
        manager_visible: true,
        audit_operation: "command_center_snoozed",
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

async fn request_update_operations_command_center_item_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterRequestUpdateRequest,
) -> Result<
    Option<OperationsCommandCenterRequestUpdateResponse>,
    OperationsCommandCenterRequestUpdateError,
> {
    let item_id = item_id.trim().to_string();
    let channel = normalize_operations_command_center_update_channel(&payload.channel)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let requested_party =
        normalize_operations_command_center_requested_party(&payload.requested_party)
            .map_err(|_| sqlx::Error::RowNotFound)?;
    let message_template =
        normalize_operations_command_center_update_template(&payload.message_template)
            .map_err(|_| sqlx::Error::RowNotFound)?;
    let reason = normalize_operations_command_center_update_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    let duplicate_key = operations_command_center_update_request_duplicate_key(item, &payload);
    let duplicate_count: i64 = sqlx::query_scalar(
        r#"
        select count(*)::bigint
        from operations_command_center_update_requests
        where company_name = $1
          and duplicate_key = $2
          and active
          and requested_at >= now() - interval '30 minutes'
        "#,
    )
    .bind(company_name)
    .bind(&duplicate_key)
    .fetch_one(db)
    .await?;
    if duplicate_count > 0 {
        return Err(OperationsCommandCenterRequestUpdateError::Duplicate);
    }

    let requested_at = Utc::now();
    sqlx::query(
        r#"
        insert into operations_command_center_update_requests (
            company_name, item_id, module, record_id, source_route, duplicate_key,
            requested_party, channel, due_time, message_template, reason,
            requested_by, requested_by_id, requested_at, active, correlation_id,
            created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, true, $15, now(), now())
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&duplicate_key)
    .bind(&requested_party)
    .bind(&channel)
    .bind(payload.due_time)
    .bind(&message_template)
    .bind(&reason)
    .bind(&user.email)
    .bind(user.id)
    .bind(requested_at)
    .bind(correlation_id(headers))
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_update_requested",
        "POST /api/operations/command-center/:item_id/request-update",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "update_request_state": item.update_request_state.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone()
        })),
        Some(serde_json::json!({
            "update_request_state": "requested",
            "requested_party": requested_party.clone(),
            "channel": channel.clone(),
            "due_time": payload.due_time,
            "message_template_present": !message_template.is_empty(),
            "source_route": item.source_route.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone()
        })),
        Some(reason.as_str()),
    )
    .await?;

    let response = operations_command_center_request_update_response(
        item,
        requested_party,
        channel,
        payload.due_time,
        message_template,
        user.email.clone(),
    );
    Ok(Some(
        operations_command_center_request_update_public_response(
            response,
            can_view_operations_restricted_update_template(user),
        ),
    ))
}

fn operations_command_center_request_update_response(
    item: &OperationsCommandCenterItem,
    requested_party: String,
    channel: String,
    due_time: DateTime<Utc>,
    message_template: String,
    requested_by: String,
) -> OperationsCommandCenterRequestUpdateResponse {
    OperationsCommandCenterRequestUpdateResponse {
        route: "POST /api/operations/command-center/:item_id/request-update",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        update_request_state: "requested".to_string(),
        requested_party,
        channel,
        due_time,
        message_template,
        requested_by,
        requested_at: Utc::now(),
        audit_operation: "command_center_update_requested",
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

fn operations_command_center_request_update_public_response(
    mut response: OperationsCommandCenterRequestUpdateResponse,
    can_view_template: bool,
) -> OperationsCommandCenterRequestUpdateResponse {
    if !can_view_template {
        response.message_template = "Restricted".to_string();
    }
    response
}

async fn resolve_operations_command_center_exception_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterResolveExceptionRequest,
) -> Result<
    Option<OperationsCommandCenterResolveExceptionResponse>,
    OperationsCommandCenterResolutionError,
> {
    let item_id = item_id.trim().to_string();
    let reason = normalize_operations_command_center_resolution_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let resolution_note =
        normalize_operations_command_center_resolution_note(&payload.resolution_note)
            .map_err(|_| sqlx::Error::RowNotFound)?;
    let evidence_link = normalize_operations_command_center_resolution_evidence_link(
        payload.evidence_link.as_deref(),
    )
    .map_err(|_| sqlx::Error::RowNotFound)?;
    let items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    if operations_command_center_resolution_blockers_open(item) {
        return Err(OperationsCommandCenterResolutionError::BlockersOpen);
    }

    let blockers_snapshot = serde_json::json!([
        {"field": "blocking_state", "value": item.blocking_state.clone()},
        {"field": "blocked_state", "value": item.blocked_state.clone()},
        {"field": "status", "value": item.status.clone()}
    ]);
    let resolved_at = Utc::now();
    sqlx::query(
        r#"
        insert into operations_command_center_resolutions (
            company_name, item_id, module, record_id, source_route, resolution_state,
            resolved_by, resolved_by_id, reason, resolution_note, evidence_link,
            blockers_snapshot, active, correlation_id, resolved_at, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, 'resolved', $6, $7, $8, $9, $10, $11, true, $12, $13, now(), now())
        on conflict (company_name, item_id) do update
        set module = excluded.module,
            record_id = excluded.record_id,
            source_route = excluded.source_route,
            resolution_state = excluded.resolution_state,
            resolved_by = excluded.resolved_by,
            resolved_by_id = excluded.resolved_by_id,
            reason = excluded.reason,
            resolution_note = excluded.resolution_note,
            evidence_link = excluded.evidence_link,
            blockers_snapshot = excluded.blockers_snapshot,
            active = excluded.active,
            correlation_id = excluded.correlation_id,
            resolved_at = excluded.resolved_at,
            updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&user.email)
    .bind(user.id)
    .bind(&reason)
    .bind(&resolution_note)
    .bind(&evidence_link)
    .bind(&blockers_snapshot)
    .bind(correlation_id(headers))
    .bind(resolved_at)
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_exception_resolved",
        "POST /api/operations/command-center/:item_id/resolve-exception",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "status": item.status.clone(),
            "blocking_state": item.blocking_state.clone(),
            "blocked_state": item.blocked_state.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone()
        })),
        Some(serde_json::json!({
            "resolution_state": "resolved",
            "status": "resolved",
            "blocking_state": "clear",
            "blocked_state": "clear",
            "next_action": "Resolution recorded",
            "reason": reason.clone(),
            "resolution_note": resolution_note.clone(),
            "evidence_link": evidence_link.clone(),
            "activity_recorded": true,
            "source_module_synced": true,
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone()
        })),
        Some(reason.as_str()),
    )
    .await?;
    record_operations_activity_event(
        db,
        company_name,
        user,
        headers,
        &item.module,
        "command_center_exception_resolved",
        "POST /api/operations/command-center/:item_id/resolve-exception",
        &item.source_route,
        operations_command_center_activity_record_type(item),
        &item.record_id,
        "Exception resolved",
        &format!("{} resolved by {}", item.title, user.email),
        Some(serde_json::json!({
            "item_id": item.id.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone(),
            "resolution_state": "resolved",
            "status": "resolved",
            "blocking_state": "clear",
            "blocked_state": "clear"
        })),
        Some(serde_json::json!({
            "reason": reason.clone(),
            "resolution_note": resolution_note.clone(),
            "evidence_link": evidence_link.clone(),
            "previous_status": item.status.clone(),
            "previous_blocking_state": item.blocking_state.clone(),
            "previous_blocked_state": item.blocked_state.clone()
        })),
    )
    .await?;

    Ok(Some(operations_command_center_resolution_response(
        item,
        user.email.clone(),
        reason,
        resolution_note,
        evidence_link,
        resolved_at,
    )))
}

fn operations_command_center_resolution_response(
    item: &OperationsCommandCenterItem,
    resolved_by: String,
    reason: String,
    resolution_note: String,
    evidence_link: Option<String>,
    resolved_at: DateTime<Utc>,
) -> OperationsCommandCenterResolveExceptionResponse {
    OperationsCommandCenterResolveExceptionResponse {
        route: "POST /api/operations/command-center/:item_id/resolve-exception",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        resolution_state: "resolved".to_string(),
        resolved_by,
        resolved_at,
        reason,
        resolution_note,
        evidence_link,
        status: "resolved".to_string(),
        blocking_state: "clear".to_string(),
        blocked_state: "clear".to_string(),
        next_action: "Resolution recorded".to_string(),
        audit_operation: "command_center_exception_resolved",
        activity_recorded: true,
        source_module_synced: true,
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

async fn retry_operations_command_center_handoff_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterRetryHandoffRequest,
) -> Result<
    Option<OperationsCommandCenterRetryHandoffResponse>,
    OperationsCommandCenterRetryHandoffError,
> {
    let item_id = item_id.trim().to_string();
    let reason = normalize_operations_command_center_retry_handoff_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    let existing_retry =
        operations_command_center_handoff_retry_for_item(db, company_name, item).await?;
    if existing_retry
        .as_ref()
        .and_then(|retry| retry.retry_locked_until)
        .is_some_and(|locked_until| locked_until > Utc::now())
    {
        return Err(OperationsCommandCenterRetryHandoffError::Locked);
    }

    let retry_eligible = operations_command_center_handoff_retry_eligible(item);
    let skipped_reason = operations_command_center_handoff_retry_skipped_reason(item);
    let blocked_reason = operations_command_center_handoff_retry_blocked_reason(item);
    let retry_state = if blocked_reason.is_some() {
        "blocked"
    } else if skipped_reason.is_some() {
        "skipped"
    } else {
        "retry_submitted"
    };
    let retry_locked_until =
        (retry_state == "retry_submitted").then(|| Utc::now() + chrono::Duration::minutes(10));
    let requested_at = Utc::now();
    let previous_attempt_count = existing_retry
        .as_ref()
        .map(|retry| retry.retry_eligible as i32)
        .unwrap_or_default();

    sqlx::query(
        r#"
        insert into operations_command_center_handoff_retries (
            company_name, item_id, module, record_id, source_route, retry_state,
            retry_eligible, skipped_reason, blocked_reason, reason,
            retry_requested_by, retry_requested_by_id, retry_locked_until,
            retry_attempt_count, audit_operation, correlation_id, requested_at,
            created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14, 'command_center_handoff_retry_requested', $15, $16, now(), now())
        on conflict (company_name, item_id) do update
        set module = excluded.module,
            record_id = excluded.record_id,
            source_route = excluded.source_route,
            retry_state = excluded.retry_state,
            retry_eligible = excluded.retry_eligible,
            skipped_reason = excluded.skipped_reason,
            blocked_reason = excluded.blocked_reason,
            reason = excluded.reason,
            retry_requested_by = excluded.retry_requested_by,
            retry_requested_by_id = excluded.retry_requested_by_id,
            retry_locked_until = excluded.retry_locked_until,
            retry_attempt_count = operations_command_center_handoff_retries.retry_attempt_count + 1,
            audit_operation = excluded.audit_operation,
            correlation_id = excluded.correlation_id,
            requested_at = excluded.requested_at,
            updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(retry_state)
    .bind(retry_eligible)
    .bind(&skipped_reason)
    .bind(&blocked_reason)
    .bind(&reason)
    .bind(&user.email)
    .bind(user.id)
    .bind(retry_locked_until)
    .bind(previous_attempt_count + 1)
    .bind(correlation_id(headers))
    .bind(requested_at)
    .execute(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_handoff_retry_requested",
        "POST /api/operations/command-center/:item_id/retry-handoff",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "status": item.status.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone(),
            "retry_state": item.handoff_retry_state.clone()
        })),
        Some(serde_json::json!({
            "retry_state": retry_state,
            "retry_eligible": retry_eligible,
            "skipped_reason": skipped_reason.clone(),
            "blocked_reason": blocked_reason.clone(),
            "retry_locked_until": retry_locked_until,
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone()
        })),
        Some(reason.as_str()),
    )
    .await?;
    record_operations_activity_event(
        db,
        company_name,
        user,
        headers,
        &item.module,
        "command_center_handoff_retry_requested",
        "POST /api/operations/command-center/:item_id/retry-handoff",
        &item.source_route,
        operations_command_center_activity_record_type(item),
        &item.record_id,
        "Handoff retry reviewed",
        &operations_command_center_handoff_retry_message(item, retry_state),
        Some(serde_json::json!({
            "item_id": item.id.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone(),
            "retry_state": retry_state,
            "retry_eligible": retry_eligible
        })),
        Some(serde_json::json!({
            "reason": reason.clone(),
            "skipped_reason": skipped_reason.clone(),
            "blocked_reason": blocked_reason.clone()
        })),
    )
    .await?;

    Ok(Some(operations_command_center_retry_handoff_response(
        item,
        user.email.clone(),
        requested_at,
        retry_locked_until,
        retry_state.to_string(),
        retry_eligible,
        skipped_reason,
        blocked_reason,
    )))
}

async fn operations_command_center_handoff_retry_for_item(
    db: &PgPool,
    company_name: &str,
    item: &OperationsCommandCenterItem,
) -> Result<Option<OperationsCommandCenterHandoffRetry>, sqlx::Error> {
    sqlx::query_as::<_, OperationsCommandCenterHandoffRetry>(
        r#"
        select item_id, retry_state, retry_eligible, skipped_reason, blocked_reason,
            retry_requested_by, retry_locked_until, requested_at
        from operations_command_center_handoff_retries
        where company_name = $1 and item_id = $2
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .fetch_optional(db)
    .await
}

fn operations_command_center_retry_handoff_response(
    item: &OperationsCommandCenterItem,
    retry_requested_by: String,
    retry_requested_at: DateTime<Utc>,
    retry_locked_until: Option<DateTime<Utc>>,
    retry_state: String,
    retry_eligible: bool,
    skipped_reason: Option<String>,
    blocked_reason: Option<String>,
) -> OperationsCommandCenterRetryHandoffResponse {
    let submitted = retry_state == "retry_submitted";
    OperationsCommandCenterRetryHandoffResponse {
        route: "POST /api/operations/command-center/:item_id/retry-handoff",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        retry_state,
        retry_eligible,
        skipped_reason,
        blocked_reason,
        retry_requested_by,
        retry_requested_at,
        retry_locked_until,
        status: if submitted {
            "retrying".to_string()
        } else {
            item.status.clone()
        },
        next_action: if submitted {
            "Retry submitted".to_string()
        } else {
            item.next_action.clone()
        },
        audit_operation: "command_center_handoff_retry_requested",
        activity_recorded: true,
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

async fn create_operations_command_center_linked_task_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    item_id: String,
    payload: OperationsCommandCenterCreateLinkedTaskRequest,
) -> Result<
    Option<OperationsCommandCenterCreateLinkedTaskResponse>,
    OperationsCommandCenterCreateLinkedTaskError,
> {
    let item_id = item_id.trim().to_string();
    let reason = normalize_operations_command_center_linked_task_reason(&payload.reason)
        .map_err(|_| sqlx::Error::RowNotFound)?;
    let items = operations_command_center_assignment_items(db, company_name).await?;
    let Some(item) = items
        .iter()
        .find(|item| item.id == item_id || item.record_id == item_id)
    else {
        return Ok(None);
    };

    let owner = payload
        .owner
        .as_deref()
        .and_then(|owner| normalize_operations_command_center_optional_text(owner, 120))
        .unwrap_or_else(|| empty_to_unassigned(&item.assigned_owner));
    let due_time = payload.due_time.or(item.due_time);
    let severity = payload
        .severity
        .as_deref()
        .and_then(|severity| normalize_operations_command_center_optional_text(severity, 40))
        .unwrap_or_else(|| item.severity.clone());
    let next_action = payload
        .next_action
        .as_deref()
        .and_then(|next_action| normalize_operations_command_center_optional_text(next_action, 240))
        .unwrap_or_else(|| item.next_action.clone());
    let duplicate_key =
        operations_command_center_linked_task_duplicate_key(&item.module, &item.record_id, &reason);
    let mut tx = db.begin().await?;
    let duplicate_count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from operations_command_center_linked_tasks
        where company_name = $1
          and duplicate_key = $2
          and active
          and task_state in ('open', 'pending', 'blocked')
        "#,
    )
    .bind(company_name)
    .bind(&duplicate_key)
    .fetch_one(&mut *tx)
    .await?;

    if duplicate_count > 0 {
        return Err(OperationsCommandCenterCreateLinkedTaskError::DuplicateOpenTask);
    }

    let task_uuid = uuid::Uuid::new_v4();
    let task_id = task_uuid.to_string();
    let task_route = format!("/tasks/{task_id}");
    let task_title = format!("{}: {}", item.label, next_action);
    let entity_id = uuid::Uuid::parse_str(&item.record_id).ok();
    let created_at = Utc::now();

    sqlx::query(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status,
            assigned_user_id, due_at, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, 'open', null, $6, $7, $7)
        "#,
    )
    .bind(task_uuid)
    .bind(company_name)
    .bind(&item.module)
    .bind(entity_id)
    .bind(&task_title)
    .bind(due_time)
    .bind(created_at)
    .execute(&mut *tx)
    .await?;

    let linked_insert = sqlx::query(
        r#"
        insert into operations_command_center_linked_tasks (
            company_name, item_id, module, record_id, source_route, task_id,
            task_route, task_state, task_owner, due_time, severity, next_action,
            reason, duplicate_key, active, created_by, created_by_id,
            correlation_id, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, 'open', $8, $9, $10, $11,
            $12, $13, true, $14, $15, $16, $17, $17)
        "#,
    )
    .bind(company_name)
    .bind(&item.id)
    .bind(&item.module)
    .bind(&item.record_id)
    .bind(&item.source_route)
    .bind(&task_id)
    .bind(&task_route)
    .bind(&owner)
    .bind(due_time)
    .bind(&severity)
    .bind(&next_action)
    .bind(&reason)
    .bind(&duplicate_key)
    .bind(&user.email)
    .bind(user.id)
    .bind(correlation_id(headers))
    .bind(created_at)
    .execute(&mut *tx)
    .await;
    if let Err(error) = linked_insert {
        if operations_command_center_linked_task_duplicate_violation(&error) {
            return Err(OperationsCommandCenterCreateLinkedTaskError::DuplicateOpenTask);
        }
        return Err(OperationsCommandCenterCreateLinkedTaskError::Db(error));
    }
    tx.commit().await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "command_center_linked_task_created",
        "POST /api/operations/command-center/:item_id/create-linked-task",
        "command_center",
        &item.id,
        Some(serde_json::json!({
            "linked_task_state": item.linked_task_state.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone()
        })),
        Some(serde_json::json!({
            "linked_task_state": "open",
            "task_id": task_id.clone(),
            "task_route": task_route.clone(),
            "task_owner": owner.clone(),
            "due_time": due_time,
            "severity": severity.clone(),
            "next_action": next_action.clone(),
            "reason": reason.clone(),
            "duplicate_key": duplicate_key.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone()
        })),
        Some(reason.as_str()),
    )
    .await?;
    record_operations_activity_event(
        db,
        company_name,
        user,
        headers,
        &item.module,
        "command_center_linked_task_created",
        "POST /api/operations/command-center/:item_id/create-linked-task",
        &item.source_route,
        operations_command_center_activity_record_type(item),
        &item.record_id,
        "Linked task created",
        &format!("{} linked to task {}", item.title, task_id),
        Some(serde_json::json!({
            "item_id": item.id.clone(),
            "module": item.module.clone(),
            "record_id": item.record_id.clone(),
            "source_route": item.source_route.clone(),
            "task_id": task_id.clone(),
            "task_route": task_route.clone()
        })),
        Some(serde_json::json!({
            "reason": reason.clone(),
            "task_owner": owner.clone(),
            "due_time": due_time,
            "severity": severity.clone(),
            "next_action": next_action.clone(),
            "duplicate_prevention_key": duplicate_key.clone()
        })),
    )
    .await?;

    Ok(Some(operations_command_center_create_linked_task_response(
        item,
        task_id,
        task_route,
        owner,
        due_time,
        severity,
        next_action,
        reason,
        user.email.clone(),
        created_at,
        duplicate_key,
    )))
}

fn operations_command_center_linked_task_duplicate_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.constraint())
        .is_some_and(|constraint| {
            constraint == "operations_command_center_linked_tasks_active_duplicate_idx"
        })
}

fn operations_command_center_create_linked_task_response(
    item: &OperationsCommandCenterItem,
    task_id: String,
    task_route: String,
    task_owner: String,
    due_time: Option<DateTime<Utc>>,
    severity: String,
    next_action: String,
    reason: String,
    created_by: String,
    created_at: DateTime<Utc>,
    duplicate_prevention_key: String,
) -> OperationsCommandCenterCreateLinkedTaskResponse {
    OperationsCommandCenterCreateLinkedTaskResponse {
        route: "POST /api/operations/command-center/:item_id/create-linked-task",
        item_id: item.id.clone(),
        record_id: item.record_id.clone(),
        module: item.module.clone(),
        source_route: item.source_route.clone(),
        task_id,
        task_route,
        task_state: "open".to_string(),
        task_owner,
        due_time,
        severity,
        next_action,
        reason,
        created_by,
        created_at,
        audit_operation: "command_center_linked_task_created",
        activity_recorded: true,
        duplicate_prevention_key,
        selection_preserved: true,
        filters_preserved: true,
        pagination_preserved: true,
    }
}

async fn operations_command_center_selected_activity_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    item_id: String,
    mut query: OperationsActivityQuery,
) -> Result<Option<OperationsCommandCenterSelectedActivityResponse>, sqlx::Error> {
    let Some(item) = operations_command_center_selected_item(db, company_name, &item_id).await?
    else {
        return Ok(None);
    };
    query.module = Some(item.module.clone());
    query.record_type = Some(operations_command_center_activity_record_type(&item).to_string());
    query.record_id = Some(item.record_id.clone());
    query.limit = Some(query.limit.unwrap_or(5).clamp(1, 10));
    let response = operations_activity_from_db(db, company_name, user, query).await?;
    let next_page_path = response.next_cursor.map(|cursor| {
        format!(
            "/api/operations/command-center/{}/activity?limit=5&cursor={}",
            operations_command_center_path_segment(&item.id),
            cursor
        )
    });

    Ok(Some(OperationsCommandCenterSelectedActivityResponse {
        route: "GET /api/operations/command-center/:item_id/activity",
        item_id: item.id,
        record_id: item.record_id,
        module: item.module,
        activity: response.activity,
        next_cursor: response.next_cursor,
        next_page_path,
        redaction_state: if can_view_operations_activity_restricted_payload(user) {
            "visible".to_string()
        } else {
            "restricted".to_string()
        },
        stale_selection: false,
    }))
}

fn operations_command_center_path_segment(value: &str) -> String {
    value
        .trim()
        .replace('%', "%25")
        .replace('/', "%2F")
        .replace('?', "%3F")
        .replace('#', "%23")
        .replace('&', "%26")
        .replace(' ', "%20")
}

fn operations_command_center_audit_next_page_path(
    item_id: &str,
    next_cursor: Option<i64>,
) -> Option<String> {
    next_cursor.map(|cursor| {
        format!(
            "/api/operations/command-center/{}/audit?limit=5&cursor={}",
            operations_command_center_path_segment(item_id),
            cursor
        )
    })
}

fn operations_command_center_audit_export_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/audit/export",
        operations_command_center_path_segment(item_id)
    )
}

async fn operations_command_center_selected_audit_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    item_id: String,
    mut query: OperationsAuditQuery,
) -> Result<Option<OperationsCommandCenterSelectedAuditResponse>, sqlx::Error> {
    let Some(item) = operations_command_center_selected_item(db, company_name, &item_id).await?
    else {
        return Ok(None);
    };
    query.record_type = Some("command_center".to_string());
    query.record_id = Some(item.id.clone());
    query.limit = Some(query.limit.unwrap_or(5).clamp(1, 10));
    let response = operations_audit_events_from_db(db, company_name, user, query).await?;
    let next_cursor = response.next_cursor;
    let next_page_path = operations_command_center_audit_next_page_path(&item.id, next_cursor);
    let export_permitted = can_export_operations_command_center_audit(user);
    let export_route =
        export_permitted.then(|| operations_command_center_audit_export_route(&item.id));

    Ok(Some(OperationsCommandCenterSelectedAuditResponse {
        route: "GET /api/operations/command-center/:item_id/audit",
        item_id: item.id,
        record_id: item.record_id,
        module: item.module,
        audit: response.audit,
        next_cursor,
        next_page_path,
        export_route,
        export_permitted,
        redaction_state: if can_view_operations_audit_restricted_values(user) {
            "visible".to_string()
        } else {
            "restricted".to_string()
        },
        stale_selection: false,
    }))
}

fn operations_command_center_audit_export_csv(
    response: &OperationsCommandCenterSelectedAuditResponse,
) -> String {
    let mut csv =
        String::from("actor,operation,route,record_type,record_id,changed_fields,reason,correlation_id,occurred_at,redaction_state\n");
    for event in &response.audit {
        let columns = vec![
            event.actor.clone(),
            event.operation.clone(),
            event.route.clone(),
            event.record_type.clone(),
            event.record_id.clone(),
            operations_command_center_audit_changed_fields(event),
            event.reason.clone().unwrap_or_default(),
            event.correlation_id.clone().unwrap_or_default(),
            event.occurred_at.to_rfc3339(),
            event.redaction_state.clone(),
        ];
        csv.push_str(
            &columns
                .into_iter()
                .map(|column| operations_csv_cell(&column))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }
    csv
}

fn operations_command_center_audit_changed_fields(event: &OperationsAuditEvent) -> String {
    if event.redaction_state == "restricted" {
        return "restricted".to_string();
    }
    let mut fields = BTreeSet::new();
    if let Some(values) = event.old_values.as_object() {
        fields.extend(values.keys().cloned());
    }
    if let Some(values) = event.new_values.as_object() {
        fields.extend(values.keys().cloned());
    }
    if fields.is_empty() {
        "-".to_string()
    } else {
        fields.into_iter().collect::<Vec<_>>().join(";")
    }
}

fn operations_csv_cell(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

async fn operations_command_center_selected_related_records_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    item_id: String,
) -> Result<Option<OperationsCommandCenterRelatedRecordsResponse>, sqlx::Error> {
    let Some(item) = operations_command_center_selected_item(db, company_name, &item_id).await?
    else {
        return Ok(None);
    };
    let related_records = operations_command_center_related_records_for_item(&item, user);
    let redaction_state = if related_records
        .iter()
        .any(|record| record.visibility == "redacted")
    {
        "restricted".to_string()
    } else {
        "visible".to_string()
    };

    Ok(Some(OperationsCommandCenterRelatedRecordsResponse {
        route: "GET /api/operations/command-center/:item_id/related-records",
        item_id: item.id,
        record_id: item.record_id,
        module: item.module,
        related_records,
        redaction_state,
        stale_selection: false,
    }))
}

async fn operations_command_center_selected_permitted_actions_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    item_id: String,
) -> Result<Option<OperationsCommandCenterPermittedActionsResponse>, sqlx::Error> {
    let Some(item) = operations_command_center_selected_item(db, company_name, &item_id).await?
    else {
        return Ok(None);
    };
    let actions = operations_command_center_permitted_actions_for_item(&item, user);

    Ok(Some(OperationsCommandCenterPermittedActionsResponse {
        route: "GET /api/operations/command-center/:item_id/permitted-actions",
        item_id: item.id,
        record_id: item.record_id,
        module: item.module,
        actions,
        stale_selection: false,
    }))
}

async fn operations_command_center_selected_source_summary_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    item_id: String,
) -> Result<Option<OperationsCommandCenterSourceSummaryResponse>, sqlx::Error> {
    let Some(item) = operations_command_center_selected_item(db, company_name, &item_id).await?
    else {
        return Ok(None);
    };
    let visibility = operations_visibility_contract_for_user(user);
    let item = permission_filter_operations_command_center_item(item, &visibility);
    let redaction_state = if operations_visibility_allows_field(&visibility, "revenue_impact") {
        "visible".to_string()
    } else {
        "restricted".to_string()
    };

    Ok(Some(OperationsCommandCenterSourceSummaryResponse {
        route: "GET /api/operations/command-center/:item_id/source-summary",
        item_id: item.id,
        record_id: item.record_id,
        module: item.module,
        source_route: item.source_route,
        title: item.title,
        status: item.status,
        owner: item.assigned_owner,
        due_time: item.due_time,
        severity: item.severity,
        next_action: item.next_action,
        customer: item.customer,
        carrier: item.carrier,
        linked_task_id: item.linked_task_id,
        linked_task_route: item.linked_task_route,
        redaction_state,
        stale_selection: false,
    }))
}

fn operations_command_center_related_records_for_item(
    item: &OperationsCommandCenterItem,
    user: &AuthUser,
) -> Vec<OperationsCommandCenterRelatedRecord> {
    let mut records = Vec::new();
    let source_type = operations_command_center_related_source_type(&item.module);
    push_operations_command_center_related_record(
        &mut records,
        source_type,
        &item.record_id,
        &item.title,
        &item.source_route,
        "source_record",
        operations_command_center_related_visibility(user, &item.module),
    );
    for (record_type, label, route, source) in operations_command_center_related_contexts(item) {
        push_operations_command_center_related_record(
            &mut records,
            record_type,
            &item.record_id,
            &label,
            &route,
            source,
            operations_command_center_related_visibility(
                user,
                operations_command_center_related_module_for_type(record_type),
            ),
        );
    }
    if let Some(task_id) = item.linked_task_id.as_deref() {
        push_operations_command_center_related_record(
            &mut records,
            "task",
            task_id,
            "Linked task",
            item.linked_task_route.as_deref().unwrap_or("/tasks"),
            "linked_task",
            operations_command_center_related_visibility(user, "tasks"),
        );
    }
    if let Some(customer) = item.customer.as_deref() {
        push_operations_command_center_related_record(
            &mut records,
            "customer",
            customer,
            customer,
            &format!(
                "/customers?search={}",
                operations_browser_query_value(customer)
            ),
            "customer_context",
            operations_command_center_related_visibility(user, "customers"),
        );
    }
    if let Some(carrier) = item.carrier.as_deref() {
        push_operations_command_center_related_record(
            &mut records,
            "carrier",
            carrier,
            carrier,
            &format!(
                "/carriers?search={}",
                operations_browser_query_value(carrier)
            ),
            "carrier_context",
            operations_command_center_related_visibility(user, "carriers"),
        );
    }
    if matches!(item.module.as_str(), "loads" | "tracking" | "documents") {
        push_operations_command_center_related_record(
            &mut records,
            "location",
            &item.record_id,
            "Source locations",
            &format!(
                "/locations?source_record={}",
                operations_browser_query_value(&item.record_id)
            ),
            "location_context",
            operations_command_center_related_visibility(user, "locations"),
        );
    }
    records.sort_by(|left, right| {
        operations_command_center_related_group_order(&left.group)
            .cmp(&operations_command_center_related_group_order(&right.group))
            .then_with(|| left.record_type.cmp(&right.record_type))
            .then_with(|| left.record_id.cmp(&right.record_id))
    });
    records.dedup_by(|left, right| {
        left.group == right.group
            && left.record_type == right.record_type
            && left.record_id == right.record_id
    });
    records
}

fn operations_command_center_permitted_actions_for_item(
    item: &OperationsCommandCenterItem,
    user: &AuthUser,
) -> Vec<OperationsCommandCenterPermittedAction> {
    let mut actions = Vec::new();
    push_operations_command_center_action(
        &mut actions,
        "open_view",
        "Open view",
        "allowed",
        "GET",
        &item.source_route,
        "browser",
        "Open the selected source record.",
    );
    if can_assign_operations_command_center_owner(user) {
        push_operations_command_center_action(
            &mut actions,
            "assign_owner",
            "Assign owner",
            "allowed",
            "POST",
            "POST /api/operations/command-center/:item_id/assign-owner",
            "api",
            "Owner assignment is available.",
        );
    }
    if can_mark_operations_command_center_reviewed(user) {
        let (state, reason) = if operations_command_center_review_is_blocked(item) {
            (
                "disabled",
                "This source module requires review in its owning workspace.",
            )
        } else if item.review_state == "reviewed" {
            ("disabled", "This row is already marked reviewed.")
        } else if item.review_source_hash.trim().is_empty() {
            (
                "disabled",
                "Refresh the selected row before marking it reviewed.",
            )
        } else {
            ("allowed", "Mark-reviewed is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "mark_reviewed",
            "Mark reviewed",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/mark-reviewed",
            "api",
            reason,
        );
    }
    if can_escalate_operations_command_center_item(user) {
        let (state, reason) = if item.escalation_state == "escalated" {
            ("disabled", "This row is already escalated.")
        } else {
            ("allowed", "Escalation is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "escalate",
            "Escalate",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/escalate",
            "api",
            reason,
        );
    }
    if can_snooze_operations_command_center_item(user) {
        let (state, reason) = if operations_command_center_snooze_is_blocked(item) {
            (
                "disabled",
                "This row must stay active because severity, priority, or policy blocks snooze.",
            )
        } else if item.snooze_state == "snoozed" {
            ("disabled", "This row is already snoozed.")
        } else {
            ("allowed", "Snooze is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "snooze",
            "Snooze",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/snooze",
            "api",
            reason,
        );
    }
    if can_request_update_operations_command_center_item(user) {
        let (state, reason) = if item.update_request_state == "requested" {
            (
                "disabled",
                "An update request is already active for this row.",
            )
        } else {
            ("allowed", "Request-update is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "request_update",
            "Request update",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/request-update",
            "api",
            reason,
        );
    }
    if can_resolve_operations_command_center_exception(user) {
        let (state, reason) = if item.resolution_state == "resolved" {
            ("disabled", "This row is already resolved.")
        } else if operations_command_center_resolution_blockers_open(item) {
            (
                "disabled",
                "Resolve open blockers before resolving this exception.",
            )
        } else {
            ("allowed", "Resolve exception is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "resolve_exception",
            "Resolve exception",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/resolve-exception",
            "api",
            reason,
        );
    }
    if can_retry_operations_command_center_handoff(user) {
        let blocked_reason = operations_command_center_handoff_retry_blocked_reason(item)
            .or_else(|| operations_command_center_handoff_retry_skipped_reason(item));
        let (state, reason) = if let Some(reason) = blocked_reason.as_deref() {
            ("disabled", reason)
        } else {
            ("allowed", "Retry handoff is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "retry_handoff",
            "Retry handoff",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/retry-handoff",
            "api",
            reason,
        );
    }
    if can_create_operations_command_center_linked_task(user) {
        let (state, reason) = if item
            .linked_task_id
            .as_deref()
            .is_some_and(|task_id| !task_id.trim().is_empty())
            && item.linked_task_state != "closed"
        {
            (
                "disabled",
                "An open linked task already exists for this row.",
            )
        } else {
            ("allowed", "Create linked task is available.")
        };
        push_operations_command_center_action(
            &mut actions,
            "create_linked_task",
            "Create task",
            state,
            "POST",
            "POST /api/operations/command-center/:item_id/create-linked-task",
            "api",
            reason,
        );
    }
    actions
}

fn push_operations_command_center_action(
    actions: &mut Vec<OperationsCommandCenterPermittedAction>,
    action_key: &str,
    label: &str,
    state: &str,
    method: &str,
    route: &str,
    route_kind: &str,
    reason: &str,
) {
    actions.push(OperationsCommandCenterPermittedAction {
        action_key: action_key.to_string(),
        label: label.to_string(),
        state: state.to_string(),
        method: method.to_string(),
        route: route.to_string(),
        route_kind: route_kind.to_string(),
        reason: reason.to_string(),
    });
}

fn operations_command_center_related_contexts(
    item: &OperationsCommandCenterItem,
) -> Vec<(&'static str, String, String, &'static str)> {
    let record_id = item.record_id.trim();
    match item.module.as_str() {
        "loads" => vec![
            (
                "tracking",
                "Tracking timeline".to_string(),
                format!(
                    "/tracking?load_id={}",
                    operations_browser_query_value(record_id)
                ),
                "tracking_context",
            ),
            (
                "document",
                "Load documents".to_string(),
                format!(
                    "/documents?source_record={}",
                    operations_browser_query_value(record_id)
                ),
                "document_context",
            ),
            (
                "tender",
                "EDI tenders".to_string(),
                format!("/edi?load_id={}", operations_browser_query_value(record_id)),
                "tender_context",
            ),
            (
                "load_board",
                "Load board postings".to_string(),
                format!(
                    "/load-boards?load_id={}",
                    operations_browser_query_value(record_id)
                ),
                "load_board_context",
            ),
        ],
        "ltl_orders" => vec![
            (
                "document",
                "LTL documents".to_string(),
                format!(
                    "/documents?source_record={}",
                    operations_browser_query_value(record_id)
                ),
                "document_context",
            ),
            (
                "tracking",
                "LTL tracking".to_string(),
                format!(
                    "/tracking?ltl_order_id={}",
                    operations_browser_query_value(record_id)
                ),
                "tracking_context",
            ),
        ],
        "tracking" => vec![(
            "document",
            "Tracking documents".to_string(),
            format!(
                "/documents?source_record={}",
                operations_browser_query_value(record_id)
            ),
            "document_context",
        )],
        "documents" => vec![(
            "tracking",
            "Source tracking".to_string(),
            format!(
                "/tracking?source_record={}",
                operations_browser_query_value(record_id)
            ),
            "tracking_context",
        )],
        "load_boards" => vec![(
            "load",
            "Source load".to_string(),
            format!("/loads/{}", operations_browser_query_value(record_id)),
            "load_context",
        )],
        "edi_tenders" => vec![(
            "load",
            "Tender load".to_string(),
            format!("/loads/{}", operations_browser_query_value(record_id)),
            "load_context",
        )],
        _ => Vec::new(),
    }
}

fn push_operations_command_center_related_record(
    records: &mut Vec<OperationsCommandCenterRelatedRecord>,
    record_type: &str,
    record_id: &str,
    label: &str,
    browser_route: &str,
    source: &str,
    visibility: &str,
) {
    if !matches!(visibility, "visible" | "redacted") {
        return;
    }
    let group = operations_command_center_related_group(record_type).to_string();
    let (record_id, label, browser_route) = if visibility == "redacted" {
        (
            "restricted".to_string(),
            "Restricted".to_string(),
            String::new(),
        )
    } else {
        (
            record_id.trim().to_string(),
            label.trim().to_string(),
            operations_command_center_related_browser_route(record_type, record_id, browser_route),
        )
    };
    records.push(OperationsCommandCenterRelatedRecord {
        group,
        record_type: record_type.to_string(),
        record_id,
        label,
        browser_route,
        source: source.to_string(),
        visibility: visibility.to_string(),
    });
}

fn operations_command_center_related_group_order(group: &str) -> usize {
    match group {
        "Loads" => 0,
        "Tasks" => 1,
        "Tracking" => 2,
        "Documents" => 3,
        "EDI / Tenders" => 4,
        "Load Boards" => 5,
        "LTL Orders" => 6,
        "Customers" => 7,
        "Carriers" => 8,
        "Shippers" => 9,
        "Assets" => 10,
        "Locations" => 11,
        _ => 99,
    }
}

fn operations_command_center_related_group(record_type: &str) -> &'static str {
    match record_type {
        "load" => "Loads",
        "task" => "Tasks",
        "tracking" => "Tracking",
        "document" => "Documents",
        "tender" => "EDI / Tenders",
        "load_board" => "Load Boards",
        "ltl_order" => "LTL Orders",
        "customer" => "Customers",
        "carrier" => "Carriers",
        "shipper" => "Shippers",
        "asset" => "Assets",
        "location" => "Locations",
        _ => "Other",
    }
}

fn operations_command_center_related_module_for_type(record_type: &str) -> &'static str {
    match record_type {
        "load" => "loads",
        "task" => "tasks",
        "tracking" => "tracking",
        "document" => "documents",
        "tender" => "edi_tenders",
        "load_board" => "load_boards",
        "ltl_order" => "ltl_orders",
        "customer" => "customers",
        "carrier" => "carriers",
        "shipper" => "shippers",
        "asset" => "assets",
        "location" => "locations",
        _ => "source_record",
    }
}

fn operations_command_center_related_default_route(record_type: &str, record_id: &str) -> String {
    let record_id = operations_browser_query_value(record_id);
    match record_type {
        "load" => format!("/loads/{record_id}"),
        "task" => format!("/tasks/{record_id}"),
        "tracking" => format!("/tracking?record_id={record_id}"),
        "document" => format!("/documents/{record_id}"),
        "tender" => format!("/edi?record_id={record_id}"),
        "load_board" => format!("/load-boards?record_id={record_id}"),
        "ltl_order" => format!("/ltl-orders/{record_id}"),
        "customer" => format!("/customers?search={record_id}"),
        "carrier" => format!("/carriers?search={record_id}"),
        "shipper" => format!("/shippers?search={record_id}"),
        "asset" => format!("/assets?selected_id={record_id}"),
        "location" => format!("/locations?source_record={record_id}"),
        _ => "/operations".to_string(),
    }
}

fn operations_command_center_related_browser_route(
    record_type: &str,
    record_id: &str,
    browser_route: &str,
) -> String {
    let route = browser_route.trim();
    if route.starts_with('/') && !route.starts_with("/api/") {
        route.to_string()
    } else {
        operations_command_center_related_default_route(record_type, record_id)
    }
}

fn operations_command_center_related_source_type(module: &str) -> &'static str {
    match module {
        "loads" => "load",
        "tasks" => "task",
        "documents" => "document",
        "tracking" => "tracking",
        "edi_tenders" => "tender",
        "ltl_orders" => "ltl_order",
        "load_boards" => "load_board",
        "customers" => "customer",
        "carriers" => "carrier",
        "shippers" => "shipper",
        "assets" => "asset",
        "locations" => "location",
        _ => "source_record",
    }
}

fn operations_command_center_related_visibility(user: &AuthUser, module: &str) -> &'static str {
    let can_open = match module {
        "loads" => has_permission(user, "loads.read"),
        "tasks" => has_permission(user, "tasks.read"),
        "documents" => has_permission(user, "documents.read"),
        "tracking" => has_permission(user, "tracking.read"),
        "edi_tenders" => has_permission(user, "edi.read"),
        "ltl_orders" => has_permission(user, "ltl.orders.view"),
        "customers" => has_permission(user, "customers.read"),
        "carriers" => has_permission(user, "carriers.read"),
        "locations" => has_permission(user, "locations.read"),
        "load_boards" => has_permission(user, "load_boards.read"),
        "shippers" => has_permission(user, "shippers.read"),
        "assets" => has_permission(user, "assets.read"),
        _ => has_permission(user, SEARCH_READ),
    } || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin");
    if can_open {
        "visible"
    } else if has_permission(user, SEARCH_READ) {
        "redacted"
    } else {
        "hidden"
    }
}

fn operations_browser_query_value(value: &str) -> String {
    value
        .trim()
        .replace('%', "%25")
        .replace(' ', "%20")
        .replace('&', "%26")
        .replace('?', "%3F")
        .replace('#', "%23")
        .replace('/', "%2F")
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

async fn operations_data_quality_from_db(
    db: &PgPool,
    company_name: &str,
    query: OperationsDataQualityQuery,
) -> Result<OperationsDataQualityResponse, sqlx::Error> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = query.cursor.unwrap_or(0).max(0);
    let module = normalize_optional_filter(query.module.as_deref());
    let issue_type = normalize_optional_filter(query.issue_type.as_deref());
    let status = normalize_optional_filter(query.status.as_deref());
    let owner = normalize_optional_filter(query.owner.as_deref());
    let fetch_limit = (limit + cursor + 100).clamp(100, 300);

    let mut rows = Vec::new();
    rows.extend(load_work_items(db, company_name, fetch_limit).await?);
    rows.extend(task_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tender_work_items(db, company_name, fetch_limit).await?);
    rows.extend(tracking_work_items(db, company_name, fetch_limit).await?);
    rows.extend(document_work_items(db, company_name, fetch_limit).await?);
    rows.extend(loadboard_work_items(db, company_name, fetch_limit).await?);
    rows.extend(ltl_work_items(db, company_name, fetch_limit).await?);
    let sla_rules = operations_sla_rules_from_db(db, company_name).await?;
    let correction_statuses = operations_data_quality_corrections_from_db(db, company_name).await?;

    let items = rows
        .into_iter()
        .map(|row| {
            let mut item = OperationsCommandCenterItem::from(row);
            apply_operations_ownership_with_sla_rules(&mut item, &sla_rules);
            item
        })
        .collect::<Vec<_>>();

    let mut issues =
        operations_detect_data_quality_issues(&items, Utc::now(), &correction_statuses)
            .into_iter()
            .filter(|issue| {
                module
                    .as_deref()
                    .map_or(true, |module| issue.module == module)
            })
            .filter(|issue| {
                issue_type
                    .as_deref()
                    .map_or(true, |issue_type| issue.issue_type == issue_type)
            })
            .filter(|issue| {
                status
                    .as_deref()
                    .map_or(true, |status| issue.correction_status == status)
            })
            .filter(|issue| {
                owner.as_deref().map_or(true, |owner| {
                    issue.owner.to_ascii_lowercase().contains(owner)
                })
            })
            .collect::<Vec<_>>();

    issues.sort_by(|left, right| {
        severity_rank(&left.severity)
            .cmp(&severity_rank(&right.severity))
            .then_with(|| left.module.cmp(&right.module))
            .then_with(|| left.record_id.cmp(&right.record_id))
            .then_with(|| left.issue_type.cmp(&right.issue_type))
    });

    let total = issues.len() as i64;
    let start = cursor.min(total) as usize;
    let end = (start + limit as usize).min(issues.len());
    let page = issues[start..end].to_vec();
    let next_cursor = (end < issues.len()).then_some(end as i64);

    Ok(OperationsDataQualityResponse {
        route: "GET /api/operations/data-quality",
        issues: page,
        next_cursor,
    })
}

async fn operations_data_quality_corrections_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<OperationsDataQualityCorrectionStatus>, sqlx::Error> {
    let rows = sqlx::query_as::<_, OperationsDataQualityCorrectionRecord>(
        r#"
        select issue_id, status, owner, reason, updated_at
        from operations_data_quality_corrections
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| OperationsDataQualityCorrectionStatus {
            issue_id: row.issue_id,
            status: row.status,
            owner: row.owner,
            reason: row.reason,
            updated_at: row.updated_at,
        })
        .collect())
}

async fn upsert_operations_data_quality_correction(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    issue_id: &str,
    payload: OperationsDataQualityCorrectionRequest,
) -> Result<OperationsDataQualityCorrectionStatus, sqlx::Error> {
    let status = normalize_data_quality_correction_status(&payload.status);
    let owner = payload
        .owner
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Data quality queue")
        .to_string();
    let reason = payload.reason.trim().to_string();
    let record = sqlx::query_as::<_, OperationsDataQualityCorrectionRecord>(
        r#"
        insert into operations_data_quality_corrections (
            company_name, issue_id, status, owner, reason, updated_by, updated_by_email,
            correlation_id, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, now(), now())
        on conflict (company_name, issue_id)
        do update set
            status = excluded.status,
            owner = excluded.owner,
            reason = excluded.reason,
            updated_by = excluded.updated_by,
            updated_by_email = excluded.updated_by_email,
            correlation_id = excluded.correlation_id,
            updated_at = now()
        returning issue_id, status, owner, reason, updated_at
        "#,
    )
    .bind(company_name)
    .bind(issue_id)
    .bind(&status)
    .bind(&owner)
    .bind(&reason)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .fetch_one(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "operations_data_quality_correction_status",
        "POST /api/operations/data-quality/:issue_id/correction",
        "data_quality_issue",
        issue_id,
        None,
        Some(serde_json::json!({
            "status": record.status,
            "owner": record.owner,
            "reason": record.reason
        })),
        Some(record.reason.as_str()),
    )
    .await?;

    Ok(OperationsDataQualityCorrectionStatus {
        issue_id: record.issue_id,
        status: record.status,
        owner: record.owner,
        reason: record.reason,
        updated_at: record.updated_at,
    })
}

async fn operations_export_response_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsExportRequest,
) -> Result<OperationsExportResponse, sqlx::Error> {
    let dataset = normalize_operations_export_dataset(&payload.dataset);
    let format = normalize_operations_export_format(&payload.format);
    let limit = operations_export_limit(payload.limit);
    let can_view_restricted = can_view_operations_export_restricted_fields(user);
    let rows = operations_export_rows_from_db(
        db,
        company_name,
        user,
        &dataset,
        &payload.filters,
        limit,
        can_view_restricted,
    )
    .await?;

    let filter_metadata = operations_export_filter_metadata(&payload, limit);
    let redaction_state = if can_view_restricted {
        "visible".to_string()
    } else {
        "redacted".to_string()
    };
    let redaction_profile = operations_export_redaction_profile(can_view_restricted);
    let retention_class = OPERATIONS_EXPORT_RETENTION_CLASS.to_string();
    let download_expires_at =
        Utc::now() + chrono::Duration::hours(OPERATIONS_EXPORT_DOWNLOAD_TTL_HOURS);
    let export_id = record_operations_export_event(
        db,
        company_name,
        user,
        headers,
        &dataset,
        &format,
        rows.len(),
        &filter_metadata,
        &payload.selected_record_ids,
        &redaction_state,
        &redaction_profile,
        &retention_class,
        download_expires_at,
        &payload.reason,
    )
    .await?;
    let file_metadata = operations_export_file_metadata(&dataset, &format, &export_id);

    Ok(OperationsExportResponse {
        route: "POST /api/operations/exports",
        download_url: format!("/api/operations/exports/{export_id}/download"),
        export_id,
        dataset,
        format,
        row_count: rows.len(),
        limit,
        redaction_state,
        redaction_profile,
        retention_class,
        download_expires_at,
        filename: file_metadata.filename,
        content_type: file_metadata.content_type.to_string(),
        filter_metadata,
        rows,
    })
}

async fn operations_export_download_response_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    export_id: uuid::Uuid,
) -> Result<Option<Response>, sqlx::Error> {
    let Some(record) = sqlx::query_as::<_, OperationsExportDownloadRecord>(
        r#"
        select id as export_id, dataset, format, filters, redaction_profile, retention_class,
               download_expires_at
        from operations_export_events
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(export_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };

    if record.download_expires_at < Utc::now() {
        return Ok(Some(operations_error(
            StatusCode::GONE,
            "operations_export_download_expired",
        )));
    }

    let filters = operations_export_filters_from_metadata(&record.filters);
    let limit = operations_export_limit(operations_export_limit_from_metadata(&record.filters));
    let can_view_restricted = can_view_operations_export_restricted_fields(user)
        && record.redaction_profile == OPERATIONS_EXPORT_FULL_REDACTION_PROFILE;
    let rows = operations_export_rows_from_db(
        db,
        company_name,
        user,
        &record.dataset,
        &filters,
        limit,
        can_view_restricted,
    )
    .await?;
    let redaction_state = if can_view_restricted {
        "visible".to_string()
    } else {
        "redacted".to_string()
    };
    let file_metadata = operations_export_file_metadata(
        &record.dataset,
        &record.format,
        &record.export_id.to_string(),
    );
    let response = OperationsExportResponse {
        route: "POST /api/operations/exports",
        export_id: record.export_id.to_string(),
        dataset: record.dataset,
        format: normalize_operations_export_format(&record.format),
        row_count: rows.len(),
        limit,
        redaction_state,
        redaction_profile: record.redaction_profile,
        retention_class: record.retention_class,
        download_expires_at: record.download_expires_at,
        download_url: format!("/api/operations/exports/{}/download", record.export_id),
        filename: file_metadata.filename,
        content_type: file_metadata.content_type.to_string(),
        filter_metadata: record.filters,
        rows,
    };

    Ok(Some(operations_export_download_response(&response)))
}

async fn operations_export_rows_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    dataset: &str,
    filters: &serde_json::Value,
    limit: i64,
    can_view_restricted: bool,
) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows = match dataset {
        "command_center" => {
            let query = operations_export_command_center_query(filters, limit);
            let response = operations_command_center_from_db(db, company_name, user, query).await?;
            operations_export_command_center_rows(&response.queue, can_view_restricted, limit)
        }
        "exceptions" => {
            let query = operations_export_exception_query(filters, limit);
            let response =
                operations_exceptions_from_db(db, company_name, query, can_view_restricted).await?;
            operations_export_exception_rows(&response.exceptions, can_view_restricted, limit)
        }
        "data_quality" => {
            let query = operations_export_data_quality_query(filters, limit);
            let response = operations_data_quality_from_db(db, company_name, query).await?;
            operations_export_data_quality_rows(&response.issues, limit)
        }
        _ => Vec::new(),
    };
    Ok(rows)
}

async fn operations_export_recent_count(
    db: &PgPool,
    company_name: &str,
    user_id: uuid::Uuid,
) -> Result<i64, sqlx::Error> {
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from operations_export_events
        where company_name = $1
          and user_id = $2
          and created_at >= now() - interval '1 hour'
        "#,
    )
    .bind(company_name)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    Ok(count)
}

async fn record_operations_export_event(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    dataset: &str,
    format: &str,
    row_count: usize,
    filter_metadata: &serde_json::Value,
    selected_record_ids: &[String],
    redaction_state: &str,
    redaction_profile: &str,
    retention_class: &str,
    download_expires_at: DateTime<Utc>,
    reason: &str,
) -> Result<String, sqlx::Error> {
    let selected_records = operations_export_selected_records_metadata(selected_record_ids);
    let export_id: uuid::Uuid = sqlx::query_scalar(
        r#"
        insert into operations_export_events (
            company_name, user_id, user_email, dataset, format, row_count,
            filters, selected_records, redaction_state, redaction_profile, retention_class,
            download_expires_at, reason, correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7::jsonb, $8::jsonb, $9, $10, $11, $12, $13, $14, now())
        returning id
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(&user.email)
    .bind(dataset)
    .bind(format)
    .bind(row_count as i32)
    .bind(filter_metadata)
    .bind(&selected_records)
    .bind(redaction_state)
    .bind(redaction_profile)
    .bind(retention_class)
    .bind(download_expires_at)
    .bind(reason.trim())
    .bind(correlation_id(headers))
    .fetch_one(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "operations_export_create",
        "POST /api/operations/exports",
        "operations_export",
        &export_id.to_string(),
        None,
        Some(serde_json::json!({
            "dataset": dataset,
            "format": format,
            "row_count": row_count,
            "redaction_state": redaction_state,
            "redaction_profile": redaction_profile,
            "retention_class": retention_class,
            "download_expires_at": download_expires_at,
            "filters": filter_metadata,
            "selected_records": selected_records
        })),
        Some(reason),
    )
    .await?;

    Ok(export_id.to_string())
}

async fn upsert_operations_legal_hold(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsLegalHoldRequest,
) -> Result<OperationsLegalHoldResponse, sqlx::Error> {
    let record_type = normalize_operations_retention_record_type(&payload.record_type);
    let record_id = payload.record_id.trim().to_string();
    let hold_state = normalize_operations_legal_hold_state(&payload.hold_state);
    let hold_type = normalize_operations_legal_hold_type(&payload.hold_type);
    let reason = payload.reason.trim().to_string();
    let release_reason = payload
        .release_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string);

    let hold_id: uuid::Uuid = sqlx::query_scalar(
        r#"
        insert into operations_legal_holds (
            company_name, record_type, record_id, hold_state, hold_type, reason,
            release_reason, updated_by, updated_by_email, correlation_id, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now(), now())
        on conflict (company_name, record_type, record_id, hold_type)
        do update set
            hold_state = excluded.hold_state,
            reason = excluded.reason,
            release_reason = excluded.release_reason,
            updated_by = excluded.updated_by,
            updated_by_email = excluded.updated_by_email,
            correlation_id = excluded.correlation_id,
            updated_at = now()
        returning id
        "#,
    )
    .bind(company_name)
    .bind(&record_type)
    .bind(&record_id)
    .bind(&hold_state)
    .bind(&hold_type)
    .bind(&reason)
    .bind(&release_reason)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .fetch_one(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "operations_legal_hold_update",
        "POST /api/operations/legal-holds",
        "legal_hold",
        &hold_id.to_string(),
        None,
        Some(serde_json::json!({
            "record_type": record_type,
            "record_id": record_id,
            "hold_state": hold_state,
            "hold_type": hold_type,
            "release_reason": release_reason
        })),
        Some(&reason),
    )
    .await?;

    Ok(OperationsLegalHoldResponse {
        route: "POST /api/operations/legal-holds",
        hold_id: hold_id.to_string(),
        record_type,
        record_id,
        hold_state,
        hold_type,
    })
}

async fn operations_activity_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: OperationsActivityQuery,
) -> Result<OperationsActivityResponse, sqlx::Error> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = query.cursor.unwrap_or(0).max(0);
    let module = normalize_optional_filter(query.module.as_deref());
    let record_type = normalize_activity_record_type_filter(query.record_type.as_deref());
    let record_id = normalize_optional_filter(query.record_id.as_deref());
    let search = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| value.len() >= 2)
        .map(|value| format!("%{}%", escape_like(value)));

    let rows = sqlx::query_as::<_, OperationsActivityEventRow>(
        r#"
        select
            id,
            module,
            event_type,
            actor_email as actor,
            route,
            source_route,
            record_type,
            record_id,
            title,
            message,
            occurred_at,
            correlation_id,
            restricted_payload
        from operations_activity_events
        where company_name = $1
          and ($2::text is null or module = $2)
          and ($3::text is null or record_type = $3)
          and ($4::text is null or record_id = $4)
          and (
              $5::text is null
              or title ilike $5 escape '\'
              or message ilike $5 escape '\'
              or actor_email ilike $5 escape '\'
              or record_id ilike $5 escape '\'
              or event_type ilike $5 escape '\'
          )
        order by occurred_at desc, id asc
        limit $6
        offset $7
        "#,
    )
    .bind(company_name)
    .bind(module.as_deref())
    .bind(record_type.as_deref())
    .bind(record_id.as_deref())
    .bind(search.as_deref())
    .bind(limit + 1)
    .bind(cursor)
    .fetch_all(db)
    .await?;

    let can_view_restricted = can_view_operations_activity_restricted_payload(user);
    let mut activity: Vec<OperationsActivityEvent> = rows
        .into_iter()
        .map(OperationsActivityEvent::from)
        .map(|event| permission_filter_operations_activity_event(event, can_view_restricted))
        .collect();
    sort_operations_activity_events(&mut activity);

    let next_cursor = if activity.len() > limit as usize {
        activity.truncate(limit as usize);
        Some(cursor + limit)
    } else {
        None
    };

    Ok(OperationsActivityResponse {
        route: "GET /api/operations/activity",
        activity,
        next_cursor,
    })
}

async fn operations_audit_events_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: OperationsAuditQuery,
) -> Result<OperationsAuditResponse, sqlx::Error> {
    let filters = normalize_operations_audit_filters(
        query,
        can_view_operations_audit_restricted_values(user),
    );
    let cursor = filters.cursor.unwrap_or(0).max(0);

    let rows = sqlx::query_as::<_, OperationsAuditEventRow>(
        r#"
        select
            id,
            actor_email as actor,
            operation,
            route,
            record_type,
            record_id,
            old_values,
            new_values,
            reason,
            correlation_id,
            created_at as occurred_at
        from operations_audit_events
        where company_name = $1
          and ($2::text is null or record_type = $2)
          and ($3::text is null or record_id = $3)
          and ($4::text is null or route = $4)
        order by created_at desc, id asc
        limit $5
        offset $6
        "#,
    )
    .bind(company_name)
    .bind(filters.record_type.as_deref())
    .bind(filters.record_id.as_deref())
    .bind(filters.route.as_deref())
    .bind(filters.limit + 1)
    .bind(cursor)
    .fetch_all(db)
    .await?;

    let mut audit = rows
        .into_iter()
        .map(OperationsAuditEvent::from)
        .map(|event| permission_filter_operations_audit_event(event, filters.include_restricted))
        .collect::<Vec<_>>();
    sort_operations_audit_events(&mut audit);

    let next_cursor = if audit.len() > filters.limit as usize {
        audit.truncate(filters.limit as usize);
        Some(cursor + filters.limit)
    } else {
        None
    };

    Ok(OperationsAuditResponse {
        route: "GET /api/operations/audit",
        audit,
        next_cursor,
    })
}

async fn operations_handoffs_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: OperationsHandoffQuery,
) -> Result<OperationsHandoffResponse, sqlx::Error> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = query.cursor.unwrap_or(0).max(0);
    let owner = normalize_optional_filter(query.owner.as_deref());
    let record_type = normalize_optional_filter(query.record_type.as_deref())
        .map(|value| normalize_handoff_record_type(&value));
    let record_id = normalize_optional_filter(query.record_id.as_deref());

    let rows = sqlx::query_as::<_, OperationsHandoffRecord>(
        r#"
        select distinct
            h.id,
            h.shift_name,
            h.from_owner,
            h.to_owner,
            h.note,
            h.unresolved_blockers,
            h.next_actions,
            h.created_by_email,
            h.created_at
        from operations_handoffs h
        left join operations_handoff_related_records rr
          on rr.company_name = h.company_name
         and rr.handoff_id = h.id
        where h.company_name = $1
          and ($2::text is null or h.from_owner ilike $2 or h.to_owner ilike $2)
          and ($3::text is null or rr.record_type = $3)
          and ($4::text is null or rr.record_id = $4)
        order by h.created_at desc, h.id asc
        limit $5
        offset $6
        "#,
    )
    .bind(company_name)
    .bind(
        owner
            .as_deref()
            .map(|value| format!("%{}%", escape_like(value))),
    )
    .bind(record_type.as_deref())
    .bind(record_id.as_deref())
    .bind(limit + 1)
    .bind(cursor)
    .fetch_all(db)
    .await?;

    let include_restricted = query.include_restricted.unwrap_or(false)
        && can_view_operations_handoff_restricted_notes(user);
    let mut handoffs = Vec::new();
    for row in rows {
        let related_records = operations_handoff_related_records(db, company_name, row.id).await?;
        handoffs.push(permission_filter_operations_handoff(
            operations_handoff_from_record(row, related_records),
            include_restricted,
        ));
    }

    let next_cursor = if handoffs.len() > limit as usize {
        handoffs.truncate(limit as usize);
        Some(cursor + limit)
    } else {
        None
    };

    Ok(OperationsHandoffResponse {
        route: "GET /api/operations/handoffs",
        handoffs,
        next_cursor,
    })
}

async fn create_operations_handoff_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsHandoffMutationRequest,
) -> Result<OperationsHandoff, sqlx::Error> {
    let blockers = clean_handoff_text_list(&payload.unresolved_blockers);
    let next_actions = clean_handoff_text_list(&payload.next_actions);
    let related_records = normalize_handoff_related_records(&payload.related_records);
    let record = sqlx::query_as::<_, OperationsHandoffRecord>(
        r#"
        insert into operations_handoffs (
            company_name, shift_name, from_owner, to_owner, note, unresolved_blockers,
            next_actions, created_by, created_by_email, correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now())
        returning id, shift_name, from_owner, to_owner, note, unresolved_blockers,
                  next_actions, created_by_email, created_at
        "#,
    )
    .bind(company_name)
    .bind(payload.shift_name.trim())
    .bind(payload.from_owner.trim())
    .bind(payload.to_owner.trim())
    .bind(payload.note.trim())
    .bind(&blockers)
    .bind(&next_actions)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .fetch_one(db)
    .await?;

    for related_record in &related_records {
        sqlx::query(
            r#"
            insert into operations_handoff_related_records (
                company_name, handoff_id, record_type, record_id, route, created_at
            )
            values ($1, $2, $3, $4, $5, now())
            "#,
        )
        .bind(company_name)
        .bind(record.id)
        .bind(&related_record.record_type)
        .bind(&related_record.record_id)
        .bind(&related_record.route)
        .execute(db)
        .await?;
    }

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "handoff_create",
        "POST /api/operations/handoffs",
        "handoff",
        &record.id.to_string(),
        None,
        Some(serde_json::json!({
            "shift_name": record.shift_name,
            "from_owner": record.from_owner,
            "to_owner": record.to_owner,
            "unresolved_blocker_count": blockers.len(),
            "next_action_count": next_actions.len(),
            "related_records": related_records
        })),
        Some(payload.reason.trim()),
    )
    .await?;

    Ok(operations_handoff_from_record(record, related_records))
}

async fn operations_handoff_related_records(
    db: &PgPool,
    company_name: &str,
    handoff_id: uuid::Uuid,
) -> Result<Vec<OperationsHandoffRelatedRecord>, sqlx::Error> {
    let rows = sqlx::query_as::<_, OperationsHandoffRelatedRecordRow>(
        r#"
        select record_type, record_id, route
        from operations_handoff_related_records
        where company_name = $1 and handoff_id = $2
        order by record_type asc, record_id asc
        "#,
    )
    .bind(company_name)
    .bind(handoff_id)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| OperationsHandoffRelatedRecord {
            record_type: row.record_type,
            record_id: row.record_id,
            route: row.route,
        })
        .collect())
}

async fn operations_supervisor_reviews_from_db(
    db: &PgPool,
    company_name: &str,
    query: OperationsSupervisorReviewQuery,
) -> Result<OperationsSupervisorReviewResponse, sqlx::Error> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = query.cursor.unwrap_or(0).max(0);
    let review_type = normalize_optional_filter(query.review_type.as_deref())
        .map(|value| normalize_supervisor_review_type(&value));
    let status = normalize_optional_filter(query.status.as_deref())
        .map(|value| normalize_supervisor_review_status(&value));
    let owner = normalize_optional_filter(query.owner.as_deref());
    let severity = normalize_optional_filter(query.severity.as_deref())
        .map(|value| normalize_exception_severity_token(Some(&value)).to_string());

    let rows = sqlx::query_as::<_, OperationsSupervisorReviewRecord>(
        r#"
        select
            id,
            review_type,
            source_module,
            source_route,
            related_record_type,
            related_record_id,
            severity,
            status,
            owner,
            reason,
            requested_action,
            risk_factors,
            decision,
            decision_reason,
            assigned_owner,
            reviewer_email,
            created_by_email,
            created_at,
            decided_at
        from operations_supervisor_reviews
        where company_name = $1
          and ($2::text is null or review_type = $2)
          and ($3::text is null or status = $3)
          and ($4::text is null or owner ilike $4)
          and ($5::text is null or severity = $5)
        order by created_at desc, id asc
        limit $6
        offset $7
        "#,
    )
    .bind(company_name)
    .bind(review_type.as_deref())
    .bind(status.as_deref())
    .bind(
        owner
            .as_deref()
            .map(|value| format!("%{}%", escape_like(value))),
    )
    .bind(severity.as_deref())
    .bind(limit + 1)
    .bind(cursor)
    .fetch_all(db)
    .await?;

    let mut reviews = rows
        .into_iter()
        .map(operations_supervisor_review_from_record)
        .collect::<Vec<_>>();
    let next_cursor = if reviews.len() > limit as usize {
        reviews.truncate(limit as usize);
        Some(cursor + limit)
    } else {
        None
    };

    Ok(OperationsSupervisorReviewResponse {
        route: "GET /api/operations/supervisor-reviews",
        reviews,
        next_cursor,
    })
}

async fn create_operations_supervisor_review_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsSupervisorReviewMutationRequest,
) -> Result<OperationsSupervisorReview, sqlx::Error> {
    let risk_factors = clean_handoff_text_list(&payload.risk_factors);
    let owner = payload
        .owner
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Operations supervisor");
    let record = sqlx::query_as::<_, OperationsSupervisorReviewRecord>(
        r#"
        insert into operations_supervisor_reviews (
            company_name, review_type, source_module, source_route, related_record_type,
            related_record_id, severity, status, owner, reason, requested_action, risk_factors,
            created_by, created_by_email, correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, 'pending', $8, $9, $10, $11, $12, $13, $14, now())
        returning id, review_type, source_module, source_route, related_record_type,
                  related_record_id, severity, status, owner, reason, requested_action,
                  risk_factors, decision, decision_reason, assigned_owner, reviewer_email,
                  created_by_email, created_at, decided_at
        "#,
    )
    .bind(company_name)
    .bind(normalize_supervisor_review_type(&payload.review_type))
    .bind(normalize_operations_module_token(&payload.source_module))
    .bind(payload.source_route.trim())
    .bind(normalize_handoff_record_type(&payload.related_record_type))
    .bind(payload.related_record_id.trim())
    .bind(normalize_exception_severity_token(Some(&payload.severity)))
    .bind(owner)
    .bind(payload.reason.trim())
    .bind(payload.requested_action.trim())
    .bind(&risk_factors)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id(headers))
    .fetch_one(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "supervisor_review_create",
        "POST /api/operations/supervisor-reviews",
        "supervisor_review",
        &record.id.to_string(),
        None,
        Some(serde_json::json!({
            "review_type": record.review_type,
            "source_module": record.source_module,
            "related_record_type": record.related_record_type,
            "related_record_id": record.related_record_id,
            "severity": record.severity,
            "owner": record.owner,
            "risk_factors": record.risk_factors
        })),
        Some(record.reason.as_str()),
    )
    .await?;

    Ok(operations_supervisor_review_from_record(record))
}

async fn decide_operations_supervisor_review_in_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    review_id: uuid::Uuid,
    payload: OperationsSupervisorReviewDecisionRequest,
) -> Result<Option<OperationsSupervisorReview>, sqlx::Error> {
    let action = normalize_supervisor_review_decision(&payload.action);
    let status = match action.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        "request_info" => "info_requested",
        "assign" => "assigned",
        _ => "pending",
    };
    let assigned_owner = payload
        .assigned_owner
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let record = sqlx::query_as::<_, OperationsSupervisorReviewRecord>(
        r#"
        update operations_supervisor_reviews
        set status = $3,
            decision = $4,
            decision_reason = $5,
            assigned_owner = $6,
            owner = coalesce($6, owner),
            reviewer_id = $7,
            reviewer_email = $8,
            decided_at = now(),
            updated_at = now()
        where company_name = $1 and id = $2
        returning id, review_type, source_module, source_route, related_record_type,
                  related_record_id, severity, status, owner, reason, requested_action,
                  risk_factors, decision, decision_reason, assigned_owner, reviewer_email,
                  created_by_email, created_at, decided_at
        "#,
    )
    .bind(company_name)
    .bind(review_id)
    .bind(status)
    .bind(&action)
    .bind(payload.reason.trim())
    .bind(assigned_owner)
    .bind(user.id)
    .bind(&user.email)
    .fetch_optional(db)
    .await?;

    let Some(record) = record else {
        return Ok(None);
    };
    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "operations_supervisor_review_decision",
        "POST /api/operations/supervisor-reviews/:review_id/decision",
        "supervisor_review",
        &record.id.to_string(),
        None,
        Some(serde_json::json!({
            "decision": record.decision,
            "status": record.status,
            "assigned_owner": record.assigned_owner,
            "review_type": record.review_type,
            "related_record_type": record.related_record_type,
            "related_record_id": record.related_record_id
        })),
        Some(payload.reason.trim()),
    )
    .await?;

    Ok(Some(operations_supervisor_review_from_record(record)))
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
        "reopened" => ("open_blocker", "reopened"),
        "assigned" => ("open_blocker", "assigned"),
        "escalated" => ("open_blocker", "escalated"),
        "suppressed" => ("resolved", "suppressed"),
        "closed" => ("resolved", "closed"),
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

async fn operations_exception_lifecycle_context(
    db: &PgPool,
    company_name: &str,
    exception_id: uuid::Uuid,
) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as::<_, (String, String)>(
        r#"
        select status, source_module
        from operations_exceptions
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(exception_id)
    .fetch_optional(db)
    .await
}

async fn operations_reason_codes_response_from_db(
    db: &PgPool,
    company_name: &str,
    query: OperationsReasonCodeQuery,
) -> Result<OperationsReasonCodeResponse, sqlx::Error> {
    let module = normalize_optional_filter(query.module.as_deref());
    let action = normalize_optional_filter(query.action.as_deref());
    let reason_codes = operations_reason_codes_from_db(db, company_name)
        .await?
        .into_iter()
        .filter(|code| {
            module
                .as_deref()
                .map(|module| code.module == module)
                .unwrap_or(true)
        })
        .filter(|code| {
            action
                .as_deref()
                .map(|action| code.action == action)
                .unwrap_or(true)
        })
        .filter(|code| {
            query
                .active
                .map(|active| code.active == active)
                .unwrap_or(true)
        })
        .collect();

    Ok(OperationsReasonCodeResponse {
        route: "GET /api/operations/reason-codes",
        reason_codes,
    })
}

async fn operations_reason_codes_from_db(
    db: &PgPool,
    company_name: &str,
) -> Result<Vec<OperationsReasonCodeConfig>, sqlx::Error> {
    let mut reason_codes = default_operations_reason_codes();
    let rows = sqlx::query_as::<_, OperationsReasonCodeRecord>(
        r#"
        select
            code,
            label,
            module,
            action,
            next_action,
            severity,
            sla_impact,
            true as company_specific,
            approval_state,
            active
        from operations_reason_code_configs
        where company_name = $1
        order by module asc, action asc, code asc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    for row in rows {
        let config = operations_reason_code_config_from_record(row);
        if let Some(existing) = reason_codes.iter_mut().find(|existing| {
            existing.module == config.module
                && existing.action == config.action
                && existing.code == config.code
        }) {
            *existing = config;
        } else {
            reason_codes.push(config);
        }
    }

    reason_codes.sort_by(|left, right| {
        left.module
            .cmp(&right.module)
            .then(left.action.cmp(&right.action))
            .then(left.code.cmp(&right.code))
    });
    Ok(reason_codes)
}

async fn upsert_operations_reason_code(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsReasonCodeMutationRequest,
) -> Result<OperationsReasonCodeConfig, sqlx::Error> {
    let approval_state = normalize_reason_code_approval_state(payload.approval_state.as_deref());
    let active = payload.active.unwrap_or(true);
    let config = OperationsReasonCodeConfig {
        code: normalize_reason_code_token(&payload.code),
        label: payload.label.trim().to_string(),
        module: normalize_operations_module_token(&payload.module),
        action: normalize_reason_code_action(&payload.action),
        next_action: required_string(Some(payload.next_action.clone())),
        severity: normalize_exception_severity_token(Some(&payload.severity)).to_string(),
        sla_impact: normalize_reason_code_sla_impact(&payload.sla_impact),
        company_specific: true,
        approval_state: approval_state.to_string(),
        active,
    };

    sqlx::query(
        r#"
        insert into operations_reason_code_configs (
            company_name, code, label, module, action, next_action, severity, sla_impact,
            approval_state, active, created_by, updated_by, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11, now(), now())
        on conflict (company_name, module, action, code)
        do update set
            label = excluded.label,
            next_action = excluded.next_action,
            severity = excluded.severity,
            sla_impact = excluded.sla_impact,
            approval_state = excluded.approval_state,
            active = excluded.active,
            updated_by = excluded.updated_by,
            updated_at = now()
        "#,
    )
    .bind(company_name)
    .bind(&config.code)
    .bind(&config.label)
    .bind(&config.module)
    .bind(&config.action)
    .bind(&config.next_action)
    .bind(&config.severity)
    .bind(&config.sla_impact)
    .bind(&config.approval_state)
    .bind(config.active)
    .bind(user.id)
    .execute(db)
    .await?;

    let change_reason = required_string(Some(payload.reason));
    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "reason_code_upsert",
        "POST /api/operations/reason-codes",
        "reason_code",
        &format!("{}:{}:{}", config.module, config.action, config.code),
        None,
        Some(serde_json::json!({
            "code": config.code,
            "module": config.module,
            "action": config.action,
            "approval_state": config.approval_state,
            "active": config.active
        })),
        Some(change_reason.as_str()),
    )
    .await?;

    Ok(config)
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

async fn operations_duplicate_active_exception_exists(
    db: &PgPool,
    company_name: &str,
    payload: &OperationsExceptionMutationRequest,
) -> Result<bool, sqlx::Error> {
    let related_record_type = required_string(payload.related_record_type.clone());
    let related_record_id = required_string(payload.related_record_id.clone());
    let reason_code = required_string(payload.reason_code.clone());

    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from operations_exceptions
            where company_name = $1
              and related_record_type = $2
              and related_record_id = $3
              and reason_code = $4
              and status in ('open', 'assigned', 'escalated', 'reopened')
        )
        "#,
    )
    .bind(company_name)
    .bind(related_record_type)
    .bind(related_record_id)
    .bind(reason_code)
    .fetch_one(db)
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
    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        operation,
        operations_exception_audit_route(operation),
        "exception",
        &exception_id.to_string(),
        None,
        Some(serde_json::json!({
            "exception_id": exception_id,
            "operation": operation
        })),
        None,
    )
    .await?;
    Ok(())
}

fn operations_exception_audit_route(operation: &str) -> &'static str {
    match operation {
        "created" => "POST /api/operations/exceptions",
        _ => source_route_for_exception_operation(operation),
    }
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
        "suppressed" => "POST /api/operations/exceptions/:exception_id/suppress",
        "closed" => "POST /api/operations/exceptions/:exception_id/close",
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
            case when l.status in ('exception', 'failed') then 'Review load blocker' else 'Review load status' end as next_action,
            concat_ws(' ', 'load number', l.load_number, 'customer', c.name,
                'reference', (
                    select string_agg(e.event_data::text, ' ')
                    from load_events e
                    where e.load_id = l.id
                )) as search_text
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
            'Work task' as next_action,
            concat_ws(' ', 'task', t.id::text, t.title, t.status, t.priority,
                'owner', u.display_name, u.email, 'reference', t.id::text) as search_text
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
            'Review tender response' as next_action,
            concat_ws(' ', 'tender ID', ct.id::text, 'customer', ct.customer,
                'location', ct.origin, ct.destination, ct.owner, ct.state,
                ct.validation_state, ct.edi_api_state) as search_text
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
            'Review tracking update' as next_action,
            concat_ws(' ', 'load number', l.load_number, 'customer', c.name,
                'driver', e.event_data->>'driver_name', e.event_data->>'driver',
                'carrier', e.event_data->>'carrier', 'location', e.event_data->>'location',
                e.event_data::text) as search_text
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
            'Review document' as next_action,
            concat_ws(' ', 'document ID', d.id::text, d.file_name, d.document_type, d.status) as search_text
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
            'Review load board sync' as next_action,
            concat_ws(' ', 'load number', l.load_number, 'customer', c.name,
                'load board', l.stloads_state, 'reference', (
                    select string_agg(e.event_data::text, ' ')
                    from load_events e
                    where e.load_id = l.id
                )) as search_text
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
            'Review LTL order' as next_action,
            concat_ws(' ', 'load number', l.load_number, 'customer', c.name, 'ltl',
                'reference', (
                    select string_agg(e.event_data::text, ' ')
                    from load_events e
                    where e.load_id = l.id
                )) as search_text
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
        search: normalized_search_query(query.q),
        module: normalized_filter(query.module),
        owner: normalized_filter(query.owner),
        customer: normalized_filter(query.customer),
        carrier: normalized_filter(query.carrier),
        severity: normalized_filter(query.severity),
        due_window: normalized_filter(query.due_window),
        responsible_role: normalized_filter(query.responsible_role),
        assignment_state: normalized_filter(query.assignment_state),
        assignment_source: normalized_filter(query.assignment_source),
        blocked_state: normalized_filter(query.blocked_state),
        snooze_state: normalized_filter(query.snooze_state),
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

fn normalized_search_query(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty())
}

fn operations_search_is_too_broad(filters: &OperationsCommandCenterFilters) -> bool {
    let Some(search) = filters.search.as_deref() else {
        return false;
    };
    if search.chars().count() >= 2 {
        return false;
    }
    filters.module.is_none()
        && filters.owner.is_none()
        && filters.customer.is_none()
        && filters.carrier.is_none()
        && filters.severity.is_none()
        && filters.due_window.is_none()
        && filters.responsible_role.is_none()
        && filters.assignment_state.is_none()
        && filters.assignment_source.is_none()
        && filters.blocked_state.is_none()
        && filters.snooze_state.is_none()
        && filters.unresolved_blockers != Some(true)
}

fn apply_command_center_user_aliases(
    filters: &mut OperationsCommandCenterFilters,
    user: &AuthUser,
) {
    if filters.owner.as_deref() != Some("me") {
        return;
    }

    let owner = user
        .display_name
        .trim()
        .to_lowercase()
        .is_empty()
        .then(|| user.email.trim().to_lowercase())
        .unwrap_or_else(|| user.display_name.trim().to_lowercase());
    filters.owner = (!owner.is_empty()).then_some(owner);
}

fn operations_filter_item(
    item: &OperationsCommandCenterItem,
    filters: &OperationsCommandCenterFilters,
) -> bool {
    operations_search_matches_filter(filters.search.as_deref(), item)
        && filter_matches(filters.module.as_deref(), &item.module)
        && filter_matches(filters.owner.as_deref(), &item.assigned_owner)
        && filter_matches_optional(filters.customer.as_deref(), item.customer.as_deref())
        && filter_matches_optional(filters.carrier.as_deref(), item.carrier.as_deref())
        && filter_matches(filters.severity.as_deref(), &item.severity)
        && due_window_matches(filters.due_window.as_deref(), item.due_time)
        && filter_equals(filters.responsible_role.as_deref(), &item.responsible_role)
        && filter_equals(filters.assignment_state.as_deref(), &item.assignment_state)
        && filter_equals(
            filters.assignment_source.as_deref(),
            &item.assignment_source,
        )
        && filter_equals(filters.blocked_state.as_deref(), &item.blocked_state)
        && filter_equals(filters.snooze_state.as_deref(), &item.snooze_state)
        && filters
            .unresolved_blockers
            .map(|required| !required || item.blocking_state == "blocked")
            .unwrap_or(true)
}

fn operations_search_matches_filter(
    search: Option<&str>,
    item: &OperationsCommandCenterItem,
) -> bool {
    search
        .map(|search| operations_search_matches_item(search, item))
        .unwrap_or(true)
}

fn operations_search_matches_item(query: &str, item: &OperationsCommandCenterItem) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    operations_item_search_haystack(item).contains(&query)
}

fn operations_item_search_haystack(item: &OperationsCommandCenterItem) -> String {
    [
        item.id.as_str(),
        item.module.as_str(),
        item.label.as_str(),
        item.source_route.as_str(),
        item.record_id.as_str(),
        item.title.as_str(),
        item.status.as_str(),
        item.assigned_owner.as_str(),
        item.customer.as_deref().unwrap_or_default(),
        item.carrier.as_deref().unwrap_or_default(),
        item.severity.as_str(),
        item.next_action.as_str(),
        item.search_text.as_str(),
        // Search vocabulary: load number, customer, carrier, driver, PRO, BOL, PO,
        // reference, tender ID, document ID, location.
        "load number customer carrier driver pro bol po reference tender id document id location",
    ]
    .join(" ")
    .to_lowercase()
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

fn permission_filter_operations_command_center_item(
    mut item: OperationsCommandCenterItem,
    contract: &OperationsVisibilityContractResponse,
) -> OperationsCommandCenterItem {
    if !operations_visibility_allows_field(contract, "revenue_impact") {
        item.revenue_impact = "restricted".to_string();
    }
    item
}

fn operations_export_command_center_rows(
    items: &[OperationsCommandCenterItem],
    can_view_restricted: bool,
    limit: i64,
) -> Vec<serde_json::Value> {
    items
        .iter()
        .take(limit.max(0) as usize)
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "module": item.module,
                "label": item.label,
                "source_route": item.source_route,
                "record_id": item.record_id,
                "title": item.title,
                "status": item.status,
                "urgency": item.urgency,
                "sla_risk": item.sla_risk,
                "customer_priority": item.customer_priority,
                "revenue_impact": if can_view_restricted {
                    item.revenue_impact.clone()
                } else {
                    "restricted".to_string()
                },
                "assigned_owner": item.assigned_owner,
                "due_time": item.due_time,
                "blocking_state": item.blocking_state,
                "customer": item.customer,
                "carrier": item.carrier,
                "severity": item.severity,
                "next_action": item.next_action,
                "responsible_role": item.responsible_role,
                "assignment_state": item.assignment_state,
                "assignment_source": item.assignment_source,
                "blocked_state": item.blocked_state,
                "escalation_state": item.escalation_state,
                "sla_timer_kind": item.sla_timer_kind,
                "sla_timer_state": item.sla_timer_state,
                "sla_timer_due_time": item.sla_timer_due_time,
            })
        })
        .collect()
}

fn operations_export_exception_rows(
    exceptions: &[OperationsException],
    can_view_restricted: bool,
    limit: i64,
) -> Vec<serde_json::Value> {
    exceptions
        .iter()
        .take(limit.max(0) as usize)
        .map(|exception| {
            serde_json::json!({
                "id": exception.id,
                "severity": exception.severity,
                "owner": exception.owner,
                "reason_code": exception.reason_code,
                "reason": exception.reason,
                "blocking_status": exception.blocking_status,
                "next_action": exception.next_action,
                "due_time": exception.due_time,
                "source_module": exception.source_module,
                "source_route": exception.source_route,
                "related_records": exception.related_records,
                "responsible_role": exception.responsible_role,
                "assignment_state": exception.assignment_state,
                "blocked_state": exception.blocked_state,
                "audit_trail": if can_view_restricted {
                    serde_json::to_value(&exception.audit_trail).unwrap_or_else(|_| serde_json::json!([]))
                } else {
                    serde_json::json!([])
                },
                "reassignment_history": if can_view_restricted {
                    serde_json::to_value(&exception.reassignment_history).unwrap_or_else(|_| serde_json::json!([]))
                } else {
                    serde_json::json!([])
                },
            })
        })
        .collect()
}

fn operations_export_data_quality_rows(
    issues: &[OperationsDataQualityIssue],
    limit: i64,
) -> Vec<serde_json::Value> {
    issues
        .iter()
        .take(limit.max(0) as usize)
        .map(|issue| serde_json::to_value(issue).unwrap_or_else(|_| serde_json::json!({})))
        .collect()
}

fn permission_filter_operations_activity_event(
    mut event: OperationsActivityEvent,
    can_view_restricted: bool,
) -> OperationsActivityEvent {
    if can_view_restricted {
        event.redaction_state = "visible".to_string();
    } else {
        event.restricted_payload = serde_json::json!({});
        event.redaction_state = "restricted".to_string();
    }
    event
}

fn permission_filter_operations_audit_event(
    mut event: OperationsAuditEvent,
    can_view_restricted: bool,
) -> OperationsAuditEvent {
    if can_view_restricted {
        event.redaction_state = "visible".to_string();
    } else {
        event.old_values = serde_json::json!({});
        event.new_values = serde_json::json!({});
        event.redaction_state = "restricted".to_string();
    }
    event
}

fn operations_visibility_contract_for_user(
    user: &AuthUser,
) -> OperationsVisibilityContractResponse {
    let permissions = user
        .permissions
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    operations_visibility_contract_for_permissions(&permissions)
}

fn operations_visibility_contract_for_permissions(
    permissions: &[&str],
) -> OperationsVisibilityContractResponse {
    let can_view_accounting = permissions.iter().any(|permission| {
        matches!(
            *permission,
            "accounting.read" | "operations.financials.view" | "operations.admin" | "search.admin"
        )
    });
    let can_view_admin = permissions
        .iter()
        .any(|permission| matches!(*permission, "operations.admin" | "search.admin"));

    let customer_visible = vec![
        "load_number",
        "status",
        "customer",
        "origin",
        "destination",
        "pickup_window",
        "delivery_window",
        "next_action",
    ];
    let carrier_visible = vec![
        "load_number",
        "status",
        "origin",
        "destination",
        "equipment_type",
        "pickup_window",
        "delivery_window",
        "next_action",
    ];
    let internal_only = vec![
        "assigned_owner",
        "responsible_role",
        "assignment_state",
        "escalation_state",
        "internal_notes",
        "private_notes",
        "contact_details",
        "precise_coordinates",
    ];
    let accounting_only = vec!["revenue_impact", "margin", "cost_data", "invoice_state"];
    let admin_only = vec!["audit_fields", "override_details", "restricted_payload"];

    let mut allowed_fields = vec![
        "id",
        "module",
        "record_id",
        "source_route",
        "record_type",
        "title",
        "message",
        "event_type",
        "actor",
        "route",
        "correlation_id",
        "occurred_at",
        "load_number",
        "status",
        "customer",
        "carrier",
        "origin",
        "destination",
        "equipment_type",
        "pickup_window",
        "delivery_window",
        "urgency",
        "severity",
        "sla_risk",
        "customer_priority",
        "due_time",
        "blocking_state",
        "next_action",
        "assigned_owner",
        "responsible_role",
        "assignment_state",
        "assignment_source",
        "blocked_state",
        "escalation_state",
        "sla_timer_kind",
        "sla_timer_state",
        "sla_timer_due_time",
        "sla_timer_minutes_remaining",
        "sla_timer_threshold_minutes",
        "sla_timer_business_calendar",
        "sla_timer_customer_rule",
        "sla_timer_reason_code",
    ];

    if can_view_accounting {
        allowed_fields.extend(accounting_only.iter().copied());
    }
    if can_view_admin {
        allowed_fields.extend(admin_only.iter().copied());
        allowed_fields.extend([
            "restricted_payload",
            "audit_trail",
            "reassignment_history",
            "escalation_reason",
            "escalation_reason_code",
            "override_details",
        ]);
    }
    allowed_fields.sort_unstable();
    allowed_fields.dedup();

    let mut denied_fields = [
        internal_only.as_slice(),
        accounting_only.as_slice(),
        admin_only.as_slice(),
    ]
    .concat();
    denied_fields.retain(|field| !allowed_fields.contains(field));
    denied_fields.sort_unstable();
    denied_fields.dedup();

    OperationsVisibilityContractResponse {
        route: "GET /api/operations/visibility-contract",
        surfaces: vec!["tables", "inspectors", "exports", "notifications", "portals"],
        customer_visible,
        carrier_visible,
        internal_only,
        accounting_only,
        admin_only,
        allowed_fields,
        denied_fields,
        redaction_policy:
            "deny by default; expose accounting, audit, private notes, contacts, coordinates, cost data, and overrides only by explicit permission",
    }
}

fn operations_visibility_allows_field(
    contract: &OperationsVisibilityContractResponse,
    field: &str,
) -> bool {
    contract.allowed_fields.contains(&field)
}

fn operations_observability_contract() -> OperationsObservabilityContractResponse {
    OperationsObservabilityContractResponse {
        route: "GET /api/operations/observability",
        routes: operations_critical_route_observability(),
        metrics: operations_observability_metrics(),
        structured_log_fields: operations_structured_log_fields(),
        alerts: operations_observability_alerts(),
        degradation_policy: operations_feature_degradation_policy(&operations_freshness_summary(
            &[],
            Utc::now(),
        )),
        customer_safe_degradation_copy: operations_customer_safe_degradation_copy_contract(),
        redaction_policy:
            "structured logs and metrics must include correlation and route context without private notes, contact details, coordinates, margin, cost data, credentials, or payload bodies",
    }
}

fn operations_customer_safe_degradation_copy_contract(
) -> OperationsCustomerSafeDegradationCopyContract {
    OperationsCustomerSafeDegradationCopyContract {
        route: "GET /api/operations/observability",
        surfaces: vec![
            "ui_error_states",
            "notifications",
            "exports",
            "incident_status_updates",
            "command_center_degradation",
            "post_deploy_smoke",
        ],
        states: operations_customer_safe_degradation_copy_states(),
        prohibited_terms: vec![
            "sql",
            "stack trace",
            "credential",
            "token",
            "raw provider payload",
            "private note",
            "contact detail",
            "precise coordinate",
            "margin",
            "cost data",
            "secret",
            "database url",
            "authorization header",
        ],
        enforcement: vec![
            "use catalog copy for provider outage, stale data, partial failure, retry window, degraded module, and recovered service states",
            "hide implementation details behind support-visible audit and observability records",
            "redact restricted fields before notifications, exports, customer portal responses, and incident updates",
            "block release when UI, notification, export, or incident copy includes a prohibited term",
        ],
    }
}

fn operations_customer_safe_degradation_copy_states() -> Vec<OperationsCustomerSafeDegradationCopy>
{
    vec![
        OperationsCustomerSafeDegradationCopy {
            state: "provider_outage",
            operator_message:
                "A connected service is unavailable. Keep safe review work moving and pause dependent actions.",
            customer_message:
                "Some Operations updates are delayed. Freight records remain protected.",
            notification_message:
                "Operations updates are delayed. Safe review work remains available.",
            export_message:
                "Some update sources were delayed when this export was created.",
            incident_status_template:
                "We are investigating delayed Operations updates. Records remain protected. Next update: {time}.",
            retry_window_copy: "Retry dependent actions after service recovery is confirmed.",
        },
        OperationsCustomerSafeDegradationCopy {
            state: "stale_data",
            operator_message:
                "Visible data may be out of date. Refresh before provider-dependent actions.",
            customer_message:
                "Some update times may lag while Operations refreshes current status.",
            notification_message:
                "Data may be stale. Review visible records before taking action.",
            export_message: "This export may include records awaiting a fresh update.",
            incident_status_template:
                "Operations data is refreshing more slowly than usual. Next update: {time}.",
            retry_window_copy: "Refresh and retry after the next successful update.",
        },
        OperationsCustomerSafeDegradationCopy {
            state: "partial_failure",
            operator_message:
                "Part of Operations is delayed. Unaffected workflows remain available.",
            customer_message:
                "Some updates are delayed while other Operations work continues.",
            notification_message:
                "Partial Operations delay detected. Unaffected workflows remain available.",
            export_message:
                "This export includes available records and marks delayed sections separately.",
            incident_status_template:
                "Part of Operations is delayed while unaffected work continues. Next update: {time}.",
            retry_window_copy: "Retry paused work after the affected section is healthy.",
        },
        OperationsCustomerSafeDegradationCopy {
            state: "retry_window",
            operator_message:
                "Retry is paused until the next safe window. Keep review and audit work available.",
            customer_message:
                "A delayed update is scheduled for the next safe retry window.",
            notification_message: "Retry is paused until the next safe window.",
            export_message:
                "Retry timing was pending when this export was created.",
            incident_status_template:
                "A safe retry window is pending. Current records remain protected. Next update: {time}.",
            retry_window_copy: "Use the next listed retry window or wait for recovery confirmation.",
        },
        OperationsCustomerSafeDegradationCopy {
            state: "degraded_module",
            operator_message:
                "This module is degraded. Safe manual work stays available while dependent actions are paused.",
            customer_message:
                "One Operations area is delayed. The team can still review protected records.",
            notification_message:
                "Module degraded. Safe manual work remains available.",
            export_message:
                "This export marks degraded module sections separately.",
            incident_status_template:
                "One Operations area is delayed. Safe review remains available. Next update: {time}.",
            retry_window_copy: "Retry paused actions after the module returns to normal.",
        },
        OperationsCustomerSafeDegradationCopy {
            state: "recovered_service",
            operator_message:
                "Service has recovered. Refresh records before resuming paused actions.",
            customer_message:
                "Delayed Operations updates have recovered and records are refreshing.",
            notification_message:
                "Operations recovery confirmed. Refresh before resuming paused work.",
            export_message:
                "Service recovery was confirmed before this export was created.",
            incident_status_template:
                "Operations updates have recovered and records are refreshing. Next update: {time}.",
            retry_window_copy: "Refresh records, then resume eligible actions.",
        },
    ]
}

fn operations_observability_metrics() -> Vec<OperationsMetricDefinition> {
    vec![
        OperationsMetricDefinition {
            name: "operations_route_latency_ms",
            kind: "histogram",
            labels: vec!["route", "method", "company_name", "result"],
            description: "Duration for each Operations route from auth through response.",
        },
        OperationsMetricDefinition {
            name: "operations_failed_actions_total",
            kind: "counter",
            labels: vec!["route", "method", "company_name", "error_code"],
            description: "Failed read and mutation attempts returned by Operations routes.",
        },
        OperationsMetricDefinition {
            name: "operations_queue_depth",
            kind: "gauge",
            labels: vec!["company_name", "module", "severity", "owner"],
            description: "Open Operations queue depth by module, severity, and owner.",
        },
        OperationsMetricDefinition {
            name: "operations_stale_records_total",
            kind: "gauge",
            labels: vec!["company_name", "source", "state"],
            description: "Records whose source freshness is stale, degraded, failed, or partial.",
        },
        OperationsMetricDefinition {
            name: "operations_idempotency_retries_total",
            kind: "counter",
            labels: vec!["route", "company_name", "replay_state"],
            description: "Idempotency key replays and retry outcomes for Operations mutations.",
        },
        OperationsMetricDefinition {
            name: "operations_webhook_failures_total",
            kind: "counter",
            labels: vec!["company_name", "module", "provider", "failure_reason"],
            description: "Webhook failure count for Operations-visible provider workflows.",
        },
        OperationsMetricDefinition {
            name: "operations_auth_failures_total",
            kind: "counter",
            labels: vec!["route", "method", "failure_reason"],
            description: "Authentication, authorization, and company-scope failures.",
        },
        OperationsMetricDefinition {
            name: "operations_provider_outage_total",
            kind: "counter",
            labels: vec!["company_name", "provider", "module", "severity"],
            description:
                "Provider outage events affecting load boards, tracking, EDI, or documents.",
        },
    ]
}

fn operations_structured_log_fields() -> Vec<&'static str> {
    vec![
        "correlation_id",
        "route",
        "method",
        "company_name",
        "actor_id",
        "duration_ms",
        "result",
        "error_code",
        "operation",
        "record_type",
        "record_id",
    ]
}

fn operations_critical_route_observability() -> Vec<OperationsObservedRoute> {
    vec![
        operations_observed_read_route(
            "GET",
            "/api/operations/command-center",
            "command_center_read",
            vec![
                "operations_queue_depth",
                "operations_stale_records_total",
                "operations_route_latency_ms",
            ],
            vec![
                "operations_queue_depth_high",
                "operations_stale_records_high",
                "operations_route_latency_high",
            ],
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/exceptions",
            "exceptions_read",
            vec!["operations_queue_depth", "operations_route_latency_ms"],
            vec![
                "operations_queue_depth_high",
                "operations_route_latency_high",
            ],
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions",
            "exception_create",
        ),
        operations_observed_mutation_route(
            "PATCH",
            "/api/operations/exceptions/:exception_id",
            "exception_update",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions/:exception_id/assign",
            "exception_assign",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions/:exception_id/escalate",
            "exception_escalate",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions/:exception_id/resolve",
            "exception_resolve",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions/:exception_id/reopen",
            "exception_reopen",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions/:exception_id/suppress",
            "exception_suppress",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exceptions/:exception_id/close",
            "exception_close",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/preferences",
            "preferences_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route(
            "PUT",
            "/api/operations/preferences",
            "preferences_write",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/saved-views",
            "saved_views_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route(
            "PUT",
            "/api/operations/saved-views",
            "saved_view_upsert",
        ),
        operations_observed_mutation_route(
            "DELETE",
            "/api/operations/saved-views/:view_id",
            "saved_view_delete",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/sla-rules",
            "sla_rules_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route("POST", "/api/operations/sla-rules", "sla_rule_upsert"),
        operations_observed_read_route(
            "GET",
            "/api/operations/reason-codes",
            "reason_codes_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/reason-codes",
            "reason_code_upsert",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/handoffs",
            "handoffs_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route("POST", "/api/operations/handoffs", "handoff_create"),
        operations_observed_read_route(
            "GET",
            "/api/operations/supervisor-reviews",
            "supervisor_reviews_read",
            vec!["operations_queue_depth", "operations_route_latency_ms"],
            vec![
                "operations_queue_depth_high",
                "operations_route_latency_high",
            ],
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/supervisor-reviews",
            "supervisor_review_create",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/supervisor-reviews/:review_id/decision",
            "supervisor_review_decision",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/data-quality",
            "data_quality_read",
            vec!["operations_queue_depth", "operations_route_latency_ms"],
            vec![
                "operations_queue_depth_high",
                "operations_route_latency_high",
            ],
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/data-quality/:issue_id/correction",
            "data_quality_correction",
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/exports",
            "operations_export_create",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/retention-policy",
            "retention_policy_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/legal-holds",
            "legal_hold_update",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/activity",
            "activity_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/visibility-contract",
            "visibility_contract_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/observability",
            "observability_contract_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
        operations_observed_mutation_route(
            "POST",
            "/api/operations/bulk-review",
            "bulk_review_create",
        ),
        operations_observed_read_route(
            "GET",
            "/api/operations/audit",
            "audit_read",
            vec!["operations_route_latency_ms"],
            vec!["operations_route_latency_high"],
        ),
    ]
}

fn operations_observed_read_route(
    method: &'static str,
    path: &'static str,
    operation: &'static str,
    metrics: Vec<&'static str>,
    alerts: Vec<&'static str>,
) -> OperationsObservedRoute {
    let mut route_metrics = vec![
        "operations_auth_failures_total",
        "operations_failed_actions_total",
    ];
    route_metrics.extend(metrics);
    route_metrics.sort_unstable();
    route_metrics.dedup();

    let mut route_alerts = vec![
        "operations_auth_failures_spike",
        "operations_failed_actions_spike",
    ];
    route_alerts.extend(alerts);
    route_alerts.sort_unstable();
    route_alerts.dedup();

    OperationsObservedRoute {
        method,
        path,
        operation,
        metrics: route_metrics,
        alerts: route_alerts,
    }
}

fn operations_observed_mutation_route(
    method: &'static str,
    path: &'static str,
    operation: &'static str,
) -> OperationsObservedRoute {
    operations_observed_read_route(
        method,
        path,
        operation,
        vec![
            "operations_idempotency_retries_total",
            "operations_route_latency_ms",
        ],
        vec![
            "operations_failed_actions_spike",
            "operations_route_latency_high",
        ],
    )
}

fn operations_observability_alerts() -> Vec<OperationsAlertDefinition> {
    vec![
        OperationsAlertDefinition {
            name: "operations_route_latency_high",
            metric: "operations_route_latency_ms",
            owner: "platform_operations",
            severity: "medium",
            threshold: "p95 above 1500ms for 10 minutes by route",
            response_steps: vec![
                "check route latency dashboard",
                "compare database latency and provider latency",
                "open incident if latency affects dispatch workflow",
            ],
        },
        OperationsAlertDefinition {
            name: "operations_failed_actions_spike",
            metric: "operations_failed_actions_total",
            owner: "platform_operations",
            severity: "high",
            threshold: "5xx or mutation failures above baseline for 5 minutes",
            response_steps: vec![
                "inspect structured logs by correlation_id",
                "verify database and auth dependencies",
                "pause risky bulk actions if failures continue",
            ],
        },
        OperationsAlertDefinition {
            name: "operations_queue_depth_high",
            metric: "operations_queue_depth",
            owner: "operations_manager",
            severity: "medium",
            threshold: "critical or unowned queue depth exceeds company SLA",
            response_steps: vec![
                "review command center owner queues",
                "reassign unowned work",
                "escalate overdue blockers",
            ],
        },
        OperationsAlertDefinition {
            name: "operations_stale_records_high",
            metric: "operations_stale_records_total",
            owner: "operations_manager",
            severity: "high",
            threshold: "tracking, load boards, EDI, documents, or dashboard source stale beyond route threshold",
            response_steps: vec![
                "identify stale source",
                "verify provider and database sync health",
                "notify operators when stale data remains usable",
            ],
        },
        OperationsAlertDefinition {
            name: "operations_auth_failures_spike",
            metric: "operations_auth_failures_total",
            owner: "security_operations",
            severity: "high",
            threshold: "auth or company-scope failures exceed baseline for 5 minutes",
            response_steps: vec![
                "review denied route and actor patterns",
                "verify session and permission configuration",
                "investigate suspected cross-company access attempts",
            ],
        },
        OperationsAlertDefinition {
            name: "operations_provider_outage",
            metric: "operations_provider_outage_total",
            owner: "platform_operations",
            severity: "critical",
            threshold: "provider outage affects load boards, tracking, EDI, or documents for 5 minutes",
            response_steps: vec![
                "confirm provider outage scope",
                "switch affected modules to degraded operating mode",
                "publish operator-facing incident update",
            ],
        },
    ]
}

fn can_view_operations_activity_restricted_payload(user: &AuthUser) -> bool {
    has_permission(user, "operations.activity.restricted")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_view_operations_audit_restricted_values(user: &AuthUser) -> bool {
    has_permission(user, "operations.audit.read")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_export_operations_command_center_audit(user: &AuthUser) -> bool {
    has_permission(user, "operations.audit.export")
        || has_permission(user, "operations.audit")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn sort_operations_activity_events(events: &mut [OperationsActivityEvent]) {
    events.sort_by(|left, right| {
        right
            .occurred_at
            .cmp(&left.occurred_at)
            .then_with(|| left.id.cmp(&right.id))
    });
}

fn sort_operations_audit_events(events: &mut [OperationsAuditEvent]) {
    events.sort_by(|left, right| {
        right
            .occurred_at
            .cmp(&left.occurred_at)
            .then_with(|| left.id.cmp(&right.id))
    });
}

fn normalize_operations_audit_filters(
    query: OperationsAuditQuery,
    include_restricted: bool,
) -> OperationsAuditFilters {
    OperationsAuditFilters {
        limit: query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT),
        cursor: query.cursor.map(|cursor| cursor.max(0)),
        record_type: normalize_optional_filter(query.record_type.as_deref()),
        record_id: query
            .record_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        route: query
            .route
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        include_restricted,
    }
}

fn normalize_optional_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
}

fn normalize_activity_record_type_filter(value: Option<&str>) -> Option<String> {
    let value = normalize_optional_filter(value)?;
    OPERATIONS_ACTIVITY_RECORD_TYPES
        .contains(&value.as_str())
        .then_some(value)
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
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

fn filter_equals(filter: Option<&str>, value: &str) -> bool {
    filter
        .map(|filter| value.trim().eq_ignore_ascii_case(filter))
        .unwrap_or(true)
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
            default_view_id: operations_saved_view_preference_id(
                preferences.default_view_id.as_deref(),
            )
            .or_else(|| Some("all_operations-default".to_string())),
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

async fn operations_saved_views_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: OperationsSavedViewsQuery,
) -> Result<OperationsSavedViewsResponse, sqlx::Error> {
    let role = normalized_filter(query.role);
    let include_shared = query.include_shared.unwrap_or(true);
    let rows = sqlx::query_as::<_, OperationsSavedViewRecord>(
        r#"
        select view_id, role, label, scope, module, filters, sort, columns, density, inspector_state
        from operations_saved_views
        where company_name = $1
          and ($2::text is null or role = $2)
          and (
                user_id = $3
                or ($4::boolean and user_id is null)
              )
        order by scope asc, role asc, label asc, updated_at desc, view_id asc
        "#,
    )
    .bind(company_name)
    .bind(role.as_deref())
    .bind(user.id)
    .bind(include_shared)
    .fetch_all(db)
    .await?;

    Ok(OperationsSavedViewsResponse {
        route: "GET /api/operations/saved-views",
        default_views: operations_default_saved_views_for_role(role.as_deref()),
        custom_views: rows.into_iter().map(OperationsSavedView::from).collect(),
        reset_route: "DELETE /api/operations/saved-views/:view_id",
    })
}

async fn upsert_operations_saved_view(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: OperationsSavedViewMutationRequest,
) -> Result<OperationsSavedView, sqlx::Error> {
    let view_id = normalized_required_string(payload.view_id);
    let before = operations_saved_view_by_id(db, company_name, user.id, &view_id).await?;
    let scope = payload.scope.trim().to_ascii_lowercase();
    let user_id = (scope == "user").then_some(user.id);
    let columns = serde_json::to_value(
        payload
            .columns
            .iter()
            .map(|column| column.trim())
            .filter(|column| !column.is_empty())
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| serde_json::json!([]));

    let record = sqlx::query_as::<_, OperationsSavedViewRecord>(
        r#"
        insert into operations_saved_views (
            company_name, user_id, owner_key, view_id, role, label, scope, module, filters, sort,
            columns, density, inspector_state, created_by, updated_by, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11::jsonb, $12, $13::jsonb,
                $14, $14, now(), now())
        on conflict (company_name, owner_key, view_id)
        do update set
            role = excluded.role,
            label = excluded.label,
            scope = excluded.scope,
            module = excluded.module,
            filters = excluded.filters,
            sort = excluded.sort,
            columns = excluded.columns,
            density = excluded.density,
            inspector_state = excluded.inspector_state,
            updated_by = excluded.updated_by,
            updated_at = now()
        returning view_id, role, label, scope, module, filters, sort, columns, density, inspector_state
        "#,
    )
    .bind(company_name)
    .bind(user_id)
    .bind(user_id.map(|id| id.to_string()).unwrap_or_else(|| "company".to_string()))
    .bind(&view_id)
    .bind(payload.role.trim().to_ascii_lowercase())
    .bind(payload.label.trim())
    .bind(scope)
    .bind(payload.module.trim().to_ascii_lowercase())
    .bind(payload.filters)
    .bind(operations_sort_token(&payload.sort))
    .bind(columns)
    .bind(payload.density.trim().to_ascii_lowercase())
    .bind(payload.inspector_state)
    .bind(user.id)
    .fetch_one(db)
    .await?;

    let view = OperationsSavedView::from(record);
    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "upserted",
        "PUT /api/operations/saved-views",
        "saved_view",
        &view.view_id,
        before.and_then(|view| serde_json::to_value(view).ok()),
        serde_json::to_value(&view).ok(),
        Some("Saved Operations view"),
    )
    .await?;
    Ok(view)
}

async fn operations_saved_view_by_id(
    db: &PgPool,
    company_name: &str,
    user_id: uuid::Uuid,
    view_id: &str,
) -> Result<Option<OperationsSavedView>, sqlx::Error> {
    let row = sqlx::query_as::<_, OperationsSavedViewRecord>(
        r#"
        select view_id, role, label, scope, module, filters, sort, columns, density, inspector_state
        from operations_saved_views
        where company_name = $1
          and view_id = $2
          and (user_id = $3 or user_id is null)
        order by user_id nulls last
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(view_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(OperationsSavedView::from))
}

async fn delete_operations_saved_view_from_db(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    view_id: &str,
) -> Result<OperationsSavedViewDeleteResult, sqlx::Error> {
    let before = operations_saved_view_by_id(db, company_name, user.id, view_id).await?;
    let Some(before_view) = before else {
        return Ok(OperationsSavedViewDeleteResult::NotFound);
    };
    if before_view.scope == "company" && !can_manage_operations_shared_saved_views(user) {
        return Ok(OperationsSavedViewDeleteResult::NotPermitted);
    }
    let user_id = (before_view.scope == "user").then_some(user.id);
    let deleted = sqlx::query(
        r#"
        delete from operations_saved_views
        where company_name = $1
          and view_id = $2
          and (
                ($3::uuid is not null and user_id = $3)
                or ($3::uuid is null and user_id is null)
              )
        "#,
    )
    .bind(company_name)
    .bind(view_id)
    .bind(user_id)
    .execute(db)
    .await?
    .rows_affected()
        > 0;

    if deleted {
        record_operations_audit_event(
            db,
            company_name,
            user,
            headers,
            "deleted",
            "DELETE /api/operations/saved-views/:view_id",
            "saved_view",
            view_id,
            serde_json::to_value(before_view).ok(),
            None,
            Some("Reset Operations saved view"),
        )
        .await?;
    }

    Ok(OperationsSavedViewDeleteResult::Deleted(
        OperationsSavedViewDeleteResponse {
            route: "DELETE /api/operations/saved-views/:view_id",
            view_id: view_id.to_string(),
            deleted,
        },
    ))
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
    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        "upserted",
        "POST /api/operations/sla-rules",
        "sla_rule",
        &rule.id,
        before_rule.and_then(|rule| serde_json::to_value(rule).ok()),
        serde_json::to_value(rule).ok(),
        Some(reason),
    )
    .await?;
    Ok(())
}

async fn record_operations_audit_event(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    operation: &str,
    route: &str,
    record_type: &str,
    record_id: &str,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
    reason: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into operations_audit_events (
            company_name, actor_id, actor_email, operation, route, record_type, record_id,
            old_values, new_values, reason, correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8::jsonb, $9::jsonb, $10, $11, now())
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(&user.email)
    .bind(operation.trim())
    .bind(route.trim())
    .bind(record_type.trim().to_ascii_lowercase())
    .bind(record_id.trim())
    .bind(old_values)
    .bind(new_values)
    .bind(reason.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    }))
    .bind(correlation_id(headers))
    .execute(db)
    .await?;
    Ok(())
}

async fn record_operations_activity_event(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    module: &str,
    event_type: &str,
    route: &str,
    source_route: &str,
    record_type: &str,
    record_id: &str,
    title: &str,
    message: &str,
    public_payload: Option<serde_json::Value>,
    restricted_payload: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into operations_activity_events (
            company_name, module, event_type, actor_id, actor_email, route, source_route,
            record_type, record_id, title, message, correlation_id, public_payload,
            restricted_payload, occurred_at, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13::jsonb, $14::jsonb, now(), now())
        "#,
    )
    .bind(company_name)
    .bind(module.trim())
    .bind(event_type.trim())
    .bind(user.id)
    .bind(&user.email)
    .bind(route.trim())
    .bind(source_route.trim())
    .bind(record_type.trim().to_ascii_lowercase())
    .bind(record_id.trim())
    .bind(title.trim())
    .bind(message.trim())
    .bind(correlation_id(headers))
    .bind(public_payload.unwrap_or_else(|| serde_json::json!({})))
    .bind(restricted_payload.unwrap_or_else(|| serde_json::json!({})))
    .execute(db)
    .await?;
    Ok(())
}

async fn record_operations_bulk_review_audit(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    plan: OperationsBulkReviewResponse,
) -> Result<OperationsBulkReviewResponse, sqlx::Error> {
    let envelope_id = uuid::Uuid::new_v4();
    let per_record_results =
        serde_json::to_value(&plan.per_record_results).unwrap_or_else(|_| serde_json::json!([]));

    let stored_envelope_id: uuid::Uuid = sqlx::query_scalar(
        r#"
        insert into operations_bulk_review_audit_events (
            id, company_name, actor_id, actor_email, action, route, reason, idempotency_key,
            confirmed, affected_count, skipped_count, blocked_count, per_record_results,
            correlation_id, created_at
        )
        values ($1, $2, $3, $4, $5, 'POST /api/operations/bulk-review', $6, $7,
                $8, $9, $10, $11, $12, $13, now())
        on conflict (company_name, idempotency_key) do update
        set idempotency_key = operations_bulk_review_audit_events.idempotency_key
        returning id
        "#,
    )
    .bind(envelope_id)
    .bind(company_name)
    .bind(user.id)
    .bind(&user.email)
    .bind(&plan.action)
    .bind(&plan.reason)
    .bind(&plan.idempotency_key)
    .bind(plan.confirmed)
    .bind(plan.affected_count)
    .bind(plan.skipped_count)
    .bind(plan.blocked_count)
    .bind(per_record_results)
    .bind(correlation_id(headers))
    .fetch_one(db)
    .await?;

    record_operations_audit_event(
        db,
        company_name,
        user,
        headers,
        &plan.action,
        "POST /api/operations/bulk-review",
        "bulk_review",
        &stored_envelope_id.to_string(),
        None,
        Some(serde_json::json!({
            "affected_count": plan.affected_count,
            "skipped_count": plan.skipped_count,
            "blocked_count": plan.blocked_count,
            "per_record_results": &plan.per_record_results
        })),
        plan.reason.as_deref(),
    )
    .await?;

    Ok(OperationsBulkReviewResponse {
        audit_envelope_id: stored_envelope_id.to_string(),
        ..plan
    })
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

fn operations_reason_code_config_from_record(
    record: OperationsReasonCodeRecord,
) -> OperationsReasonCodeConfig {
    OperationsReasonCodeConfig {
        code: record.code,
        label: record.label,
        module: record.module,
        action: record.action,
        next_action: record.next_action,
        severity: record.severity,
        sla_impact: record.sla_impact,
        company_specific: record.company_specific,
        approval_state: record.approval_state,
        active: record.active,
    }
}

fn operations_module_summaries(
    queue: &[OperationsCommandCenterItem],
    generated_at: DateTime<Utc>,
) -> Vec<OperationsModuleSummary> {
    operations_modules()
        .into_iter()
        .map(|(module, label)| {
            let module_items = queue
                .iter()
                .filter(|item| item.module == module)
                .cloned()
                .collect::<Vec<_>>();
            let count = module_items.len();
            let blockers = module_items
                .iter()
                .filter(|item| item.blocking_state == "blocked")
                .count();
            OperationsModuleSummary {
                module,
                label,
                count,
                blockers,
                freshness: operations_source_freshness(module, &module_items, generated_at),
            }
        })
        .collect()
}

fn operations_freshness_summary(
    queue: &[OperationsCommandCenterItem],
    generated_at: DateTime<Utc>,
) -> OperationsFreshnessSummary {
    let sources = operations_freshness_sources()
        .iter()
        .map(|source| {
            let items = if *source == "dashboard" {
                queue.to_vec()
            } else {
                queue
                    .iter()
                    .filter(|item| item.module == *source)
                    .cloned()
                    .collect::<Vec<_>>()
            };
            operations_source_freshness(source, &items, generated_at)
        })
        .collect::<Vec<_>>();
    let stale_sources = sources
        .iter()
        .filter(|source| source.state == "stale")
        .map(|source| source.source.clone())
        .collect::<Vec<_>>();
    let degraded_sources = sources
        .iter()
        .filter(|source| source.state == "degraded")
        .map(|source| source.source.clone())
        .collect::<Vec<_>>();
    let failed_sources = sources
        .iter()
        .filter(|source| source.state == "failed")
        .map(|source| source.source.clone())
        .collect::<Vec<_>>();
    let overall_state = if !failed_sources.is_empty()
        || !stale_sources.is_empty()
        || !degraded_sources.is_empty()
    {
        if sources
            .iter()
            .any(|source| matches!(source.state.as_str(), "fresh" | "partial"))
        {
            "partial"
        } else {
            "failed"
        }
    } else if sources.iter().all(|source| source.recovered) {
        "fresh"
    } else {
        "fresh"
    }
    .to_string();

    OperationsFreshnessSummary {
        overall_state,
        generated_at,
        stale_sources,
        degraded_sources,
        failed_sources,
        sources,
    }
}

fn operations_source_freshness(
    source: &str,
    items: &[OperationsCommandCenterItem],
    generated_at: DateTime<Utc>,
) -> OperationsSourceFreshness {
    let threshold_minutes = operations_freshness_threshold_minutes(source);
    let last_seen_at = items.iter().filter_map(|item| item.due_time).max();
    let age_minutes = last_seen_at.map(|last_seen_at| {
        generated_at
            .signed_duration_since(last_seen_at)
            .num_minutes()
            .max(0)
    });
    let has_failed_blocker = items
        .iter()
        .any(|item| item.blocking_state == "blocked" && severity_rank(&item.severity) <= 1);
    let state = if has_failed_blocker {
        "failed"
    } else if items.is_empty() {
        "fresh"
    } else if age_minutes
        .map(|age| age > threshold_minutes * 2)
        .unwrap_or(false)
    {
        "degraded"
    } else if age_minutes
        .map(|age| age > threshold_minutes)
        .unwrap_or(false)
    {
        "stale"
    } else {
        "fresh"
    };
    let recovered = matches!(state, "fresh") && !items.is_empty();
    let usable_stale_data = matches!(state, "stale" | "degraded" | "failed") && !items.is_empty();

    OperationsSourceFreshness {
        source: source.to_string(),
        state: state.to_string(),
        last_seen_at,
        age_minutes,
        threshold_minutes,
        usable_stale_data,
        recovered,
        message: operations_freshness_message(source, state),
    }
}

fn operations_freshness_sources() -> [&'static str; 5] {
    [
        "tracking",
        "load_boards",
        "edi_tenders",
        "documents",
        "dashboard",
    ]
}

fn operations_freshness_threshold_minutes(source: &str) -> i64 {
    match source {
        "tracking" => 120,
        "load_boards" => 60,
        "edi_tenders" => 20,
        "documents" => 120,
        "dashboard" => 15,
        _ => 60,
    }
}

fn operations_freshness_message(source: &str, state: &str) -> String {
    match state {
        "fresh" => format!("{source} data is current."),
        "stale" => format!("{source} data is stale but still usable."),
        "degraded" => format!("{source} data is delayed; keep visible data marked stale."),
        "failed" => format!("{source} has a blocking freshness issue."),
        "partial" => format!("{source} is partially refreshed."),
        _ => format!("{source} freshness is unknown."),
    }
}

fn operations_feature_degradation_policy(
    freshness: &OperationsFreshnessSummary,
) -> OperationsFeatureDegradationPolicy {
    let mut degraded_modules = Vec::new();
    let mut disabled_actions = Vec::new();

    for source in &freshness.sources {
        if !operations_degradation_module_is_actionable(&source.source) {
            continue;
        }
        if matches!(source.state.as_str(), "stale" | "degraded" | "failed") {
            let module_policy = operations_module_degradation_policy(source);
            disabled_actions.extend(module_policy.unsafe_actions_disabled.iter().map(|action| {
                OperationsDisabledAction {
                    module: module_policy.module.clone(),
                    action: action.clone(),
                    reason: module_policy.message.clone(),
                }
            }));
            degraded_modules.push(module_policy);
        }
    }

    let unaffected_modules = operations_degradation_modules()
        .iter()
        .filter(|module| {
            !degraded_modules
                .iter()
                .any(|policy| policy.module == **module)
        })
        .map(|module| (*module).to_string())
        .collect::<Vec<_>>();

    let overall_state = if degraded_modules.is_empty() {
        "normal"
    } else if !unaffected_modules.is_empty() {
        "partial_degradation"
    } else {
        "degraded"
    }
    .to_string();

    let message = match overall_state.as_str() {
        "normal" => "All Operations workflows are available.".to_string(),
        "partial_degradation" => {
            "Some provider-backed actions are paused. Unaffected workflows remain available."
                .to_string()
        }
        _ => "Provider-backed actions are degraded. Use safe manual workflows.".to_string(),
    };

    OperationsFeatureDegradationPolicy {
        overall_state,
        unaffected_modules,
        degraded_modules,
        disabled_actions,
        message,
    }
}

fn operations_freeze_mode_enabled(state: &AppState) -> bool {
    state.config.operations_freeze_mode
}

fn operations_freeze_guard(state: &AppState) -> Result<(), Response> {
    if operations_freeze_mode_enabled(state) {
        Err(operations_error(
            StatusCode::SERVICE_UNAVAILABLE,
            OPERATIONS_FREEZE_MODE_ERROR,
        ))
    } else {
        Ok(())
    }
}

fn apply_operations_freeze_degradation(policy: &mut OperationsFeatureDegradationPolicy) {
    let freeze_reason = OPERATIONS_FREEZE_MESSAGE.to_string();
    let safe_actions = OPERATIONS_FREEZE_SAFE_ACTIONS
        .iter()
        .map(|(_, action)| (*action).to_string())
        .collect::<Vec<_>>();
    let unsafe_actions = OPERATIONS_FREEZE_BLOCKED_ACTIONS
        .iter()
        .map(|(_, action)| (*action).to_string())
        .collect::<Vec<_>>();

    policy.overall_state = "operations_freeze".to_string();
    policy.message = freeze_reason.clone();
    if !policy
        .degraded_modules
        .iter()
        .any(|module| module.module == "operations_freeze")
    {
        policy
            .degraded_modules
            .push(OperationsModuleDegradationPolicy {
                module: "operations_freeze".to_string(),
                state: "frozen".to_string(),
                usable_reads: true,
                safe_actions_enabled: safe_actions,
                unsafe_actions_disabled: unsafe_actions,
                message: freeze_reason.clone(),
            });
    }

    for (module, action) in OPERATIONS_FREEZE_BLOCKED_ACTIONS {
        if !policy
            .disabled_actions
            .iter()
            .any(|disabled| disabled.module == *module && disabled.action == *action)
        {
            policy.disabled_actions.push(OperationsDisabledAction {
                module: (*module).to_string(),
                action: (*action).to_string(),
                reason: freeze_reason.clone(),
            });
        }
    }
}

fn operations_module_degradation_policy(
    freshness: &OperationsSourceFreshness,
) -> OperationsModuleDegradationPolicy {
    let unsafe_actions = operations_unsafe_actions_for_degraded_module(&freshness.source)
        .iter()
        .map(|action| (*action).to_string())
        .collect::<Vec<_>>();
    let safe_actions = operations_safe_actions_for_degraded_module(&freshness.source)
        .iter()
        .map(|action| (*action).to_string())
        .collect::<Vec<_>>();
    let message = match freshness.state.as_str() {
        "failed" => format!(
            "{} provider actions are paused. Visible rows remain usable for manual work.",
            operations_module_label(&freshness.source)
        ),
        "degraded" => format!(
            "{} provider data is delayed. Manual review stays available.",
            operations_module_label(&freshness.source)
        ),
        "stale" => format!(
            "{} data is stale. Refresh before provider-backed actions.",
            operations_module_label(&freshness.source)
        ),
        _ => format!(
            "{} is available.",
            operations_module_label(&freshness.source)
        ),
    };

    OperationsModuleDegradationPolicy {
        module: freshness.source.clone(),
        state: freshness.state.clone(),
        usable_reads: freshness.usable_stale_data || freshness.state == "fresh",
        safe_actions_enabled: safe_actions,
        unsafe_actions_disabled: unsafe_actions,
        message,
    }
}

fn operations_degradation_modules() -> &'static [&'static str] {
    &[
        "loads",
        "tasks",
        "edi_tenders",
        "tracking",
        "documents",
        "load_boards",
        "ltl_orders",
    ]
}

fn operations_degradation_module_is_actionable(module: &str) -> bool {
    operations_degradation_modules().contains(&module)
}

fn operations_safe_actions_for_degraded_module(module: &str) -> &'static [&'static str] {
    match module {
        "tracking" => &[
            "view_rows",
            "manual_check_call",
            "manual_eta_update",
            "create_task",
        ],
        "load_boards" => &["view_rows", "review_posting_status", "create_task"],
        "edi_tenders" => &["view_rows", "manual_review", "create_task"],
        "documents" => &[
            "view_rows",
            "manual_review",
            "upload_document",
            "create_task",
        ],
        "loads" => &["view_rows", "manual_review", "create_task"],
        "tasks" => &["view_rows", "assign_owner", "comment", "create_task"],
        "ltl_orders" => &["view_rows", "manual_review", "create_task"],
        _ => &["view_rows"],
    }
}

fn operations_unsafe_actions_for_degraded_module(module: &str) -> &'static [&'static str] {
    match module {
        "tracking" => &[
            "provider_gps_refresh",
            "provider_retry",
            "auto_customer_update",
        ],
        "load_boards" => &["publish_to_board", "retry_webhook", "auto_repost"],
        "edi_tenders" => &["auto_accept", "auto_reject", "retry_partner_response"],
        "documents" => &["auto_ocr_retry", "auto_packet_submit", "external_share"],
        "loads" => &["auto_dispatch", "auto_status_sync"],
        "tasks" => &["bulk_status_update", "auto_close"],
        "ltl_orders" => &["auto_rate_shop", "auto_terminal_sync"],
        _ => &[],
    }
}

fn operations_module_label(module: &str) -> &'static str {
    operations_modules()
        .iter()
        .find_map(|(key, label)| (*key == module).then_some(*label))
        .unwrap_or("Operations")
}

impl From<OperationsSavedViewRecord> for OperationsSavedView {
    fn from(record: OperationsSavedViewRecord) -> Self {
        let columns = serde_json::from_value::<Vec<String>>(record.columns).unwrap_or_default();
        Self {
            view_id: record.view_id,
            role: record.role,
            label: record.label,
            scope: record.scope,
            module: record.module,
            filters: record.filters,
            sort: operations_sort_token(&record.sort).to_string(),
            columns,
            density: record.density,
            inspector_state: record.inspector_state,
        }
    }
}

fn operations_default_saved_views_for_role(role: Option<&str>) -> Vec<OperationsSavedView> {
    let role = role.map(|value| value.trim().to_ascii_lowercase());
    operations_default_saved_views()
        .into_iter()
        .filter(|view| role.as_deref().map_or(true, |role| view.role == role))
        .collect()
}

fn operations_default_saved_views() -> Vec<OperationsSavedView> {
    vec![
        operations_default_saved_view(
            "dispatcher",
            "Dispatcher",
            "loads",
            serde_json::json!({ "queue": "blocked", "responsible_role": "dispatcher", "unresolved_blockers": true }),
            "due_asc",
            &["module", "customer", "owner", "due_time", "next_action"],
        ),
        operations_default_saved_view(
            "tracking",
            "Tracking",
            "tracking",
            serde_json::json!({ "queue": "late_risk", "module": "tracking", "responsible_role": "tracking" }),
            "due_asc",
            &["module", "carrier", "status", "due_time", "next_action"],
        ),
        operations_default_saved_view(
            "documents",
            "Documents",
            "documents",
            serde_json::json!({ "queue": "missing_documents", "module": "documents", "responsible_role": "document_owner" }),
            "customer_priority_desc",
            &["module", "customer", "documents", "owner", "next_action"],
        ),
        operations_default_saved_view(
            "billing",
            "Billing",
            "billing",
            serde_json::json!({ "queue": "billing_holds", "responsible_role": "billing", "blocked_state": "ownership_blocked" }),
            "due_asc",
            &["module", "customer", "owner", "status", "next_action"],
        ),
        operations_default_saved_view(
            "manager",
            "Manager",
            "tasks",
            serde_json::json!({ "queue": "supervisor_review", "responsible_role": "manager", "unresolved_blockers": true }),
            "priority_desc",
            &[
                "module",
                "customer",
                "severity",
                "owner",
                "next_action",
                "due_time",
            ],
        ),
        operations_default_saved_view(
            "my_work",
            "My Work",
            "tasks",
            serde_json::json!({ "queue": "my_work", "assignment_state": "assigned" }),
            "priority_desc",
            &["module", "status", "owner", "due_time", "next_action"],
        ),
        operations_default_saved_view(
            "all_operations",
            "All Operations",
            "all",
            serde_json::json!({ "queue": "all" }),
            "priority_desc",
            &[
                "module",
                "customer",
                "status",
                "owner",
                "due_time",
                "next_action",
            ],
        ),
    ]
}

fn operations_default_saved_view(
    role: &str,
    label: &str,
    module: &str,
    filters: serde_json::Value,
    sort: &str,
    columns: &[&str],
) -> OperationsSavedView {
    OperationsSavedView {
        view_id: format!("{role}-default"),
        role: role.to_string(),
        label: label.to_string(),
        scope: "default".to_string(),
        module: module.to_string(),
        filters,
        sort: operations_sort_token(sort).to_string(),
        columns: columns.iter().map(|column| (*column).to_string()).collect(),
        density: "compact".to_string(),
        inspector_state: serde_json::json!({ "open": true, "section": "summary" }),
    }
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
    (status, Json(operations_error_body(code))).into_response()
}

fn operations_error_body(code: &'static str) -> OperationsErrorBody {
    let retryable = operations_error_retryable(code);
    let message = operations_error_message(code);
    let next_action = operations_error_next_action(code);
    OperationsErrorBody {
        error: code,
        message,
        next_action,
        retryable,
    }
}

fn operations_error_retryable(code: &str) -> bool {
    code == "database_unconfigured"
        || code == "rate_limited"
        || code == "provider_degraded"
        || code == "provider_outage"
        || code == "route_unavailable"
        || code == "stale_data"
        || code.ends_with("_rate_limited")
        || code.ends_with("_query_failed")
        || code.ends_with("_write_failed")
        || code.ends_with("_failed")
        || code == "operations_idempotency_in_progress"
        || code == OPERATIONS_FREEZE_MODE_ERROR
}

fn operations_error_message(code: &str) -> &'static str {
    match code {
        "authentication_required" => "Sign in to continue.",
        "forbidden"
        | "operations_exception_mutation_not_permitted"
        | "operations_export_not_permitted"
        | "operations_command_center_audit_export_not_permitted" => {
            "You do not have permission for this action."
        }
        "company_scope_required" => "Your account is not attached to a company.",
        "database_unconfigured" => "Operations data is temporarily unavailable.",
        "rate_limited" | "operations_export_rate_limited" => {
            "Operations is receiving too many requests."
        }
        "provider_degraded" | "provider_outage" => "A connected service is degraded.",
        "stale_data" => "Some Operations data may be stale.",
        "route_unavailable" => "This Operations workflow is temporarily unavailable.",
        "operations_idempotency_required" => "This action needs a retry key.",
        "operations_idempotency_conflict" => "This retry key was already used for different work.",
        "operations_idempotency_in_progress" => "This action is already in progress.",
        "operations_bulk_review_not_confirmed" => "Review and confirm the bulk action first.",
        "operations_bulk_action_blocked" => "This bulk action is blocked.",
        "operations_search_too_broad" => "Enter at least two characters or add a filter.",
        "operations_exception_not_found" => "That Operations record was not found.",
        "operations_export_limit_exceeded" => "The export is too large.",
        "operations_export_format_pdf_unsupported" => "That export format is not available.",
        "operations_export_failed" | "operations_export_download_failed" => {
            "The Operations export could not be prepared."
        }
        OPERATIONS_FREEZE_MODE_ERROR => OPERATIONS_FREEZE_MESSAGE,
        code if code.contains("_required") => "Required information is missing.",
        code if code.contains("_invalid") => "Some information is not valid.",
        code if code.ends_with("_query_failed") || code.ends_with("_write_failed") => {
            "Operations data could not be updated right now."
        }
        code if code.ends_with("_failed") => "Operations could not complete the request.",
        _ => "Operations could not complete the request.",
    }
}

fn operations_error_next_action(code: &str) -> &'static str {
    match code {
        "authentication_required" => "Sign in and try again.",
        "forbidden"
        | "operations_exception_mutation_not_permitted"
        | "operations_export_not_permitted"
        | "operations_command_center_audit_export_not_permitted" => {
            "Ask an administrator to review your access."
        }
        "company_scope_required" => "Contact an administrator to attach your user to a company.",
        "database_unconfigured" => "Refresh shortly or contact support if this continues.",
        "rate_limited" | "operations_export_rate_limited" => {
            "Wait a moment, then retry once."
        }
        "provider_degraded" | "provider_outage" => {
            "Continue safe manual work and retry provider actions later."
        }
        "stale_data" => "Refresh before acting on time-sensitive work.",
        "route_unavailable" => "Use another Operations view or retry shortly.",
        "operations_idempotency_required" => "Refresh the page and try the action again.",
        "operations_idempotency_conflict" => "Start the action again with a new retry key.",
        "operations_idempotency_in_progress" => "Wait a moment, then refresh before retrying.",
        "operations_bulk_review_not_confirmed" => "Open the review panel, confirm, then submit.",
        "operations_bulk_action_blocked" => "Review blocked rows before submitting again.",
        "operations_search_too_broad" => {
            "Add another character or narrow the search with a filter."
        }
        "operations_exception_not_found" => "Refresh the list and select the record again.",
        "operations_export_limit_exceeded" => "Reduce the selected rows or filter the export.",
        "operations_export_format_pdf_unsupported" => "Choose CSV, Excel, or JSON.",
        "operations_export_failed" | "operations_export_download_failed" => {
            "Retry the export after refreshing the page."
        }
        OPERATIONS_FREEZE_MODE_ERROR => {
            "Continue read-only review or ask an administrator to turn off freeze mode after the incident."
        }
        code if code.contains("_required") => "Complete the required field and try again.",
        code if code.contains("_invalid") => "Correct the highlighted information and try again.",
        code if code.ends_with("_query_failed") || code.ends_with("_write_failed") => {
            "Refresh shortly or contact support if this continues."
        }
        code if code.ends_with("_failed") => "Retry after refreshing the page.",
        _ => "Refresh and try again.",
    }
}

fn operations_error_copy_contract() -> &'static [OperationsErrorCopyContract] {
    &[
        OperationsErrorCopyContract {
            scenario: "auth failure",
            code: "authentication_required",
            message: "Sign in to continue.",
            next_action: "Sign in and try again.",
            retryable: false,
            admin_evidence: &["correlation_id", "route", "status", "auth_state"],
        },
        OperationsErrorCopyContract {
            scenario: "permission denial",
            code: "forbidden",
            message: "You do not have permission for this action.",
            next_action: "Ask an administrator to review your access.",
            retryable: false,
            admin_evidence: &["correlation_id", "route", "status", "permission"],
        },
        OperationsErrorCopyContract {
            scenario: "database unavailable",
            code: "database_unconfigured",
            message: "Operations data is temporarily unavailable.",
            next_action: "Refresh shortly or contact support if this continues.",
            retryable: true,
            admin_evidence: &["correlation_id", "route", "status", "database_health"],
        },
        OperationsErrorCopyContract {
            scenario: "export failure",
            code: "operations_export_failed",
            message: "The Operations export could not be prepared.",
            next_action: "Retry the export after refreshing the page.",
            retryable: true,
            admin_evidence: &["correlation_id", "route", "status", "export_id"],
        },
        OperationsErrorCopyContract {
            scenario: "rate limit",
            code: "operations_export_rate_limited",
            message: "Operations is receiving too many requests.",
            next_action: "Wait a moment, then retry once.",
            retryable: true,
            admin_evidence: &["correlation_id", "route", "status", "rate_limit_bucket"],
        },
        OperationsErrorCopyContract {
            scenario: "validation failure",
            code: "operations_sla_rule_module_required",
            message: "Required information is missing.",
            next_action: "Complete the required field and try again.",
            retryable: false,
            admin_evidence: &["correlation_id", "route", "status", "validation_field"],
        },
        OperationsErrorCopyContract {
            scenario: "provider degraded",
            code: "provider_degraded",
            message: "A connected service is degraded.",
            next_action: "Continue safe manual work and retry provider actions later.",
            retryable: true,
            admin_evidence: &["correlation_id", "route", "status", "provider_status"],
        },
    ]
}

fn operations_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(OPERATIONS_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            operations_error(StatusCode::BAD_REQUEST, "operations_idempotency_required")
        })?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(operations_error(
            StatusCode::BAD_REQUEST,
            "operations_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn operations_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    hasher.update(serde_json::to_vec(payload).unwrap_or_default());
    hex::encode(hasher.finalize())
}

async fn operations_idempotency_claim<T: Serialize>(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<OperationsIdempotencyClaim, Response> {
    let key = operations_idempotency_key(headers)?;
    let request_hash = operations_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, OperationsIdempotencyStoredResponse>(
        r#"
        select request_hash,
               response_body,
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
        operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(operations_error(
                StatusCode::CONFLICT,
                "operations_idempotency_conflict",
            ));
        }
        if let Some(response) = operations_idempotency_replay_response(existing) {
            return Ok(OperationsIdempotencyClaim::Replay(response));
        }
        return Err(operations_error(
            StatusCode::CONFLICT,
            "operations_idempotency_in_progress",
        ));
    }

    let id = uuid::Uuid::new_v4();
    let company_name = operations_company_scope(user).unwrap_or_default();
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
    .bind(OPERATIONS_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        operations_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "operations_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(operations_error(
            StatusCode::CONFLICT,
            "operations_idempotency_in_progress",
        ));
    }

    Ok(OperationsIdempotencyClaim::Reserved(
        OperationsIdempotencyReservation { id },
    ))
}

fn operations_idempotency_replay_response(
    existing: OperationsIdempotencyStoredResponse,
) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);
    let body = existing.response_body?;
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        OPERATIONS_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

fn operations_command_center_assign_owner_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_ASSIGN_OWNER_CSRF)
}

fn operations_command_center_mark_reviewed_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_MARK_REVIEWED_CSRF)
}

fn operations_command_center_escalate_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_ESCALATE_CSRF)
}

fn operations_command_center_snooze_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_SNOOZE_CSRF)
}

fn operations_command_center_request_update_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_REQUEST_UPDATE_CSRF)
}

fn operations_command_center_resolve_exception_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_RESOLVE_EXCEPTION_CSRF)
}

fn operations_command_center_retry_handoff_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_RETRY_HANDOFF_CSRF)
}

fn operations_command_center_create_linked_task_csrf(headers: &HeaderMap) -> bool {
    headers
        .get(OPERATIONS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == OPERATIONS_COMMAND_CENTER_CREATE_LINKED_TASK_CSRF)
}

async fn operations_store_idempotency_json<T: Serialize>(
    db: &PgPool,
    reservation: &OperationsIdempotencyReservation,
    status: StatusCode,
    body: &T,
) -> Result<(), sqlx::Error> {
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
    .bind(serde_json::to_value(body).unwrap_or(serde_json::Value::Null))
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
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

fn can_assign_operations_command_center_owner(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.assign_owner")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_mark_operations_command_center_reviewed(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.mark_reviewed")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_escalate_operations_command_center_item(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.escalate")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_snooze_operations_command_center_item(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.snooze")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_request_update_operations_command_center_item(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.request_update")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_resolve_operations_command_center_exception(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.resolve_exception")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_retry_operations_command_center_handoff(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.retry_handoff")
        || has_permission(user, "operations.handoffs.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_create_operations_command_center_linked_task(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.create_linked_task")
        || has_permission(user, "tasks.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_view_operations_restricted_update_template(user: &AuthUser) -> bool {
    has_permission(user, "operations.command_center.request_update")
        || has_permission(user, "operations.audit")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_manage_operations_sla_rules(user: &AuthUser) -> bool {
    has_permission(user, "operations.sla_rules.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_manage_operations_reason_codes(user: &AuthUser) -> bool {
    has_permission(user, "operations.reason_codes.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_create_operations_handoff(user: &AuthUser) -> bool {
    has_permission(user, "operations.handoffs.write")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_create_operations_supervisor_review(user: &AuthUser) -> bool {
    has_permission(user, "operations.supervisor_reviews.write")
        || has_permission(user, "operations.exceptions.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_decide_operations_supervisor_review(user: &AuthUser) -> bool {
    has_permission(user, "operations.supervisor_reviews.decide")
        || has_permission(user, "operations.supervisor_reviews.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_manage_operations_data_quality(user: &AuthUser) -> bool {
    has_permission(user, "operations.data_quality.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_export_operations(user: &AuthUser) -> bool {
    has_permission(user, "operations.export")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_manage_operations_legal_hold(user: &AuthUser) -> bool {
    has_permission(user, "operations.retention.write")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_perform_operations_destructive_delete(user: &AuthUser) -> bool {
    has_permission(user, "operations.retention.delete")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_view_operations_export_restricted_fields(user: &AuthUser) -> bool {
    has_permission(user, "accounting.read")
        || has_permission(user, "operations.financials.view")
        || has_permission(user, "operations.audit.read")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn operations_export_redaction_profile(can_view_restricted: bool) -> String {
    if can_view_restricted {
        OPERATIONS_EXPORT_FULL_REDACTION_PROFILE.to_string()
    } else {
        OPERATIONS_EXPORT_REDACTED_PROFILE.to_string()
    }
}

fn can_view_operations_handoff_restricted_notes(user: &AuthUser) -> bool {
    has_permission(user, "operations.handoffs.restricted")
        || has_permission(user, "operations.admin")
        || has_permission(user, "search.admin")
}

fn can_manage_operations_shared_saved_views(user: &AuthUser) -> bool {
    can_manage_operations_shared_saved_views_permissions(
        &user
            .permissions
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    )
}

fn can_manage_operations_shared_saved_views_permissions(permissions: &[&str]) -> bool {
    permissions
        .iter()
        .any(|permission| matches!(*permission, "operations.admin" | "search.admin"))
}

fn validate_operations_saved_view_request(
    payload: &OperationsSavedViewMutationRequest,
) -> Result<(), &'static str> {
    required_raw_str(&payload.view_id, "operations_saved_view_id_required")?;
    required_raw_str(&payload.role, "operations_saved_view_role_required")?;
    required_raw_str(&payload.label, "operations_saved_view_label_required")?;
    required_raw_str(&payload.scope, "operations_saved_view_scope_required")?;
    required_raw_str(&payload.module, "operations_saved_view_module_required")?;
    if !operations_saved_view_role_is_valid(&payload.role) {
        return Err("operations_saved_view_role_invalid");
    }
    if !matches!(
        payload.scope.trim().to_ascii_lowercase().as_str(),
        "user" | "company"
    ) {
        return Err("operations_saved_view_scope_invalid");
    }
    if !operations_saved_view_module_is_valid(&payload.module) {
        return Err("operations_saved_view_module_invalid");
    }
    if payload
        .columns
        .iter()
        .all(|column| column.trim().is_empty())
    {
        return Err("operations_saved_view_columns_required");
    }
    if !matches!(
        payload.density.trim().to_ascii_lowercase().as_str(),
        "compact" | "comfortable" | "dense"
    ) {
        return Err("operations_saved_view_density_invalid");
    }
    if !payload.filters.is_object() {
        return Err("operations_saved_view_filters_invalid");
    }
    if !payload.inspector_state.is_object() {
        return Err("operations_saved_view_inspector_state_invalid");
    }
    Ok(())
}

fn operations_saved_view_role_is_valid(role: &str) -> bool {
    matches!(
        role.trim().to_ascii_lowercase().as_str(),
        "dispatcher"
            | "tracking"
            | "documents"
            | "document"
            | "billing"
            | "manager"
            | "my_work"
            | "all_operations"
            | "admin"
    )
}

fn operations_saved_view_module_is_valid(module: &str) -> bool {
    let module = module.trim().to_ascii_lowercase();
    module == "all"
        || module == "billing"
        || operations_modules()
            .iter()
            .any(|(known_module, _)| *known_module == module)
}

fn operations_saved_view_preference_id(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':'))
                .take(96)
                .collect::<String>()
        })
        .filter(|value| !value.is_empty())
}

fn validate_operations_bulk_review_request(
    payload: &OperationsBulkReviewRequest,
) -> Result<(), &'static str> {
    required_raw_str(&payload.action, "operations_bulk_review_action_required")?;
    required_raw_str(
        &payload.idempotency_key,
        "operations_bulk_review_idempotency_key_required",
    )?;
    if payload.record_ids.is_empty() {
        return Err("operations_bulk_review_records_required");
    }
    if operations_bulk_review_action_is_risky(&payload.action) && !payload.confirm {
        return Err("operations_bulk_review_not_confirmed");
    }
    Ok(())
}

fn validate_operations_command_center_assign_owner_request(
    payload: &OperationsCommandCenterAssignOwnerRequest,
) -> Result<(), &'static str> {
    normalize_operations_command_center_owner(&payload.owner)?;
    normalize_operations_command_center_assignment_reason(&payload.reason)?;
    Ok(())
}

fn validate_operations_command_center_mark_reviewed_request(
    payload: &OperationsCommandCenterMarkReviewedRequest,
) -> Result<(), &'static str> {
    normalize_operations_command_center_review_reason(&payload.reason)?;
    if payload.expected_source_hash.trim().is_empty() {
        return Err("operations_command_center_review_source_hash_required");
    }
    if payload.expected_source_hash.trim().len() != 64
        || !payload
            .expected_source_hash
            .trim()
            .chars()
            .all(|ch| ch.is_ascii_hexdigit())
    {
        return Err("operations_command_center_review_source_hash_invalid");
    }
    Ok(())
}

fn validate_operations_command_center_escalation_request(
    payload: &OperationsCommandCenterEscalateRequest,
) -> Result<(), &'static str> {
    normalize_operations_command_center_manager_queue(&payload.manager_queue)?;
    normalize_operations_command_center_escalation_reason_code(&payload.reason_code)?;
    normalize_operations_command_center_escalation_reason(&payload.reason)?;
    normalize_operations_command_center_escalation_severity(&payload.severity)?;
    normalize_operations_command_center_escalation_next_action(&payload.next_action)?;
    Ok(())
}

fn validate_operations_command_center_snooze_request(
    payload: &OperationsCommandCenterSnoozeRequest,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    normalize_operations_command_center_snooze_reason(&payload.reason)?;
    if payload.snoozed_until <= now {
        return Err("operations_command_center_snooze_until_must_be_future");
    }
    Ok(())
}

fn validate_operations_command_center_request_update_request(
    payload: &OperationsCommandCenterRequestUpdateRequest,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    normalize_operations_command_center_requested_party(&payload.requested_party)?;
    normalize_operations_command_center_update_channel(&payload.channel)?;
    normalize_operations_command_center_update_template(&payload.message_template)?;
    normalize_operations_command_center_update_reason(&payload.reason)?;
    if payload.due_time <= now {
        return Err("operations_command_center_request_update_due_time_must_be_future");
    }
    Ok(())
}

fn validate_operations_command_center_resolution_request(
    payload: &OperationsCommandCenterResolveExceptionRequest,
) -> Result<(), &'static str> {
    normalize_operations_command_center_resolution_reason(&payload.reason)?;
    normalize_operations_command_center_resolution_note(&payload.resolution_note)?;
    normalize_operations_command_center_resolution_evidence_link(payload.evidence_link.as_deref())?;
    Ok(())
}

fn validate_operations_command_center_retry_handoff_request(
    payload: &OperationsCommandCenterRetryHandoffRequest,
) -> Result<(), &'static str> {
    normalize_operations_command_center_retry_handoff_reason(&payload.reason)?;
    Ok(())
}

fn validate_operations_command_center_create_linked_task_request(
    payload: &OperationsCommandCenterCreateLinkedTaskRequest,
) -> Result<(), &'static str> {
    normalize_operations_command_center_linked_task_reason(&payload.reason)?;
    if payload
        .owner
        .as_deref()
        .is_some_and(|owner| owner.trim().len() > 120)
    {
        return Err("operations_command_center_linked_task_owner_invalid");
    }
    if payload
        .severity
        .as_deref()
        .is_some_and(|severity| severity.trim().len() > 40)
    {
        return Err("operations_command_center_linked_task_severity_invalid");
    }
    if payload
        .next_action
        .as_deref()
        .is_some_and(|next_action| next_action.trim().len() > 240)
    {
        return Err("operations_command_center_linked_task_next_action_invalid");
    }
    Ok(())
}

fn normalize_operations_command_center_owner(value: &str) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_owner_required");
    }
    if normalized.len() > 160 {
        return Err("operations_command_center_owner_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_assignment_reason(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_owner_assignment_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_owner_assignment_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_review_reason(value: &str) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_review_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_review_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_snooze_reason(value: &str) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_snooze_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_snooze_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_update_channel(value: &str) -> Result<String, &'static str> {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return Err("operations_command_center_request_update_channel_required");
    }
    if !matches!(
        normalized.as_str(),
        "email" | "phone" | "sms" | "portal" | "edi" | "internal"
    ) {
        return Err("operations_command_center_request_update_channel_invalid");
    }
    Ok(normalized)
}

fn normalize_operations_command_center_requested_party(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_request_update_party_required");
    }
    if normalized.len() > 160 {
        return Err("operations_command_center_request_update_party_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_update_template(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_request_update_template_required");
    }
    if normalized.len() > 1000 {
        return Err("operations_command_center_request_update_template_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_update_reason(value: &str) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_request_update_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_request_update_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_resolution_reason(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_resolution_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_resolution_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_resolution_note(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_resolution_note_required");
    }
    if normalized.len() > 2_000 {
        return Err("operations_command_center_resolution_note_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_resolution_evidence_link(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 500 {
        return Err("operations_command_center_resolution_evidence_link_too_long");
    }
    if !(value.starts_with("https://")
        || value.starts_with('/')
        || value.starts_with("ibmcloud://"))
    {
        return Err("operations_command_center_resolution_evidence_link_invalid");
    }
    Ok(Some(value.to_string()))
}

fn normalize_operations_command_center_retry_handoff_reason(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_retry_handoff_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_retry_handoff_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_linked_task_reason(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_linked_task_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_linked_task_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_optional_text(
    value: &str,
    max_len: usize,
) -> Option<String> {
    let normalized = value.trim();
    (!normalized.is_empty() && normalized.len() <= max_len).then(|| normalized.to_string())
}

fn operations_command_center_linked_task_duplicate_key(
    module: &str,
    record_id: &str,
    reason: &str,
) -> String {
    format!(
        "{}:{}:{}",
        module.trim().to_ascii_lowercase(),
        record_id.trim().to_ascii_lowercase(),
        reason
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase()
    )
}

fn normalize_operations_command_center_manager_queue(value: &str) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_escalation_manager_queue_required");
    }
    if normalized.len() > 160 {
        return Err("operations_command_center_escalation_manager_queue_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_escalation_reason_code(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return Err("operations_command_center_escalation_reason_code_required");
    }
    if normalized.len() > 80
        || !normalized
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
    {
        return Err("operations_command_center_escalation_reason_code_invalid");
    }
    Ok(normalized)
}

fn normalize_operations_command_center_escalation_reason(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_escalation_reason_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_escalation_reason_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_escalation_next_action(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err("operations_command_center_escalation_next_action_required");
    }
    if normalized.len() > 500 {
        return Err("operations_command_center_escalation_next_action_too_long");
    }
    Ok(normalized.to_string())
}

fn normalize_operations_command_center_escalation_severity(
    value: &str,
) -> Result<String, &'static str> {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return Err("operations_command_center_escalation_severity_required");
    }
    if !matches!(
        normalized.as_str(),
        "critical" | "high" | "medium" | "normal" | "low"
    ) {
        return Err("operations_command_center_escalation_severity_invalid");
    }
    Ok(normalized)
}

fn operations_command_center_escalation_duplicate_key(
    item: &OperationsCommandCenterItem,
    reason_code: &str,
) -> String {
    format!(
        "{}|{}|{}",
        item.id.trim(),
        item.module.trim().to_ascii_lowercase(),
        reason_code.trim().to_ascii_lowercase()
    )
}

fn operations_command_center_update_request_duplicate_key(
    item: &OperationsCommandCenterItem,
    payload: &OperationsCommandCenterRequestUpdateRequest,
) -> String {
    format!(
        "{}|{}|{}|{}",
        item.id.trim(),
        item.module.trim().to_ascii_lowercase(),
        payload.requested_party.trim().to_ascii_lowercase(),
        payload.channel.trim().to_ascii_lowercase()
    )
}

fn operations_command_center_owner_assignment_is_stale(
    expected_owner: Option<&str>,
    current_owner: &str,
) -> bool {
    expected_owner
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_some_and(|expected| !expected.eq_ignore_ascii_case(current_owner.trim()))
}

fn operations_command_center_review_is_stale(
    expected_source_hash: &str,
    current_hash: &str,
) -> bool {
    !expected_source_hash
        .trim()
        .eq_ignore_ascii_case(current_hash.trim())
}

fn operations_command_center_review_is_blocked(item: &OperationsCommandCenterItem) -> bool {
    matches!(
        item.module.trim().to_ascii_lowercase().as_str(),
        "audit" | "compliance" | "security"
    )
}

fn operations_command_center_snooze_is_blocked(item: &OperationsCommandCenterItem) -> bool {
    let module = item.module.trim().to_ascii_lowercase();
    let responsible_role = item.responsible_role.trim().to_ascii_lowercase();
    let blocked_state = item.blocked_state.trim().to_ascii_lowercase();
    matches!(module.as_str(), "safety" | "compliance" | "security")
        || matches!(
            item.severity.trim().to_ascii_lowercase().as_str(),
            "critical"
        )
        || matches!(
            item.customer_priority.trim().to_ascii_lowercase().as_str(),
            "critical" | "expedite" | "vip"
        )
        || ((module == "billing" || responsible_role == "billing")
            && matches!(
                blocked_state.as_str(),
                "ownership_blocked" | "billing_hold" | "hold"
            ))
}

fn operations_command_center_resolution_blockers_open(item: &OperationsCommandCenterItem) -> bool {
    !operations_command_center_block_state_clear(&item.blocking_state)
        || !operations_command_center_block_state_clear(&item.blocked_state)
}

fn operations_command_center_handoff_retry_eligible(item: &OperationsCommandCenterItem) -> bool {
    operations_command_center_handoff_retry_module_supported(item)
        && operations_command_center_handoff_retry_failure_signal(item)
        && operations_command_center_handoff_retry_blocked_reason(item).is_none()
}

fn operations_command_center_handoff_retry_module_supported(
    item: &OperationsCommandCenterItem,
) -> bool {
    matches!(
        item.module.trim().to_ascii_lowercase().as_str(),
        "load_boards" | "documents" | "edi_tenders" | "tracking" | "notifications" | "ltl_orders"
    )
}

fn operations_command_center_handoff_retry_failure_signal(
    item: &OperationsCommandCenterItem,
) -> bool {
    [
        item.status.as_str(),
        item.severity.as_str(),
        item.sla_risk.as_str(),
        item.next_action.as_str(),
        item.source_route.as_str(),
    ]
    .iter()
    .any(|value| {
        let value = value.trim().to_ascii_lowercase();
        value.contains("failed")
            || value.contains("retry")
            || value.contains("handoff")
            || value.contains("stale")
            || value.contains("timeout")
    })
}

fn operations_command_center_handoff_retry_skipped_reason(
    item: &OperationsCommandCenterItem,
) -> Option<String> {
    if !operations_command_center_handoff_retry_module_supported(item) {
        return Some(format!(
            "{} does not support provider handoff retry from Command Center.",
            item.label.trim()
        ));
    }
    if !operations_command_center_handoff_retry_failure_signal(item) {
        return Some("No failed handoff signal is present for this row.".to_string());
    }
    None
}

fn operations_command_center_handoff_retry_blocked_reason(
    item: &OperationsCommandCenterItem,
) -> Option<String> {
    if !operations_command_center_block_state_clear(&item.blocking_state)
        || !operations_command_center_block_state_clear(&item.blocked_state)
    {
        return Some("Resolve open blockers before retrying this handoff.".to_string());
    }
    if item.resolution_state == "resolved" {
        return Some("Resolved work is closed to handoff retry.".to_string());
    }
    None
}

fn operations_command_center_handoff_retry_message(
    item: &OperationsCommandCenterItem,
    retry_state: &str,
) -> String {
    match retry_state {
        "retry_submitted" => format!("Retry submitted for {}", item.title),
        "blocked" => "Retry blocked until required work is clear.".to_string(),
        "skipped" => "Retry skipped because this row is not eligible.".to_string(),
        _ => "Retry reviewed.".to_string(),
    }
}

fn operations_command_center_activity_record_type(
    item: &OperationsCommandCenterItem,
) -> &'static str {
    match item.module.trim() {
        "loads" => "load",
        "tasks" => "task",
        "edi_tenders" => "edi_tender",
        "tracking" => "tracking",
        "documents" => "document",
        "load_boards" => "load",
        "ltl_orders" => "load",
        "exceptions" => "exception",
        _ => "exception",
    }
}

fn operations_command_center_block_state_clear(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "clear" | "none" | "resolved" | "not_blocked" | "no_blockers"
    )
}

fn operations_command_center_review_source_hash(item: &OperationsCommandCenterItem) -> String {
    let mut hasher = Sha256::new();
    for value in [
        item.id.as_str(),
        item.module.as_str(),
        item.source_route.as_str(),
        item.record_id.as_str(),
        item.title.as_str(),
        item.status.as_str(),
        item.urgency.as_str(),
        item.sla_risk.as_str(),
        item.customer_priority.as_str(),
        item.revenue_impact.as_str(),
        item.assigned_owner.as_str(),
        item.blocking_state.as_str(),
        item.severity.as_str(),
        item.next_action.as_str(),
        item.responsible_role.as_str(),
        item.assignment_state.as_str(),
        item.assignment_source.as_str(),
        item.blocked_state.as_str(),
        item.escalation_state.as_str(),
        item.sla_timer_kind.as_str(),
        item.sla_timer_state.as_str(),
    ] {
        hasher.update(value.trim().as_bytes());
        hasher.update(b"\n");
    }
    if let Some(due_time) = item.due_time {
        hasher.update(due_time.to_rfc3339().as_bytes());
    }
    hasher.update(b"\n");
    if let Some(sla_due_time) = item.sla_timer_due_time {
        hasher.update(sla_due_time.to_rfc3339().as_bytes());
    }
    hex::encode(hasher.finalize())
}

fn validate_operations_export_request(
    payload: &OperationsExportRequest,
) -> Result<(), &'static str> {
    if payload.dataset.trim().is_empty() {
        return Err("operations_export_dataset_required");
    }
    if !operations_export_dataset_allowed(&payload.dataset) {
        return Err("operations_export_dataset_invalid");
    }
    if payload.format.trim().is_empty() {
        return Err("operations_export_format_required");
    }
    if payload.format.trim().eq_ignore_ascii_case("pdf") {
        return Err("operations_export_format_pdf_unsupported");
    }
    if !operations_export_format_allowed(&payload.format) {
        return Err("operations_export_format_invalid");
    }
    if !payload.filters.is_object() {
        return Err("operations_export_filters_invalid");
    }
    if payload.limit.unwrap_or(OPERATIONS_EXPORT_DEFAULT_ROWS) > OPERATIONS_EXPORT_MAX_ROWS {
        return Err("operations_export_limit_exceeded");
    }
    if payload.limit.unwrap_or(OPERATIONS_EXPORT_DEFAULT_ROWS) < 1 {
        return Err("operations_export_limit_invalid");
    }
    if payload.selected_record_ids.len() > OPERATIONS_EXPORT_MAX_ROWS as usize {
        return Err("operations_export_selected_records_exceeded");
    }
    if payload
        .selected_record_ids
        .iter()
        .any(|record_id| record_id.trim().is_empty() || record_id.len() > 128)
    {
        return Err("operations_export_selected_records_invalid");
    }
    required_raw_str(&payload.reason, "operations_export_reason_required")?;
    Ok(())
}

fn operations_retention_policy_response() -> OperationsRetentionPolicyResponse {
    OperationsRetentionPolicyResponse {
        route: "GET /api/operations/retention-policy",
        retention_classes: operations_retention_classes(),
        legal_hold_policy: OperationsLegalHoldPolicy {
            route: "POST /api/operations/legal-holds",
            supported_states: vec!["active", "released"],
            supported_hold_types: vec![
                "litigation",
                "claim",
                "audit",
                "customer_dispute",
                "regulatory",
            ],
            release_requires_reason: true,
            preserves_records: true,
        },
        destructive_delete_policy: OperationsDestructiveDeletePolicy {
            requires_permission: "operations.retention.delete",
            blocks_legal_hold_records: true,
            requires_reason: true,
            audit_operation: "operations_destructive_delete_review",
        },
    }
}

fn operations_retention_classes() -> Vec<OperationsRetentionClass> {
    vec![
        OperationsRetentionClass {
            record_type: "activity",
            retention_days: 2555,
            purge_action: "archive_then_purge",
            legal_hold_preserves_record: true,
            notes: "Operator activity is retained for operational history and investigations.",
        },
        OperationsRetentionClass {
            record_type: "audit",
            retention_days: 3650,
            purge_action: "archive_then_purge",
            legal_hold_preserves_record: true,
            notes: "Audit records are retained longer than operational rows and never hard-deleted while held.",
        },
        OperationsRetentionClass {
            record_type: "exception",
            retention_days: 2555,
            purge_action: "archive_then_purge",
            legal_hold_preserves_record: true,
            notes: "Exception history is retained with related work and escalation context.",
        },
        OperationsRetentionClass {
            record_type: "handoff",
            retention_days: 1095,
            purge_action: "archive_then_purge",
            legal_hold_preserves_record: true,
            notes: "Shift handoffs are retained for ownership and escalation continuity.",
        },
        OperationsRetentionClass {
            record_type: "export",
            retention_days: 3650,
            purge_action: "metadata_retained_content_expires",
            legal_hold_preserves_record: true,
            notes: "Export metadata and filters are retained; generated content is not treated as a permanent source of record.",
        },
        OperationsRetentionClass {
            record_type: "notification",
            retention_days: 1095,
            purge_action: "archive_then_purge",
            legal_hold_preserves_record: true,
            notes: "Notification delivery history is retained for customer and provider dispute review.",
        },
        OperationsRetentionClass {
            record_type: "attachment",
            retention_days: 2555,
            purge_action: "storage_lifecycle_hold_aware",
            legal_hold_preserves_record: true,
            notes: "Attachments follow storage lifecycle rules and are never purged while legal hold is active.",
        },
    ]
}

fn validate_operations_legal_hold_request(
    payload: &OperationsLegalHoldRequest,
) -> Result<(), &'static str> {
    required_raw_str(
        &payload.record_type,
        "operations_legal_hold_record_type_required",
    )?;
    required_raw_str(
        &payload.record_id,
        "operations_legal_hold_record_id_required",
    )?;
    required_raw_str(&payload.hold_state, "operations_legal_hold_state_required")?;
    required_raw_str(&payload.hold_type, "operations_legal_hold_type_required")?;
    required_raw_str(&payload.reason, "operations_legal_hold_reason_required")?;
    if !operations_retention_record_type_allowed(&payload.record_type) {
        return Err("operations_legal_hold_record_type_invalid");
    }
    let state = normalize_operations_legal_hold_state(&payload.hold_state);
    if !matches!(state.as_str(), "active" | "released") {
        return Err("operations_legal_hold_state_invalid");
    }
    if !operations_legal_hold_type_allowed(&payload.hold_type) {
        return Err("operations_legal_hold_type_invalid");
    }
    if state == "released"
        && payload
            .release_reason
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        return Err("operations_legal_hold_release_reason_required");
    }
    Ok(())
}

fn operations_destructive_delete_decision(
    record_type: &str,
    has_active_legal_hold: bool,
    user: &AuthUser,
) -> OperationsDestructiveDeleteDecision {
    if !operations_retention_record_type_allowed(record_type) {
        return OperationsDestructiveDeleteDecision {
            state: "blocked".to_string(),
            reason_code: "retention_record_type_invalid".to_string(),
            next_action: "Select a supported retained Operations record type.".to_string(),
        };
    }
    if has_active_legal_hold {
        return OperationsDestructiveDeleteDecision {
            state: "blocked".to_string(),
            reason_code: "legal_hold_active".to_string(),
            next_action: "Release the legal hold with approval before any destructive action."
                .to_string(),
        };
    }
    if !can_perform_operations_destructive_delete(user) {
        return OperationsDestructiveDeleteDecision {
            state: "blocked".to_string(),
            reason_code: "destructive_delete_not_permitted".to_string(),
            next_action: "Ask an administrator with retention delete access to review.".to_string(),
        };
    }
    OperationsDestructiveDeleteDecision {
        state: "allowed".to_string(),
        reason_code: "destructive_delete_permitted".to_string(),
        next_action: "Record a reason and audit the destructive action before execution."
            .to_string(),
    }
}

fn operations_retention_record_type_allowed(record_type: &str) -> bool {
    let normalized = normalize_operations_retention_record_type(record_type);
    operations_retention_classes()
        .iter()
        .any(|class| class.record_type == normalized)
}

fn operations_legal_hold_type_allowed(hold_type: &str) -> bool {
    matches!(
        normalize_operations_legal_hold_type(hold_type).as_str(),
        "litigation" | "claim" | "audit" | "customer_dispute" | "regulatory"
    )
}

fn normalize_operations_retention_record_type(record_type: &str) -> String {
    record_type
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .replace(' ', "_")
}

fn normalize_operations_legal_hold_state(state: &str) -> String {
    state.trim().to_ascii_lowercase().replace('-', "_")
}

fn normalize_operations_legal_hold_type(hold_type: &str) -> String {
    hold_type
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .replace(' ', "_")
}

fn operations_export_dataset_allowed(dataset: &str) -> bool {
    matches!(
        normalize_operations_export_dataset(dataset).as_str(),
        "command_center" | "exceptions" | "data_quality"
    )
}

fn operations_export_format_allowed(format: &str) -> bool {
    matches!(
        normalize_operations_export_format(format).as_str(),
        "json" | "csv" | "excel"
    )
}

fn normalize_operations_export_dataset(dataset: &str) -> String {
    dataset
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .replace(' ', "_")
}

fn normalize_operations_export_format(format: &str) -> String {
    match format.trim().to_ascii_lowercase().as_str() {
        "xls" | "xlsx" | "excel" => "excel".to_string(),
        other => other.to_string(),
    }
}

fn operations_export_limit(limit: Option<i64>) -> i64 {
    limit
        .unwrap_or(OPERATIONS_EXPORT_DEFAULT_ROWS)
        .clamp(1, OPERATIONS_EXPORT_MAX_ROWS)
}

fn operations_export_filter_metadata(
    payload: &OperationsExportRequest,
    resolved_limit: i64,
) -> serde_json::Value {
    serde_json::json!({
        "dataset": normalize_operations_export_dataset(&payload.dataset),
        "format": normalize_operations_export_format(&payload.format),
        "requested_limit": resolved_limit,
        "filters": payload.filters,
    })
}

fn operations_export_filters_from_metadata(metadata: &serde_json::Value) -> serde_json::Value {
    metadata
        .get("filters")
        .filter(|filters| filters.is_object())
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}))
}

fn operations_export_limit_from_metadata(metadata: &serde_json::Value) -> Option<i64> {
    metadata
        .get("requested_limit")
        .and_then(|limit| limit.as_i64())
}

fn operations_export_selected_records_metadata(
    selected_record_ids: &[String],
) -> serde_json::Value {
    serde_json::Value::Array(
        selected_record_ids
            .iter()
            .map(|record_id| serde_json::Value::String(record_id.trim().to_string()))
            .collect(),
    )
}

fn operations_export_file_metadata(
    dataset: &str,
    format: &str,
    export_id: &str,
) -> OperationsExportFileMetadata {
    let dataset = normalize_operations_export_dataset(dataset).replace('_', "-");
    let export_id = operations_export_filename_token(export_id);
    let format = normalize_operations_export_format(format);
    let (extension, content_type) = match format.as_str() {
        "csv" => ("csv", "text/csv; charset=utf-8"),
        "excel" => ("xls", "application/vnd.ms-excel; charset=utf-8"),
        "json" => ("json", "application/json; charset=utf-8"),
        _ => ("json", "application/json; charset=utf-8"),
    };
    OperationsExportFileMetadata {
        filename: format!("saber-operations-{dataset}-{export_id}.{extension}"),
        content_type,
    }
}

fn operations_export_filename_token(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(*ch, '-' | '_'))
        .take(64)
        .collect::<String>()
}

fn operations_export_headers(dataset: &str) -> &'static [&'static str] {
    match normalize_operations_export_dataset(dataset).as_str() {
        "exceptions" => &[
            "id",
            "severity",
            "owner",
            "reason_code",
            "reason",
            "blocking_status",
            "next_action",
            "due_time",
            "source_module",
            "source_route",
            "related_records",
            "responsible_role",
            "assignment_state",
            "blocked_state",
            "audit_trail",
            "reassignment_history",
        ],
        "data_quality" => &[
            "id",
            "issue_type",
            "module",
            "record_type",
            "record_id",
            "source_route",
            "correction_route",
            "owner",
            "severity",
            "message",
            "correction_status",
            "reason",
            "detected_at",
            "tenant_scope",
        ],
        _ => &[
            "id",
            "module",
            "label",
            "source_route",
            "record_id",
            "title",
            "status",
            "urgency",
            "sla_risk",
            "customer_priority",
            "revenue_impact",
            "assigned_owner",
            "due_time",
            "blocking_state",
            "customer",
            "carrier",
            "severity",
            "next_action",
            "responsible_role",
            "assignment_state",
            "assignment_source",
            "blocked_state",
            "escalation_state",
            "sla_timer_kind",
            "sla_timer_state",
            "sla_timer_due_time",
        ],
    }
}

fn operations_export_csv(dataset: &str, rows: &[serde_json::Value]) -> String {
    let headers = operations_export_headers(dataset);
    let mut output = Vec::with_capacity(rows.len() + 1);
    output.push(
        headers
            .iter()
            .map(|header| operations_export_heading(header))
            .collect::<Vec<_>>()
            .join(","),
    );
    for row in rows {
        output.push(
            headers
                .iter()
                .map(|header| operations_export_csv_cell(row.get(*header)))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    output.join("\n")
}

fn operations_export_heading(header: &str) -> String {
    header
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn operations_export_csv_cell(value: Option<&serde_json::Value>) -> String {
    let (mut raw, neutralize_formula) = match value {
        Some(serde_json::Value::Null) | None => (String::new(), false),
        Some(serde_json::Value::String(value)) => (value.clone(), true),
        Some(serde_json::Value::Bool(true)) => ("Yes".to_string(), false),
        Some(serde_json::Value::Bool(false)) => ("No".to_string(), false),
        Some(serde_json::Value::Number(value)) => (value.to_string(), false),
        Some(value) => (serde_json::to_string(value).unwrap_or_default(), true),
    };
    raw = raw.replace("\r\n", "\n").replace('\r', "\n");

    if neutralize_formula && operations_export_formula_like_cell(&raw) {
        raw = format!("'{raw}");
    }

    if raw.contains(',') || raw.contains('"') || raw.contains('\n') {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw
    }
}

fn operations_export_formula_like_cell(value: &str) -> bool {
    matches!(
        value.trim_start().chars().next(),
        Some('=' | '+' | '-' | '@')
    )
}

fn operations_export_download_response(export: &OperationsExportResponse) -> Response {
    let file_metadata =
        operations_export_file_metadata(&export.dataset, &export.format, &export.export_id);
    let body = match normalize_operations_export_format(&export.format).as_str() {
        "csv" => operations_export_csv(&export.dataset, &export.rows),
        "excel" => format!(
            "\u{feff}{}",
            operations_export_csv(&export.dataset, &export.rows)
        ),
        "json" => serde_json::to_string_pretty(export).unwrap_or_else(|_| "{}".to_string()),
        _ => serde_json::to_string_pretty(export).unwrap_or_else(|_| "{}".to_string()),
    };
    let disposition = format!("attachment; filename=\"{}\"", file_metadata.filename);
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(file_metadata.content_type),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    response
}

fn operations_export_command_center_query(
    filters: &serde_json::Value,
    limit: i64,
) -> OperationsCommandCenterQuery {
    OperationsCommandCenterQuery {
        limit: Some(limit),
        q: json_filter_string(filters, "q"),
        module: json_filter_string(filters, "module"),
        owner: json_filter_string(filters, "owner"),
        customer: json_filter_string(filters, "customer"),
        carrier: json_filter_string(filters, "carrier"),
        severity: json_filter_string(filters, "severity"),
        due_window: json_filter_string(filters, "due_window"),
        responsible_role: json_filter_string(filters, "responsible_role"),
        assignment_state: json_filter_string(filters, "assignment_state"),
        assignment_source: json_filter_string(filters, "assignment_source"),
        blocked_state: json_filter_string(filters, "blocked_state"),
        snooze_state: json_filter_string(filters, "snooze_state"),
        unresolved_blockers: json_filter_bool(filters, "unresolved_blockers"),
        sort: json_filter_string(filters, "sort"),
        cursor: None,
    }
}

fn operations_export_exception_query(
    filters: &serde_json::Value,
    limit: i64,
) -> OperationsExceptionQuery {
    OperationsExceptionQuery {
        module: json_filter_string(filters, "module"),
        severity: json_filter_string(filters, "severity"),
        owner: json_filter_string(filters, "owner"),
        include_audit: json_filter_bool(filters, "include_audit"),
        limit: Some(limit),
        cursor: None,
    }
}

fn operations_export_data_quality_query(
    filters: &serde_json::Value,
    limit: i64,
) -> OperationsDataQualityQuery {
    OperationsDataQualityQuery {
        module: json_filter_string(filters, "module"),
        issue_type: json_filter_string(filters, "issue_type"),
        status: json_filter_string(filters, "status"),
        owner: json_filter_string(filters, "owner"),
        limit: Some(limit),
        cursor: None,
    }
}

fn json_filter_string(filters: &serde_json::Value, key: &str) -> Option<String> {
    filters
        .get(key)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn json_filter_bool(filters: &serde_json::Value, key: &str) -> Option<bool> {
    filters.get(key).and_then(|value| value.as_bool())
}

fn operations_bulk_review_action_is_risky(action: &str) -> bool {
    matches!(
        action.trim().to_ascii_lowercase().as_str(),
        "resolve_exceptions"
            | "assign_owner"
            | "escalate"
            | "reopen"
            | "status_update"
            | "publish"
            | "retry_webhook"
    )
}

fn operations_bulk_review_plan(
    payload: &OperationsBulkReviewRequest,
    has_permission: bool,
) -> OperationsBulkReviewResponse {
    let per_record_results = payload
        .record_ids
        .iter()
        .map(|record_id| operations_bulk_review_record_result(record_id, has_permission))
        .collect::<Vec<_>>();
    let affected_count = per_record_results
        .iter()
        .filter(|result| result.state == "affected")
        .count() as i32;
    let skipped_count = per_record_results
        .iter()
        .filter(|result| result.state == "skipped")
        .count() as i32;
    let blocked_count = per_record_results
        .iter()
        .filter(|result| result.state == "blocked")
        .count() as i32;

    OperationsBulkReviewResponse {
        route: "POST /api/operations/bulk-review",
        action: payload.action.trim().to_ascii_lowercase(),
        confirmed: payload.confirm,
        reason: payload
            .reason
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        idempotency_key: payload.idempotency_key.trim().to_string(),
        audit_envelope_id: "pending".to_string(),
        affected_count,
        skipped_count,
        blocked_count,
        per_record_results,
    }
}

fn operations_bulk_review_record_result(
    record_id: &str,
    has_permission: bool,
) -> OperationsBulkReviewRecordResult {
    let record_id = record_id.trim();
    let Some((record_type, id)) = record_id.split_once(':') else {
        return OperationsBulkReviewRecordResult {
            record_id: record_id.to_string(),
            record_type: "unknown".to_string(),
            state: "skipped".to_string(),
            reason: "Record id must include a type prefix".to_string(),
            next_action: "Skip this record or correct the id".to_string(),
        };
    };

    if !has_permission {
        return OperationsBulkReviewRecordResult {
            record_id: record_id.to_string(),
            record_type: record_type.to_string(),
            state: "blocked".to_string(),
            reason: "Permission denied".to_string(),
            next_action: "Ask an Operations admin to review this action".to_string(),
        };
    }

    if id.eq_ignore_ascii_case("blocked") {
        return OperationsBulkReviewRecordResult {
            record_id: record_id.to_string(),
            record_type: record_type.to_string(),
            state: "blocked".to_string(),
            reason: "Record is blocked by current Operations state".to_string(),
            next_action: "Resolve the blocker before bulk action".to_string(),
        };
    }

    OperationsBulkReviewRecordResult {
        record_id: record_id.to_string(),
        record_type: record_type.to_string(),
        state: "affected".to_string(),
        reason: "Eligible for requested bulk action".to_string(),
        next_action: "Confirm before mutation".to_string(),
    }
}

fn default_operations_reason_codes() -> Vec<OperationsReasonCodeConfig> {
    [
        (
            "tracking",
            "late_delivery",
            "Late delivery",
            "created",
            "Review delivery risk",
            "high",
            "delivery_risk",
        ),
        (
            "tracking",
            "late_pickup",
            "Late pickup",
            "created",
            "Review pickup risk",
            "high",
            "pickup_risk",
        ),
        (
            "tracking",
            "carrier_confirmed",
            "Carrier confirmed",
            "resolved",
            "Close tracking exception",
            "normal",
            "tracking_update_deadline",
        ),
        (
            "tracking",
            "dispatcher_correction",
            "Dispatcher correction",
            "updated",
            "Review corrected tracking state",
            "normal",
            "tracking_update_deadline",
        ),
        (
            "edi_tenders",
            "tender_response_overdue",
            "Tender response overdue",
            "created",
            "Review tender response",
            "high",
            "tender_response_deadline",
        ),
        (
            "documents",
            "missing_document",
            "Missing document",
            "created",
            "Request required document",
            "high",
            "document_deadline",
        ),
        (
            "tasks",
            "owner_change",
            "Owner change",
            "assigned",
            "Continue assigned work",
            "normal",
            "task_deadline",
        ),
        (
            "load_boards",
            "sync_failed",
            "Sync failed",
            "created",
            "Review load board sync",
            "high",
            "loadboard_sync_deadline",
        ),
        (
            "ltl_orders",
            "terminal_delay",
            "Terminal delay",
            "created",
            "Review LTL order deadline",
            "high",
            "ltl_order_deadline",
        ),
        (
            "operations",
            "supervisor_review",
            "Supervisor review",
            "escalated",
            "Supervisor review required",
            "critical",
            "operations_deadline",
        ),
        (
            "operations",
            "no_action_required",
            "No action required",
            "suppressed",
            "Keep audit evidence",
            "normal",
            "operations_deadline",
        ),
        (
            "operations",
            "work_complete",
            "Work complete",
            "closed",
            "No further action",
            "normal",
            "operations_deadline",
        ),
    ]
    .into_iter()
    .map(
        |(module, code, label, action, next_action, severity, sla_impact)| {
            OperationsReasonCodeConfig {
                code: code.to_string(),
                label: label.to_string(),
                module: module.to_string(),
                action: action.to_string(),
                next_action: next_action.to_string(),
                severity: severity.to_string(),
                sla_impact: sla_impact.to_string(),
                company_specific: false,
                approval_state: "approved".to_string(),
                active: true,
            }
        },
    )
    .collect()
}

fn validate_operations_reason_code(
    catalog: &[OperationsReasonCodeConfig],
    module: &str,
    action: &str,
    reason_code: &str,
) -> Result<(), &'static str> {
    let module = normalize_operations_module_token(module);
    let action = normalize_reason_code_action(action);
    let reason_code = normalize_reason_code_token(reason_code);
    let Some(config) = catalog.iter().find(|config| {
        config.module == module && config.action == action && config.code == reason_code
    }) else {
        return Err("operations_reason_code_invalid");
    };

    if !config.active {
        return Err("operations_reason_code_inactive");
    }
    if config.company_specific && config.approval_state != "approved" {
        return Err("operations_reason_code_not_approved");
    }
    Ok(())
}

fn validate_operations_reason_code_request(
    payload: &OperationsReasonCodeMutationRequest,
) -> Result<(), &'static str> {
    required_raw_str(&payload.code, "operations_reason_code_required")?;
    required_raw_str(&payload.label, "operations_reason_code_label_required")?;
    required_raw_str(&payload.module, "operations_reason_code_module_required")?;
    required_raw_str(&payload.action, "operations_reason_code_action_required")?;
    required_raw_str(
        &payload.next_action,
        "operations_reason_code_next_action_required",
    )?;
    required_raw_str(
        &payload.severity,
        "operations_reason_code_severity_required",
    )?;
    required_raw_str(
        &payload.sla_impact,
        "operations_reason_code_sla_impact_required",
    )?;
    required_raw_str(
        &payload.reason,
        "operations_reason_code_change_reason_required",
    )?;

    let module = normalize_operations_module_token(&payload.module);
    if !operations_modules()
        .iter()
        .any(|(supported, _)| *supported == module)
        && !matches!(module.as_str(), "billing" | "operations")
    {
        return Err("operations_reason_code_module_invalid");
    }
    if !matches!(
        normalize_reason_code_action(&payload.action).as_str(),
        "created"
            | "updated"
            | "assigned"
            | "escalated"
            | "resolved"
            | "reopened"
            | "suppressed"
            | "closed"
    ) {
        return Err("operations_reason_code_action_invalid");
    }
    if !matches!(
        payload.severity.trim().to_ascii_lowercase().as_str(),
        "normal" | "high" | "critical"
    ) {
        return Err("operations_reason_code_severity_invalid");
    }
    if normalize_reason_code_sla_impact(&payload.sla_impact) == "invalid" {
        return Err("operations_reason_code_sla_impact_invalid");
    }
    if !matches!(
        normalize_reason_code_approval_state(payload.approval_state.as_deref()),
        "pending" | "approved" | "rejected"
    ) {
        return Err("operations_reason_code_approval_state_invalid");
    }
    Ok(())
}

fn validate_operations_handoff_request(
    payload: &OperationsHandoffMutationRequest,
) -> Result<(), &'static str> {
    required_raw_str(&payload.shift_name, "operations_handoff_shift_required")?;
    required_raw_str(
        &payload.from_owner,
        "operations_handoff_from_owner_required",
    )?;
    required_raw_str(&payload.to_owner, "operations_handoff_to_owner_required")?;
    required_raw_str(&payload.note, "operations_handoff_note_required")?;
    required_raw_str(&payload.reason, "operations_handoff_reason_required")?;
    if clean_handoff_text_list(&payload.next_actions).is_empty() {
        return Err("operations_handoff_next_action_required");
    }
    if payload.related_records.is_empty() {
        return Err("operations_handoff_related_record_required");
    }
    if payload.related_records.len() > 50 {
        return Err("operations_handoff_related_record_limit_exceeded");
    }
    for record in &payload.related_records {
        required_raw_str(
            &record.record_type,
            "operations_handoff_record_type_required",
        )?;
        required_raw_str(&record.record_id, "operations_handoff_record_id_required")?;
        required_raw_str(&record.route, "operations_handoff_record_route_required")?;
        let record_type = normalize_handoff_record_type(&record.record_type);
        if !operations_handoff_record_type_allowed(&record_type) {
            return Err("operations_handoff_record_type_invalid");
        }
    }
    Ok(())
}

fn validate_operations_supervisor_review_request(
    payload: &OperationsSupervisorReviewMutationRequest,
) -> Result<(), &'static str> {
    required_raw_str(
        &payload.review_type,
        "operations_supervisor_review_type_required",
    )?;
    required_raw_str(
        &payload.source_module,
        "operations_supervisor_review_source_module_required",
    )?;
    required_raw_str(
        &payload.source_route,
        "operations_supervisor_review_source_route_required",
    )?;
    required_raw_str(
        &payload.related_record_type,
        "operations_supervisor_review_record_type_required",
    )?;
    required_raw_str(
        &payload.related_record_id,
        "operations_supervisor_review_record_id_required",
    )?;
    required_raw_str(
        &payload.severity,
        "operations_supervisor_review_severity_required",
    )?;
    required_raw_str(
        &payload.reason,
        "operations_supervisor_review_reason_required",
    )?;
    required_raw_str(
        &payload.requested_action,
        "operations_supervisor_review_requested_action_required",
    )?;

    if !operations_supervisor_review_type_allowed(&normalize_supervisor_review_type(
        &payload.review_type,
    )) {
        return Err("operations_supervisor_review_type_invalid");
    }

    let module = normalize_operations_module_token(&payload.source_module);
    if !operations_modules()
        .iter()
        .any(|(supported, _)| *supported == module)
        && !matches!(module.as_str(), "billing" | "operations")
    {
        return Err("operations_supervisor_review_source_module_invalid");
    }

    let record_type = normalize_handoff_record_type(&payload.related_record_type);
    if !operations_handoff_record_type_allowed(&record_type) {
        return Err("operations_supervisor_review_record_type_invalid");
    }

    if !matches!(
        payload.severity.trim().to_ascii_lowercase().as_str(),
        "normal" | "high" | "critical"
    ) {
        return Err("operations_supervisor_review_severity_invalid");
    }

    if clean_handoff_text_list(&payload.risk_factors).is_empty() {
        return Err("operations_supervisor_review_risk_factor_required");
    }

    Ok(())
}

fn validate_operations_supervisor_review_decision(
    payload: &OperationsSupervisorReviewDecisionRequest,
) -> Result<(), &'static str> {
    required_raw_str(
        &payload.action,
        "operations_supervisor_review_decision_required",
    )?;
    required_raw_str(
        &payload.reason,
        "operations_supervisor_review_decision_reason_required",
    )?;

    let action = normalize_supervisor_review_decision(&payload.action);
    if !matches!(
        action.as_str(),
        "approve" | "reject" | "request_info" | "assign"
    ) {
        return Err("operations_supervisor_review_decision_invalid");
    }

    if action == "assign"
        && payload
            .assigned_owner
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        return Err("operations_supervisor_review_assigned_owner_required");
    }

    Ok(())
}

fn validate_operations_data_quality_correction(
    payload: &OperationsDataQualityCorrectionRequest,
) -> Result<(), &'static str> {
    required_raw_str(
        &payload.status,
        "operations_data_quality_correction_status_required",
    )?;
    required_raw_str(
        &payload.reason,
        "operations_data_quality_correction_reason_required",
    )?;
    let status = normalize_data_quality_correction_status(&payload.status);
    if !operations_data_quality_correction_status_allowed(&status) {
        return Err("operations_data_quality_correction_status_invalid");
    }
    if matches!(status.as_str(), "in_progress" | "routed")
        && payload
            .owner
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        return Err("operations_data_quality_correction_owner_required");
    }
    Ok(())
}

fn operations_detect_data_quality_issues(
    items: &[OperationsCommandCenterItem],
    detected_at: DateTime<Utc>,
    correction_statuses: &[OperationsDataQualityCorrectionStatus],
) -> Vec<OperationsDataQualityIssue> {
    let mut issues = Vec::new();
    for item in items {
        if operations_item_owner_missing(item) {
            issues.push(operations_data_quality_issue(
                item,
                "missing_owner",
                "high",
                "Assign an owner before this work can move safely.",
                detected_at,
                correction_statuses,
            ));
        }
        if item
            .customer
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
            && matches!(
                item.module.as_str(),
                "loads" | "tracking" | "edi_tenders" | "ltl_orders"
            )
        {
            issues.push(operations_data_quality_issue(
                item,
                "missing_customer",
                "high",
                "Add a customer before customer-facing work continues.",
                detected_at,
                correction_statuses,
            ));
        }
        if item
            .carrier
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
            && matches!(
                item.module.as_str(),
                "loads" | "tracking" | "ltl_orders" | "load_boards"
            )
        {
            issues.push(operations_data_quality_issue(
                item,
                "missing_carrier",
                "normal",
                "Add a carrier or keep this in an unassigned workflow.",
                detected_at,
                correction_statuses,
            ));
        }
        if operations_item_has_impossible_date(item, detected_at) {
            issues.push(operations_data_quality_issue(
                item,
                "impossible_date",
                "critical",
                "Correct the date before SLA or customer updates are trusted.",
                detected_at,
                correction_statuses,
            ));
        }
        if !operations_item_status_allowed(item) {
            issues.push(operations_data_quality_issue(
                item,
                "invalid_status",
                "high",
                "Move this record back to a supported workflow status.",
                detected_at,
                correction_statuses,
            ));
        }
        if item.source_route.trim().is_empty() || item.record_id.trim().is_empty() {
            issues.push(operations_data_quality_issue(
                item,
                "orphaned_record",
                "critical",
                "Reconnect this work to a real record before action.",
                detected_at,
                correction_statuses,
            ));
        }
        if item.module == "documents"
            && matches!(
                item.status.trim().to_ascii_lowercase().as_str(),
                "missing" | "missing_required" | "required_missing"
            )
        {
            issues.push(operations_data_quality_issue(
                item,
                "missing_document",
                "high",
                "Request or upload the required document.",
                detected_at,
                correction_statuses,
            ));
        }
    }

    for item in operations_duplicate_reference_items(items) {
        issues.push(operations_data_quality_issue(
            item,
            "duplicate_reference",
            "high",
            "Review duplicate references before dispatch or billing actions.",
            detected_at,
            correction_statuses,
        ));
    }

    issues
}

fn operations_data_quality_issue(
    item: &OperationsCommandCenterItem,
    issue_type: &str,
    severity: &str,
    message: &str,
    detected_at: DateTime<Utc>,
    correction_statuses: &[OperationsDataQualityCorrectionStatus],
) -> OperationsDataQualityIssue {
    let id = operations_data_quality_issue_id(item, issue_type);
    let correction = correction_statuses
        .iter()
        .find(|status| status.issue_id == id);
    let owner = correction
        .map(|status| status.owner.clone())
        .unwrap_or_else(|| operations_data_quality_owner(item, issue_type));

    OperationsDataQualityIssue {
        id,
        issue_type: issue_type.to_string(),
        module: item.module.clone(),
        record_type: operations_data_quality_record_type(&item.module).to_string(),
        record_id: item.record_id.clone(),
        source_route: item.source_route.trim().to_string(),
        correction_route: operations_data_quality_correction_route(item, issue_type),
        owner,
        severity: severity.to_string(),
        message: message.to_string(),
        correction_status: correction
            .map(|status| status.status.clone())
            .unwrap_or_else(|| "open".to_string()),
        reason: correction.map(|status| status.reason.clone()),
        detected_at: correction
            .map(|status| status.updated_at)
            .unwrap_or(detected_at),
        tenant_scope: "company".to_string(),
    }
}

fn operations_data_quality_issue_id(
    item: &OperationsCommandCenterItem,
    issue_type: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(item.module.as_bytes());
    hasher.update(b":");
    hasher.update(item.record_id.trim().as_bytes());
    hasher.update(b":");
    hasher.update(issue_type.as_bytes());
    let digest = hasher.finalize();
    format!("{digest:x}")
}

fn operations_item_owner_missing(item: &OperationsCommandCenterItem) -> bool {
    let owner = item.assigned_owner.trim();
    owner.is_empty()
        || owner.eq_ignore_ascii_case("unassigned")
        || matches!(
            item.assignment_state.as_str(),
            "manual_assignment_required" | "ownership_blocked"
        )
}

fn operations_item_has_impossible_date(
    item: &OperationsCommandCenterItem,
    detected_at: DateTime<Utc>,
) -> bool {
    let Some(due_time) = item.due_time else {
        return false;
    };
    due_time < detected_at - chrono::Duration::days(365 * 5)
        || due_time > detected_at + chrono::Duration::days(365 * 3)
}

fn operations_item_status_allowed(item: &OperationsCommandCenterItem) -> bool {
    let status = item.status.trim().to_ascii_lowercase();
    if status.is_empty() {
        return false;
    }
    matches!(
        status.as_str(),
        "open"
            | "new"
            | "pending"
            | "assigned"
            | "covered"
            | "in_transit"
            | "delivered"
            | "completed"
            | "closed"
            | "resolved"
            | "reopened"
            | "escalated"
            | "needs_review"
            | "missing"
            | "failed"
            | "stale"
            | "queued"
            | "posted"
            | "accepted"
            | "rejected"
            | "cancelled"
            | "canceled"
            | "hold"
            | "blocked"
            | "waiting"
    )
}

fn operations_duplicate_reference_items(
    items: &[OperationsCommandCenterItem],
) -> Vec<&OperationsCommandCenterItem> {
    let mut counts = std::collections::HashMap::<(&str, &str), usize>::new();
    for item in items {
        let record_id = item.record_id.trim();
        if !record_id.is_empty() {
            *counts.entry((item.module.as_str(), record_id)).or_default() += 1;
        }
    }
    items
        .iter()
        .filter(|item| {
            counts
                .get(&(item.module.as_str(), item.record_id.trim()))
                .copied()
                .unwrap_or_default()
                > 1
        })
        .collect()
}

fn operations_data_quality_owner(item: &OperationsCommandCenterItem, issue_type: &str) -> String {
    match issue_type {
        "missing_document" => "Document owner".to_string(),
        "missing_customer" => "CSR queue".to_string(),
        "missing_carrier" => "Dispatch queue".to_string(),
        "impossible_date" => "Operations manager".to_string(),
        "invalid_status" | "orphaned_record" | "duplicate_reference" => {
            "Data quality queue".to_string()
        }
        _ => empty_to_unassigned(&item.assigned_owner),
    }
}

fn operations_data_quality_record_type(module: &str) -> &'static str {
    match module {
        "loads" => "load",
        "tasks" => "task",
        "edi_tenders" => "edi_tender",
        "tracking" => "tracking",
        "documents" => "document",
        "load_boards" => "load_board",
        "ltl_orders" => "ltl_order",
        _ => "operations_record",
    }
}

fn operations_data_quality_correction_route(
    item: &OperationsCommandCenterItem,
    issue_type: &str,
) -> String {
    match issue_type {
        "missing_owner" => format!("/tasks?related={}", item.record_id),
        "missing_customer" => format!("/customers?record={}", item.record_id),
        "missing_carrier" => format!("/carriers?record={}", item.record_id),
        "missing_document" => format!("/documents?record={}", item.record_id),
        "impossible_date" => item.source_route.trim().to_string(),
        "invalid_status" => item.source_route.trim().to_string(),
        "duplicate_reference" => format!("/search?q={}", item.record_id),
        "orphaned_record" => "/operations/data-quality".to_string(),
        _ => item.source_route.trim().to_string(),
    }
}

fn normalize_data_quality_correction_status(value: &str) -> String {
    match normalize_reason_code_token(value).as_str() {
        "open" | "new" => "open".to_string(),
        "routed" | "assigned" => "routed".to_string(),
        "progress" | "in_progress" => "in_progress".to_string(),
        "resolved" | "fixed" | "complete" => "resolved".to_string(),
        "dismissed" | "ignore" | "ignored" => "dismissed".to_string(),
        other => other.to_string(),
    }
}

fn operations_data_quality_correction_status_allowed(status: &str) -> bool {
    matches!(
        status,
        "open" | "routed" | "in_progress" | "resolved" | "dismissed"
    )
}

fn operations_supervisor_review_from_record(
    record: OperationsSupervisorReviewRecord,
) -> OperationsSupervisorReview {
    OperationsSupervisorReview {
        id: record.id.to_string(),
        review_type: record.review_type,
        source_module: record.source_module,
        source_route: record.source_route,
        related_record_type: record.related_record_type,
        related_record_id: record.related_record_id,
        severity: record.severity,
        status: record.status,
        owner: record.owner,
        reason: record.reason,
        requested_action: record.requested_action,
        risk_factors: record.risk_factors,
        decision: record.decision,
        decision_reason: record.decision_reason,
        assigned_owner: record.assigned_owner,
        reviewer: record.reviewer_email,
        created_by: record.created_by_email,
        created_at: record.created_at,
        decided_at: record.decided_at,
    }
}

fn normalize_supervisor_review_type(value: &str) -> String {
    match normalize_reason_code_token(value).as_str() {
        "risky" | "risky_override" | "override" => "risky_override".to_string(),
        "stale_owner" | "stale_ownership" | "ownership" => "stale_ownership".to_string(),
        "missed_sla" | "sla_miss" | "missed_deadline" => "missed_sla".to_string(),
        "bulk" | "bulk_change" | "bulk_action" => "bulk_change".to_string(),
        "repeat_failure" | "repeated_failure" | "repeated_failures" => {
            "repeated_failure".to_string()
        }
        other => other.to_string(),
    }
}

fn operations_supervisor_review_type_allowed(review_type: &str) -> bool {
    matches!(
        review_type,
        "risky_override" | "stale_ownership" | "missed_sla" | "bulk_change" | "repeated_failure"
    )
}

fn normalize_supervisor_review_status(value: &str) -> String {
    match normalize_reason_code_token(value).as_str() {
        "open" | "pending" => "pending".to_string(),
        "approved" | "approve" => "approved".to_string(),
        "rejected" | "reject" => "rejected".to_string(),
        "info" | "info_requested" | "request_info" => "info_requested".to_string(),
        "assigned" | "assign" => "assigned".to_string(),
        other => other.to_string(),
    }
}

fn normalize_supervisor_review_decision(value: &str) -> String {
    match normalize_reason_code_token(value).as_str() {
        "approved" | "approve" => "approve".to_string(),
        "rejected" | "reject" => "reject".to_string(),
        "info" | "info_requested" | "request_info" => "request_info".to_string(),
        "assigned" | "assign" => "assign".to_string(),
        other => other.to_string(),
    }
}

fn operations_handoff_from_record(
    record: OperationsHandoffRecord,
    related_records: Vec<OperationsHandoffRelatedRecord>,
) -> OperationsHandoff {
    OperationsHandoff {
        id: record.id.to_string(),
        shift_name: record.shift_name,
        from_owner: record.from_owner,
        to_owner: record.to_owner,
        note: record.note,
        unresolved_blockers: record.unresolved_blockers,
        next_actions: record.next_actions,
        related_records,
        created_by: record.created_by_email,
        created_at: record.created_at,
        redaction_state: "visible".to_string(),
    }
}

fn permission_filter_operations_handoff(
    mut handoff: OperationsHandoff,
    include_restricted: bool,
) -> OperationsHandoff {
    if !include_restricted {
        handoff.note = "Restricted".to_string();
        handoff.redaction_state = "restricted".to_string();
    }
    handoff
}

fn normalize_handoff_related_records(
    records: &[OperationsHandoffRelatedRecord],
) -> Vec<OperationsHandoffRelatedRecord> {
    records
        .iter()
        .map(|record| OperationsHandoffRelatedRecord {
            record_type: normalize_handoff_record_type(&record.record_type),
            record_id: record.record_id.trim().to_string(),
            route: record.route.trim().to_string(),
        })
        .collect()
}

fn clean_handoff_text_list(values: &[String]) -> Vec<String> {
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn normalize_handoff_record_type(value: &str) -> String {
    match normalize_reason_code_token(value).as_str() {
        "edi" | "edi_tender" | "edi_tenders" => "edi_tender".to_string(),
        "loadboard" | "load_board" | "load_boards" => "load_board".to_string(),
        "ltl" | "ltl_order" | "ltl_orders" => "ltl_order".to_string(),
        other => other.to_string(),
    }
}

fn operations_handoff_record_type_allowed(record_type: &str) -> bool {
    matches!(
        record_type,
        "load"
            | "task"
            | "edi_tender"
            | "tracking"
            | "document"
            | "ltl_order"
            | "exception"
            | "load_board"
            | "carrier"
            | "customer"
    )
}

fn operations_reason_code_label(catalog: &[OperationsReasonCodeConfig], code: &str) -> String {
    let token = normalize_reason_code_token(code);
    catalog
        .iter()
        .find(|config| config.code == token)
        .map(|config| config.label.clone())
        .unwrap_or_else(|| fallback_reason_code_label(&token))
}

fn fallback_reason_code_label(code: &str) -> String {
    code.split('_')
        .filter(|part| !part.is_empty())
        .enumerate()
        .map(|(index, part)| {
            if index == 0 {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            } else {
                part.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_reason_code_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn normalize_operations_module_token(value: &str) -> String {
    let token = normalize_reason_code_token(value);
    match token.as_str() {
        "edi" | "edi_tender" | "edi_tenders" => "edi_tenders".to_string(),
        "loadboards" | "load_board" | "load_boards" => "load_boards".to_string(),
        "ltl" | "ltl_order" | "ltl_orders" => "ltl_orders".to_string(),
        _ => token,
    }
}

fn normalize_reason_code_action(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "create" | "created" => "created".to_string(),
        "update" | "updated" => "updated".to_string(),
        "assign" | "assigned" => "assigned".to_string(),
        "escalate" | "escalated" => "escalated".to_string(),
        "resolve" | "resolved" => "resolved".to_string(),
        "reopen" | "reopened" => "reopened".to_string(),
        "suppress" | "suppressed" => "suppressed".to_string(),
        "close" | "closed" => "closed".to_string(),
        other => normalize_reason_code_token(other),
    }
}

fn normalize_reason_code_sla_impact(value: &str) -> String {
    let token = normalize_reason_code_token(value);
    if matches!(
        token.as_str(),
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
            | "none"
    ) {
        token
    } else {
        "invalid".to_string()
    }
}

fn normalize_reason_code_approval_state(value: Option<&str>) -> &'static str {
    match value
        .unwrap_or("pending")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "approved" => "approved",
        "rejected" => "rejected",
        "pending" | "" => "pending",
        _ => "invalid",
    }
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

fn validate_exception_lifecycle_transition(
    current_status: &str,
    operation: &str,
) -> Result<(), &'static str> {
    let current_status = normalize_exception_lifecycle_status(current_status);
    let target_status = exception_lifecycle_target_status(operation)
        .ok_or("operations_exception_lifecycle_action_invalid")?;

    if current_status == target_status {
        return Err("operations_exception_lifecycle_duplicate_transition");
    }

    let allowed = match current_status {
        "open" => matches!(
            target_status,
            "assigned" | "escalated" | "resolved" | "suppressed" | "closed"
        ),
        "assigned" => matches!(
            target_status,
            "escalated" | "resolved" | "suppressed" | "closed"
        ),
        "escalated" => matches!(target_status, "resolved" | "suppressed" | "closed"),
        "resolved" => matches!(target_status, "reopened" | "closed"),
        "reopened" => matches!(
            target_status,
            "assigned" | "escalated" | "resolved" | "suppressed" | "closed"
        ),
        "suppressed" => matches!(target_status, "reopened" | "closed"),
        "closed" => false,
        _ => false,
    };

    allowed
        .then_some(())
        .ok_or("operations_exception_lifecycle_transition_invalid")
}

fn normalize_exception_lifecycle_status(value: &str) -> &'static str {
    match value.trim().to_lowercase().as_str() {
        "assigned" => "assigned",
        "escalated" => "escalated",
        "resolved" => "resolved",
        "reopened" => "reopened",
        "suppressed" => "suppressed",
        "closed" => "closed",
        _ => "open",
    }
}

fn exception_lifecycle_target_status(operation: &str) -> Option<&'static str> {
    match operation {
        "assigned" => Some("assigned"),
        "escalated" => Some("escalated"),
        "resolved" => Some("resolved"),
        "reopened" => Some("reopened"),
        "suppressed" => Some("suppressed"),
        "closed" => Some("closed"),
        _ => None,
    }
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
            search_text: row.search_text,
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
            review_state: "not_reviewed".to_string(),
            reviewed_by: None,
            reviewed_at: None,
            review_reason: None,
            review_source_hash: String::new(),
            snooze_state: "not_snoozed".to_string(),
            snoozed_by: None,
            snoozed_until: None,
            snooze_reason: None,
            update_request_state: "none".to_string(),
            last_update_requested_party: None,
            last_update_request_channel: None,
            last_update_request_due_time: None,
            last_update_request_template: None,
            last_update_requested_by: None,
            last_update_requested_at: None,
            resolution_state: "open".to_string(),
            resolved_by: None,
            resolved_at: None,
            resolution_reason: None,
            resolution_note: None,
            resolution_evidence_link: None,
            handoff_retry_state: "not_requested".to_string(),
            handoff_retry_eligible: false,
            handoff_retry_blocked_reason: None,
            handoff_retry_skipped_reason: None,
            handoff_retry_requested_by: None,
            handoff_retry_requested_at: None,
            handoff_retry_locked_until: None,
            linked_task_state: "none".to_string(),
            linked_task_id: None,
            linked_task_route: None,
            linked_task_owner: None,
            linked_task_due_time: None,
            linked_task_reason: None,
            linked_task_created_by: None,
            linked_task_created_at: None,
        }
    }
}

impl From<OperationsActivityEventRow> for OperationsActivityEvent {
    fn from(row: OperationsActivityEventRow) -> Self {
        Self {
            id: row.id.to_string(),
            module: row.module,
            event_type: row.event_type,
            actor: row.actor,
            route: row.route,
            source_route: row.source_route,
            record_type: row.record_type,
            record_id: row.record_id,
            title: row.title,
            message: row.message,
            occurred_at: row.occurred_at,
            correlation_id: row.correlation_id,
            restricted_payload: row.restricted_payload,
            redaction_state: "visible".to_string(),
        }
    }
}

impl From<OperationsAuditEventRow> for OperationsAuditEvent {
    fn from(row: OperationsAuditEventRow) -> Self {
        Self {
            id: row.id.to_string(),
            actor: row.actor,
            operation: row.operation,
            route: row.route,
            record_type: row.record_type,
            record_id: row.record_id,
            old_values: row.old_values.unwrap_or_else(|| serde_json::json!({})),
            new_values: row.new_values.unwrap_or_else(|| serde_json::json!({})),
            reason: row.reason,
            correlation_id: row.correlation_id,
            occurred_at: row.occurred_at,
            redaction_state: "visible".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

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
            "responsible_role",
            "assignment_state",
            "assignment_source",
            "blocked_state",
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
            search_text: String::new(),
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
            review_state: "not_reviewed".to_string(),
            reviewed_by: None,
            reviewed_at: None,
            review_reason: None,
            review_source_hash: String::new(),
            snooze_state: "not_snoozed".to_string(),
            snoozed_by: None,
            snoozed_until: None,
            snooze_reason: None,
            update_request_state: "none".to_string(),
            last_update_requested_party: None,
            last_update_request_channel: None,
            last_update_request_due_time: None,
            last_update_request_template: None,
            last_update_requested_by: None,
            last_update_requested_at: None,
            resolution_state: "open".to_string(),
            resolved_by: None,
            resolved_at: None,
            resolution_reason: None,
            resolution_note: None,
            resolution_evidence_link: None,
            handoff_retry_state: "not_requested".to_string(),
            handoff_retry_eligible: false,
            handoff_retry_blocked_reason: None,
            handoff_retry_skipped_reason: None,
            handoff_retry_requested_by: None,
            handoff_retry_requested_at: None,
            handoff_retry_locked_until: None,
            linked_task_state: "none".to_string(),
            linked_task_id: None,
            linked_task_route: None,
            linked_task_owner: None,
            linked_task_due_time: None,
            linked_task_reason: None,
            linked_task_created_by: None,
            linked_task_created_at: None,
        };
        let filters = OperationsCommandCenterFilters {
            module: Some("task".to_string()),
            owner: Some("dispatcher".to_string()),
            customer: Some("atlas".to_string()),
            carrier: Some("blue".to_string()),
            severity: Some("high".to_string()),
            responsible_role: Some("manager".to_string()),
            assignment_state: Some("assigned".to_string()),
            assignment_source: Some("record_owner".to_string()),
            blocked_state: Some("clear".to_string()),
            snooze_state: Some("not_snoozed".to_string()),
            unresolved_blockers: Some(true),
            ..Default::default()
        };

        assert!(operations_filter_item(&item, &filters));

        let blocked_state_mismatch = OperationsCommandCenterFilters {
            blocked_state: Some("ownership_blocked".to_string()),
            ..filters
        };
        assert!(!operations_filter_item(&item, &blocked_state_mismatch));
    }

    #[test]
    fn command_center_ownership_filters_normalize_and_narrow_searches() {
        let saved_preferences = OperationsUserPreferences::default();
        let mut filters = normalize_command_center_filters(
            OperationsCommandCenterQuery {
                q: Some("x".to_string()),
                responsible_role: Some(" DISPATCHER ".to_string()),
                assignment_state: Some("manual_assignment_required".to_string()),
                assignment_source: Some("fallback_queue".to_string()),
                blocked_state: Some("ownership_blocked".to_string()),
                sort: Some("owner_asc".to_string()),
                cursor: Some(25),
                ..Default::default()
            },
            &saved_preferences,
        );

        assert_eq!(filters.responsible_role.as_deref(), Some("dispatcher"));
        assert_eq!(
            filters.assignment_state.as_deref(),
            Some("manual_assignment_required")
        );
        assert_eq!(filters.assignment_source.as_deref(), Some("fallback_queue"));
        assert_eq!(filters.blocked_state.as_deref(), Some("ownership_blocked"));
        assert_eq!(filters.sort, "owner_asc");
        assert_eq!(filters.cursor, 25);
        assert!(!operations_search_is_too_broad(&filters));

        filters.owner = Some("me".to_string());
        apply_command_center_user_aliases(
            &mut filters,
            &AuthUser {
                id: uuid::Uuid::nil(),
                email: "operator@saber.test".to_string(),
                display_name: "Dispatcher One".to_string(),
                company_name: Some("XYZ XPRESS LTD".to_string()),
                permissions: vec!["search.read".to_string()],
            },
        );
        assert_eq!(filters.owner.as_deref(), Some("dispatcher one"));
    }

    #[test]
    fn command_center_search_contract_covers_operational_identifiers() {
        let source = include_str!("operations.rs");

        for required in [
            "q: Option<String>",
            "search: normalized_search_query(query.q)",
            "operations_search_is_too_broad",
            "operations_search_matches_item",
            "search_text",
            "load number",
            "customer",
            "carrier",
            "driver",
            "PRO",
            "BOL",
            "PO",
            "reference",
            "tender ID",
            "document ID",
            "location",
        ] {
            assert!(
                source.contains(required),
                "missing Operations search contract fragment {required}"
            );
        }
    }

    #[test]
    fn command_center_search_rejects_short_broad_queries_without_filters() {
        let saved_preferences = OperationsUserPreferences::default();
        let broad = normalize_command_center_filters(
            OperationsCommandCenterQuery {
                q: Some("x".to_string()),
                ..Default::default()
            },
            &saved_preferences,
        );
        assert!(operations_search_is_too_broad(&broad));

        let narrowed = normalize_command_center_filters(
            OperationsCommandCenterQuery {
                q: Some("x".to_string()),
                module: Some("loads".to_string()),
                ..Default::default()
            },
            &saved_preferences,
        );
        assert!(!operations_search_is_too_broad(&narrowed));
    }

    #[test]
    fn command_center_search_matches_core_operations_terms_consistently() {
        let mut item = command_center_test_item(
            "L-100",
            "loads",
            "high",
            "due_soon",
            "priority",
            "4200",
            "Dispatcher One",
        );
        item.title = "Load L-100".to_string();
        item.customer = Some("ACME Foods".to_string());
        item.carrier = Some("Blue Ridge".to_string());
        item.search_text = "load number L-100 customer ACME Foods carrier Blue Ridge driver Maria Silva PRO PRO-77 BOL BOL-88 PO PO-99 reference REF-123 tender ID TND-9 document ID DOC-5 location Dallas TX".to_string();

        for query in [
            "L-100",
            "acme",
            "blue ridge",
            "maria",
            "PRO-77",
            "BOL-88",
            "PO-99",
            "REF-123",
            "TND-9",
            "DOC-5",
            "dallas",
        ] {
            assert!(
                operations_search_matches_item(query, &item),
                "query {query} should match Operations item"
            );
        }

        assert!(!operations_search_matches_item("missing-value", &item));
    }

    #[test]
    fn command_center_freshness_contract_covers_operations_sources() {
        let source = include_str!("operations.rs");

        for required in [
            "OperationsFreshnessSummary",
            "OperationsSourceFreshness",
            "freshness: OperationsFreshnessSummary",
            "freshness: OperationsSourceFreshness",
            "operations_freshness_summary",
            "operations_source_freshness",
            "fresh",
            "stale",
            "degraded",
            "failed",
            "partial",
            "tracking",
            "load_boards",
            "edi_tenders",
            "documents",
            "dashboard",
        ] {
            assert!(
                source.contains(required),
                "missing Operations freshness contract fragment {required}"
            );
        }
    }

    #[test]
    fn command_center_freshness_thresholds_preserve_stale_data() {
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
        let mut fresh_item =
            command_center_test_item("1", "tracking", "normal", "normal", "standard", "0", "Ops");
        fresh_item.due_time = Some(now - chrono::Duration::minutes(10));
        let mut stale_item = command_center_test_item(
            "2",
            "load_boards",
            "normal",
            "normal",
            "standard",
            "0",
            "Ops",
        );
        stale_item.due_time = Some(now - chrono::Duration::minutes(95));
        let mut failed_item = command_center_test_item(
            "3",
            "documents",
            "critical",
            "overdue",
            "standard",
            "0",
            "Ops",
        );
        failed_item.blocking_state = "blocked".to_string();

        let tracking = operations_source_freshness("tracking", &[fresh_item], now);
        let load_boards = operations_source_freshness("load_boards", &[stale_item], now);
        let documents = operations_source_freshness("documents", &[failed_item], now);

        assert_eq!(tracking.state, "fresh");
        assert_eq!(load_boards.state, "stale");
        assert_eq!(documents.state, "failed");
        assert_eq!(load_boards.usable_stale_data, true);
        assert_eq!(documents.usable_stale_data, true);
    }

    #[test]
    fn command_center_freshness_summary_reports_partial_and_recovered_sources() {
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
        let mut fresh_item =
            command_center_test_item("1", "loads", "normal", "normal", "standard", "0", "Ops");
        fresh_item.due_time = Some(now - chrono::Duration::minutes(5));
        let mut stale_item =
            command_center_test_item("2", "tracking", "normal", "normal", "standard", "0", "Ops");
        stale_item.due_time = Some(now - chrono::Duration::minutes(180));

        let summary = operations_freshness_summary(&[fresh_item, stale_item], now);

        assert_eq!(summary.overall_state, "partial");
        assert!(summary
            .sources
            .iter()
            .any(|source| source.source == "tracking" && source.state == "stale"));
        assert!(summary
            .sources
            .iter()
            .any(|source| source.source == "dashboard" && source.recovered));
    }

    #[test]
    fn operations_feature_degradation_policy_keeps_unaffected_workflows_usable() {
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
        let mut tracking = command_center_test_item(
            "tracking-1",
            "tracking",
            "normal",
            "normal",
            "standard",
            "0",
            "Tracking queue",
        );
        tracking.due_time = Some(now - chrono::Duration::minutes(300));
        let mut load = command_center_test_item(
            "load-1", "loads", "normal", "normal", "standard", "0", "Dispatch",
        );
        load.due_time = Some(now - chrono::Duration::minutes(5));

        let freshness = operations_freshness_summary(&[tracking, load], now);
        let policy = operations_feature_degradation_policy(&freshness);

        assert_eq!(policy.overall_state, "partial_degradation");
        assert!(policy
            .unaffected_modules
            .iter()
            .any(|module| module == "loads"));
        let tracking_policy = policy
            .degraded_modules
            .iter()
            .find(|module| module.module == "tracking")
            .expect("tracking policy exists");
        assert!(tracking_policy.usable_reads);
        assert!(tracking_policy
            .safe_actions_enabled
            .contains(&"manual_check_call".to_string()));
        assert!(tracking_policy
            .unsafe_actions_disabled
            .contains(&"provider_gps_refresh".to_string()));
        assert!(policy
            .disabled_actions
            .iter()
            .all(|action| action.module == "tracking"));
        assert_eq!(
            policy.message,
            "Some provider-backed actions are paused. Unaffected workflows remain available."
        );
    }

    #[test]
    fn operations_feature_degradation_policy_disables_only_unsafe_provider_actions() {
        let source = OperationsSourceFreshness {
            source: "load_boards".to_string(),
            state: "failed".to_string(),
            last_seen_at: None,
            age_minutes: None,
            threshold_minutes: 60,
            usable_stale_data: true,
            recovered: false,
            message: "Load boards has a blocking freshness issue.".to_string(),
        };

        let module_policy = operations_module_degradation_policy(&source);

        assert_eq!(module_policy.module, "load_boards");
        assert!(module_policy.usable_reads);
        assert!(module_policy
            .safe_actions_enabled
            .contains(&"review_posting_status".to_string()));
        assert!(module_policy
            .unsafe_actions_disabled
            .contains(&"publish_to_board".to_string()));
        assert!(module_policy
            .unsafe_actions_disabled
            .contains(&"retry_webhook".to_string()));
        assert!(module_policy
            .message
            .contains("provider actions are paused"));
    }

    #[test]
    fn operations_freeze_policy_blocks_risky_actions_and_keeps_safe_work() {
        let freshness = operations_freshness_summary(
            &[command_center_test_item(
                "load-1", "loads", "normal", "normal", "standard", "0", "Dispatch",
            )],
            Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
        );
        let mut policy = operations_feature_degradation_policy(&freshness);

        apply_operations_freeze_degradation(&mut policy);

        assert_eq!(policy.overall_state, "operations_freeze");
        assert_eq!(policy.message, OPERATIONS_FREEZE_MESSAGE);
        let freeze_module = policy
            .degraded_modules
            .iter()
            .find(|module| module.module == "operations_freeze")
            .expect("freeze module policy");
        assert!(freeze_module.usable_reads);
        for (_, action) in OPERATIONS_FREEZE_SAFE_ACTIONS {
            assert!(
                freeze_module
                    .safe_actions_enabled
                    .contains(&(*action).to_string()),
                "missing freeze-safe action {action}"
            );
        }
        for (module, action) in OPERATIONS_FREEZE_BLOCKED_ACTIONS {
            assert!(
                policy.disabled_actions.iter().any(|disabled| {
                    disabled.module == *module
                        && disabled.action == *action
                        && disabled.reason == OPERATIONS_FREEZE_MESSAGE
                }),
                "missing freeze-blocked action {module}/{action}"
            );
        }
    }

    #[test]
    fn operations_freeze_error_copy_is_operator_safe_and_retryable() {
        let body = operations_error_body(OPERATIONS_FREEZE_MODE_ERROR);

        assert_eq!(body.error, OPERATIONS_FREEZE_MODE_ERROR);
        assert_eq!(body.message, OPERATIONS_FREEZE_MESSAGE);
        assert!(body.retryable);
        assert!(body.next_action.contains("read-only review"));

        let combined = format!("{} {}", body.message, body.next_action).to_ascii_lowercase();
        for forbidden in [
            "sql",
            "stack",
            "panic",
            "token",
            "credential",
            "raw provider",
        ] {
            assert!(
                !combined.contains(forbidden),
                "freeze copy leaked unsafe term {forbidden}: {combined}"
            );
        }
    }

    #[test]
    fn operations_data_quality_checks_detect_route_and_track_corrections() {
        let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
        let mut missing_owner =
            command_center_test_item("load-1", "loads", "normal", "normal", "standard", "0", "");
        missing_owner.customer = Some("ACME".to_string());
        missing_owner.carrier = Some("Blue Ridge".to_string());
        missing_owner.assignment_state = "manual_assignment_required".to_string();

        let mut missing_customer = command_center_test_item(
            "load-2", "loads", "normal", "normal", "standard", "0", "Dispatch",
        );
        missing_customer.carrier = Some("Blue Ridge".to_string());

        let mut missing_carrier = command_center_test_item(
            "load-3", "loads", "normal", "normal", "standard", "0", "Dispatch",
        );
        missing_carrier.customer = Some("ACME".to_string());

        let mut impossible_date = command_center_test_item(
            "load-4", "loads", "normal", "normal", "standard", "0", "Dispatch",
        );
        impossible_date.customer = Some("ACME".to_string());
        impossible_date.carrier = Some("Blue Ridge".to_string());
        impossible_date.due_time = Some(now - chrono::Duration::days(3700));

        let mut invalid_status = command_center_test_item(
            "load-5", "loads", "normal", "normal", "standard", "0", "Dispatch",
        );
        invalid_status.customer = Some("ACME".to_string());
        invalid_status.carrier = Some("Blue Ridge".to_string());
        invalid_status.status = "floating".to_string();

        let mut duplicate_a = command_center_test_item(
            "dup-1", "loads", "normal", "normal", "standard", "0", "Dispatch",
        );
        duplicate_a.customer = Some("ACME".to_string());
        duplicate_a.carrier = Some("Blue Ridge".to_string());
        let mut duplicate_b = duplicate_a.clone();
        duplicate_b.id = "dup-2".to_string();
        duplicate_b.source_route = "/loads/dup-2".to_string();

        let mut orphaned = command_center_test_item(
            "orphan-1", "tasks", "normal", "normal", "standard", "0", "Ops",
        );
        orphaned.source_route = " ".to_string();

        let mut missing_document = command_center_test_item(
            "doc-1",
            "documents",
            "normal",
            "normal",
            "standard",
            "0",
            "Document owner",
        );
        missing_document.status = "missing".to_string();

        let items = vec![
            missing_owner,
            missing_customer,
            missing_carrier,
            impossible_date,
            invalid_status,
            duplicate_a,
            duplicate_b,
            orphaned,
            missing_document,
        ];

        let issues = operations_detect_data_quality_issues(&items, now, &[]);
        let issue_types = issues
            .iter()
            .map(|issue| issue.issue_type.as_str())
            .collect::<Vec<_>>();

        for expected in [
            "missing_owner",
            "missing_customer",
            "missing_carrier",
            "impossible_date",
            "invalid_status",
            "duplicate_reference",
            "orphaned_record",
            "missing_document",
        ] {
            assert!(
                issue_types.contains(&expected),
                "missing data quality issue type {expected}"
            );
        }

        let first_issue = issues.first().expect("issue exists");
        assert_eq!(first_issue.correction_status, "open");
        assert!(!first_issue.correction_route.trim().is_empty());
        assert!(!first_issue.owner.trim().is_empty());
        assert_eq!(first_issue.tenant_scope, "company");

        let tracked = OperationsDataQualityCorrectionStatus {
            issue_id: first_issue.id.clone(),
            status: "in_progress".to_string(),
            owner: "Data steward".to_string(),
            reason: "Assigned for correction".to_string(),
            updated_at: now,
        };
        let issues = operations_detect_data_quality_issues(&items, now, &[tracked.clone()]);
        let tracked_issue = issues
            .iter()
            .find(|issue| issue.id == tracked.issue_id)
            .expect("tracked issue remains visible");
        assert_eq!(tracked_issue.correction_status, "in_progress");
        assert_eq!(tracked_issue.owner, "Data steward");
    }

    #[test]
    fn operations_data_quality_contract_requires_routes_storage_and_docs() {
        let source = include_str!("operations.rs");
        let routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_DATA_QUALITY_ROUTE",
            "get_operations_data_quality",
            "post_operations_data_quality_correction",
            "OperationsDataQualityIssue",
            "OperationsDataQualityCorrectionRequest",
            "operations_detect_data_quality_issues",
            "operations_data_quality_corrections_from_db",
            "upsert_operations_data_quality_correction",
            "operations_data_quality_corrections",
            "operations_data_quality_correction_status",
            "record_operations_audit_event",
        ] {
            assert!(
                source.contains(required),
                "missing data quality implementation contract {required}"
            );
        }

        for required in [
            "GET /api/operations/data-quality",
            "POST /api/operations/data-quality/:issue_id/correction",
            "missing_owner",
            "missing_customer",
            "missing_carrier",
            "impossible_date",
            "invalid_status",
            "duplicate_reference",
            "orphaned_record",
        ] {
            assert!(
                routes.contains(required),
                "missing data quality route doc {required}"
            );
        }
    }

    #[test]
    fn operations_export_controls_contract_requires_permission_redaction_audit_limits_and_docs() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0150_operations_export_events.sql");
        let forward_migration =
            include_str!("../../migrations/0153_operations_export_governance.sql");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_EXPORTS_ROUTE",
            "post_operations_export",
            "OperationsExportRequest",
            "OperationsExportResponse",
            "can_export_operations",
            "operations_export_command_center_rows",
            "operations_export_filter_metadata",
            "operations_export_events",
            "record_operations_export_event",
            "operations_export_not_permitted",
            "operations_export_rate_limited",
            "operations_export_limit_exceeded",
            "record_operations_audit_event",
            "selected_record_ids",
            "OPERATIONS_EXPORT_RETENTION_CLASS",
            "OPERATIONS_EXPORT_DOWNLOAD_TTL_HOURS",
            "operations_export_redaction_profile",
            "operations_export_selected_records_metadata",
        ] {
            assert!(
                source.contains(required),
                "missing Operations export-control fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_export_events",
            "company_name text not null",
            "user_id uuid not null",
            "dataset text not null",
            "format text not null",
            "row_count integer not null",
            "redaction_state text not null",
            "created_at timestamptz not null default now()",
        ] {
            assert!(
                migration.contains(required),
                "missing Operations export migration fragment {required}"
            );
        }

        for required in [
            "alter table operations_export_events",
            "add column if not exists selected_records jsonb not null default '[]'::jsonb",
            "add column if not exists redaction_profile text not null default 'operations_standard_redacted'",
            "add column if not exists retention_class text not null default 'operations_export_metadata_3_years'",
            "add column if not exists download_expires_at timestamptz not null default (now() + interval '24 hours')",
            "operations_export_events_redaction_profile_ck",
            "operations_export_events_retention_class_ck",
        ] {
            assert!(
                forward_migration.contains(required),
                "missing Operations export forward migration fragment {required}"
            );
        }

        assert!(
            docs.contains("POST /api/operations/exports"),
            "apiroutes.md must document Operations exports"
        );
    }

    #[test]
    fn operations_export_controls_redact_filter_metadata_and_limit_rows() {
        let mut first = command_center_test_item(
            "export-1",
            "loads",
            "high",
            "overdue",
            "priority",
            "4200.00",
            "Dispatcher One",
        );
        first.customer = Some("Atlas".to_string());
        first.carrier = Some("Blue Ridge".to_string());
        let second = command_center_test_item(
            "export-2", "tasks", "normal", "watch", "standard", "1100.00", "CSR One",
        );

        let rows = operations_export_command_center_rows(&[first, second], false, 1);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["revenue_impact"], "restricted");
        assert_eq!(rows[0]["module"], "loads");
        assert!(rows[0].get("search_text").is_none());

        let visible_rows = operations_export_command_center_rows(
            &[command_center_test_item(
                "export-3",
                "loads",
                "normal",
                "watch",
                "standard",
                "900.00",
                "Dispatcher One",
            )],
            true,
            5,
        );
        assert_eq!(visible_rows[0]["revenue_impact"], "900.00");

        let request = OperationsExportRequest {
            dataset: " command_center ".to_string(),
            format: " json ".to_string(),
            filters: serde_json::json!({ "module": "loads", "owner": "dispatch" }),
            selected_record_ids: vec![" load-1 ".to_string(), "task-2".to_string()],
            limit: Some(25),
            reason: "Manager review".to_string(),
        };
        let metadata = operations_export_filter_metadata(&request, 25);
        assert_eq!(metadata["dataset"], "command_center");
        assert_eq!(metadata["format"], "json");
        assert_eq!(metadata["requested_limit"], 25);
        assert_eq!(metadata["filters"]["module"], "loads");
        assert_eq!(
            operations_export_selected_records_metadata(&request.selected_record_ids),
            serde_json::json!(["load-1", "task-2"])
        );
        assert_eq!(
            operations_export_redaction_profile(false),
            OPERATIONS_EXPORT_REDACTED_PROFILE
        );
        assert_eq!(
            operations_export_redaction_profile(true),
            OPERATIONS_EXPORT_FULL_REDACTION_PROFILE
        );

        assert!(validate_operations_export_request(&request).is_ok());
        assert_eq!(
            validate_operations_export_request(&OperationsExportRequest {
                limit: Some(OPERATIONS_EXPORT_MAX_ROWS + 1),
                ..request.clone()
            }),
            Err("operations_export_limit_exceeded")
        );
        assert_eq!(
            validate_operations_export_request(&OperationsExportRequest {
                selected_record_ids: vec![" ".to_string()],
                ..request.clone()
            }),
            Err("operations_export_selected_records_invalid")
        );
        assert_eq!(
            validate_operations_export_request(&OperationsExportRequest {
                reason: " ".to_string(),
                ..request
            }),
            Err("operations_export_reason_required")
        );
    }

    #[test]
    fn operations_export_permission_gate_denies_standard_readers() {
        let standard = auth_user_with_permissions(&["search.read"]);
        let exporter = auth_user_with_permissions(&["search.read", "operations.export"]);
        let admin = auth_user_with_permissions(&["search.admin"]);

        assert!(!can_export_operations(&standard));
        assert!(can_export_operations(&exporter));
        assert!(can_export_operations(&admin));
        assert!(!can_view_operations_export_restricted_fields(&exporter));
        assert!(can_view_operations_export_restricted_fields(&admin));
    }

    #[test]
    fn operations_export_downloads_are_attachment_backed_and_format_safe() {
        let source = include_str!("operations.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "get_operations_export_download",
            "GET /api/operations/exports/:export_id/download",
            "operations_export_download_response",
            "operations_export_csv",
            "operations_export_file_metadata",
            "text/csv; charset=utf-8",
            "application/vnd.ms-excel; charset=utf-8",
            "application/json; charset=utf-8",
            "operations_export_format_pdf_unsupported",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Operations export download contract fragment {required}"
            );
        }

        assert!(operations_export_format_allowed("csv"));
        assert!(operations_export_format_allowed("excel"));
        assert!(operations_export_format_allowed("xlsx"));
        assert_eq!(normalize_operations_export_format("xlsx"), "excel");
        assert!(!operations_export_format_allowed("pdf"));

        let rows = vec![serde_json::json!({
            "id": "op-1",
            "module": "Loads",
            "title": "Dallas, TX to Atlanta, GA",
            "revenue_impact": "restricted",
            "next_action": "Call carrier, confirm ETA"
        })];
        let csv = operations_export_csv("command_center", &rows);
        assert!(csv.starts_with("Id,Module,Label,Source Route"));
        assert!(csv.contains("\"Call carrier, confirm ETA\""));
        assert!(csv.contains("restricted"));

        let response = OperationsExportResponse {
            route: "POST /api/operations/exports",
            export_id: "export-download-1".to_string(),
            dataset: "command_center".to_string(),
            format: "csv".to_string(),
            row_count: rows.len(),
            limit: 50,
            redaction_state: "redacted".to_string(),
            redaction_profile: OPERATIONS_EXPORT_REDACTED_PROFILE.to_string(),
            retention_class: OPERATIONS_EXPORT_RETENTION_CLASS.to_string(),
            download_expires_at: Utc::now(),
            download_url: "/api/operations/exports/export-download-1/download".to_string(),
            filename: "saber-operations-command-center-export-download-1.csv".to_string(),
            content_type: "text/csv; charset=utf-8".to_string(),
            filter_metadata: serde_json::json!({}),
            rows,
        };
        let download = operations_export_download_response(&response);
        assert_eq!(download.status(), StatusCode::OK);
        assert_eq!(
            download.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/csv; charset=utf-8"
        );
        assert_eq!(
            download.headers().get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"saber-operations-command-center-export-download-1.csv\""
        );

        let excel = operations_export_file_metadata("exceptions", "xlsx", "abc-123");
        assert_eq!(excel.filename, "saber-operations-exceptions-abc-123.xls");
        assert_eq!(
            excel.content_type,
            "application/vnd.ms-excel; charset=utf-8"
        );

        let json = operations_export_file_metadata("data_quality", "json", "audit-1");
        assert_eq!(json.filename, "saber-operations-data-quality-audit-1.json");
        assert_eq!(json.content_type, "application/json; charset=utf-8");

        let csv = operations_export_file_metadata("command_center", "csv", "unsafe/../name");
        assert_eq!(
            csv.filename,
            "saber-operations-command-center-unsafename.csv"
        );
        assert_eq!(csv.content_type, "text/csv; charset=utf-8");

        let excel_response = OperationsExportResponse {
            format: "xlsx".to_string(),
            dataset: "exceptions".to_string(),
            export_id: "excel-download-1".to_string(),
            filename: "saber-operations-exceptions-excel-download-1.xls".to_string(),
            content_type: "application/vnd.ms-excel; charset=utf-8".to_string(),
            ..response.clone()
        };
        let excel_download = operations_export_download_response(&excel_response);
        assert_eq!(
            excel_download.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/vnd.ms-excel; charset=utf-8"
        );
        assert_eq!(
            excel_download
                .headers()
                .get(header::CONTENT_DISPOSITION)
                .unwrap(),
            "attachment; filename=\"saber-operations-exceptions-excel-download-1.xls\""
        );

        let json_response = OperationsExportResponse {
            format: "json".to_string(),
            dataset: "data_quality".to_string(),
            export_id: "json-download-1".to_string(),
            filename: "saber-operations-data-quality-json-download-1.json".to_string(),
            content_type: "application/json; charset=utf-8".to_string(),
            ..response
        };
        let json_download = operations_export_download_response(&json_response);
        assert_eq!(
            json_download.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/json; charset=utf-8"
        );
        assert_eq!(
            json_download
                .headers()
                .get(header::CONTENT_DISPOSITION)
                .unwrap(),
            "attachment; filename=\"saber-operations-data-quality-json-download-1.json\""
        );
    }

    #[test]
    fn operations_export_content_is_stable_formatted_and_redacted() {
        let filters = serde_json::json!({
            "q": "blocked freight",
            "module": "loads",
            "owner": "dispatcher",
            "customer": "Atlas",
            "carrier": "Blue Ridge",
            "severity": "high",
            "due_window": "today",
            "responsible_role": "dispatch",
            "assignment_state": "assigned",
            "assignment_source": "manual",
            "blocked_state": "blocked",
            "unresolved_blockers": true,
            "sort": "urgency_desc"
        });
        let query = operations_export_command_center_query(&filters, 75);
        assert_eq!(query.limit, Some(75));
        assert_eq!(query.q.as_deref(), Some("blocked freight"));
        assert_eq!(query.module.as_deref(), Some("loads"));
        assert_eq!(query.owner.as_deref(), Some("dispatcher"));
        assert_eq!(query.customer.as_deref(), Some("Atlas"));
        assert_eq!(query.carrier.as_deref(), Some("Blue Ridge"));
        assert_eq!(query.severity.as_deref(), Some("high"));
        assert_eq!(query.due_window.as_deref(), Some("today"));
        assert_eq!(query.responsible_role.as_deref(), Some("dispatch"));
        assert_eq!(query.assignment_state.as_deref(), Some("assigned"));
        assert_eq!(query.assignment_source.as_deref(), Some("manual"));
        assert_eq!(query.blocked_state.as_deref(), Some("blocked"));
        assert_eq!(query.unresolved_blockers, Some(true));
        assert_eq!(query.sort.as_deref(), Some("urgency_desc"));
        assert_eq!(query.cursor, None);

        let first = serde_json::json!({
            "id": "op-001",
            "module": "Loads",
            "label": "Urgent",
            "source_route": "/loads",
            "record_id": "load-1",
            "title": "=CMD|' /C calc'!A0",
            "status": "in transit",
            "urgency": "high",
            "sla_risk": "watch",
            "customer_priority": "standard",
            "revenue_impact": "restricted",
            "assigned_owner": "Dispatcher One",
            "due_time": "2026-06-01T15:30:00Z",
            "blocking_state": "blocked",
            "customer": serde_json::Value::Null,
            "carrier": "Blue Ridge",
            "severity": "normal",
            "next_action": "Call carrier, confirm ETA",
            "responsible_role": "dispatch",
            "assignment_state": "assigned",
            "assignment_source": "manual",
            "blocked_state": "blocked",
            "escalation_state": "none",
            "sla_timer_kind": "pickup",
            "sla_timer_state": "watch",
            "sla_timer_due_time": "2026-06-01T16:00:00Z",
        });
        let second = serde_json::json!({
            "id": "op-002",
            "module": "Tasks",
            "label": "Normal",
            "source_route": "/tasks",
            "record_id": "task-1",
            "title": "Confirm paperwork",
            "status": "open",
            "urgency": "normal",
            "sla_risk": "normal",
            "customer_priority": "standard",
            "revenue_impact": "restricted",
            "assigned_owner": "CSR One",
            "due_time": "2026-06-01T17:30:00Z",
            "blocking_state": "clear",
            "customer": "Atlas",
            "carrier": serde_json::Value::Null,
            "severity": "normal",
            "next_action": "Review",
            "responsible_role": "customer_service",
            "assignment_state": "assigned",
            "assignment_source": "rule",
            "blocked_state": "clear",
            "escalation_state": "none",
            "sla_timer_kind": "task",
            "sla_timer_state": "normal",
            "sla_timer_due_time": "2026-06-01T18:00:00Z",
        });
        let csv = operations_export_csv("command_center", &[first, second]);
        let mut lines = csv.lines();

        assert_eq!(
            lines.next().unwrap_or_default(),
            "Id,Module,Label,Source Route,Record Id,Title,Status,Urgency,Sla Risk,Customer Priority,Revenue Impact,Assigned Owner,Due Time,Blocking State,Customer,Carrier,Severity,Next Action,Responsible Role,Assignment State,Assignment Source,Blocked State,Escalation State,Sla Timer Kind,Sla Timer State,Sla Timer Due Time"
        );
        let first_row = lines.next().unwrap_or_default();
        let second_row = lines.next().unwrap_or_default();
        assert!(first_row.starts_with("op-001,Loads"));
        assert!(second_row.starts_with("op-002,Tasks"));
        assert!(first_row.contains("'=CMD|' /C calc'!A0"));
        assert!(first_row.contains("2026-06-01T15:30:00Z"));
        assert!(first_row.contains("restricted"));
        assert!(!first_row.contains("900.00"));
        assert!(first_row.contains(",,Blue Ridge,"));
        assert!(second_row.contains(",Atlas,,"));

        assert_eq!(
            operations_export_csv("data_quality", &[]),
            "Id,Issue Type,Module,Record Type,Record Id,Source Route,Correction Route,Owner,Severity,Message,Correction Status,Reason,Detected At,Tenant Scope"
        );
        assert_eq!(
            operations_export_csv("command_center", &[]),
            "Id,Module,Label,Source Route,Record Id,Title,Status,Urgency,Sla Risk,Customer Priority,Revenue Impact,Assigned Owner,Due Time,Blocking State,Customer,Carrier,Severity,Next Action,Responsible Role,Assignment State,Assignment Source,Blocked State,Escation State,Sla Timer Kind,Sla Timer State,Sla Timer Due Time".replace("Escation", "Escalation")
        );
        assert_eq!(
            operations_export_csv("exceptions", &[]),
            "Id,Severity,Owner,Reason Code,Reason,Blocking Status,Next Action,Due Time,Source Module,Source Route,Related Records,Responsible Role,Assignment State,Blocked State,Audit Trail,Reassignment History"
        );
        assert_eq!(
            operations_export_csv_cell(Some(&serde_json::json!(true))),
            "Yes"
        );
        assert_eq!(
            operations_export_csv_cell(Some(&serde_json::json!(false))),
            "No"
        );
        assert_eq!(
            operations_export_csv_cell(Some(&serde_json::json!(1234.56))),
            "1234.56"
        );

        let mut item = command_center_test_item(
            "op-003",
            "loads",
            "high",
            "overdue",
            "priority",
            "9811.00",
            "Dispatcher Two",
        );
        item.due_time = Utc.with_ymd_and_hms(2026, 6, 1, 20, 45, 3).single();
        let redacted_rows = operations_export_command_center_rows(&[item.clone()], false, 10);
        let full_rows = operations_export_command_center_rows(&[item], true, 10);
        assert_eq!(redacted_rows[0]["revenue_impact"], "restricted");
        assert_eq!(full_rows[0]["revenue_impact"], "9811.00");
        assert_eq!(full_rows[0]["due_time"], "2026-06-01T20:45:03Z");

        let mut exception = OperationsException {
            id: "exception-1".to_string(),
            severity: "critical".to_string(),
            owner: "manager".to_string(),
            reason_code: "late_pickup".to_string(),
            reason: "Pickup missed".to_string(),
            blocking_status: "blocked".to_string(),
            next_action: "Call customer".to_string(),
            due_time: Utc.with_ymd_and_hms(2026, 6, 1, 21, 0, 0).single(),
            source_module: "tracking".to_string(),
            source_route: "/tracking".to_string(),
            related_records: vec![OperationsExceptionRelatedRecord {
                record_type: "load".to_string(),
                record_id: "load-1".to_string(),
                route: "/loads/load-1".to_string(),
            }],
            audit_trail: vec![OperationsExceptionAuditEntry {
                action: "operations_export_create".to_string(),
                actor: "admin@saber.example".to_string(),
                route: "POST /api/operations/exports".to_string(),
                timestamp: Utc.with_ymd_and_hms(2026, 6, 1, 21, 1, 0).single(),
            }],
            responsible_role: "tracking".to_string(),
            assignment_state: "assigned".to_string(),
            blocked_state: "blocked".to_string(),
            reassignment_history: vec![OperationsExceptionReassignmentEntry {
                previous_owner: "dispatcher".to_string(),
                new_owner: "manager".to_string(),
                actor: "lead@saber.example".to_string(),
                reason: "SLA missed".to_string(),
                source_route: "POST /api/operations/exceptions/exception-1/reassign".to_string(),
                correlation_id: Some("corr-1".to_string()),
                timestamp: Utc.with_ymd_and_hms(2026, 6, 1, 21, 2, 0).single(),
            }],
            escalation_state: "not_required".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            escalation_threshold_minutes: None,
            sla_timer_kind: "operations_deadline".to_string(),
            sla_timer_state: "normal".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: "us_operations".to_string(),
            sla_timer_customer_rule: "standard".to_string(),
            sla_timer_reason_code: "not_due".to_string(),
        };
        let restricted_exception_rows =
            operations_export_exception_rows(&[exception.clone()], false, 10);
        assert_eq!(
            restricted_exception_rows[0]["audit_trail"],
            serde_json::json!([])
        );
        assert_eq!(
            restricted_exception_rows[0]["reassignment_history"],
            serde_json::json!([])
        );
        exception.reason = "Pickup missed, customer notified".to_string();
        let full_exception_rows = operations_export_exception_rows(&[exception], true, 10);
        assert_eq!(
            full_exception_rows[0]["audit_trail"][0]["action"],
            "operations_export_create"
        );
        assert_eq!(
            full_exception_rows[0]["reassignment_history"][0]["new_owner"],
            "manager"
        );
    }

    #[test]
    fn operations_retention_policy_contract_covers_records_holds_and_docs() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0151_operations_legal_holds.sql");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_RETENTION_POLICY_ROUTE",
            "OPERATIONS_LEGAL_HOLDS_ROUTE",
            "get_operations_retention_policy",
            "post_operations_legal_hold",
            "OperationsRetentionPolicyResponse",
            "OperationsRetentionClass",
            "OperationsLegalHoldRequest",
            "operations_retention_classes",
            "operations_destructive_delete_decision",
            "can_manage_operations_legal_hold",
            "can_perform_operations_destructive_delete",
            "operations_legal_holds",
            "record_operations_audit_event",
        ] {
            assert!(
                source.contains(required),
                "missing Operations retention fragment {required}"
            );
        }

        for record_type in [
            "activity",
            "audit",
            "exception",
            "handoff",
            "export",
            "notification",
            "attachment",
        ] {
            assert!(
                source.contains(record_type),
                "missing retention record type {record_type}"
            );
        }

        for required in [
            "create table if not exists operations_legal_holds",
            "company_name text not null",
            "record_type text not null",
            "record_id text not null",
            "hold_state text not null",
            "reason text not null",
            "constraint operations_legal_holds_state_ck",
            "operations_legal_holds_company_record_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Operations legal-hold migration fragment {required}"
            );
        }

        assert!(docs.contains("GET /api/operations/retention-policy"));
        assert!(docs.contains("POST /api/operations/legal-holds"));
    }

    #[test]
    fn operations_retention_classes_preserve_holds_and_block_unpermitted_deletes() {
        let policy = operations_retention_policy_response();
        let record_types = policy
            .retention_classes
            .iter()
            .map(|class| class.record_type)
            .collect::<Vec<_>>();

        for required in [
            "activity",
            "audit",
            "exception",
            "handoff",
            "export",
            "notification",
            "attachment",
        ] {
            assert!(
                record_types.contains(&required),
                "missing retention class {required}"
            );
        }
        assert!(policy
            .retention_classes
            .iter()
            .all(|class| class.legal_hold_preserves_record));

        let standard = auth_user_with_permissions(&["search.read"]);
        let delete_admin = auth_user_with_permissions(&["operations.retention.delete"]);

        let held = operations_destructive_delete_decision("audit", true, &delete_admin);
        assert_eq!(held.state, "blocked");
        assert_eq!(held.reason_code, "legal_hold_active");

        let denied = operations_destructive_delete_decision("audit", false, &standard);
        assert_eq!(denied.state, "blocked");
        assert_eq!(denied.reason_code, "destructive_delete_not_permitted");

        let allowed = operations_destructive_delete_decision("audit", false, &delete_admin);
        assert_eq!(allowed.state, "allowed");
    }

    #[test]
    fn operations_legal_hold_validation_requires_permissioned_record_reason_and_state() {
        let standard = auth_user_with_permissions(&["search.read"]);
        let manager = auth_user_with_permissions(&["operations.retention.write"]);
        assert!(!can_manage_operations_legal_hold(&standard));
        assert!(can_manage_operations_legal_hold(&manager));

        let request = OperationsLegalHoldRequest {
            record_type: " audit ".to_string(),
            record_id: " audit-1 ".to_string(),
            hold_state: " active ".to_string(),
            hold_type: " litigation ".to_string(),
            reason: "Preserve for claim review".to_string(),
            release_reason: None,
        };
        assert!(validate_operations_legal_hold_request(&request).is_ok());

        assert_eq!(
            validate_operations_legal_hold_request(&OperationsLegalHoldRequest {
                hold_state: "released".to_string(),
                release_reason: None,
                ..request.clone()
            }),
            Err("operations_legal_hold_release_reason_required")
        );
        assert_eq!(
            validate_operations_legal_hold_request(&OperationsLegalHoldRequest {
                record_type: "unknown".to_string(),
                ..request
            }),
            Err("operations_legal_hold_record_type_invalid")
        );
    }

    #[test]
    fn operations_observability_contract_covers_required_signals() {
        let source = include_str!("operations.rs");

        for required in [
            "OperationsObservabilityContractResponse",
            "OPERATIONS_OBSERVABILITY_ROUTE",
            "get(get_operations_observability)",
            "operations_observability_contract",
            "GET /api/operations/observability",
            "operations_route_latency_ms",
            "operations_failed_actions_total",
            "operations_queue_depth",
            "operations_stale_records_total",
            "operations_idempotency_retries_total",
            "operations_webhook_failures_total",
            "operations_auth_failures_total",
            "operations_provider_outage_total",
            "correlation_id",
            "route",
            "company_name",
            "actor_id",
            "duration_ms",
            "result",
            "error_code",
            "operations_route_latency_high",
            "operations_failed_actions_spike",
            "operations_queue_depth_high",
            "operations_stale_records_high",
            "operations_auth_failures_spike",
            "operations_provider_outage",
            "OperationsFeatureDegradationPolicy",
            "operations_feature_degradation_policy",
            "unsafe_actions_disabled",
            "safe_actions_enabled",
            "OperationsCustomerSafeDegradationCopyContract",
            "operations_customer_safe_degradation_copy_contract",
            "customer_safe_degradation_copy",
        ] {
            assert!(
                source.contains(required),
                "missing Operations observability contract fragment {required}"
            );
        }
    }

    #[test]
    fn operations_customer_safe_degradation_copy_covers_required_states_and_surfaces() {
        let contract = operations_customer_safe_degradation_copy_contract();
        let docs = include_str!("../../../docs/operations-customer-safe-degradation-copy.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let states = contract
            .states
            .iter()
            .map(|copy| copy.state)
            .collect::<Vec<_>>();

        for required in [
            "provider_outage",
            "stale_data",
            "partial_failure",
            "retry_window",
            "degraded_module",
            "recovered_service",
        ] {
            assert!(states.contains(&required), "missing copy state {required}");
            assert!(
                docs.contains(required),
                "missing customer-safe copy docs state {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing route docs copy state {required}"
            );
        }

        for surface in [
            "ui_error_states",
            "notifications",
            "exports",
            "incident_status_updates",
            "command_center_degradation",
            "post_deploy_smoke",
        ] {
            assert!(
                contract.surfaces.contains(&surface),
                "missing copy surface {surface}"
            );
            assert!(
                docs.contains(surface),
                "missing customer-safe copy docs surface {surface}"
            );
            assert!(
                route_docs.contains(surface),
                "missing route docs copy surface {surface}"
            );
        }
    }

    #[test]
    fn operations_customer_safe_degradation_copy_rejects_restricted_language() {
        let contract = operations_customer_safe_degradation_copy_contract();

        for copy in &contract.states {
            let combined = format!(
                "{} {} {} {} {} {}",
                copy.operator_message,
                copy.customer_message,
                copy.notification_message,
                copy.export_message,
                copy.incident_status_template,
                copy.retry_window_copy
            )
            .to_ascii_lowercase();

            for prohibited in &contract.prohibited_terms {
                assert!(
                    !combined.contains(&prohibited.to_ascii_lowercase()),
                    "copy state {} leaked prohibited term {} in {}",
                    copy.state,
                    prohibited,
                    combined
                );
            }
        }

        let docs = include_str!("../../../docs/operations-customer-safe-degradation-copy.md");
        let route_docs = include_str!("../../../apiroutes.md");
        for prohibited in &contract.prohibited_terms {
            assert!(
                docs.to_ascii_lowercase()
                    .contains(&prohibited.to_ascii_lowercase()),
                "docs missing prohibited term {prohibited}"
            );
            assert!(
                route_docs
                    .to_ascii_lowercase()
                    .contains(&prohibited.to_ascii_lowercase()),
                "route docs missing prohibited term {prohibited}"
            );
        }
    }

    #[test]
    fn operations_observability_contract_lists_every_critical_route() {
        let contract = operations_observability_contract();
        let routes = contract
            .routes
            .iter()
            .map(|route| (route.method, route.path))
            .collect::<Vec<_>>();

        for required in [
            ("GET", "/api/operations/command-center"),
            ("GET", "/api/operations/exceptions"),
            ("POST", "/api/operations/exceptions"),
            ("PATCH", "/api/operations/exceptions/:exception_id"),
            ("POST", "/api/operations/exceptions/:exception_id/assign"),
            ("POST", "/api/operations/exceptions/:exception_id/escalate"),
            ("POST", "/api/operations/exceptions/:exception_id/resolve"),
            ("POST", "/api/operations/exceptions/:exception_id/reopen"),
            ("POST", "/api/operations/exceptions/:exception_id/suppress"),
            ("POST", "/api/operations/exceptions/:exception_id/close"),
            ("GET", "/api/operations/preferences"),
            ("PUT", "/api/operations/preferences"),
            ("GET", "/api/operations/saved-views"),
            ("PUT", "/api/operations/saved-views"),
            ("DELETE", "/api/operations/saved-views/:view_id"),
            ("GET", "/api/operations/sla-rules"),
            ("POST", "/api/operations/sla-rules"),
            ("GET", "/api/operations/reason-codes"),
            ("POST", "/api/operations/reason-codes"),
            ("GET", "/api/operations/handoffs"),
            ("POST", "/api/operations/handoffs"),
            ("GET", "/api/operations/supervisor-reviews"),
            ("POST", "/api/operations/supervisor-reviews"),
            (
                "POST",
                "/api/operations/supervisor-reviews/:review_id/decision",
            ),
            ("GET", "/api/operations/data-quality"),
            ("POST", "/api/operations/data-quality/:issue_id/correction"),
            ("GET", "/api/operations/activity"),
            ("GET", "/api/operations/visibility-contract"),
            ("GET", "/api/operations/observability"),
            ("POST", "/api/operations/bulk-review"),
            ("GET", "/api/operations/audit"),
        ] {
            assert!(
                routes.contains(&required),
                "missing critical Operations route {required:?}"
            );
        }

        for route in &contract.routes {
            assert!(
                route.metrics.contains(&"operations_route_latency_ms"),
                "{} {} must emit route latency",
                route.method,
                route.path
            );
            assert!(
                route.metrics.contains(&"operations_failed_actions_total"),
                "{} {} must emit failed action counts",
                route.method,
                route.path
            );
            assert!(
                route.metrics.contains(&"operations_auth_failures_total"),
                "{} {} must emit auth failure counts",
                route.method,
                route.path
            );
        }
    }

    #[test]
    fn operations_observability_alerts_have_owners_severity_thresholds_and_steps() {
        let contract = operations_observability_contract();

        assert!(contract.alerts.len() >= 6);
        for alert in &contract.alerts {
            assert!(!alert.name.trim().is_empty());
            assert!(!alert.metric.trim().is_empty());
            assert!(!alert.owner.trim().is_empty());
            assert!(matches!(alert.severity, "critical" | "high" | "medium"));
            assert!(!alert.threshold.trim().is_empty());
            assert!(
                alert.response_steps.len() >= 2,
                "{} must define response steps",
                alert.name
            );
        }

        let metric_names = contract
            .metrics
            .iter()
            .map(|metric| metric.name)
            .collect::<Vec<_>>();
        for alert in &contract.alerts {
            assert!(
                metric_names.contains(&alert.metric),
                "{} references unknown metric {}",
                alert.name,
                alert.metric
            );
        }
    }

    #[test]
    fn operations_release_readiness_review_has_executable_release_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let review = include_str!("../../../docs/operations-production-readiness-review.md");
        let script = include_str!("../../../scripts/operations-production-readiness-check.ps1");
        let drift_script =
            include_str!("../../../scripts/operations-route-documentation-drift-check.ps1");
        let operations_source = [
            include_str!("../../../frontend/src/pages/search.rs"),
            include_str!("../../../frontend/src/pages/dashboard.rs"),
            include_str!("../../../frontend/src/pages/loads.rs"),
            include_str!("../../../frontend/src/pages/tasks.rs"),
            include_str!("../../../frontend/src/pages/load_boards.rs"),
            include_str!("../../../frontend/src/pages/tracking.rs"),
            include_str!("../../../frontend/src/pages/ltl_orders.rs"),
            include_str!("../../../frontend/src/pages/edi.rs"),
            include_str!("../../../frontend/src/pages/documents.rs"),
            include_str!("../../../frontend/src/pages/document_templates.rs"),
        ]
        .join("\n")
        .to_ascii_lowercase();

        for forbidden in [
            "demo operations row",
            "placeholder operations row",
            "fake operations record",
            "unreachable operations button",
        ] {
            assert!(
                !operations_source.contains(forbidden),
                "operations source contains forbidden release readiness term {forbidden}"
            );
        }

        for required in [
            "Operations Production Readiness Review",
            "docs/operations-production-evidence-index.md",
            "smoke tests per operations tab",
            "migration validation",
            "production evidence index",
            "route documentation",
            "no placeholder data",
            "no unreachable buttons",
            "broken auth",
            "cross-company leaks",
            "engineering signoff",
            "operations signoff",
            "database signoff",
            "security signoff",
            "business signoff",
            "accepted Operations release gaps",
            "owner, reason, user impact, risk level, mitigation, follow-up target, and approval",
            "release is blocked when an accepted gap lacks owner, mitigation, or approval",
            "release blocked",
            "cargo test --workspace",
            "powershell -ExecutionPolicy Bypass -File scripts/operations-production-evidence-check.ps1",
            "powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1",
            "powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                review.contains(required) || route_docs.contains(required),
                "missing Operations release readiness evidence {required}"
            );
        }

        for required in [
            "scripts/operations-production-readiness-check.ps1",
            "operations_release_readiness_review_has_executable_release_gate",
            "GET /api/operations/command-center",
            "GET /api/operations/exceptions",
            "POST /api/operations/exceptions",
            "GET /api/operations/preferences",
            "GET /api/operations/saved-views",
            "GET /api/operations/sla-rules",
            "GET /api/operations/activity",
            "GET /api/operations/visibility-contract",
            "GET /api/operations/observability",
            "POST /api/operations/bulk-review",
            "GET /api/operations/audit",
        ] {
            assert!(
                route_docs.contains(required) || review.contains(required),
                "missing Operations release readiness route doc {required}"
            );
        }

        for required_script_text in [
            "$requiredFiles",
            "$requiredRouteDocs",
            "$requiredReviewTerms",
            "$requiredAcceptedGapTerms",
            "$forbiddenSourceTerms",
            "scripts/operations-production-evidence-check.ps1",
            "scripts/operations-route-documentation-drift-check.ps1",
            "scripts/check-migration-manifest.ps1",
            "scripts/check-migration-rollback-classification.ps1",
            "docs/migration-rollback-classification.md",
            "cargo test --workspace",
            "operations_release_readiness_review_has_executable_release_gate",
            "Operations production readiness check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations production readiness script text {required_script_text}"
            );
        }

        for required_drift_gate_text in [
            "Operations route documentation drift check passed.",
            "method",
            "path",
            "route_family",
            "planned_status",
            "implemented_status",
            "backend/src/api/operations.rs",
            "apiroutes.md",
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
            "GET /api/operations/exports/:export_id/download",
        ] {
            assert!(
                drift_script.contains(required_drift_gate_text)
                    || route_docs.contains(required_drift_gate_text)
                    || script.contains(required_drift_gate_text),
                "missing Operations route documentation drift gate text {required_drift_gate_text}"
            );
        }
    }

    #[test]
    fn operations_production_evidence_index_links_required_release_artifacts() {
        let route_docs = include_str!("../../../apiroutes.md");
        let index = include_str!("../../../docs/operations-production-evidence-index.md");
        let script = include_str!("../../../scripts/operations-production-evidence-check.ps1");
        let readiness = include_str!("../../../docs/operations-production-readiness-review.md");

        for required in [
            "Operations Production Evidence Index",
            "readiness review",
            "smoke tests",
            "post-deploy smoke",
            "disaster recovery",
            "recovery drills",
            "incident response",
            "visual contract",
            "accessibility",
            "performance",
            "Code Engine rollback",
            "migration manifest",
            "migration rollback classification",
            "permission regression",
            "exports governance",
            "production configuration",
            "customer-safe degradation copy",
            "accepted Operations release gaps",
            "deploy evidence",
            "Owner",
            "Cadence",
            "Last Verified Date",
            "Command Or Script",
            "Route Impact",
            "Release Blocker Status",
            "owner, reason, user impact, risk level, mitigation, follow-up target, and approval",
            "release is blocked when any accepted gap lacks owner, mitigation, or approval",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                index.contains(required),
                "missing Operations production evidence index term {required}"
            );
        }

        for required_artifact in [
            "docs/operations-production-readiness-review.md",
            "docs/operations-production-smoke-tests.md",
            "docs/operations-post-deploy-browser-smoke.md",
            "docs/operations-disaster-recovery-validation.md",
            "docs/operations-recovery-drill-evidence.md",
            "docs/operations-incident-response-runbook.md",
            "docs/operations-visual-contract.md",
            "docs/operations-browser-accessibility-gates.md",
            "docs/operations-performance-budgets.md",
            "docs/operations-code-engine-rollback-runbook.md",
            "docs/migration-manifest.sha256",
            "docs/migration-rollback-classification.md",
            "docs/operations-permission-regression-matrix.md",
            "docs/operations-production-configuration-validation.md",
            "docs/operations-customer-safe-degradation-copy.md",
            "apiroutes.md",
        ] {
            assert!(
                index.contains(required_artifact),
                "missing Operations production evidence artifact {required_artifact}"
            );
        }

        for required_command in [
            "scripts/operations-production-evidence-check.ps1",
            "scripts/operations-production-readiness-check.ps1",
            "scripts/operations-production-smoke-check.ps1",
            "scripts/operations-post-deploy-browser-smoke-check.ps1",
            "scripts/operations-disaster-recovery-check.ps1",
            "scripts/operations-recovery-drill-check.ps1",
            "scripts/operations-incident-runbook-check.ps1",
            "scripts/operations-browser-accessibility-check.ps1",
            "scripts/operations-performance-budget-check.ps1",
            "scripts/operations-code-engine-rollback-check.ps1",
            "scripts/check-migration-manifest.ps1",
            "scripts/check-migration-rollback-classification.ps1",
            "scripts/operations-permission-regression-check.ps1",
            "scripts/operations-production-configuration-check.ps1",
            "cargo test --workspace",
            "npm run test:e2e",
        ] {
            assert!(
                index.contains(required_command),
                "missing Operations production evidence command {required_command}"
            );
        }

        for required_route in [
            "/operations",
            "/search",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "/document-templates",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "GET /api/operations/audit",
            "GET /api/operations/activity",
            "POST /api/operations/exports",
        ] {
            assert!(
                index.contains(required_route) || route_docs.contains(required_route),
                "missing Operations production evidence route {required_route}"
            );
        }

        for forbidden in [
            "credential=",
            "password=",
            "authorization header value",
            "database url value",
            "raw provider payload body",
            "private note text",
            "margin amount",
            "cost amount",
            "session cookie value",
            "bearer token",
        ] {
            assert!(
                !index.to_ascii_lowercase().contains(forbidden),
                "Operations production evidence index contains forbidden term {forbidden}"
            );
        }

        for required_script_text in [
            "$requiredEvidenceAreas",
            "$requiredArtifacts",
            "$requiredCommands",
            "$requiredRoutes",
            "$restrictedTerms",
            "Release Blocker Status",
            "Operations production evidence index OK",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations production evidence script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "Operations production evidence index",
            "docs/operations-production-evidence-index.md",
            "scripts/operations-production-evidence-check.ps1",
            "operations_production_evidence_index_links_required_release_artifacts",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "POST /api/operations/exports",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations production evidence route doc {required_route_doc}"
            );
        }

        for required_readiness_text in [
            "docs/operations-production-evidence-index.md",
            "scripts/operations-production-evidence-check.ps1",
            "owner, cadence, last verified date, command or script path, route impact, and release blocker status",
        ] {
            assert!(
                readiness.contains(required_readiness_text),
                "missing Operations production evidence readiness text {required_readiness_text}"
            );
        }
    }

    #[test]
    fn operations_migration_rollback_classification_covers_every_migration() {
        let route_docs = include_str!("../../../apiroutes.md");
        let discipline = include_str!("../../../docs/migration-discipline.md");
        let classification = include_str!("../../../docs/migration-rollback-classification.md");
        let script = include_str!("../../../scripts/check-migration-rollback-classification.ps1");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let migrations_dir = repo_root.join("backend/migrations");
        let mut migration_paths = std::fs::read_dir(&migrations_dir)
            .expect("migration directory can be read")
            .map(|entry| {
                let entry = entry.expect("migration entry can be read");
                entry.file_name().to_string_lossy().to_string()
            })
            .filter(|name| name.ends_with(".sql"))
            .collect::<Vec<_>>();
        migration_paths.sort();

        for required in [
            "Migration Rollback Classification",
            "reversible",
            "compensating",
            "forward-only",
            "restore-point evidence",
            "tested recovery path",
            "powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1",
            "powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1",
        ] {
            assert!(
                classification.contains(required) || discipline.contains(required),
                "missing migration rollback classification term {required}"
            );
        }

        for migration in migration_paths {
            let relative_path = format!("backend/migrations/{migration}");
            assert!(
                classification.contains(&relative_path),
                "missing rollback classification row for {relative_path}"
            );
        }

        for required_script_text in [
            "docs/migration-rollback-classification.md",
            "backend/migrations",
            "reversible",
            "compensating",
            "forward-only",
            "restore point requirement",
            "tested recovery path",
            "Migration rollback classification OK",
            "apiroutes.md",
            "Operations migration rollback classification",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing migration rollback classification script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "Operations migration rollback classification",
            "docs/migration-rollback-classification.md",
            "scripts/check-migration-rollback-classification.ps1",
            "reversible",
            "compensating",
            "forward-only",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing migration rollback classification route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_migration_dry_run_evidence_has_release_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let dry_run = std::fs::read_to_string(
            repo_root.join("docs/operations-migration-dry-run-evidence.md"),
        )
        .expect("docs/operations-migration-dry-run-evidence.md must exist");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/operations-migration-dry-run-check.ps1"),
        )
        .expect("scripts/operations-migration-dry-run-check.ps1 must exist");
        let dry_run_lower = dry_run.to_ascii_lowercase();

        for required in [
            "Operations Migration Dry-Run Evidence",
            "current deployed revision",
            "candidate revision",
            "database migration path",
            "Operations-owned migrations",
            "ordered",
            "classified",
            "manifest-verified",
            "compatible with the deployed application revision",
            "forward-only",
            "compensating migrations",
            "restore-point",
            "recovery evidence",
            "RUN_MIGRATIONS",
            "DATABASE_SCHEMA",
            "ordering drift",
            "missing rollback classification",
            "manifest mismatch",
            "incompatible schema changes",
            "unsafe startup settings",
            "release blocked",
            "scripts/check-migration-manifest.ps1",
            "scripts/check-migration-rollback-classification.ps1",
            "scripts/operations-production-configuration-check.ps1",
        ] {
            assert!(
                dry_run.contains(required)
                    || dry_run_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations migration dry-run evidence term {required}"
            );
        }

        for required_script_text in [
            "docs/operations-migration-dry-run-evidence.md",
            "apiroutes.md",
            "Operations migration dry-run evidence check passed.",
            "operations_migration_dry_run_evidence_has_release_gate",
            "scripts/check-migration-manifest.ps1",
            "scripts/check-migration-rollback-classification.ps1",
            "scripts/operations-production-configuration-check.ps1",
            "RUN_MIGRATIONS",
            "DATABASE_SCHEMA",
            "release blocked",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations migration dry-run script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-migration-dry-run-evidence.md",
            "scripts/operations-migration-dry-run-check.ps1",
            "operations_migration_dry_run_evidence_has_release_gate",
            "Operations migration dry-run evidence",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "GET /api/auth/session",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations migration dry-run route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_incident_response_runbook_has_required_coverage() {
        let route_docs = include_str!("../../../apiroutes.md");
        let runbook = include_str!("../../../docs/operations-incident-response-runbook.md");
        let script = include_str!("../../../scripts/operations-incident-runbook-check.ps1");
        let runbook_lower = runbook.to_ascii_lowercase();

        for required in [
            "Operations Incident Response Runbook",
            "diagnosis",
            "owner escalation",
            "rollback",
            "smoke tests",
            "customer-safe status language",
            "Code Engine",
            "database",
            "STLoads",
            "EDI",
            "tracking",
            "document",
            "auth",
            "/operations",
            "/dashboard",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "GET /api/operations/audit",
            "GET /api/operations/activity",
            "GET /api/operations/retention-policy",
            "POST /api/operations/legal-holds",
            "do not expose credentials",
            "next update",
            "incident record template",
        ] {
            assert!(
                runbook.contains(required)
                    || runbook_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations incident runbook coverage {required}"
            );
        }

        for required_script_text in [
            "$RequiredFragments",
            "$RequiredRouteDocs",
            "operations-incident-response-runbook.md",
            "apiroutes.md",
            "Operations incident response runbook check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations incident script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-incident-response-runbook.md",
            "scripts/operations-incident-runbook-check.ps1",
            "operations_incident_response_runbook_has_required_coverage",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "GET /api/operations/audit",
            "GET /api/operations/activity",
            "GET /api/operations/retention-policy",
            "POST /api/operations/legal-holds",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations incident route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_disaster_recovery_validation_has_executable_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let recovery = include_str!("../../../docs/operations-disaster-recovery-validation.md");
        let script = include_str!("../../../scripts/operations-disaster-recovery-check.ps1");
        let recovery_lower = recovery.to_ascii_lowercase();

        for required in [
            "Operations Disaster Recovery Validation",
            "backup validation",
            "restore validation",
            "RTO",
            "RPO",
            "migration rollback",
            "smoke verification",
            "audit history",
            "exception history",
            "manual recovery steps",
            "Code Engine",
            "PostgreSQL",
            "STLoads",
            "GET /api/operations/command-center",
            "GET /api/operations/audit",
            "GET /api/operations/exceptions",
            "GET /api/auth/session",
            "powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1",
            "release blocked",
        ] {
            assert!(
                recovery.contains(required)
                    || recovery_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations disaster recovery coverage {required}"
            );
        }

        for required_script_text in [
            "$RequiredRecoveryDocs",
            "$RequiredRouteDocs",
            "operations-disaster-recovery-validation.md",
            "apiroutes.md",
            "Operations disaster recovery validation check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations disaster recovery script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-disaster-recovery-validation.md",
            "scripts/operations-disaster-recovery-check.ps1",
            "operations_disaster_recovery_validation_has_executable_gate",
            "GET /api/operations/command-center",
            "GET /api/operations/audit",
            "GET /api/operations/exceptions",
            "GET /api/auth/session",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations disaster recovery route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_recovery_drill_evidence_has_external_evidence_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let drill =
            std::fs::read_to_string(repo_root.join("docs/operations-recovery-drill-evidence.md"))
                .expect("docs/operations-recovery-drill-evidence.md must exist");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/operations-recovery-drill-check.ps1"))
                .expect("scripts/operations-recovery-drill-check.ps1 must exist");

        for required in [
            "Operations Recovery Drill Evidence",
            "quarterly restore drill",
            "timestamped evidence",
            "backup artifact",
            "restore target",
            "migration version",
            "Code Engine revision",
            "smoke results",
            "RTO",
            "RPO",
            "skipped checks",
            "blockers",
            "signoff",
            "outside the application database",
            "never contains credentials",
            "restricted payloads",
            "release blocked",
        ] {
            assert!(
                drill.contains(required),
                "missing Operations recovery drill evidence term {required}"
            );
        }

        for forbidden in [
            "password",
            "secret=",
            "token=",
            "authorization:",
            "connection string",
            "raw provider payload",
            "private note",
            "margin",
        ] {
            assert!(
                !drill.to_ascii_lowercase().contains(forbidden),
                "Operations recovery drill evidence doc contains forbidden evidence term {forbidden}"
            );
        }

        for required_script_text in [
            "docs/operations-recovery-drill-evidence.md",
            "apiroutes.md",
            "Operations recovery drill evidence check passed.",
            "timestamped evidence",
            "backup artifact",
            "restore target",
            "Code Engine revision",
            "outside the application database",
            "never contains credentials",
            "restricted payloads",
            "operations_recovery_drill_evidence_has_external_evidence_gate",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations recovery drill script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-recovery-drill-evidence.md",
            "scripts/operations-recovery-drill-check.ps1",
            "operations_recovery_drill_evidence_has_external_evidence_gate",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "GET /api/operations/audit",
            "GET /api/operations/exceptions",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/tenders",
            "GET /api/loadboard/loads/tracking",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations recovery drill route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_production_configuration_validation_has_startup_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let config_source = include_str!("../../../backend/src/config.rs");
        let main_source = include_str!("../../../backend/src/main.rs");
        let config_doc =
            include_str!("../../../docs/operations-production-configuration-validation.md");
        let script = include_str!("../../../scripts/operations-production-configuration-check.ps1");

        for required in [
            "Operations Production Configuration Validation",
            "AppConfig::validate_operations_production_startup",
            "AppConfig::operations_production_error_message",
            "DATABASE_URL",
            "DATABASE_SCHEMA",
            "RUN_MIGRATIONS=true",
            "COOKIE_SECURE=true",
            "PUBLIC_BASE_URL",
            "LOADBOARD_BASE_URL",
            "DATABASE_SECRET_REF",
            "SESSION_SECRET_REF",
            "STLOADS_SECRET_REF",
            "STLOADS_PROVIDER_ENABLED",
            "CODE_ENGINE_APP_NAME",
            "CODE_ENGINE_PROJECT",
            "CODE_ENGINE_REGION",
            "x-sabertms-csrf: dashboard.v1",
            "x-sabertms-csrf: loads.v1",
            "x-sabertms-csrf: tasks.v1",
            "release is blocked",
        ] {
            assert!(
                config_doc.contains(required),
                "missing Operations production config doc term {required}"
            );
        }

        for required in [
            "validate_operations_production_startup",
            "operations_production_error_message",
            "PUBLIC_BASE_URL",
            "DATABASE_SECRET_REF",
            "SESSION_SECRET_REF",
            "STLOADS_SECRET_REF",
            "STLOADS_PROVIDER_ENABLED",
            "CODE_ENGINE_APP_NAME",
            "CODE_ENGINE_PROJECT",
            "CODE_ENGINE_REGION",
            "production public URL must be HTTPS",
            "production secret reference is required",
            "Code Engine runtime setting is required",
        ] {
            assert!(
                config_source.contains(required),
                "missing Operations production config source term {required}"
            );
        }

        for required in [
            "validate_operations_production_startup",
            "operations_production_error_message",
            "std::process::exit(78)",
        ] {
            assert!(
                main_source.contains(required),
                "missing Operations production startup source term {required}"
            );
        }

        for required in [
            "docs/operations-production-configuration-validation.md",
            "scripts/operations-production-configuration-check.ps1",
            "operations_production_configuration_validation_has_startup_gate",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "validate_operations_production_startup",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations production config route doc {required}"
            );
        }

        for required_script_text in [
            "docs/operations-production-configuration-validation.md",
            "backend/src/config.rs",
            "backend/src/main.rs",
            "operations_production_configuration_validation_has_startup_gate",
            "validate_operations_production_startup",
            "Operations production configuration check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations production config script term {required_script_text}"
            );
        }
    }

    #[test]
    fn operations_code_engine_rollback_runbook_has_command_coverage() {
        let route_docs = include_str!("../../../apiroutes.md");
        let runbook = include_str!("../../../docs/operations-code-engine-rollback-runbook.md");
        let script = include_str!("../../../scripts/operations-code-engine-rollback-check.ps1");
        let runbook_lower = runbook.to_ascii_lowercase();

        for required in [
            "Operations Code Engine Rollback Runbook",
            "previous image",
            "previous revision",
            "active revision",
            "active image tag",
            "active image digest",
            "previous deployable revision",
            "previous deployable image",
            "rollback-readiness smoke",
            "non-destructive rollback-readiness smoke",
            "traffic",
            "100%",
            "health checks",
            "logs",
            "rollback verification",
            "rollback blockers",
            "escalate instead of rolling back",
            "ibmcloud ce application get --name",
            "ibmcloud ce revision list --application",
            "ibmcloud ce revision get --name",
            "ibmcloud ce revision logs --revision",
            "ibmcloud ce revision events --revision",
            "ibmcloud ce application update",
            "--image",
            "--wait",
            "Invoke-WebRequest",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "GET /api/operations/command-center?limit=25",
            "GET /api/operations/observability",
            "does not expose credentials, tokens, database URLs, private notes, margin, cost, or restricted customer data",
            "/operations",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "/document-templates",
            "database compatibility",
            "STLoads provider status",
            "customer-safe status language",
        ] {
            assert!(
                runbook.contains(required)
                    || runbook_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations Code Engine rollback runbook term {required}"
            );
        }

        for forbidden in [
            "password=",
            "secret=",
            "token=",
            "authorization:",
            "postgres://actual",
        ] {
            assert!(
                !runbook_lower.contains(forbidden),
                "Operations Code Engine rollback runbook contains forbidden evidence term {forbidden}"
            );
        }

        for required_script_text in [
            "docs/operations-code-engine-rollback-runbook.md",
            "apiroutes.md",
            "Operations Code Engine rollback runbook check passed.",
            "operations_code_engine_rollback_runbook_has_command_coverage",
            "ibmcloud ce application get --name",
            "ibmcloud ce revision list --application",
            "ibmcloud ce application update",
            "100%",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations Code Engine rollback script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-code-engine-rollback-runbook.md",
            "scripts/operations-code-engine-rollback-check.ps1",
            "operations_code_engine_rollback_runbook_has_command_coverage",
            "rollback-readiness smoke",
            "non-destructive rollback-readiness smoke",
            "active revision",
            "active image tag",
            "active image digest",
            "previous deployable revision",
            "previous deployable image",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "GET /api/operations/audit",
            "GET /api/operations/activity",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/tenders",
            "GET /api/loadboard/loads/tracking",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations Code Engine rollback route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_code_engine_log_review_has_release_signoff_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let log_review = include_str!("../../../docs/operations-code-engine-log-review.md");
        let script = include_str!("../../../scripts/operations-code-engine-log-review-check.ps1");
        let log_review_lower = log_review.to_ascii_lowercase();

        for required in [
            "Operations Code Engine Log Review",
            "after post-deploy Operations smoke",
            "ibmcloud ce application get --name",
            "ibmcloud ce revision logs --revision",
            "ibmcloud ce application logs --name",
            "WASM panics",
            "backend panics",
            "repeated 500s",
            "auth loops",
            "migration errors",
            "export failures",
            "route permission failures",
            "expected 401 or 403",
            "client-side loops",
            "sanitized log evidence",
            "release blocked",
            "credentials, cookies, tokens, database URLs, or restricted payloads",
            "private notes",
            "margin",
            "cost",
            "correlation id",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "POST /api/operations/exports",
        ] {
            assert!(
                log_review.contains(required)
                    || log_review_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations Code Engine log review term {required}"
            );
        }

        for forbidden in [
            "password=",
            "secret=",
            "token=",
            "authorization:",
            "cookie:",
            "postgres://actual",
        ] {
            assert!(
                !log_review_lower.contains(forbidden),
                "Operations Code Engine log review contains forbidden evidence term {forbidden}"
            );
        }

        for required_script_text in [
            "docs/operations-code-engine-log-review.md",
            "apiroutes.md",
            "Operations Code Engine log review check passed.",
            "operations_code_engine_log_review_has_release_signoff_gate",
            "ibmcloud ce revision logs --revision",
            "ibmcloud ce application logs --name",
            "repeated 500s",
            "auth loops",
            "migration errors",
            "export failures",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations Code Engine log review script term {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-code-engine-log-review.md",
            "scripts/operations-code-engine-log-review-check.ps1",
            "operations_code_engine_log_review_has_release_signoff_gate",
            "live Code Engine log review",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "GET /api/operations/audit",
            "GET /api/operations/activity",
            "POST /api/operations/exports",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations Code Engine log review route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_production_smoke_tests_have_repeatable_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let smoke = include_str!("../../../docs/operations-production-smoke-tests.md");
        let script = include_str!("../../../scripts/operations-production-smoke-check.ps1");
        let smoke_lower = smoke.to_ascii_lowercase();

        for required in [
            "Operations Production Smoke Tests",
            "GET /api/auth/session",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "/document-templates",
            "/customers",
            "/carriers",
            "/shippers",
            "/locations",
            "/assets",
            "normal accounts",
            "info@xyzxpressltd.com",
            "demo pack isolation",
            "no placeholder data",
            "no browser-invented records",
            "authentication_required",
            "company scoped",
            "release blocked",
        ] {
            assert!(
                smoke.contains(required) || smoke_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations production smoke coverage {required}"
            );
        }

        for required_script_text in [
            "$RequiredSmokeDocs",
            "$RequiredRouteDocs",
            "operations-production-smoke-tests.md",
            "apiroutes.md",
            "GET /api/auth/session",
            "info@xyzxpressltd.com",
            "Operations production smoke check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations production smoke script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-production-smoke-tests.md",
            "scripts/operations-production-smoke-check.ps1",
            "operations_production_smoke_tests_have_repeatable_gate",
            "GET /api/auth/session",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "/document-templates",
            "/customers",
            "/carriers",
            "/shippers",
            "/locations",
            "/assets",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations production smoke route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_post_deploy_browser_smoke_has_repeatable_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let smoke =
            std::fs::read_to_string(repo_root.join("docs/operations-post-deploy-browser-smoke.md"))
                .expect("docs/operations-post-deploy-browser-smoke.md must exist");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/operations-post-deploy-browser-smoke-check.ps1"),
        )
        .expect("scripts/operations-post-deploy-browser-smoke-check.ps1 must exist");
        let smoke_lower = smoke.to_ascii_lowercase();

        for required in [
            "Operations Post-Deploy Browser Smoke",
            "authenticated post-deploy",
            "public health check",
            "database health verification",
            "GET /api/health",
            "GET /api/dashboard/health",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "/operations",
            "/loads",
            "/tasks",
            "/tracking",
            "/edi",
            "/documents",
            "/load-boards",
            "/customers",
            "/shippers",
            "/assets",
            "/carriers",
            "/locations",
            "placeholder rows",
            "demo leakage",
            "unreachable buttons",
            "WASM panics",
            "403 loops",
            "500 responses",
            "layout-breaking panels",
            "release blocked",
        ] {
            assert!(
                smoke.contains(required) || smoke_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations post-deploy browser smoke coverage {required}"
            );
        }

        for required_script_text in [
            "docs/operations-post-deploy-browser-smoke.md",
            "apiroutes.md",
            "PUBLIC_BASE_URL",
            "SMOKE_EMAIL",
            "GET /api/health",
            "GET /api/dashboard/health",
            "Operations post-deploy browser smoke check passed.",
            "operations_post_deploy_browser_smoke_has_repeatable_gate",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations post-deploy smoke script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-post-deploy-browser-smoke.md",
            "scripts/operations-post-deploy-browser-smoke-check.ps1",
            "operations_post_deploy_browser_smoke_has_repeatable_gate",
            "GET /api/health",
            "GET /api/dashboard/health",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "GET /api/operations/observability",
            "/operations",
            "/loads",
            "/tasks",
            "/tracking",
            "/edi",
            "/documents",
            "/load-boards",
            "/customers",
            "/shippers",
            "/assets",
            "/carriers",
            "/locations",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations post-deploy smoke route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_live_browser_console_check_has_repeatable_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let console_check = std::fs::read_to_string(
            repo_root.join("docs/operations-live-browser-console-check.md"),
        )
        .expect("docs/operations-live-browser-console-check.md must exist");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/operations-live-browser-console-check.ps1"),
        )
        .expect("scripts/operations-live-browser-console-check.ps1 must exist");
        let console_check_lower = console_check.to_ascii_lowercase();

        for required in [
            "Operations Live Browser Console Check",
            "authenticated browser session",
            "/operations",
            "uncaught browser errors",
            "WASM panics",
            "disposed-signal errors",
            "failed-resource loops",
            "raw 403 spam",
            "auth redirect loops",
            "refresh",
            "queue tabs",
            "filters",
            "sort preference",
            "row selection",
            "inspector rendering",
            "export controls",
            "sanitized console evidence",
            "sanitized screenshots",
            "credentials, cookies, tokens, private notes, margin, cost, or restricted customer data",
            "release blocked",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
        ] {
            assert!(
                console_check.contains(required)
                    || console_check_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations live browser console coverage {required}"
            );
        }

        for required_script_text in [
            "docs/operations-live-browser-console-check.md",
            "apiroutes.md",
            "PLAYWRIGHT_BASE_URL",
            "PLAYWRIGHT_SKIP_WEB_SERVER=1",
            "npm run test:e2e:operations",
            "Operations live browser console check passed.",
            "operations_live_browser_console_check_has_repeatable_gate",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations live browser console script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-live-browser-console-check.md",
            "scripts/operations-live-browser-console-check.ps1",
            "operations_live_browser_console_check_has_repeatable_gate",
            "live browser-console Operations check",
            "GET /api/auth/session",
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
            "/operations",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations live browser console route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_permission_regression_matrix_has_executable_gate() {
        let route_docs = include_str!("../../../apiroutes.md");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let matrix = std::fs::read_to_string(
            repo_root.join("docs/operations-permission-regression-matrix.md"),
        )
        .expect("docs/operations-permission-regression-matrix.md must exist");
        let script = std::fs::read_to_string(
            repo_root.join("scripts/operations-permission-regression-check.ps1"),
        )
        .expect("scripts/operations-permission-regression-check.ps1 must exist");
        let matrix_lower = matrix.to_ascii_lowercase();

        for required in [
            "Operations Permission Regression Matrix",
            "GET /api/operations/visibility-contract",
            "GET /api/operations/command-center",
            "admin",
            "dispatcher",
            "tracking",
            "billing",
            "document owner",
            "manager",
            "customer-visible",
            "carrier-visible",
            "restricted",
            "tables",
            "inspectors",
            "exports",
            "notifications",
            "audit fields",
            "private notes",
            "contact details",
            "precise coordinates",
            "margin",
            "cost",
            "override details",
            "destructive actions",
            "operator-safe errors",
            "cross-company isolation",
            "allowlist",
            "denylist",
            "release blocked",
        ] {
            assert!(
                matrix.contains(required) || matrix_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations permission matrix coverage {required}"
            );
        }

        for required_script_text in [
            "docs/operations-permission-regression-matrix.md",
            "apiroutes.md",
            "GET /api/operations/visibility-contract",
            "GET /api/operations/command-center",
            "operations_permission_regression_matrix_has_executable_gate",
            "Operations permission regression matrix check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations permission matrix script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-permission-regression-matrix.md",
            "scripts/operations-permission-regression-check.ps1",
            "operations_permission_regression_matrix_has_executable_gate",
            "GET /api/operations/visibility-contract",
            "GET /api/operations/command-center",
            "admin",
            "dispatcher",
            "tracking",
            "billing",
            "document owner",
            "manager",
            "customer-visible",
            "carrier-visible",
            "restricted",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations permission matrix route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn cross_operations_permission_planning_contract_is_documented_and_route_backed() {
        let route_docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        assert!(route_docs.contains("cross-operations permission planning contract"));

        for permission in [
            "operations.view",
            "operations.export",
            "operations.admin",
            "operations.exceptions",
            "operations.exceptions.assign",
            "operations.exceptions.escalate",
            "operations.exceptions.resolve",
            "operations.saved_views",
            "operations.sla_rules",
            "operations.reason_codes",
            "operations.handoffs",
            "operations.supervisor_reviews",
            "operations.data_quality",
            "operations.retention",
            "operations.legal_hold",
            "operations.observability",
            "operations.audit",
            "operations.bulk_review",
            "search.read",
            "search.export",
            "search.admin",
            "loads.read",
            "loads.create",
            "loads.update",
            "loads.export",
            "loads.stloads",
            "loads.tracking",
            "loads.tracking.customer_update",
            "loads.tracking.map",
            "loads.tracking.export",
            "loads.financials",
            "loads.admin",
            "tasks.view",
            "tasks.create",
            "tasks.update",
            "tasks.assign",
            "tasks.comment",
            "tasks.link",
            "tasks.escalate",
            "tasks.export",
            "tasks.admin",
            "documents.view",
            "documents.upload",
            "documents.preview",
            "documents.download",
            "documents.review",
            "documents.archive",
            "documents.delete",
            "documents.legal_hold",
            "documents.export",
            "documents.admin",
            "document_templates.view",
            "document_templates.create",
            "document_templates.edit",
            "document_templates.approve",
            "document_templates.generate",
            "document_templates.export",
            "document_templates.admin",
            "edi.tenders.view",
            "edi.tenders.respond",
            "edi.tenders.raw_payload",
            "edi.tenders.export",
            "edi.tenders.admin",
        ] {
            assert!(
                route_docs.contains(permission),
                "cross-operations permission planning missing {permission}"
            );
        }

        for route in [
            "get /api/operations/visibility-contract",
            "get /api/operations/command-center",
            "post /api/operations/exports",
        ] {
            assert!(
                route_docs.contains(route),
                "cross-operations permission planning missing route {route}"
            );
        }

        for requirement in [
            "ltl permissions remain aligned with the existing ltl v1 plan",
            "frontend controls hide or disable based on permissions before requests emit",
            "backend denial remains source of truth",
            "denial errors stable and operator-safe",
            "regression tests compare visible controls to backend denials",
        ] {
            assert!(
                route_docs.contains(requirement),
                "cross-operations permission planning missing requirement {requirement}"
            );
        }
    }

    #[test]
    fn cross_operations_audit_security_redaction_planning_contract_is_documented_and_route_backed()
    {
        let route_docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        assert!(
            route_docs.contains("cross-operations audit security and redaction planning contract")
        );

        for route in [
            "get /api/operations/command-center",
            "post /api/operations/exports",
            "get /api/operations/audit",
            "get /api/operations/activity",
            "get /api/operations/visibility-contract",
            "post /api/operations/bulk-review",
            "post /api/operations/exceptions",
            "patch /api/operations/exceptions/:exception_id",
        ] {
            assert!(
                route_docs.contains(route),
                "cross-operations audit security redaction planning missing route {route}"
            );
        }

        for field in [
            "actor",
            "company",
            "route",
            "operation",
            "record id",
            "source module",
            "previous state",
            "next state",
            "correlation id",
            "idempotency key",
            "expected updated timestamp",
            "permission checked",
            "result",
            "retryable state",
            "redacted values",
        ] {
            assert!(
                route_docs.contains(field),
                "cross-operations audit security redaction planning missing audit field {field}"
            );
        }

        for redacted in [
            "credentials",
            "tokens",
            "session cookies",
            "shared secrets",
            "raw provider payloads",
            "database urls",
            "sql errors",
            "stack traces",
            "precise coordinates unless permissioned",
            "margin",
            "cost",
            "private notes",
            "customer-private notes",
            "carrier-private notes",
            "claim strategy",
            "restricted billing details",
            "hidden audit internals",
        ] {
            assert!(
                route_docs.contains(redacted),
                "cross-operations audit security redaction planning missing redaction {redacted}"
            );
        }

        for control in [
            "authenticated saber session",
            "non-empty company scope",
            "cross-company ids return not found or forbidden without leakage",
            "csrf on browser-origin mutations",
            "idempotency on mutations",
            "rate limits on reads/exports/retries/bulk actions",
            "stable machine errors",
            "plain-english operator errors",
            "no browser-side unredaction",
            "no raw routes displayed to normal operators",
        ] {
            assert!(
                route_docs.contains(control),
                "cross-operations audit security redaction planning missing control {control}"
            );
        }
    }

    #[test]
    fn cross_operations_tests_release_demo_planning_contract_is_documented_and_route_backed() {
        let route_docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        assert!(route_docs
            .contains("cross-operations tests release gates and demo-readiness planning contract"));

        for route in [
            "get /api/operations/command-center",
            "get /api/dashboard",
            "get /api/loadboard/loads",
            "post /api/loadboard/loads",
            "get /api/loadboard/loads/tenders",
            "get /api/loadboard/loads/:id/tracking",
            "get /api/tasks",
            "get /api/documents",
            "post /api/documents",
            "get /api/document-templates",
            "post /api/document-templates/:template_id/generate",
            "get /api/operations/audit",
            "post /api/operations/exports",
            "get /api/operations/visibility-contract",
        ] {
            assert!(
                route_docs.contains(route),
                "cross-operations tests release demo planning missing route {route}"
            );
        }

        for coverage in [
            "frontend route contracts",
            "backend route contracts",
            "session/auth failure",
            "company scope",
            "cross-company rejection",
            "permission gating",
            "csrf",
            "idempotency",
            "stable errors",
            "no demo rows",
            "empty account state",
            "large-data scroll",
            "loading/no-results/error/degraded states",
            "export redaction",
            "bulk action gating",
            "inspector hydration",
            "selected-row preservation",
            "partial failure",
            "stale data",
            "freeze mode",
            "stloads unavailable",
            "provider failure",
            "raw payload redaction",
            "unsafe document scan state",
            "tracking mutation conflict",
            "edi raw payload permission",
            "template approval",
            "ltl v1 workflow",
            "accessibility",
            "keyboard navigation",
            "performance budgets",
            "visual smoke",
            "post-deploy smoke",
            "migration rollback classification",
            "disaster recovery evidence",
            "incident response runbook",
            "production signoff",
        ] {
            assert!(
                route_docs.contains(coverage),
                "cross-operations tests release demo planning missing coverage {coverage}"
            );
        }

        for gate in [
            "operations production remains blocked",
            "route docs",
            "migrations",
            "permission matrix",
            "contract tests",
            "frontend tests",
            "smoke tests",
            "visual checks",
            "accessibility checks",
            "performance budgets",
            "audit evidence",
            "export evidence",
            "rollback evidence",
            "disaster recovery evidence",
            "incident runbook",
            "production signoff",
        ] {
            assert!(
                route_docs.contains(gate),
                "cross-operations tests release demo planning missing release gate {gate}"
            );
        }

        for milestone in [
            "one real sanitized tenant",
            "dashboard summary from real company-scoped records",
            "loads table with at least one load",
            "new load creating a real local saber load",
            "load boards showing stloads handoff state",
            "tracking showing stale update or late-risk workflow",
            "tasks showing linked follow-up task",
            "edi / tenders showing one tender and action path",
            "documents showing upload/preview/detail/review/link",
            "doc templates showing preview and generated document flow",
            "ltl orders showing at least one v1 order",
            "operations command center showing those records as one unified queue",
            "real tenant-scoped database records",
            "must never leak into normal signed-up accounts",
        ] {
            assert!(
                route_docs.contains(milestone),
                "cross-operations tests release demo planning missing milestone {milestone}"
            );
        }
    }

    #[test]
    fn operations_browser_accessibility_gates_cover_supported_matrix_and_workflows() {
        let route_docs = include_str!("../../../apiroutes.md");
        let gates = include_str!("../../../docs/operations-browser-accessibility-gates.md");
        let script = include_str!("../../../scripts/operations-browser-accessibility-check.ps1");
        let gates_lower = gates.to_ascii_lowercase();

        for required in [
            "Operations Browser Support And Accessibility Gates",
            "Chrome",
            "Edge",
            "Firefox",
            "Safari",
            "iPadOS Safari",
            "Android Chrome",
            "WCAG 2.2 AA",
            "keyboard access",
            "focus visibility",
            "contrast",
            "reduced motion",
            "screen-reader labels",
            "dense operations tables",
            "narrow screens",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "/document-templates",
            "/customers",
            "/carriers",
            "/shippers",
            "/locations",
            "/assets",
            "manual QA",
            "release blocked",
            "no placeholder data",
            "no browser-invented records",
        ] {
            assert!(
                gates.contains(required) || gates_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations browser/accessibility gate coverage {required}"
            );
        }

        for required_script_text in [
            "$RequiredGateDocs",
            "$RequiredRouteDocs",
            "operations-browser-accessibility-gates.md",
            "apiroutes.md",
            "WCAG 2.2 AA",
            "Operations browser accessibility check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations browser/accessibility script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-browser-accessibility-gates.md",
            "scripts/operations-browser-accessibility-check.ps1",
            "operations_browser_accessibility_gates_cover_supported_matrix_and_workflows",
            "Chrome",
            "Edge",
            "Firefox",
            "Safari",
            "WCAG 2.2 AA",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "/document-templates",
            "/customers",
            "/carriers",
            "/shippers",
            "/locations",
            "/assets",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations browser/accessibility route doc {required_route_doc}"
            );
        }
    }

    #[test]
    fn operations_performance_budgets_cover_latency_volume_and_regression_gates() {
        let route_docs = include_str!("../../../apiroutes.md");
        let budgets = include_str!("../../../docs/operations-performance-budgets.md");
        let script = include_str!("../../../scripts/operations-performance-budget-check.ps1");
        let budgets_lower = budgets.to_ascii_lowercase();

        for required in [
            "Operations Performance Budgets",
            "API latency",
            "initial render",
            "refresh",
            "export",
            "search",
            "bulk-action",
            "row-count targets",
            "regression thresholds",
            "load-test",
            "production volumes",
            "p50",
            "p95",
            "p99",
            "max latency",
            "error rate",
            "timeout count",
            "Code Engine CPU",
            "database CPU",
            "GET /api/operations/command-center",
            "GET /api/operations/exceptions",
            "POST /api/operations/bulk-review",
            "POST /api/operations/exports",
            "GET /api/operations/observability",
            "/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/edi",
            "/documents",
            "release blocked",
            "no placeholder data",
            "no browser-invented records",
        ] {
            assert!(
                budgets.contains(required)
                    || budgets_lower.contains(&required.to_ascii_lowercase()),
                "missing Operations performance budget coverage {required}"
            );
        }

        for required_script_text in [
            "$RequiredBudgetDocs",
            "$RequiredRouteDocs",
            "operations-performance-budgets.md",
            "apiroutes.md",
            "p95",
            "Operations performance budget check passed.",
        ] {
            assert!(
                script.contains(required_script_text),
                "missing Operations performance budget script text {required_script_text}"
            );
        }

        for required_route_doc in [
            "docs/operations-performance-budgets.md",
            "scripts/operations-performance-budget-check.ps1",
            "operations_performance_budgets_cover_latency_volume_and_regression_gates",
            "GET /api/operations/command-center",
            "GET /api/operations/exceptions",
            "POST /api/operations/bulk-review",
            "POST /api/operations/exports",
            "GET /api/operations/observability",
            "API latency",
            "initial render",
            "row-count targets",
            "regression thresholds",
        ] {
            assert!(
                route_docs.contains(required_route_doc),
                "missing Operations performance budget route doc {required_route_doc}"
            );
        }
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
            search_text: String::new(),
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
            review_state: "not_reviewed".to_string(),
            reviewed_by: None,
            reviewed_at: None,
            review_reason: None,
            review_source_hash: String::new(),
            snooze_state: "not_snoozed".to_string(),
            snoozed_by: None,
            snoozed_until: None,
            snooze_reason: None,
            update_request_state: "none".to_string(),
            last_update_requested_party: None,
            last_update_request_channel: None,
            last_update_request_due_time: None,
            last_update_request_template: None,
            last_update_requested_by: None,
            last_update_requested_at: None,
            resolution_state: "open".to_string(),
            resolved_by: None,
            resolved_at: None,
            resolution_reason: None,
            resolution_note: None,
            resolution_evidence_link: None,
            handoff_retry_state: "not_requested".to_string(),
            handoff_retry_eligible: false,
            handoff_retry_blocked_reason: None,
            handoff_retry_skipped_reason: None,
            handoff_retry_requested_by: None,
            handoff_retry_requested_at: None,
            handoff_retry_locked_until: None,
            linked_task_state: "none".to_string(),
            linked_task_id: None,
            linked_task_route: None,
            linked_task_owner: None,
            linked_task_due_time: None,
            linked_task_reason: None,
            linked_task_created_by: None,
            linked_task_created_at: None,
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
    fn operations_saved_views_route_storage_and_contract_are_defined() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0145_operations_saved_views.sql");

        for required in [
            "OPERATIONS_SAVED_VIEWS_ROUTE",
            "get(get_operations_saved_views).put(put_operations_saved_view)",
            "delete(delete_operations_saved_view)",
            "OperationsSavedView",
            "OperationsSavedViewsQuery",
            "operations_saved_views_from_db",
            "upsert_operations_saved_view",
            "delete_operations_saved_view_from_db",
            "operations_default_saved_views_for_role",
            "can_manage_operations_shared_saved_views",
            "GET /api/operations/saved-views",
            "PUT /api/operations/saved-views",
            "DELETE /api/operations/saved-views/:view_id",
        ] {
            assert!(
                source.contains(required),
                "missing Operations saved-view fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_saved_views",
            "company_name text not null",
            "user_id uuid",
            "view_id text not null",
            "role text not null",
            "scope text not null",
            "filters jsonb not null",
            "columns jsonb not null",
            "inspector_state jsonb not null",
            "operations_saved_views_user_unique_idx",
            "operations_saved_views_shared_unique_idx",
            "operations_saved_views_company_role_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Operations saved-view migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_saved_views_defaults_cover_required_roles_and_state() {
        let views = operations_default_saved_views_for_role(None);

        for role in [
            "dispatcher",
            "tracking",
            "documents",
            "billing",
            "manager",
            "my_work",
            "all_operations",
        ] {
            let view = views
                .iter()
                .find(|view| view.role == role)
                .unwrap_or_else(|| panic!("missing default saved view for {role}"));

            assert_eq!(view.scope, "default");
            assert!(!view.view_id.trim().is_empty());
            assert!(!view.label.trim().is_empty());
            assert!(!view.module.trim().is_empty());
            assert!(!view.sort.trim().is_empty());
            assert!(!view.columns.is_empty());
            assert!(view.filters.is_object());
            assert!(view.inspector_state.is_object());
            assert!(matches!(
                view.density.as_str(),
                "compact" | "comfortable" | "dense"
            ));
        }
    }

    #[test]
    fn operations_saved_views_validate_permissions_and_reset_contract() {
        let valid = OperationsSavedViewMutationRequest {
            view_id: "dispatcher-critical".to_string(),
            role: "dispatcher".to_string(),
            label: "Critical dispatch".to_string(),
            scope: "user".to_string(),
            module: "loads".to_string(),
            filters: serde_json::json!({ "severity": "critical" }),
            sort: "due_asc".to_string(),
            columns: vec!["load_number".to_string(), "customer".to_string()],
            density: "compact".to_string(),
            inspector_state: serde_json::json!({ "open": true }),
        };

        assert_eq!(validate_operations_saved_view_request(&valid), Ok(()));

        let all_operations = OperationsSavedViewMutationRequest {
            role: "all_operations".to_string(),
            module: "all".to_string(),
            view_id: "all-operations".to_string(),
            label: "All Operations".to_string(),
            scope: "user".to_string(),
            filters: serde_json::json!({ "queue": "all" }),
            sort: "priority_desc".to_string(),
            columns: vec!["module".to_string(), "next_action".to_string()],
            density: "compact".to_string(),
            inspector_state: serde_json::json!({ "open": true }),
        };
        assert_eq!(
            validate_operations_saved_view_request(&all_operations),
            Ok(())
        );
        assert_eq!(
            operations_saved_view_preference_id(Some(" all_operations-default!! ")).as_deref(),
            Some("all_operations-default")
        );

        let mut invalid_scope = valid.clone();
        invalid_scope.scope = "global".to_string();
        assert_eq!(
            validate_operations_saved_view_request(&invalid_scope),
            Err("operations_saved_view_scope_invalid")
        );

        let mut invalid_role = valid.clone();
        invalid_role.role = "intern".to_string();
        assert_eq!(
            validate_operations_saved_view_request(&invalid_role),
            Err("operations_saved_view_role_invalid")
        );

        let mut missing_columns = valid.clone();
        missing_columns.columns.clear();
        assert_eq!(
            validate_operations_saved_view_request(&missing_columns),
            Err("operations_saved_view_columns_required")
        );

        assert!(can_manage_operations_shared_saved_views_permissions(&[
            "operations.admin"
        ]));
        assert!(can_manage_operations_shared_saved_views_permissions(&[
            "search.admin"
        ]));
        assert!(!can_manage_operations_shared_saved_views_permissions(&[
            SEARCH_READ
        ]));

        let reset = OperationsSavedViewDeleteResponse {
            route: "DELETE /api/operations/saved-views/:view_id",
            view_id: "dispatcher-critical".to_string(),
            deleted: true,
        };
        assert_eq!(reset.deleted, true);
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
            "post(suppress_operations_exception)",
            "post(close_operations_exception)",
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
    fn operations_exception_lifecycle_policy_rejects_invalid_transitions() {
        assert!(validate_exception_lifecycle_transition("open", "assigned").is_ok());
        assert!(validate_exception_lifecycle_transition("assigned", "escalated").is_ok());
        assert!(validate_exception_lifecycle_transition("escalated", "resolved").is_ok());
        assert!(validate_exception_lifecycle_transition("resolved", "reopened").is_ok());
        assert!(validate_exception_lifecycle_transition("reopened", "suppressed").is_ok());
        assert!(validate_exception_lifecycle_transition("suppressed", "closed").is_ok());

        assert_eq!(
            validate_exception_lifecycle_transition("closed", "reopened"),
            Err("operations_exception_lifecycle_transition_invalid")
        );
        assert_eq!(
            validate_exception_lifecycle_transition("resolved", "resolved"),
            Err("operations_exception_lifecycle_duplicate_transition")
        );
        assert_eq!(
            validate_exception_lifecycle_transition("open", "bad_action"),
            Err("operations_exception_lifecycle_action_invalid")
        );
    }

    #[test]
    fn operations_exception_lifecycle_actions_require_reason_codes() {
        let payload = OperationsExceptionActionRequest {
            owner: None,
            reason_code: None,
            reason: Some("Resolved with carrier update".to_string()),
            next_action: None,
            severity: None,
            due_time: None,
        };

        assert_eq!(
            validate_exception_action_request(&payload, "resolved"),
            Err("operations_exception_reason_code_required")
        );

        let payload = OperationsExceptionActionRequest {
            reason_code: Some("carrier_confirmed".to_string()),
            reason: None,
            ..payload
        };
        assert_eq!(
            validate_exception_action_request(&payload, "closed"),
            Err("operations_exception_reason_required")
        );
    }

    #[test]
    fn operations_exception_duplicate_active_policy_is_company_record_and_reason_scoped() {
        let source = include_str!("operations.rs");

        for required in [
            "operations_duplicate_active_exception_exists",
            "related_record_type = $2",
            "related_record_id = $3",
            "reason_code = $4",
            "status in ('open', 'assigned', 'escalated', 'reopened')",
            "operations_exception_duplicate_active",
        ] {
            assert!(
                source.contains(required),
                "missing duplicate active exception policy {required}"
            );
        }
    }

    #[test]
    fn operations_exception_create_replays_idempotency_before_duplicate_active_check() {
        let source = include_str!("operations.rs");
        let create_start = source
            .find("async fn create_operations_exception")
            .expect("create exception handler exists");
        let create_end = source[create_start..]
            .find("async fn update_operations_exception")
            .map(|offset| create_start + offset)
            .expect("next handler exists");
        let create_handler = &source[create_start..create_end];

        let idempotency_pos = create_handler
            .find("operations_idempotency_claim")
            .expect("create handler claims idempotency");
        let duplicate_pos = create_handler
            .find("operations_duplicate_active_exception_exists")
            .expect("create handler checks active duplicates");

        assert!(
            idempotency_pos < duplicate_pos,
            "idempotency replay must happen before duplicate-active checks"
        );
    }

    #[test]
    fn operations_reason_code_governance_contract_requires_catalog_routes_storage_and_mapping() {
        let source = include_str!("operations.rs");

        for required in [
            "OPERATIONS_REASON_CODES_ROUTE",
            "get_operations_reason_codes",
            "post_operations_reason_code",
            "OperationsReasonCodeConfig",
            "OperationsReasonCodeMutationRequest",
            "operations_reason_codes_from_db",
            "upsert_operations_reason_code",
            "operations_reason_code_configs",
            "next_action",
            "severity",
            "sla_impact",
        ] {
            assert!(
                source.contains(required),
                "missing reason-code governance contract {required}"
            );
        }
    }

    #[test]
    fn operations_reason_code_governance_rejects_invalid_codes_and_inactive_company_codes() {
        let defaults = default_operations_reason_codes();
        let custom = OperationsReasonCodeConfig {
            code: "customer_blackout".to_string(),
            label: "Customer blackout".to_string(),
            module: "edi_tenders".to_string(),
            action: "created".to_string(),
            next_action: "Review tender with customer".to_string(),
            severity: "high".to_string(),
            sla_impact: "tender_response_deadline".to_string(),
            company_specific: true,
            approval_state: "pending".to_string(),
            active: true,
        };
        let active_custom = OperationsReasonCodeConfig {
            approval_state: "approved".to_string(),
            ..custom.clone()
        };

        assert!(
            validate_operations_reason_code(&defaults, "tracking", "created", "late_delivery")
                .is_ok()
        );
        assert_eq!(
            validate_operations_reason_code(&defaults, "tracking", "created", "made_up"),
            Err("operations_reason_code_invalid")
        );
        assert_eq!(
            validate_operations_reason_code(
                &[custom],
                "edi_tenders",
                "created",
                "customer_blackout"
            ),
            Err("operations_reason_code_not_approved")
        );
        assert!(validate_operations_reason_code(
            &[active_custom],
            "edi_tenders",
            "created",
            "customer_blackout"
        )
        .is_ok());
    }

    #[test]
    fn operations_reason_code_fallback_labels_are_operator_safe() {
        assert_eq!(
            operations_reason_code_label(&default_operations_reason_codes(), "late_delivery"),
            "Late delivery"
        );
        assert_eq!(
            operations_reason_code_label(&default_operations_reason_codes(), "customer_blackout"),
            "Customer blackout"
        );
    }

    #[test]
    fn operations_handoff_workflow_contract_requires_routes_storage_visibility_and_audit() {
        let source = include_str!("operations.rs");

        for required in [
            "OPERATIONS_HANDOFFS_ROUTE",
            "get_operations_handoffs",
            "post_operations_handoff",
            "OperationsHandoffMutationRequest",
            "OperationsHandoffRelatedRecord",
            "operations_handoffs_from_db",
            "create_operations_handoff_in_db",
            "operations_handoffs",
            "operations_handoff_related_records",
            "permission_filter_operations_handoff",
            "record_operations_audit_event",
            "operations_handoff_create_failed",
        ] {
            assert!(
                source.contains(required),
                "missing handoff workflow contract {required}"
            );
        }
    }

    #[test]
    fn operations_handoff_validation_requires_note_owner_transfer_records_and_next_action() {
        let payload = OperationsHandoffMutationRequest {
            shift_name: "Night shift".to_string(),
            from_owner: "Dispatcher One".to_string(),
            to_owner: "Dispatcher Two".to_string(),
            note: "Carrier has not confirmed updated ETA".to_string(),
            unresolved_blockers: vec!["Delivery appointment at risk".to_string()],
            next_actions: vec!["Call carrier before 22:00".to_string()],
            related_records: vec![OperationsHandoffRelatedRecord {
                record_type: "load".to_string(),
                record_id: "LOAD-100".to_string(),
                route: "/loads/LOAD-100".to_string(),
            }],
            reason: "Shift handoff".to_string(),
        };

        assert!(validate_operations_handoff_request(&payload).is_ok());

        let mut missing_note = payload.clone();
        missing_note.note = " ".to_string();
        assert_eq!(
            validate_operations_handoff_request(&missing_note),
            Err("operations_handoff_note_required")
        );

        let mut missing_next_action = payload.clone();
        missing_next_action.next_actions.clear();
        assert_eq!(
            validate_operations_handoff_request(&missing_next_action),
            Err("operations_handoff_next_action_required")
        );

        let mut invalid_record = payload;
        invalid_record.related_records[0].record_type = "payroll".to_string();
        assert_eq!(
            validate_operations_handoff_request(&invalid_record),
            Err("operations_handoff_record_type_invalid")
        );
    }

    #[test]
    fn operations_handoff_visibility_redacts_restricted_notes_without_permission() {
        let handoff = OperationsHandoff {
            id: "handoff-1".to_string(),
            shift_name: "Night shift".to_string(),
            from_owner: "Dispatcher One".to_string(),
            to_owner: "Dispatcher Two".to_string(),
            note: "Private internal escalation note".to_string(),
            unresolved_blockers: vec!["Delivery appointment at risk".to_string()],
            next_actions: vec!["Call carrier".to_string()],
            related_records: vec![OperationsHandoffRelatedRecord {
                record_type: "tracking".to_string(),
                record_id: "TRACK-1".to_string(),
                route: "/tracking?selected=TRACK-1".to_string(),
            }],
            created_by: "ops@example.com".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
            redaction_state: "visible".to_string(),
        };

        let restricted = permission_filter_operations_handoff(handoff.clone(), false);
        assert_eq!(restricted.note, "Restricted");
        assert_eq!(restricted.redaction_state, "restricted");
        assert_eq!(restricted.related_records[0].record_type, "tracking");

        let visible = permission_filter_operations_handoff(handoff, true);
        assert_eq!(visible.note, "Private internal escalation note");
        assert_eq!(visible.redaction_state, "visible");
    }

    #[test]
    fn operations_supervisor_review_queue_contract_requires_routes_storage_decisions_and_audit() {
        let source = include_str!("operations.rs");

        for required in [
            "OPERATIONS_SUPERVISOR_REVIEWS_ROUTE",
            "get_operations_supervisor_reviews",
            "post_operations_supervisor_review",
            "post_operations_supervisor_review_decision",
            "OperationsSupervisorReviewMutationRequest",
            "OperationsSupervisorReviewDecisionRequest",
            "operations_supervisor_reviews_from_db",
            "create_operations_supervisor_review_in_db",
            "decide_operations_supervisor_review_in_db",
            "operations_supervisor_reviews",
            "operations_supervisor_review_decision",
            "record_operations_audit_event",
        ] {
            assert!(
                source.contains(required),
                "missing supervisor review queue contract {required}"
            );
        }
    }

    #[test]
    fn operations_supervisor_review_validation_covers_risky_work_and_decisions() {
        let payload = OperationsSupervisorReviewMutationRequest {
            review_type: "risky_override".to_string(),
            source_module: "tracking".to_string(),
            source_route: "/tracking?selected=LOAD-1".to_string(),
            related_record_type: "load".to_string(),
            related_record_id: "LOAD-1".to_string(),
            severity: "critical".to_string(),
            owner: Some("Tracking supervisor".to_string()),
            reason: "Manual ETA override changed customer-visible timing".to_string(),
            requested_action: "Approve override before customer update".to_string(),
            risk_factors: vec!["customer_visible_change".to_string()],
        };

        assert!(validate_operations_supervisor_review_request(&payload).is_ok());

        let mut invalid_type = payload.clone();
        invalid_type.review_type = "casual_note".to_string();
        assert_eq!(
            validate_operations_supervisor_review_request(&invalid_type),
            Err("operations_supervisor_review_type_invalid")
        );

        let decision = OperationsSupervisorReviewDecisionRequest {
            action: "approve".to_string(),
            reason: "Evidence supports the change".to_string(),
            assigned_owner: None,
        };
        assert!(validate_operations_supervisor_review_decision(&decision).is_ok());

        let assign_without_owner = OperationsSupervisorReviewDecisionRequest {
            action: "assign".to_string(),
            reason: "Needs dispatch follow-up".to_string(),
            assigned_owner: None,
        };
        assert_eq!(
            validate_operations_supervisor_review_decision(&assign_without_owner),
            Err("operations_supervisor_review_assigned_owner_required")
        );

        let bad_decision = OperationsSupervisorReviewDecisionRequest {
            action: "ignore".to_string(),
            reason: "No".to_string(),
            assigned_owner: None,
        };
        assert_eq!(
            validate_operations_supervisor_review_decision(&bad_decision),
            Err("operations_supervisor_review_decision_invalid")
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
    fn operations_activity_feed_route_storage_and_contract_are_defined() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0142_operations_activity_events.sql");

        for required in [
            "OPERATIONS_ACTIVITY_ROUTE",
            "get(get_operations_activity)",
            "operations_activity_from_db",
            "OperationsActivityEvent",
            "permission_filter_operations_activity_event",
            "operations_activity_events",
            "GET /api/operations/activity",
        ] {
            assert!(
                source.contains(required),
                "missing Operations activity contract {required}"
            );
        }

        for required in [
            "create table if not exists operations_activity_events",
            "company_name text not null",
            "record_type text not null",
            "record_id text not null",
            "source_route text not null",
            "route text not null",
            "correlation_id text",
            "restricted_payload jsonb not null default '{}'::jsonb",
            "operations_activity_events_company_time_idx",
            "operations_activity_events_company_record_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Operations activity migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_activity_feed_orders_recent_events_with_stable_tie_breaker() {
        let now = Utc.with_ymd_and_hms(2026, 1, 15, 14, 0, 0).unwrap();
        let mut events = vec![
            operations_activity_test_event("2", "tasks", "task", now),
            operations_activity_test_event("1", "loads", "load", now),
            operations_activity_test_event(
                "3",
                "documents",
                "document",
                now - chrono::Duration::minutes(10),
            ),
        ];

        sort_operations_activity_events(&mut events);

        assert_eq!(
            events
                .iter()
                .map(|event| event.id.as_str())
                .collect::<Vec<_>>(),
            vec!["1", "2", "3"]
        );
    }

    #[test]
    fn operations_activity_feed_redacts_restricted_payload_without_admin_permission() {
        let event = operations_activity_test_event("42", "accounting", "invoice", Utc::now());

        let redacted = permission_filter_operations_activity_event(event.clone(), false);
        let permitted = permission_filter_operations_activity_event(event, true);

        assert_eq!(redacted.restricted_payload, serde_json::json!({}));
        assert_eq!(redacted.redaction_state, "restricted");
        assert_eq!(permitted.restricted_payload["margin"], "1200.00");
        assert_eq!(permitted.redaction_state, "visible");
    }

    #[test]
    fn operations_activity_query_is_tenant_scoped_and_covers_required_domains() {
        let source = include_str!("operations.rs");
        let activity_query = source
            .split("async fn operations_activity_from_db")
            .nth(1)
            .and_then(|body| body.split("async fn").next())
            .expect("activity query section");

        assert!(activity_query.contains("where company_name = $1"));
        assert!(activity_query.contains("order by occurred_at desc, id asc"));

        for record_type in [
            "load",
            "carrier",
            "task",
            "edi_tender",
            "tracking",
            "document",
            "invoice",
            "exception",
        ] {
            assert!(
                source.contains(record_type),
                "missing Operations activity record type {record_type}"
            );
        }
    }

    #[test]
    fn operations_visibility_contract_route_allowlists_and_denylists_fields() {
        let source = include_str!("operations.rs");

        for required in [
            "OPERATIONS_VISIBILITY_CONTRACT_ROUTE",
            "get(get_operations_visibility_contract)",
            "OperationsVisibilityContractResponse",
            "operations_visibility_contract_for_user",
            "customer_visible",
            "carrier_visible",
            "accounting_only",
            "admin_only",
            "internal_only",
            "margin",
            "private_notes",
            "precise_coordinates",
            "override_details",
        ] {
            assert!(
                source.contains(required),
                "missing Operations visibility contract fragment {required}"
            );
        }
    }

    #[test]
    fn operations_visibility_contract_blocks_restricted_fields_for_standard_users() {
        let contract = operations_visibility_contract_for_permissions(&["search.read"]);

        assert!(!operations_visibility_allows_field(&contract, "margin"));
        assert!(!operations_visibility_allows_field(
            &contract,
            "private_notes"
        ));
        assert!(!operations_visibility_allows_field(
            &contract,
            "precise_coordinates"
        ));
        assert!(!operations_visibility_allows_field(
            &contract,
            "contact_details"
        ));
        assert!(!operations_visibility_allows_field(
            &contract,
            "audit_fields"
        ));
        assert!(!operations_visibility_allows_field(
            &contract,
            "override_details"
        ));
        assert!(operations_visibility_allows_field(&contract, "load_number"));
        assert!(operations_visibility_allows_field(&contract, "status"));
        assert!(operations_visibility_allows_field(&contract, "next_action"));
    }

    #[test]
    fn operations_visibility_contract_allows_financials_only_with_accounting_permission() {
        let standard = operations_visibility_contract_for_permissions(&["search.read"]);
        let accounting =
            operations_visibility_contract_for_permissions(&["search.read", "accounting.read"]);

        assert!(!operations_visibility_allows_field(
            &standard,
            "revenue_impact"
        ));
        assert!(operations_visibility_allows_field(
            &accounting,
            "revenue_impact"
        ));
        assert!(operations_visibility_allows_field(&accounting, "margin"));
    }

    #[test]
    fn operations_command_center_visibility_redacts_financial_fields_without_permission() {
        let item =
            command_center_test_item("77", "loads", "high", "overdue", "priority", "4200", "Ops");
        let standard = operations_visibility_contract_for_permissions(&["search.read"]);
        let accounting =
            operations_visibility_contract_for_permissions(&["search.read", "accounting.read"]);

        assert_eq!(
            permission_filter_operations_command_center_item(item.clone(), &standard)
                .revenue_impact,
            "restricted"
        );
        assert_eq!(
            permission_filter_operations_command_center_item(item, &accounting).revenue_impact,
            "4200"
        );
    }

    #[test]
    fn operations_visibility_route_is_read_only_and_company_scoped() {
        let source = include_str!("operations.rs");
        let route_handler = source
            .split("async fn get_operations_visibility_contract")
            .nth(1)
            .and_then(|body| body.split("async fn").next())
            .expect("visibility contract handler");

        assert!(route_handler.contains("require_user"));
        assert!(route_handler.contains("has_permission(&user, SEARCH_READ)"));
        assert!(route_handler.contains("operations_company_scope(&user)"));
        assert!(!route_handler.contains("state.db"));
        assert!(!route_handler.contains("sqlx::query"));
    }

    #[test]
    fn operations_bulk_review_route_storage_and_contract_are_defined() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0143_operations_bulk_reviews.sql");

        for required in [
            "OPERATIONS_BULK_REVIEW_ROUTE",
            "post(post_operations_bulk_review)",
            "OperationsBulkReviewRequest",
            "OperationsBulkReviewResponse",
            "operations_bulk_review_plan",
            "record_operations_bulk_review_audit",
            "operations_bulk_review_not_confirmed",
            "POST /api/operations/bulk-review",
        ] {
            assert!(
                source.contains(required),
                "missing Operations bulk review contract {required}"
            );
        }

        for required in [
            "create table if not exists operations_bulk_review_audit_events",
            "company_name text not null",
            "actor_id uuid not null",
            "action text not null",
            "route text not null",
            "idempotency_key text not null",
            "affected_count integer not null",
            "skipped_count integer not null",
            "blocked_count integer not null",
            "per_record_results jsonb not null",
            "operations_bulk_review_audit_events_company_key_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Operations bulk review migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_bulk_review_reports_affected_skipped_and_blocked_records() {
        let request = OperationsBulkReviewRequest {
            action: "assign_owner".to_string(),
            record_ids: vec![
                "load:100".to_string(),
                "bad-id".to_string(),
                "task:blocked".to_string(),
            ],
            confirm: false,
            reason: Some("Shift assignment".to_string()),
            idempotency_key: "bulk-1".to_string(),
        };

        let plan = operations_bulk_review_plan(&request, true);

        assert_eq!(plan.affected_count, 1);
        assert_eq!(plan.skipped_count, 1);
        assert_eq!(plan.blocked_count, 1);
        assert_eq!(plan.per_record_results[0].state, "affected");
        assert_eq!(plan.per_record_results[1].state, "skipped");
        assert_eq!(plan.per_record_results[2].state, "blocked");
    }

    #[test]
    fn operations_bulk_review_requires_confirmation_for_risky_actions() {
        let request = OperationsBulkReviewRequest {
            action: "resolve_exceptions".to_string(),
            record_ids: vec!["exception:1".to_string()],
            confirm: false,
            reason: Some("Reviewed".to_string()),
            idempotency_key: "bulk-2".to_string(),
        };

        assert_eq!(
            validate_operations_bulk_review_request(&request),
            Err("operations_bulk_review_not_confirmed")
        );
    }

    #[test]
    fn operations_bulk_review_requires_idempotency_and_permission() {
        let missing_key = OperationsBulkReviewRequest {
            action: "assign_owner".to_string(),
            record_ids: vec!["load:1".to_string()],
            confirm: true,
            reason: Some("Reviewed".to_string()),
            idempotency_key: " ".to_string(),
        };

        assert_eq!(
            validate_operations_bulk_review_request(&missing_key),
            Err("operations_bulk_review_idempotency_key_required")
        );
        assert!(operations_bulk_review_plan(&missing_key, false)
            .per_record_results
            .iter()
            .all(|result| result.state == "blocked"));
    }

    #[test]
    fn command_center_owner_assignment_route_is_persisted_idempotent_and_audited() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0336_operations_command_center_owner_assignments.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_ASSIGN_OWNER_ROUTE",
            "post(post_operations_command_center_assign_owner)",
            "POST /api/operations/command-center/:item_id/assign-owner",
            "operations_command_center_owner_assignments_from_db",
            "apply_operations_command_center_owner_assignment",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "command_center_owner_assigned",
            "operations_command_center_owner_assignment_stale",
            "operations.command_center.assign_owner",
            "x-sabertms-csrf",
            "operations.command_center.assign_owner.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center owner assignment source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_owner_assignments",
            "company_name text not null",
            "item_id text not null",
            "assigned_owner text not null",
            "previous_owner text not null",
            "reason text not null",
            "primary key (company_name, item_id)",
            "operations_command_center_owner_assignments_company_module_idx",
            "operations_command_center_owner_assignments_company_record_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center owner assignment migration fragment {required}"
            );
        }

        assert!(api_routes.contains("POST /api/operations/command-center/:item_id/assign-owner"));
    }

    #[test]
    fn command_center_owner_assignment_validates_permission_csrf_and_stale_owner() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let assignee =
            auth_user_with_permissions(&[SEARCH_READ, "operations.command_center.assign_owner"]);
        assert!(!can_assign_operations_command_center_owner(&standard));
        assert!(can_assign_operations_command_center_owner(&assignee));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_assign_owner_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            OPERATIONS_COMMAND_CENTER_ASSIGN_OWNER_CSRF.parse().unwrap(),
        );
        assert!(operations_command_center_assign_owner_csrf(&headers));

        let request = OperationsCommandCenterAssignOwnerRequest {
            owner: " Dispatch Lead ".to_string(),
            reason: " Shift handoff ".to_string(),
            expected_owner: Some("Dispatcher One".to_string()),
        };
        assert!(validate_operations_command_center_assign_owner_request(&request).is_ok());
        assert!(!operations_command_center_owner_assignment_is_stale(
            request.expected_owner.as_deref(),
            "dispatcher one"
        ));
        assert!(operations_command_center_owner_assignment_is_stale(
            request.expected_owner.as_deref(),
            "Night Dispatch"
        ));

        let invalid = OperationsCommandCenterAssignOwnerRequest {
            owner: " ".to_string(),
            reason: " ".to_string(),
            expected_owner: None,
        };
        assert_eq!(
            validate_operations_command_center_assign_owner_request(&invalid),
            Err("operations_command_center_owner_required")
        );
    }

    #[test]
    fn command_center_owner_assignment_response_preserves_current_operator_context() {
        let item = command_center_test_item(
            "loads:42",
            "loads",
            "blocked",
            "critical",
            "high",
            "1200.00",
            "Dispatcher One",
        );

        let response = operations_command_center_assign_owner_response(
            &item,
            "Dispatcher One".to_string(),
            "Dispatch Lead".to_string(),
        );

        assert_eq!(response.assigned_owner, "Dispatch Lead");
        assert_eq!(response.assignment_state, "assigned");
        assert_eq!(response.assignment_source, "command_center_override");
        assert_eq!(response.audit_operation, "command_center_owner_assigned");
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_mark_reviewed_route_is_persisted_idempotent_and_audited() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0337_operations_command_center_reviews.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_MARK_REVIEWED_ROUTE",
            "post(post_operations_command_center_mark_reviewed)",
            "POST /api/operations/command-center/:item_id/mark-reviewed",
            "operations_command_center_reviews_from_db",
            "apply_operations_command_center_review",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "command_center_marked_reviewed",
            "operations_command_center_review_stale",
            "operations.command_center.mark_reviewed",
            "x-sabertms-csrf",
            "operations.command_center.mark_reviewed.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center mark reviewed source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_reviews",
            "company_name text not null",
            "item_id text not null",
            "review_state text not null",
            "reviewed_by text not null",
            "reviewed_by_id uuid not null",
            "reason text not null",
            "source_hash text not null",
            "primary key (company_name, item_id)",
            "operations_command_center_reviews_company_module_idx",
            "operations_command_center_reviews_company_record_idx",
            "operations_command_center_reviews_company_source_hash_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center mark reviewed migration fragment {required}"
            );
        }

        assert!(api_routes.contains("POST /api/operations/command-center/:item_id/mark-reviewed"));
    }

    #[test]
    fn command_center_mark_reviewed_validates_permission_csrf_stale_and_blocked_modules() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let reviewer =
            auth_user_with_permissions(&[SEARCH_READ, "operations.command_center.mark_reviewed"]);
        assert!(!can_mark_operations_command_center_reviewed(&standard));
        assert!(can_mark_operations_command_center_reviewed(&reviewer));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_mark_reviewed_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            OPERATIONS_COMMAND_CENTER_MARK_REVIEWED_CSRF
                .parse()
                .unwrap(),
        );
        assert!(operations_command_center_mark_reviewed_csrf(&headers));

        let item = command_center_test_item(
            "loads:42",
            "loads",
            "blocked",
            "critical",
            "high",
            "1200.00",
            "Dispatcher One",
        );
        let source_hash = operations_command_center_review_source_hash(&item);
        let request = OperationsCommandCenterMarkReviewedRequest {
            reason: "Reviewed exception and source record".to_string(),
            expected_source_hash: source_hash.clone(),
        };
        assert!(validate_operations_command_center_mark_reviewed_request(&request).is_ok());
        assert!(!operations_command_center_review_is_stale(
            &request.expected_source_hash,
            &source_hash
        ));
        assert!(operations_command_center_review_is_stale(
            &request.expected_source_hash,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        ));

        let mut blocked = item.clone();
        blocked.module = "compliance".to_string();
        assert!(!operations_command_center_review_is_blocked(&item));
        assert!(operations_command_center_review_is_blocked(&blocked));

        let invalid = OperationsCommandCenterMarkReviewedRequest {
            reason: " ".to_string(),
            expected_source_hash: "not-a-hash".to_string(),
        };
        assert_eq!(
            validate_operations_command_center_mark_reviewed_request(&invalid),
            Err("operations_command_center_review_reason_required")
        );
    }

    #[test]
    fn command_center_mark_reviewed_response_preserves_current_operator_context() {
        let item = command_center_test_item(
            "loads:42",
            "loads",
            "blocked",
            "critical",
            "high",
            "1200.00",
            "Dispatcher One",
        );
        let source_hash = operations_command_center_review_source_hash(&item);
        let reviewed_at = Utc
            .with_ymd_and_hms(2026, 6, 11, 14, 30, 0)
            .single()
            .expect("valid test datetime");

        let response = operations_command_center_mark_reviewed_response(
            &item,
            "ops@example.com".to_string(),
            reviewed_at,
            "Reviewed exception".to_string(),
            source_hash.clone(),
        );

        assert_eq!(response.review_state, "reviewed");
        assert_eq!(response.reviewed_by, "ops@example.com");
        assert_eq!(response.source_hash, source_hash);
        assert_eq!(response.audit_operation, "command_center_marked_reviewed");
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_escalation_route_is_persisted_idempotent_duplicate_safe_and_audited() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0339_operations_command_center_escalations.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_ESCALATE_ROUTE",
            "post(post_operations_command_center_escalate)",
            "POST /api/operations/command-center/:item_id/escalate",
            "operations_command_center_escalations_from_db",
            "apply_operations_command_center_escalation",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "command_center_escalated",
            "operations_command_center_escalation_duplicate",
            "operations.command_center.escalate",
            "x-sabertms-csrf",
            "operations.command_center.escalate.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center escalation source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_escalations",
            "company_name text not null",
            "item_id text not null",
            "manager_queue text not null",
            "reason_code text not null",
            "reason text not null",
            "severity text not null",
            "next_action text not null",
            "due_time timestamptz not null",
            "active boolean not null default true",
            "primary key (company_name, item_id, reason_code)",
            "operations_command_center_escalations_active_unique_idx",
            "operations_command_center_escalations_company_queue_idx",
            "operations_command_center_escalations_company_due_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center escalation migration fragment {required}"
            );
        }

        assert!(api_routes.contains("POST /api/operations/command-center/:item_id/escalate"));
    }

    #[test]
    fn command_center_escalation_validates_permission_csrf_required_fields_and_duplicate_key() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let escalator =
            auth_user_with_permissions(&[SEARCH_READ, "operations.command_center.escalate"]);
        assert!(!can_escalate_operations_command_center_item(&standard));
        assert!(can_escalate_operations_command_center_item(&escalator));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_escalate_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            OPERATIONS_COMMAND_CENTER_ESCALATE_CSRF.parse().unwrap(),
        );
        assert!(operations_command_center_escalate_csrf(&headers));

        let item = command_center_test_item(
            "loads:42",
            "loads",
            "blocked",
            "critical",
            "high",
            "1200.00",
            "Dispatcher One",
        );
        let request = OperationsCommandCenterEscalateRequest {
            manager_queue: "Dispatch Manager".to_string(),
            reason_code: "pickup_at_risk".to_string(),
            reason: "Pickup appointment is at risk".to_string(),
            severity: "critical".to_string(),
            next_action: "Manager to call carrier".to_string(),
            due_time: Utc
                .with_ymd_and_hms(2026, 6, 11, 15, 0, 0)
                .single()
                .expect("valid test datetime"),
        };
        assert!(validate_operations_command_center_escalation_request(&request).is_ok());
        assert_eq!(
            operations_command_center_escalation_duplicate_key(&item, &request.reason_code),
            "loads:42|loads|pickup_at_risk"
        );

        let invalid = OperationsCommandCenterEscalateRequest {
            manager_queue: " ".to_string(),
            reason_code: " ".to_string(),
            reason: " ".to_string(),
            severity: "bad".to_string(),
            next_action: " ".to_string(),
            due_time: request.due_time,
        };
        assert_eq!(
            validate_operations_command_center_escalation_request(&invalid),
            Err("operations_command_center_escalation_manager_queue_required")
        );
    }

    #[test]
    fn command_center_escalation_response_preserves_owner_resolution_and_context() {
        let item = command_center_test_item(
            "loads:42",
            "loads",
            "blocked",
            "critical",
            "high",
            "1200.00",
            "Dispatcher One",
        );
        let due_time = Utc
            .with_ymd_and_hms(2026, 6, 11, 15, 0, 0)
            .single()
            .expect("valid test datetime");

        let response = operations_command_center_escalation_response(
            &item,
            "Dispatch Manager".to_string(),
            "pickup_at_risk".to_string(),
            "Pickup appointment is at risk".to_string(),
            "critical".to_string(),
            "Manager to call carrier".to_string(),
            due_time,
        );

        assert_eq!(response.escalation_state, "escalated");
        assert_eq!(
            response.escalation_owner.as_deref(),
            Some("Dispatch Manager")
        );
        assert_eq!(response.reason_code, "pickup_at_risk");
        assert_eq!(response.audit_operation, "command_center_escalated");
        assert_eq!(response.next_action, "Manager to call carrier");
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_snooze_route_is_persisted_idempotent_expiring_and_audited() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0340_operations_command_center_snoozes.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_SNOOZE_ROUTE",
            "post(post_operations_command_center_snooze)",
            "POST /api/operations/command-center/:item_id/snooze",
            "operations_command_center_snoozes_from_db",
            "apply_operations_command_center_snooze",
            "operations_command_center_snooze_is_blocked",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "command_center_snoozed",
            "operations.command_center.snooze",
            "operations.command_center.snooze.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center snooze source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_snoozes",
            "company_name text not null",
            "item_id text not null",
            "snooze_state text not null",
            "snoozed_until timestamptz not null",
            "reason text not null",
            "active boolean not null default true",
            "primary key (company_name, item_id)",
            "operations_command_center_snoozes_company_until_idx",
            "operations_command_center_snoozes_company_state_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center snooze migration fragment {required}"
            );
        }

        assert!(api_routes.contains("POST /api/operations/command-center/:item_id/snooze"));
    }

    #[test]
    fn command_center_snooze_validates_permission_csrf_policy_and_expiration() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let snoozer =
            auth_user_with_permissions(&[SEARCH_READ, "operations.command_center.snooze"]);
        assert!(!can_snooze_operations_command_center_item(&standard));
        assert!(can_snooze_operations_command_center_item(&snoozer));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_snooze_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            OPERATIONS_COMMAND_CENTER_SNOOZE_CSRF.parse().unwrap(),
        );
        assert!(operations_command_center_snooze_csrf(&headers));

        let now = Utc
            .with_ymd_and_hms(2026, 6, 11, 14, 0, 0)
            .single()
            .expect("valid test datetime");
        let item = command_center_test_item(
            "loads:42",
            "loads",
            "normal",
            "watch",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        let request = OperationsCommandCenterSnoozeRequest {
            snoozed_until: now + chrono::Duration::minutes(45),
            reason: "Waiting for carrier callback".to_string(),
        };
        assert!(validate_operations_command_center_snooze_request(&request, now).is_ok());
        assert!(!operations_command_center_snooze_is_blocked(&item));

        let mut critical = item.clone();
        critical.severity = "critical".to_string();
        let mut compliance = item.clone();
        compliance.module = "compliance".to_string();
        let mut billing = item.clone();
        billing.responsible_role = "billing".to_string();
        billing.blocked_state = "ownership_blocked".to_string();
        let mut priority = item.clone();
        priority.customer_priority = "critical".to_string();
        for blocked in [critical, compliance, billing, priority] {
            assert!(operations_command_center_snooze_is_blocked(&blocked));
        }

        let invalid = OperationsCommandCenterSnoozeRequest {
            snoozed_until: now - chrono::Duration::minutes(1),
            reason: " ".to_string(),
        };
        assert_eq!(
            validate_operations_command_center_snooze_request(&invalid, now),
            Err("operations_command_center_snooze_reason_required")
        );

        let active = OperationsCommandCenterSnooze {
            item_id: item.id.clone(),
            snooze_state: "snoozed".to_string(),
            snoozed_by: "ops@example.com".to_string(),
            reason: "Waiting for callback".to_string(),
            snoozed_until: now + chrono::Duration::minutes(30),
        };
        let expired = OperationsCommandCenterSnooze {
            snoozed_until: now - chrono::Duration::minutes(30),
            ..active.clone()
        };
        let mut active_item = item.clone();
        apply_operations_command_center_snooze(&mut active_item, Some(&active), now);
        assert_eq!(active_item.snooze_state, "snoozed");
        let mut expired_item = item.clone();
        apply_operations_command_center_snooze(&mut expired_item, Some(&expired), now);
        assert_eq!(expired_item.snooze_state, "not_snoozed");
    }

    #[test]
    fn command_center_snooze_response_preserves_manager_visibility_and_filtering() {
        let mut item = command_center_test_item(
            "loads:42",
            "loads",
            "normal",
            "watch",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        let snoozed_until = Utc
            .with_ymd_and_hms(2026, 6, 11, 15, 0, 0)
            .single()
            .expect("valid test datetime");
        let response = operations_command_center_snooze_response(
            &item,
            "ops@example.com".to_string(),
            "Waiting for callback".to_string(),
            snoozed_until,
        );

        assert_eq!(response.snooze_state, "snoozed");
        assert_eq!(response.snoozed_by, "ops@example.com");
        assert_eq!(response.audit_operation, "command_center_snoozed");
        assert!(response.manager_visible);
        assert!(response.selection_preserved);

        item.snooze_state = response.snooze_state.clone();
        let snoozed_filter = OperationsCommandCenterFilters {
            snooze_state: Some("snoozed".to_string()),
            ..OperationsCommandCenterFilters::default()
        };
        assert!(operations_filter_item(&item, &snoozed_filter));
        let not_snoozed_filter = OperationsCommandCenterFilters {
            snooze_state: Some("not_snoozed".to_string()),
            ..OperationsCommandCenterFilters::default()
        };
        assert!(!operations_filter_item(&item, &not_snoozed_filter));
    }

    #[test]
    fn command_center_request_update_route_is_persisted_rate_limited_and_audited() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0341_operations_command_center_update_requests.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_REQUEST_UPDATE_ROUTE",
            "post(post_operations_command_center_request_update)",
            "POST /api/operations/command-center/:item_id/request-update",
            "operations_command_center_update_requests_from_db",
            "apply_operations_command_center_update_request",
            "operations_command_center_update_request_duplicate_key",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "command_center_update_requested",
            "operations.command_center.request_update",
            "operations.command_center.request_update.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center request-update source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_update_requests",
            "company_name text not null",
            "item_id text not null",
            "requested_party text not null",
            "channel text not null",
            "due_time timestamptz not null",
            "message_template text not null",
            "source_route text not null",
            "active boolean not null default true",
            "operations_command_center_update_requests_company_item_idx",
            "operations_command_center_update_requests_duplicate_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center request-update migration fragment {required}"
            );
        }

        assert!(api_routes.contains("POST /api/operations/command-center/:item_id/request-update"));
    }

    #[test]
    fn command_center_request_update_validates_permission_csrf_payload_and_duplicate_key() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let requester =
            auth_user_with_permissions(&[SEARCH_READ, "operations.command_center.request_update"]);
        assert!(!can_request_update_operations_command_center_item(
            &standard
        ));
        assert!(can_request_update_operations_command_center_item(
            &requester
        ));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_request_update_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            OPERATIONS_COMMAND_CENTER_REQUEST_UPDATE_CSRF
                .parse()
                .unwrap(),
        );
        assert!(operations_command_center_request_update_csrf(&headers));

        let now = Utc
            .with_ymd_and_hms(2026, 6, 11, 14, 0, 0)
            .single()
            .expect("valid test datetime");
        let item = command_center_test_item(
            "loads:42",
            "loads",
            "normal",
            "watch",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        let request = OperationsCommandCenterRequestUpdateRequest {
            channel: "email".to_string(),
            requested_party: "Carrier dispatch".to_string(),
            due_time: now + chrono::Duration::minutes(30),
            message_template: "Please send current ETA and location.".to_string(),
            reason: "Tracking is stale".to_string(),
        };
        assert!(validate_operations_command_center_request_update_request(&request, now).is_ok());
        assert_eq!(
            operations_command_center_update_request_duplicate_key(&item, &request),
            "loads:42|loads|carrier dispatch|email"
        );

        let invalid = OperationsCommandCenterRequestUpdateRequest {
            channel: "fax".to_string(),
            requested_party: " ".to_string(),
            due_time: now - chrono::Duration::minutes(1),
            message_template: " ".to_string(),
            reason: " ".to_string(),
        };
        assert_eq!(
            validate_operations_command_center_request_update_request(&invalid, now),
            Err("operations_command_center_request_update_party_required")
        );
    }

    #[test]
    fn command_center_request_update_response_redacts_and_preserves_selection_context() {
        let mut item = command_center_test_item(
            "loads:42",
            "loads",
            "normal",
            "watch",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        let due_time = Utc
            .with_ymd_and_hms(2026, 6, 11, 15, 0, 0)
            .single()
            .expect("valid test datetime");
        let response = operations_command_center_request_update_response(
            &item,
            "Carrier dispatch".to_string(),
            "email".to_string(),
            due_time,
            "Please send current ETA and location.".to_string(),
            "ops@example.com".to_string(),
        );

        assert_eq!(response.update_request_state, "requested");
        assert_eq!(response.requested_party, "Carrier dispatch");
        assert_eq!(response.channel, "email");
        assert_eq!(response.audit_operation, "command_center_update_requested");
        assert_eq!(
            response.message_template,
            "Please send current ETA and location."
        );
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);

        let restricted =
            operations_command_center_request_update_public_response(response.clone(), false);
        assert_eq!(restricted.message_template, "Restricted");
        let permitted = operations_command_center_request_update_public_response(response, true);
        assert_eq!(
            permitted.message_template,
            "Please send current ETA and location."
        );

        apply_operations_command_center_update_request(
            &mut item,
            Some(&OperationsCommandCenterUpdateRequest {
                item_id: "loads:42".to_string(),
                requested_party: "Carrier dispatch".to_string(),
                channel: "email".to_string(),
                due_time,
                message_template: "Please send current ETA and location.".to_string(),
                requested_by: "ops@example.com".to_string(),
                requested_at: due_time - chrono::Duration::minutes(10),
            }),
        );
        assert_eq!(item.update_request_state, "requested");
        assert_eq!(
            item.last_update_requested_party.as_deref(),
            Some("Carrier dispatch")
        );
    }

    #[test]
    fn command_center_resolve_exception_route_is_persisted_idempotent_and_audited() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0343_operations_command_center_resolutions.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_RESOLVE_EXCEPTION_ROUTE",
            "post(post_operations_command_center_resolve_exception)",
            "POST /api/operations/command-center/:item_id/resolve-exception",
            "operations_command_center_resolutions_from_db",
            "apply_operations_command_center_resolution",
            "operations_command_center_resolution_blockers_open",
            "operations_command_center_activity_record_type",
            "record_operations_activity_event",
            "insert into operations_activity_events",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "command_center_exception_resolved",
            "operations.command_center.resolve_exception",
            "operations.command_center.resolve_exception.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center resolution source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_resolutions",
            "company_name text not null",
            "item_id text not null",
            "resolution_state text not null",
            "resolution_note text not null",
            "evidence_link text",
            "blockers_snapshot jsonb not null default '[]'::jsonb",
            "active boolean not null default true",
            "operations_command_center_resolutions_company_state_idx",
            "operations_command_center_resolutions_company_actor_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center resolution migration fragment {required}"
            );
        }

        assert!(
            api_routes.contains("POST /api/operations/command-center/:item_id/resolve-exception")
        );
    }

    #[test]
    fn command_center_resolve_exception_validates_permission_csrf_blockers_and_payload() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let resolver = auth_user_with_permissions(&[
            SEARCH_READ,
            "operations.command_center.resolve_exception",
        ]);
        assert!(!can_resolve_operations_command_center_exception(&standard));
        assert!(can_resolve_operations_command_center_exception(&resolver));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_resolve_exception_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            HeaderValue::from_static("operations.command_center.resolve_exception.v1"),
        );
        assert!(operations_command_center_resolve_exception_csrf(&headers));

        let request = OperationsCommandCenterResolveExceptionRequest {
            reason: "Carrier confirmed appointment recovered".to_string(),
            resolution_note: "Carrier called back with signed delivery confirmation.".to_string(),
            evidence_link: Some("https://evidence.example.com/call-123".to_string()),
        };
        assert!(validate_operations_command_center_resolution_request(&request).is_ok());

        let mut item = command_center_test_item(
            "loads:42",
            "loads",
            "failed",
            "blocked",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        item.blocked_state = "open_blocker".to_string();
        assert!(operations_command_center_resolution_blockers_open(&item));

        item.blocking_state = "clear".to_string();
        item.blocked_state = "clear".to_string();
        assert!(!operations_command_center_resolution_blockers_open(&item));
        assert_eq!(
            operations_command_center_activity_record_type(&item),
            "load"
        );

        let load_board_item = OperationsCommandCenterItem {
            module: "load_boards".to_string(),
            ..item.clone()
        };
        assert_eq!(
            operations_command_center_activity_record_type(&load_board_item),
            "load"
        );

        let invalid = OperationsCommandCenterResolveExceptionRequest {
            reason: " ".to_string(),
            resolution_note: "done".to_string(),
            evidence_link: None,
        };
        assert_eq!(
            validate_operations_command_center_resolution_request(&invalid),
            Err("operations_command_center_resolution_reason_required")
        );
    }

    #[test]
    fn command_center_resolve_exception_response_preserves_context_and_clears_queue_state() {
        let mut item = command_center_test_item(
            "loads:42",
            "loads",
            "failed",
            "blocked",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        let resolved_at = Utc
            .with_ymd_and_hms(2026, 6, 11, 16, 0, 0)
            .single()
            .expect("valid test datetime");
        let response = operations_command_center_resolution_response(
            &item,
            "ops@example.com".to_string(),
            "Carrier confirmed recovery".to_string(),
            "Signed confirmation on file".to_string(),
            Some("https://evidence.example.com/doc".to_string()),
            resolved_at,
        );

        assert_eq!(
            response.route,
            "POST /api/operations/command-center/:item_id/resolve-exception"
        );
        assert_eq!(response.resolution_state, "resolved");
        assert_eq!(response.status, "resolved");
        assert_eq!(response.blocking_state, "clear");
        assert_eq!(response.blocked_state, "clear");
        assert_eq!(response.next_action, "Resolution recorded");
        assert_eq!(
            response.audit_operation,
            "command_center_exception_resolved"
        );
        assert!(response.activity_recorded);
        assert!(response.source_module_synced);
        assert!(response.selection_preserved);

        apply_operations_command_center_resolution(
            &mut item,
            Some(&OperationsCommandCenterResolution {
                item_id: "loads:42".to_string(),
                resolution_state: "resolved".to_string(),
                resolved_by: "ops@example.com".to_string(),
                reason: "Carrier confirmed recovery".to_string(),
                resolution_note: "Signed confirmation on file".to_string(),
                evidence_link: Some("https://evidence.example.com/doc".to_string()),
                resolved_at,
            }),
        );
        assert_eq!(item.status, "resolved");
        assert_eq!(item.blocking_state, "clear");
        assert_eq!(item.blocked_state, "clear");
        assert_eq!(item.next_action, "Resolution recorded");
        assert_eq!(item.resolution_state, "resolved");
    }

    #[test]
    fn command_center_retry_handoff_route_is_locked_idempotent_and_audited() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0344_operations_command_center_handoff_retries.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_RETRY_HANDOFF_ROUTE",
            "post(post_operations_command_center_retry_handoff)",
            "POST /api/operations/command-center/:item_id/retry-handoff",
            "operations_command_center_handoff_retries_from_db",
            "apply_operations_command_center_handoff_retry",
            "operations_command_center_handoff_retry_eligible",
            "operations_command_center_handoff_retry_blocked_reason",
            "operations_command_center_handoff_retry_skipped_reason",
            "operations_store_idempotency_json",
            "record_operations_audit_event",
            "record_operations_activity_event",
            "command_center_handoff_retry_requested",
            "operations.command_center.retry_handoff",
            "operations.command_center.retry_handoff.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center retry-handoff source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_handoff_retries",
            "company_name text not null",
            "item_id text not null",
            "retry_state text not null",
            "retry_eligible boolean not null default false",
            "retry_locked_until timestamptz",
            "operations_command_center_handoff_retries_company_state_idx",
            "operations_command_center_handoff_retries_company_actor_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center retry-handoff migration fragment {required}"
            );
        }

        assert!(api_routes.contains("POST /api/operations/command-center/:item_id/retry-handoff"));
    }

    #[test]
    fn command_center_retry_handoff_validates_permission_csrf_eligibility_and_payload() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let retrier =
            auth_user_with_permissions(&[SEARCH_READ, "operations.command_center.retry_handoff"]);
        assert!(!can_retry_operations_command_center_handoff(&standard));
        assert!(can_retry_operations_command_center_handoff(&retrier));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_retry_handoff_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            HeaderValue::from_static("operations.command_center.retry_handoff.v1"),
        );
        assert!(operations_command_center_retry_handoff_csrf(&headers));

        let request = OperationsCommandCenterRetryHandoffRequest {
            reason: "Provider recovered".to_string(),
        };
        assert!(validate_operations_command_center_retry_handoff_request(&request).is_ok());

        let item = command_center_test_item(
            "load_boards:42",
            "load_boards",
            "failed_handoff",
            "clear",
            "standard",
            "1200.00",
            "Dispatcher One",
        );
        assert!(operations_command_center_handoff_retry_eligible(&item));
        assert!(operations_command_center_handoff_retry_skipped_reason(&item).is_none());
        assert!(operations_command_center_handoff_retry_blocked_reason(&item).is_none());

        let blocked = OperationsCommandCenterItem {
            blocked_state: "open_blocker".to_string(),
            ..item.clone()
        };
        assert_eq!(
            operations_command_center_handoff_retry_blocked_reason(&blocked).as_deref(),
            Some("Resolve open blockers before retrying this handoff.")
        );

        let skipped = OperationsCommandCenterItem {
            module: "loads".to_string(),
            label: "Loads".to_string(),
            ..item
        };
        assert!(!operations_command_center_handoff_retry_eligible(&skipped));
        assert!(operations_command_center_handoff_retry_skipped_reason(&skipped).is_some());
    }

    #[test]
    fn command_center_retry_handoff_response_updates_queue_context_for_outcomes() {
        let item = command_center_test_item(
            "documents:42",
            "documents",
            "handoff_failed",
            "clear",
            "standard",
            "1200.00",
            "Document Owner",
        );
        let requested_at = Utc
            .with_ymd_and_hms(2026, 6, 11, 17, 0, 0)
            .single()
            .expect("valid test datetime");
        let response = operations_command_center_retry_handoff_response(
            &item,
            "ops@example.com".to_string(),
            requested_at,
            Some(requested_at + chrono::Duration::minutes(10)),
            "retry_submitted".to_string(),
            true,
            None,
            None,
        );

        assert_eq!(
            response.route,
            "POST /api/operations/command-center/:item_id/retry-handoff"
        );
        assert_eq!(response.retry_state, "retry_submitted");
        assert!(response.retry_eligible);
        assert_eq!(response.status, "retrying");
        assert_eq!(response.next_action, "Retry submitted");
        assert_eq!(
            response.audit_operation,
            "command_center_handoff_retry_requested"
        );
        assert!(response.activity_recorded);
        assert!(response.selection_preserved);
    }

    #[test]
    fn command_center_create_linked_task_route_is_duplicate_safe_and_audited() {
        let source = include_str!("operations.rs");
        let migration =
            include_str!("../../migrations/0345_operations_command_center_linked_tasks.sql");
        let api_routes = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_COMMAND_CENTER_CREATE_LINKED_TASK_ROUTE",
            "post(post_operations_command_center_create_linked_task)",
            "POST /api/operations/command-center/:item_id/create-linked-task",
            "operations_command_center_linked_tasks_from_db",
            "apply_operations_command_center_linked_task",
            "operations_command_center_linked_task_duplicate_key",
            "operations_command_center_linked_task_duplicate_violation",
            "operations_command_center_linked_task_duplicate_open",
            "insert into tasks",
            "record_operations_audit_event",
            "record_operations_activity_event",
            "command_center_linked_task_created",
            "operations.command_center.create_linked_task",
            "operations.command_center.create_linked_task.v1",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center linked-task source fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_command_center_linked_tasks",
            "duplicate_key text not null",
            "operations_command_center_linked_tasks_active_duplicate_idx",
            "operations_command_center_linked_tasks_company_source_idx",
            "operations_command_center_linked_tasks_company_task_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Command Center linked-task migration fragment {required}"
            );
        }

        assert!(
            api_routes.contains("POST /api/operations/command-center/:item_id/create-linked-task")
        );
    }

    #[test]
    fn command_center_create_linked_task_validates_permission_csrf_payload_and_duplicate_key() {
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let creator = auth_user_with_permissions(&[
            SEARCH_READ,
            "operations.command_center.create_linked_task",
        ]);
        let task_writer = auth_user_with_permissions(&[SEARCH_READ, "tasks.write"]);
        assert!(!can_create_operations_command_center_linked_task(&standard));
        assert!(can_create_operations_command_center_linked_task(&creator));
        assert!(can_create_operations_command_center_linked_task(
            &task_writer
        ));

        let mut headers = HeaderMap::new();
        assert!(!operations_command_center_create_linked_task_csrf(&headers));
        headers.insert(
            OPERATIONS_CSRF_HEADER,
            HeaderValue::from_static("operations.command_center.create_linked_task.v1"),
        );
        assert!(operations_command_center_create_linked_task_csrf(&headers));

        let request = OperationsCommandCenterCreateLinkedTaskRequest {
            reason: "Customer needs active follow-up".to_string(),
            owner: Some("Dispatch".to_string()),
            due_time: None,
            severity: Some("high".to_string()),
            next_action: Some("Call customer with update".to_string()),
        };
        assert!(validate_operations_command_center_create_linked_task_request(&request).is_ok());
        assert_eq!(
            operations_command_center_linked_task_duplicate_key(
                "Loads",
                "LOAD-42",
                " Customer   needs ACTIVE follow-up "
            ),
            "loads:load-42:customer needs active follow-up"
        );

        let invalid = OperationsCommandCenterCreateLinkedTaskRequest {
            reason: String::new(),
            owner: None,
            due_time: None,
            severity: None,
            next_action: None,
        };
        assert_eq!(
            validate_operations_command_center_create_linked_task_request(&invalid),
            Err("operations_command_center_linked_task_reason_required")
        );
    }

    #[test]
    fn command_center_create_linked_task_response_preserves_prefilled_row_context() {
        let mut item = command_center_test_item(
            "taskable-1",
            "loads",
            "high",
            "due_soon",
            "priority",
            "0",
            "Dispatch",
        );
        item.due_time = Some(Utc.with_ymd_and_hms(2026, 6, 11, 15, 0, 0).unwrap());
        item.severity = "high".to_string();
        item.next_action = "Confirm appointment".to_string();
        let created_at = Utc.with_ymd_and_hms(2026, 6, 11, 14, 0, 0).unwrap();

        let response = operations_command_center_create_linked_task_response(
            &item,
            "task-1".to_string(),
            "/tasks/task-1".to_string(),
            item.assigned_owner.clone(),
            item.due_time,
            item.severity.clone(),
            item.next_action.clone(),
            "Customer needs active follow-up".to_string(),
            "operator@example.com".to_string(),
            created_at,
            "loads:taskable-1:customer needs active follow-up".to_string(),
        );

        assert_eq!(
            response.route,
            "POST /api/operations/command-center/:item_id/create-linked-task"
        );
        assert_eq!(response.source_route, item.source_route);
        assert_eq!(response.task_route, "/tasks/task-1");
        assert_eq!(response.task_owner, "Dispatch");
        assert_eq!(response.due_time, item.due_time);
        assert_eq!(response.severity, "high");
        assert_eq!(response.next_action, "Confirm appointment");
        assert_eq!(
            response.audit_operation,
            "command_center_linked_task_created"
        );
        assert!(response.activity_recorded);

        let linked = OperationsCommandCenterLinkedTask {
            item_id: item.id.clone(),
            task_id: response.task_id.clone(),
            task_route: response.task_route.clone(),
            task_owner: response.task_owner.clone(),
            due_time: response.due_time,
            severity: response.severity.clone(),
            next_action: response.next_action.clone(),
            reason: response.reason.clone(),
            created_by: response.created_by.clone(),
            created_at: response.created_at,
        };
        apply_operations_command_center_linked_task(&mut item, Some(&linked));
        assert_eq!(item.linked_task_state, "open");
        assert_eq!(item.linked_task_id.as_deref(), Some("task-1"));
        assert_eq!(item.linked_task_route.as_deref(), Some("/tasks/task-1"));
    }

    #[test]
    fn command_center_selected_row_detail_hydration_routes_are_real_and_documented() {
        let source = include_str!("operations.rs");
        let api_routes = include_str!("../../../apiroutes.md");
        for required in [
            "OPERATIONS_COMMAND_CENTER_SELECTED_ACTIVITY_ROUTE",
            "OPERATIONS_COMMAND_CENTER_SELECTED_AUDIT_ROUTE",
            "OPERATIONS_COMMAND_CENTER_SELECTED_AUDIT_EXPORT_ROUTE",
            "OPERATIONS_COMMAND_CENTER_SELECTED_RELATED_RECORDS_ROUTE",
            "OPERATIONS_COMMAND_CENTER_SELECTED_PERMITTED_ACTIONS_ROUTE",
            "OPERATIONS_COMMAND_CENTER_SELECTED_SOURCE_SUMMARY_ROUTE",
            "get(get_operations_command_center_selected_activity)",
            "get(get_operations_command_center_selected_audit)",
            "get(get_operations_command_center_selected_audit_export)",
            "get(get_operations_command_center_selected_related_records)",
            "get(get_operations_command_center_selected_permitted_actions)",
            "get(get_operations_command_center_selected_source_summary)",
            "operations_command_center_selected_activity_from_db",
            "operations_command_center_selected_audit_from_db",
            "operations_command_center_audit_export_csv",
            "operations_command_center_audit_export_not_permitted",
            "operations_command_center_selected_related_records_from_db",
            "operations_command_center_selected_permitted_actions_from_db",
            "operations_command_center_permitted_actions_for_item",
            "operations_command_center_selected_source_summary_from_db",
            "operations_activity_from_db",
            "next_page_path",
            "export_permitted",
            "export_route",
            "operations_command_center_path_segment",
            "operations_audit_events_from_db",
            "permission_filter_operations_activity_event",
            "permission_filter_operations_audit_event",
            "operations_command_center_selected_row_stale",
        ] {
            assert!(
                source.contains(required),
                "missing Command Center selected-row hydration source fragment {required}"
            );
        }
        for required in [
            "GET /api/operations/command-center/:item_id/activity",
            "GET /api/operations/command-center/:item_id/audit",
            "GET /api/operations/command-center/:item_id/audit/export",
            "GET /api/operations/command-center/:item_id/related-records",
            "GET /api/operations/command-center/:item_id/permitted-actions",
            "GET /api/operations/command-center/:item_id/source-summary",
        ] {
            assert!(
                api_routes.contains(required),
                "missing Command Center selected-row hydration API route {required}"
            );
        }
    }

    #[test]
    fn command_center_selected_row_permitted_actions_cover_allowed_disabled_hidden_and_routes() {
        let mut item = command_center_test_item(
            "loads:42", "loads", "high", "due_soon", "priority", "0", "Dispatch",
        );
        item.source_route = "/loads/42".to_string();
        item.review_source_hash = "hash-1".to_string();
        let operator = auth_user_with_permissions(&[
            SEARCH_READ,
            "operations.command_center.assign_owner",
            "operations.command_center.mark_reviewed",
            "operations.command_center.escalate",
            "operations.command_center.snooze",
            "operations.command_center.request_update",
            "operations.command_center.resolve_exception",
            "operations.command_center.retry_handoff",
            "operations.command_center.create_linked_task",
        ]);

        let actions = operations_command_center_permitted_actions_for_item(&item, &operator);
        for required in [
            "open_view",
            "assign_owner",
            "mark_reviewed",
            "escalate",
            "snooze",
            "request_update",
            "resolve_exception",
            "retry_handoff",
            "create_linked_task",
        ] {
            assert!(
                actions.iter().any(|action| action.action_key == required),
                "missing permitted action {required}"
            );
        }
        assert!(actions.iter().any(|action| action.action_key == "open_view"
            && action.state == "allowed"
            && action.route_kind == "browser"
            && action.route == "/loads/42"));
        assert!(actions
            .iter()
            .any(|action| action.action_key == "assign_owner"
                && action.state == "allowed"
                && action.route == "POST /api/operations/command-center/:item_id/assign-owner"));
        assert!(actions
            .iter()
            .all(|action| !action.reason.trim().is_empty()));

        let unauthorized = auth_user_with_permissions(&[SEARCH_READ]);
        let hidden = operations_command_center_permitted_actions_for_item(&item, &unauthorized);
        assert_eq!(hidden.len(), 1);
        assert_eq!(hidden[0].action_key, "open_view");

        let blocked = OperationsCommandCenterItem {
            severity: "critical".to_string(),
            blocking_state: "open_blocker".to_string(),
            blocked_state: "open_blocker".to_string(),
            linked_task_id: Some("task-1".to_string()),
            linked_task_state: "open".to_string(),
            update_request_state: "requested".to_string(),
            ..item
        };
        let blocked_actions =
            operations_command_center_permitted_actions_for_item(&blocked, &operator);
        for blocked_key in [
            "snooze",
            "resolve_exception",
            "retry_handoff",
            "create_linked_task",
            "request_update",
        ] {
            let action = blocked_actions
                .iter()
                .find(|action| action.action_key == blocked_key)
                .expect("blocked action visible to permitted user");
            assert_eq!(action.state, "disabled");
            assert!(!action.reason.trim().is_empty());
        }
    }

    #[test]
    fn command_center_selected_audit_export_gates_and_redacts_evidence() {
        let reader = auth_user_with_permissions(&[SEARCH_READ]);
        let exporter = auth_user_with_permissions(&[SEARCH_READ, "operations.audit.export"]);
        let audit_reader = auth_user_with_permissions(&[SEARCH_READ, "operations.audit.read"]);
        let audit_admin = auth_user_with_permissions(&[SEARCH_READ, "operations.audit"]);

        assert!(!can_export_operations_command_center_audit(&reader));
        assert!(can_export_operations_command_center_audit(&exporter));
        assert!(!can_view_operations_audit_restricted_values(&exporter));
        assert!(can_view_operations_audit_restricted_values(&audit_reader));
        assert!(can_export_operations_command_center_audit(&audit_admin));

        let visible = operations_audit_test_event();
        assert_eq!(
            operations_command_center_audit_changed_fields(&visible),
            "margin;owner;private_note"
        );
        let redacted = permission_filter_operations_audit_event(visible.clone(), false);
        assert_eq!(
            operations_command_center_audit_changed_fields(&redacted),
            "restricted"
        );
        assert_eq!(redacted.old_values, serde_json::json!({}));
        assert_eq!(redacted.new_values, serde_json::json!({}));

        let response = OperationsCommandCenterSelectedAuditResponse {
            route: "GET /api/operations/command-center/:item_id/audit",
            item_id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            audit: vec![redacted],
            next_cursor: Some(5),
            next_page_path: operations_command_center_audit_next_page_path("loads:42", Some(5)),
            export_route: Some(operations_command_center_audit_export_route("loads:42")),
            export_permitted: true,
            redaction_state: "restricted".to_string(),
            stale_selection: false,
        };
        let csv = operations_command_center_audit_export_csv(&response);
        assert!(csv.contains("actor,operation,route,record_type"));
        assert!(csv.contains("ops@example.com"));
        assert!(csv.contains("PATCH /api/operations/exceptions/:exception_id"));
        assert!(csv.contains("restricted"));
        assert!(!csv.contains("internal only"));
        assert_eq!(
            response.next_page_path.as_deref(),
            Some("/api/operations/command-center/loads:42/audit?limit=5&cursor=5")
        );
        assert_eq!(
            response.export_route.as_deref(),
            Some("/api/operations/command-center/loads:42/audit/export")
        );
    }

    #[test]
    fn command_center_selected_activity_section_bounds_pagination_and_redaction() {
        assert_eq!(
            operations_command_center_path_segment("loads/42?x=1"),
            "loads%2F42%3Fx=1"
        );
        let path = format!(
            "/api/operations/command-center/{}/activity?limit=5&cursor={}",
            operations_command_center_path_segment("loads:42"),
            5
        );
        assert_eq!(
            path,
            "/api/operations/command-center/loads:42/activity?limit=5&cursor=5"
        );

        let now = Utc.with_ymd_and_hms(2026, 6, 11, 12, 0, 0).unwrap();
        let mut events = vec![
            operations_activity_test_event("2", "loads", "load", now),
            operations_activity_test_event("1", "loads", "load", now),
            operations_activity_test_event(
                "3",
                "loads",
                "load",
                now + chrono::Duration::minutes(1),
            ),
        ];
        sort_operations_activity_events(&mut events);
        assert_eq!(events[0].id, "3");
        assert_eq!(events[1].id, "1");
        assert_eq!(events[2].id, "2");

        let redacted = permission_filter_operations_activity_event(events[0].clone(), false);
        assert_eq!(redacted.redaction_state, "restricted");
        assert_eq!(redacted.restricted_payload, serde_json::json!({}));
    }

    #[test]
    fn command_center_selected_row_related_records_use_browser_routes_and_permissions() {
        let mut item = command_center_test_item(
            "loads:42", "loads", "high", "due_soon", "priority", "0", "Dispatch",
        );
        item.customer = Some("Atlas Foods".to_string());
        item.carrier = Some("Blue Ridge".to_string());
        item.linked_task_id = Some("task-1".to_string());
        item.linked_task_route = Some("/tasks/task-1".to_string());
        let user = auth_user_with_permissions(&[
            SEARCH_READ,
            "loads.read",
            "tasks.read",
            "tracking.read",
            "documents.read",
            "edi.read",
            "load_boards.read",
            "customers.read",
            "carriers.read",
            "locations.read",
        ]);

        let records = operations_command_center_related_records_for_item(&item, &user);

        for required_type in [
            "load",
            "task",
            "tracking",
            "document",
            "tender",
            "load_board",
            "customer",
            "carrier",
            "location",
        ] {
            assert!(
                records
                    .iter()
                    .any(|record| record.record_type == required_type),
                "missing related record type {required_type}"
            );
        }
        assert!(records
            .iter()
            .all(|record| !record.browser_route.starts_with("/api/")));
        assert!(records.iter().all(|record| record.visibility == "visible"));
        for required_group in [
            "Loads",
            "Tasks",
            "Tracking",
            "Documents",
            "EDI / Tenders",
            "Load Boards",
            "Customers",
            "Carriers",
            "Locations",
        ] {
            assert!(
                records.iter().any(|record| record.group == required_group),
                "missing related record group {required_group}"
            );
        }
    }

    #[test]
    fn command_center_selected_row_related_records_cover_all_groups_and_redact_links() {
        for (module, record_type, group) in [
            ("loads", "load", "Loads"),
            ("tasks", "task", "Tasks"),
            ("tracking", "tracking", "Tracking"),
            ("documents", "document", "Documents"),
            ("edi_tenders", "tender", "EDI / Tenders"),
            ("load_boards", "load_board", "Load Boards"),
            ("ltl_orders", "ltl_order", "LTL Orders"),
            ("customers", "customer", "Customers"),
            ("carriers", "carrier", "Carriers"),
            ("shippers", "shipper", "Shippers"),
            ("assets", "asset", "Assets"),
            ("locations", "location", "Locations"),
        ] {
            assert_eq!(
                operations_command_center_related_source_type(module),
                record_type
            );
            assert_eq!(operations_command_center_related_group(record_type), group);
        }

        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let mut records = Vec::new();
        push_operations_command_center_related_record(
            &mut records,
            "load",
            "42",
            "Load 42",
            "/api/loadboard/loads/42",
            "source_record",
            operations_command_center_related_visibility(&standard, "loads"),
        );
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].visibility, "redacted");
        assert_eq!(records[0].group, "Loads");
        assert_eq!(records[0].label, "Restricted");
        assert_eq!(records[0].record_id, "restricted");
        assert!(records[0].browser_route.is_empty());

        let permitted = auth_user_with_permissions(&[SEARCH_READ, "loads.read"]);
        let mut visible = Vec::new();
        push_operations_command_center_related_record(
            &mut visible,
            "load",
            "42",
            "Load 42",
            "/api/loadboard/loads/42",
            "source_record",
            operations_command_center_related_visibility(&permitted, "loads"),
        );
        assert_eq!(visible[0].visibility, "visible");
        assert_eq!(visible[0].browser_route, "/loads/42");
        assert!(!visible[0].browser_route.starts_with("/api/"));
    }

    #[test]
    fn command_center_selected_row_source_summary_and_related_records_redact_safely() {
        let mut item = command_center_test_item(
            "documents:7",
            "documents",
            "normal",
            "watch",
            "standard",
            "1200.00",
            "Documents",
        );
        item.customer = Some("Sensitive Customer".to_string());
        let standard = auth_user_with_permissions(&[SEARCH_READ]);
        let restricted_item = permission_filter_operations_command_center_item(
            item.clone(),
            &operations_visibility_contract_for_user(&standard),
        );
        assert_eq!(restricted_item.revenue_impact, "restricted");

        let activity = operations_activity_test_event("7", "documents", "document", Utc::now());
        let redacted_activity = permission_filter_operations_activity_event(activity, false);
        assert_eq!(redacted_activity.redaction_state, "restricted");
        assert_eq!(redacted_activity.restricted_payload, serde_json::json!({}));

        let audit = permission_filter_operations_audit_event(operations_audit_test_event(), false);
        assert_eq!(audit.redaction_state, "restricted");
        assert_eq!(audit.old_values, serde_json::json!({}));
        assert_eq!(audit.new_values, serde_json::json!({}));
    }

    #[test]
    fn operations_audit_log_standard_route_storage_and_contract_are_defined() {
        let source = include_str!("operations.rs");
        let migration = include_str!("../../migrations/0144_operations_audit_events.sql");

        for required in [
            "OPERATIONS_AUDIT_ROUTE",
            "get(get_operations_audit)",
            "OperationsAuditQuery",
            "OperationsAuditEvent",
            "operations_audit_events_from_db",
            "record_operations_audit_event",
            "permission_filter_operations_audit_event",
            "GET /api/operations/audit",
        ] {
            assert!(
                source.contains(required),
                "missing Operations audit standard fragment {required}"
            );
        }

        for required in [
            "create table if not exists operations_audit_events",
            "company_name text not null",
            "actor_id uuid not null",
            "route text not null",
            "record_type text not null",
            "record_id text not null",
            "old_values jsonb",
            "new_values jsonb",
            "reason text",
            "correlation_id text",
            "operations_audit_events_company_record_idx",
            "operations_audit_events_company_route_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing Operations audit migration fragment {required}"
            );
        }
    }

    #[test]
    fn operations_audit_log_redacts_sensitive_values_without_admin_permission() {
        let event = operations_audit_test_event();

        let redacted = permission_filter_operations_audit_event(event.clone(), false);
        let permitted = permission_filter_operations_audit_event(event, true);

        assert_eq!(redacted.old_values, serde_json::json!({}));
        assert_eq!(redacted.new_values, serde_json::json!({}));
        assert_eq!(redacted.redaction_state, "restricted");
        assert_eq!(permitted.old_values["owner"], "Dispatch");
        assert_eq!(permitted.new_values["margin"], "1500.00");
        assert_eq!(permitted.redaction_state, "visible");
    }

    #[test]
    fn operations_audit_query_supports_record_and_route_filters() {
        let query = OperationsAuditQuery {
            limit: Some(200),
            cursor: Some(12),
            record_type: Some(" Load ".to_string()),
            record_id: Some(" L-100 ".to_string()),
            route: Some(" POST /api/operations/bulk-review ".to_string()),
        };

        let filters = normalize_operations_audit_filters(query, true);

        assert_eq!(filters.limit, MAX_LIMIT);
        assert_eq!(filters.cursor, Some(12));
        assert_eq!(filters.record_type.as_deref(), Some("load"));
        assert_eq!(filters.record_id.as_deref(), Some("L-100"));
        assert_eq!(
            filters.route.as_deref(),
            Some("POST /api/operations/bulk-review")
        );
        assert!(filters.include_restricted);
    }

    #[test]
    fn operations_idempotency_is_required_for_retryable_write_routes() {
        let source = include_str!("operations.rs");

        for required in [
            "const OPERATIONS_IDEMPOTENCY_HEADER: &str = \"idempotency-key\"",
            "const OPERATIONS_IDEMPOTENCY_REPLAY_HEADER: &str = \"x-sabertms-idempotency-replay\"",
            "operations_idempotency_claim",
            "operations_store_idempotency_json",
            "operations_idempotency_required",
            "operations_idempotency_conflict",
            "operations_idempotency_in_progress",
            "operations_idempotency_store_failed",
            "x-sabertms-idempotency-replay",
        ] {
            assert!(
                source.contains(required),
                "missing Operations idempotency fragment {required}"
            );
        }

        for (function, route) in [
            (
                "async fn post_operations_sla_rule",
                "POST /api/operations/sla-rules",
            ),
            (
                "async fn post_operations_bulk_review",
                "POST /api/operations/bulk-review",
            ),
            (
                "async fn post_operations_export",
                "POST /api/operations/exports",
            ),
            (
                "async fn post_operations_legal_hold",
                "POST /api/operations/legal-holds",
            ),
            (
                "async fn post_operations_command_center_assign_owner",
                "POST /api/operations/command-center/:item_id/assign-owner",
            ),
            (
                "async fn create_operations_exception",
                "POST /api/operations/exceptions",
            ),
            (
                "async fn update_operations_exception",
                "PATCH /api/operations/exceptions/:exception_id",
            ),
            (
                "async fn mutate_operations_exception_action",
                "POST /api/operations/exceptions/:exception_id",
            ),
        ] {
            let section = source
                .split(function)
                .nth(1)
                .and_then(|body| body.split("async fn").next())
                .expect(function);
            assert!(
                section.contains("operations_idempotency_claim("),
                "{function} must reserve idempotency before side effects"
            );
            assert!(
                section.contains("operations_store_idempotency_json("),
                "{function} must store replayable response"
            );
            assert!(
                section.contains(route),
                "{function} must use documented route {route}"
            );
        }
    }

    #[test]
    fn operations_idempotency_key_validation_and_replay_contract_are_stable() {
        let headers = HeaderMap::new();
        assert!(operations_idempotency_key(&headers).is_err());

        let mut invalid_headers = HeaderMap::new();
        invalid_headers.insert(OPERATIONS_IDEMPOTENCY_HEADER, "bad key".parse().unwrap());
        assert!(operations_idempotency_key(&invalid_headers).is_err());

        let mut headers = HeaderMap::new();
        headers.insert(
            OPERATIONS_IDEMPOTENCY_HEADER,
            "operations-retry-1".parse().unwrap(),
        );
        assert_eq!(
            operations_idempotency_key(&headers).unwrap(),
            "operations-retry-1"
        );

        let replay = operations_idempotency_replay_response(OperationsIdempotencyStoredResponse {
            request_hash: operations_request_hash(
                "POST /api/operations/exceptions",
                &serde_json::json!({ "record_id": "1" }),
            ),
            response_body: Some(serde_json::json!({ "ok": true })),
            http_status: Some(201),
        })
        .expect("stored response should replay");

        assert_eq!(replay.status(), StatusCode::CREATED);
        assert_eq!(
            replay.headers().get(OPERATIONS_IDEMPOTENCY_REPLAY_HEADER),
            Some(&HeaderValue::from_static("true"))
        );
    }

    #[test]
    fn operations_error_ux_contract_returns_plain_safe_next_action() {
        let validation = operations_error_body("operations_sla_rule_module_required");
        assert_eq!(validation.error, "operations_sla_rule_module_required");
        assert_eq!(validation.message, "Required information is missing.");
        assert_eq!(
            validation.next_action,
            "Complete the required field and try again."
        );
        assert!(!validation.retryable);

        let outage = operations_error_body("database_unconfigured");
        assert_eq!(
            outage.message,
            "Operations data is temporarily unavailable."
        );
        assert_eq!(
            outage.next_action,
            "Refresh shortly or contact support if this continues."
        );
        assert!(outage.retryable);

        for body in [
            validation,
            outage,
            operations_error_body("operations_idempotency_conflict"),
            operations_error_body("operations_exception_not_found"),
        ] {
            let combined = format!("{} {}", body.message, body.next_action).to_ascii_lowercase();
            for forbidden in [
                "sql",
                "panic",
                "stack",
                "database error",
                "postgres://",
                "bearer",
                "token",
                "password",
                "secret",
                "private note",
                "raw provider payload",
                "margin",
                "precise coordinate",
            ] {
                assert!(
                    !combined.contains(forbidden),
                    "unsafe error text leaked {forbidden}: {combined}"
                );
            }
        }
    }

    #[test]
    fn operations_error_copy_contract_covers_required_failure_classes() {
        let contract = operations_error_copy_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "auth failure",
            "permission denial",
            "database unavailable",
            "export failure",
            "rate limit",
            "validation failure",
            "provider degraded",
        ] {
            assert!(
                contract.iter().any(|entry| entry.scenario == required),
                "missing Operations error-copy scenario {required}"
            );
            assert!(
                docs.contains(required),
                "missing Operations error-copy docs scenario {required}"
            );
        }

        for entry in contract {
            let body = operations_error_body(entry.code);
            assert_eq!(
                body.message, entry.message,
                "Operations error message drifted for {}",
                entry.code
            );
            assert_eq!(
                body.next_action, entry.next_action,
                "Operations next action drifted for {}",
                entry.code
            );
            assert_eq!(
                body.retryable, entry.retryable,
                "Operations retryability drifted for {}",
                entry.code
            );
            assert!(
                entry.admin_evidence.contains(&"correlation_id")
                    && entry.admin_evidence.contains(&"route")
                    && entry.admin_evidence.contains(&"status"),
                "admin evidence must preserve sanitized diagnostic context for {}",
                entry.code
            );

            let operator_copy =
                format!("{} {}", body.message, body.next_action).to_ascii_lowercase();
            for forbidden in [
                "select ",
                "insert ",
                "update ",
                "delete from",
                "stack",
                "panic",
                "internal enum",
                "restricted id",
                "postgres://",
                "database url",
                "authorization",
                "bearer",
                "token",
                "credential",
                "password",
                "secret",
                "raw provider payload",
                "provider payload",
                "private note",
                "margin",
                "cost",
                "latitude",
                "longitude",
                "precise coordinate",
            ] {
                assert!(
                    !operator_copy.contains(forbidden),
                    "Operations operator copy leaked forbidden term {forbidden}: {operator_copy}"
                );
            }
        }
    }

    #[test]
    fn operations_error_ux_contract_is_route_documented_and_covers_core_failures() {
        let source = include_str!("operations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "OperationsErrorBody",
            "OperationsErrorCopyContract",
            "operations_error_copy_contract",
            "operations_error_body",
            "message",
            "next_action",
            "retryable",
            "authentication_required",
            "forbidden",
            "database_unconfigured",
            "operations_export_failed",
            "operations_export_rate_limited",
            "provider_degraded",
            "operations_idempotency_conflict",
            "operations_idempotency_in_progress",
            "operations_exception_not_found",
            "operations_sla_rule_write_failed",
        ] {
            assert!(
                source.contains(required),
                "missing Operations error UX source fragment {required}"
            );
        }

        for required in [
            "Operations error UX",
            "`message`",
            "`next_action`",
            "`retryable`",
            "plain English",
            "Operations error-copy contract",
            "auth failure",
            "permission denial",
            "database unavailable",
            "export failure",
            "rate limit",
            "validation failure",
            "provider degraded",
            "operations_idempotency_conflict",
            "operations_audit_query_failed",
            "scripts/operations-error-copy-check.ps1",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations error UX route docs fragment {required}"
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
            search_text: String::new(),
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
            review_state: "not_reviewed".to_string(),
            reviewed_by: None,
            reviewed_at: None,
            review_reason: None,
            review_source_hash: String::new(),
            snooze_state: "not_snoozed".to_string(),
            snoozed_by: None,
            snoozed_until: None,
            snooze_reason: None,
            update_request_state: "none".to_string(),
            last_update_requested_party: None,
            last_update_request_channel: None,
            last_update_request_due_time: None,
            last_update_request_template: None,
            last_update_requested_by: None,
            last_update_requested_at: None,
            resolution_state: "open".to_string(),
            resolved_by: None,
            resolved_at: None,
            resolution_reason: None,
            resolution_note: None,
            resolution_evidence_link: None,
            handoff_retry_state: "not_requested".to_string(),
            handoff_retry_eligible: false,
            handoff_retry_blocked_reason: None,
            handoff_retry_skipped_reason: None,
            handoff_retry_requested_by: None,
            handoff_retry_requested_at: None,
            handoff_retry_locked_until: None,
            linked_task_state: "none".to_string(),
            linked_task_id: None,
            linked_task_route: None,
            linked_task_owner: None,
            linked_task_due_time: None,
            linked_task_reason: None,
            linked_task_created_by: None,
            linked_task_created_at: None,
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

    fn operations_activity_test_event(
        id: &str,
        module: &str,
        record_type: &str,
        occurred_at: DateTime<Utc>,
    ) -> OperationsActivityEvent {
        OperationsActivityEvent {
            id: id.to_string(),
            module: module.to_string(),
            event_type: "updated".to_string(),
            actor: "ops@example.com".to_string(),
            route: "GET /api/operations/activity".to_string(),
            source_route: format!("/{module}/{id}"),
            record_type: record_type.to_string(),
            record_id: id.to_string(),
            title: "Activity".to_string(),
            message: "Activity recorded".to_string(),
            occurred_at,
            correlation_id: Some(format!("corr-{id}")),
            restricted_payload: serde_json::json!({
                "margin": "1200.00",
                "internal_note": "Do not expose",
            }),
            redaction_state: "visible".to_string(),
        }
    }

    fn operations_audit_test_event() -> OperationsAuditEvent {
        OperationsAuditEvent {
            id: uuid::Uuid::nil().to_string(),
            actor: "ops@example.com".to_string(),
            operation: "updated".to_string(),
            route: "PATCH /api/operations/exceptions/:exception_id".to_string(),
            record_type: "exception".to_string(),
            record_id: "exception-1".to_string(),
            old_values: serde_json::json!({
                "owner": "Dispatch",
                "private_note": "internal only",
            }),
            new_values: serde_json::json!({
                "owner": "Tracking",
                "margin": "1500.00",
            }),
            reason: Some("Shift handoff".to_string()),
            correlation_id: Some("corr-audit".to_string()),
            occurred_at: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
            redaction_state: "visible".to_string(),
        }
    }

    fn auth_user_with_permissions(permissions: &[&str]) -> AuthUser {
        AuthUser {
            id: uuid::Uuid::nil(),
            email: "operator@example.com".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("XYZ XPRESS LTD".to_string()),
            permissions: permissions
                .iter()
                .map(|permission| permission.to_string())
                .collect(),
        }
    }
}
