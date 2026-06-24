use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use gloo_net::http::Request;
use gloo_timers::callback::Interval;
use leptos::*;
use leptos_router::use_navigate;
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const COMMAND_CENTER_BASE_ROUTE: &str = "/api/operations/command-center?limit=75";
const OPERATIONS_PREFERENCES_ROUTE: &str = "/api/operations/preferences";
const OPERATIONS_SESSION_ROUTE: &str = "/api/auth/session";
const OPERATIONS_EXPORTS_ROUTE: &str = "/api/operations/exports";
const OPERATIONS_EXCEPTIONS_ROUTE: &str = "/api/operations/exceptions";
const OPERATIONS_SAVED_VIEWS_ROUTE: &str = "/api/operations/saved-views";
const OPERATIONS_SLA_RULES_ROUTE: &str = "/api/operations/sla-rules";
const OPERATIONS_REASON_CODES_ROUTE: &str = "/api/operations/reason-codes";
const OPERATIONS_COMMAND_CENTER_SEVERITY_POLICIES_ROUTE: &str =
    "/api/operations/command-center/severity-policies";
const OPERATIONS_COMMAND_CENTER_INCIDENT_MODE_ROUTE: &str =
    "/api/operations/command-center/incident-mode";
const OPERATIONS_COMMAND_CENTER_CUSTOMER_PRIORITY_OVERRIDE_ROUTE: &str =
    "/api/operations/command-center/customer-priority-override";
const OPERATIONS_COMMAND_CENTER_WORKLOAD_BALANCING_ROUTE: &str =
    "/api/operations/command-center/workload-balancing";
const OPERATIONS_COMMAND_CENTER_SHIFT_CLOSEOUT_ROUTE: &str =
    "/api/operations/command-center/shift-closeout";
const OPERATIONS_HANDOFFS_ROUTE: &str = "/api/operations/handoffs";
const OPERATIONS_SUPERVISOR_REVIEWS_ROUTE: &str = "/api/operations/supervisor-reviews";
const OPERATIONS_DATA_QUALITY_ROUTE: &str = "/api/operations/data-quality";
const OPERATIONS_RETENTION_POLICY_ROUTE: &str = "/api/operations/retention-policy";
const OPERATIONS_ACTIVITY_ROUTE: &str = "/api/operations/activity";
const OPERATIONS_VISIBILITY_CONTRACT_ROUTE: &str = "/api/operations/visibility-contract";
const OPERATIONS_OBSERVABILITY_ROUTE: &str = "/api/operations/observability";
const OPERATIONS_AUDIT_ROUTE: &str = "/api/operations/audit";
const OPERATIONS_LEGAL_HOLDS_ROUTE: &str = "/api/operations/legal-holds";
const OPERATIONS_BULK_REVIEW_ROUTE: &str = "/api/operations/bulk-review";
const DEFAULT_SORT: &str = "priority_desc";
const COMMAND_CENTER_DEFAULT_QUEUE: &str = "my_work";
const COMMAND_CENTER_ASSIGN_OWNER_CSRF: &str = "operations.command_center.assign_owner.v1";
const COMMAND_CENTER_MARK_REVIEWED_CSRF: &str = "operations.command_center.mark_reviewed.v1";
const COMMAND_CENTER_ESCALATE_CSRF: &str = "operations.command_center.escalate.v1";
const COMMAND_CENTER_SNOOZE_CSRF: &str = "operations.command_center.snooze.v1";
const COMMAND_CENTER_REQUEST_UPDATE_CSRF: &str = "operations.command_center.request_update.v1";
const COMMAND_CENTER_RESOLVE_EXCEPTION_CSRF: &str =
    "operations.command_center.resolve_exception.v1";
const COMMAND_CENTER_RETRY_HANDOFF_CSRF: &str = "operations.command_center.retry_handoff.v1";
const COMMAND_CENTER_EXCEPTION_HANDOFF_CSRF: &str =
    "operations.command_center.exception_handoff.v1";
const COMMAND_CENTER_EXCEPTION_HANDOFF_DECISION_CSRF: &str =
    "operations.command_center.exception_handoff_decision.v1";
const COMMAND_CENTER_INTERNAL_COMMENTS_CSRF: &str = "operations.command_center.comments.v1";
const COMMAND_CENTER_CREATE_LINKED_TASK_CSRF: &str =
    "operations.command_center.create_linked_task.v1";

#[derive(Clone, Debug, Deserialize)]
struct CommandCenterResponse {
    modules: Vec<CommandCenterModule>,
    queue: Vec<CommandCenterItem>,
    #[serde(default = "command_center_default_freshness")]
    freshness: CommandCenterFreshnessSummary,
    #[serde(default)]
    feature_degradation: CommandCenterFeatureDegradationPolicy,
    next_cursor: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
struct CommandCenterModule {
    module: String,
    label: String,
    count: usize,
    blockers: usize,
    #[serde(default)]
    freshness: CommandCenterSourceFreshness,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterFreshnessSummary {
    overall_state: String,
    generated_at: String,
    #[serde(default)]
    stale_sources: Vec<String>,
    #[serde(default)]
    degraded_sources: Vec<String>,
    #[serde(default)]
    failed_sources: Vec<String>,
    #[serde(default)]
    sources: Vec<CommandCenterSourceFreshness>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CommandCenterSourceFreshness {
    source: String,
    state: String,
    last_seen_at: Option<String>,
    age_minutes: Option<i64>,
    threshold_minutes: i64,
    usable_stale_data: bool,
    recovered: bool,
    message: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CommandCenterFeatureDegradationPolicy {
    overall_state: String,
    #[serde(default)]
    unaffected_modules: Vec<String>,
    #[serde(default)]
    degraded_modules: Vec<CommandCenterModuleDegradationPolicy>,
    #[serde(default)]
    disabled_actions: Vec<CommandCenterDisabledAction>,
    message: String,
    #[serde(default)]
    incident_state: String,
    #[serde(default)]
    incident_id: Option<String>,
    #[serde(default)]
    runbook_url: Option<String>,
    #[serde(default)]
    next_update_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CommandCenterModuleDegradationPolicy {
    module: String,
    state: String,
    usable_reads: bool,
    #[serde(default)]
    safe_actions_enabled: Vec<String>,
    #[serde(default)]
    unsafe_actions_disabled: Vec<String>,
    message: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CommandCenterDisabledAction {
    module: String,
    action: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterItem {
    id: String,
    #[serde(default)]
    record_id: String,
    module: String,
    label: String,
    source_route: String,
    title: String,
    status: String,
    urgency: String,
    sla_risk: String,
    customer_priority: String,
    revenue_impact: String,
    assigned_owner: String,
    due_time: Option<String>,
    blocking_state: String,
    customer: Option<String>,
    carrier: Option<String>,
    severity: String,
    next_action: String,
    responsible_role: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
    #[serde(default)]
    blocker_started_at: Option<String>,
    #[serde(default)]
    blocker_age_minutes: Option<i64>,
    #[serde(default)]
    blocker_policy_threshold_minutes: Option<i64>,
    #[serde(default)]
    blocker_policy_source: String,
    #[serde(default)]
    sla_timer_kind: String,
    #[serde(default)]
    sla_timer_state: String,
    #[serde(default)]
    sla_timer_due_time: Option<String>,
    #[serde(default)]
    sla_timer_minutes_remaining: Option<i64>,
    #[serde(default)]
    sla_timer_threshold_minutes: Option<i64>,
    #[serde(default)]
    sla_timer_business_calendar: String,
    #[serde(default)]
    sla_timer_customer_rule: String,
    #[serde(default)]
    sla_timer_reason_code: String,
    #[serde(default)]
    escalation_state: String,
    #[serde(default)]
    escalation_owner: Option<String>,
    #[serde(default)]
    escalation_reason_code: Option<String>,
    #[serde(default)]
    escalation_reason: Option<String>,
    #[serde(default)]
    escalation_due_time: Option<String>,
    #[serde(default)]
    review_state: String,
    #[serde(default)]
    reviewed_by: Option<String>,
    #[serde(default)]
    reviewed_at: Option<String>,
    #[serde(default)]
    review_reason: Option<String>,
    #[serde(default)]
    review_source_hash: String,
    #[serde(default)]
    snooze_state: String,
    #[serde(default)]
    snoozed_by: Option<String>,
    #[serde(default)]
    snoozed_until: Option<String>,
    #[serde(default)]
    snooze_reason: Option<String>,
    #[serde(default)]
    update_request_state: String,
    #[serde(default)]
    last_update_requested_party: Option<String>,
    #[serde(default)]
    last_update_request_channel: Option<String>,
    #[serde(default)]
    last_update_request_due_time: Option<String>,
    #[serde(default)]
    last_update_request_template: Option<String>,
    #[serde(default)]
    last_update_requested_by: Option<String>,
    #[serde(default)]
    last_update_requested_at: Option<String>,
    #[serde(default)]
    resolution_state: String,
    #[serde(default)]
    resolved_by: Option<String>,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    resolution_reason: Option<String>,
    #[serde(default)]
    resolution_note: Option<String>,
    #[serde(default)]
    resolution_evidence_link: Option<String>,
    #[serde(default)]
    handoff_retry_state: String,
    #[serde(default)]
    handoff_retry_eligible: bool,
    #[serde(default)]
    handoff_retry_blocked_reason: Option<String>,
    #[serde(default)]
    handoff_retry_skipped_reason: Option<String>,
    #[serde(default)]
    handoff_retry_requested_by: Option<String>,
    #[serde(default)]
    handoff_retry_requested_at: Option<String>,
    #[serde(default)]
    handoff_retry_locked_until: Option<String>,
    #[serde(default)]
    exception_handoff_state: String,
    #[serde(default)]
    exception_handoff_id: Option<String>,
    #[serde(default)]
    exception_handoff_from_owner: Option<String>,
    #[serde(default)]
    exception_handoff_to_owner: Option<String>,
    #[serde(default)]
    exception_handoff_due_time: Option<String>,
    #[serde(default)]
    exception_handoff_blocker_state: Option<String>,
    #[serde(default)]
    exception_handoff_next_action: Option<String>,
    #[serde(default)]
    exception_handoff_reason: Option<String>,
    #[serde(default)]
    exception_handoff_created_by: Option<String>,
    #[serde(default)]
    exception_handoff_created_at: Option<String>,
    #[serde(default)]
    linked_task_state: String,
    #[serde(default)]
    linked_task_id: Option<String>,
    #[serde(default)]
    linked_task_route: Option<String>,
    #[serde(default)]
    linked_task_owner: Option<String>,
    #[serde(default)]
    linked_task_due_time: Option<String>,
    #[serde(default)]
    linked_task_reason: Option<String>,
    #[serde(default)]
    linked_task_created_by: Option<String>,
    #[serde(default)]
    linked_task_created_at: Option<String>,
    #[serde(default)]
    duplicate_group_key: String,
    #[serde(default)]
    duplicate_group_role: String,
    #[serde(default = "default_duplicate_group_count")]
    duplicate_group_count: usize,
    #[serde(default)]
    duplicate_suppression_reason: Option<String>,
    #[serde(default)]
    duplicate_secondary_records: Vec<CommandCenterDuplicateRecord>,
    #[serde(default)]
    customer_priority_override_state: String,
    #[serde(default)]
    customer_priority_override_id: Option<String>,
    #[serde(default)]
    customer_priority_override_owner: Option<String>,
    #[serde(default)]
    customer_priority_override_expires_at: Option<String>,
    #[serde(default)]
    customer_priority_override_redaction_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct CommandCenterDuplicateRecord {
    item_id: String,
    module: String,
    label: String,
    record_id: String,
    title: String,
    source_route: String,
    status: String,
    assigned_owner: String,
    sla_risk: String,
    blocking_state: String,
    next_action: String,
}

fn default_duplicate_group_count() -> usize {
    1
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct OperationsPreferences {
    sort: String,
    #[serde(default)]
    default_view_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct OperationsSavedViewsResponse {
    route: String,
    #[serde(default)]
    default_views: Vec<OperationsSavedView>,
    #[serde(default)]
    custom_views: Vec<OperationsSavedView>,
    reset_route: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct OperationsSavedView {
    view_id: String,
    role: String,
    label: String,
    scope: String,
    module: String,
    filters: serde_json::Value,
    sort: String,
    #[serde(default)]
    columns: Vec<String>,
    density: String,
    inspector_state: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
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

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct OperationsSavedViewMutationResponse {
    route: String,
    view: OperationsSavedView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct OperationsSavedViewDeleteResponse {
    route: String,
    view_id: String,
    deleted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterSavedViewSelection {
    sort: String,
    queue: String,
    module: Option<String>,
    ownership_filters: OperationsOwnershipFilters,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterSavedViewToolbarState {
    active_label: String,
    reset_enabled: bool,
    save_enabled: bool,
    update_enabled: bool,
    delete_enabled: bool,
    reset_label: &'static str,
    save_label: &'static str,
    update_label: &'static str,
    delete_label: &'static str,
}

#[derive(Clone, Debug, Deserialize)]
struct OperationsSessionResponse {
    authenticated: bool,
    user: Option<OperationsSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct OperationsSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct OperationsExportRequest {
    dataset: String,
    format: String,
    filters: serde_json::Value,
    selected_record_ids: Vec<String>,
    limit: Option<i64>,
    reason: String,
}

#[derive(Clone, Debug, Deserialize)]
struct OperationsExportResponse {
    download_url: String,
    filename: String,
    content_type: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterAssignOwnerRequest {
    owner: String,
    reason: String,
    expected_owner: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterAssignOwnerResponse {
    item_id: String,
    record_id: String,
    module: String,
    previous_owner: String,
    assigned_owner: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterMarkReviewedRequest {
    reason: String,
    expected_source_hash: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterMarkReviewedResponse {
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    review_state: String,
    reviewed_by: String,
    reviewed_at: String,
    reason: String,
    source_hash: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterEscalationRequest {
    manager_queue: String,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterEscalationResponse {
    item_id: String,
    record_id: String,
    module: String,
    escalation_state: String,
    escalation_owner: Option<String>,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterSnoozeRequest {
    snoozed_until: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterSnoozeResponse {
    item_id: String,
    record_id: String,
    module: String,
    snooze_state: String,
    snoozed_by: String,
    snoozed_until: String,
    reason: String,
    manager_visible: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterRequestUpdateRequest {
    channel: String,
    requested_party: String,
    due_time: String,
    message_template: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterRequestUpdateResponse {
    item_id: String,
    record_id: String,
    module: String,
    update_request_state: String,
    requested_party: String,
    channel: String,
    due_time: String,
    message_template: String,
    requested_by: String,
    requested_at: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterResolveExceptionRequest {
    reason: String,
    resolution_note: String,
    evidence_link: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterResolveExceptionResponse {
    item_id: String,
    record_id: String,
    module: String,
    resolution_state: String,
    resolved_by: String,
    resolved_at: String,
    reason: String,
    resolution_note: String,
    evidence_link: Option<String>,
    status: String,
    blocking_state: String,
    blocked_state: String,
    next_action: String,
    activity_recorded: bool,
    source_module_synced: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterRetryHandoffRequest {
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterRetryHandoffResponse {
    item_id: String,
    record_id: String,
    module: String,
    retry_state: String,
    retry_eligible: bool,
    skipped_reason: Option<String>,
    blocked_reason: Option<String>,
    retry_requested_by: String,
    retry_requested_at: String,
    retry_locked_until: Option<String>,
    status: String,
    next_action: String,
    activity_recorded: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterExceptionHandoffRequest {
    from_owner: String,
    to_owner: String,
    reason: String,
    due_time: String,
    current_blocker_state: String,
    next_action: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterExceptionHandoffDecisionRequest {
    decision: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterExceptionHandoffResponse {
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    handoff_id: String,
    handoff_state: String,
    from_owner: String,
    to_owner: String,
    reason: String,
    due_time: String,
    current_blocker_state: String,
    next_action: String,
    created_by: String,
    created_at: String,
    activity_recorded: bool,
    duplicate_prevention_key: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterExceptionHandoffDecisionResponse {
    item_id: String,
    record_id: String,
    module: String,
    handoff_id: String,
    handoff_state: String,
    decision: String,
    reason: String,
    decided_by: String,
    decided_at: String,
    assigned_owner: String,
    next_action: String,
    activity_recorded: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterInternalComment {
    id: String,
    item_id: String,
    module: String,
    record_id: String,
    source_route: String,
    body: String,
    comment_state: String,
    created_by: String,
    created_at: String,
    correlation_id: Option<String>,
    redaction_state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterInternalCommentsResponse {
    item_id: String,
    record_id: String,
    module: String,
    comments: Vec<CommandCenterInternalComment>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterInternalCommentRequest {
    body: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterInternalCommentMutationResponse {
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    comment: CommandCenterInternalComment,
    activity_recorded: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterCreateLinkedTaskRequest {
    reason: String,
    owner: Option<String>,
    due_time: Option<String>,
    severity: Option<String>,
    next_action: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterSeverityPolicyRequest {
    customer: Option<String>,
    module: Option<String>,
    sla_type: Option<String>,
    revenue_priority: Option<String>,
    blocker_type: Option<String>,
    source_route: Option<String>,
    escalation_rule: Option<String>,
    severity: String,
    priority_boost: i32,
    effective_at: String,
    owner: String,
    reason: String,
    rollback_note: String,
    active: Option<bool>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterIncidentModeRequest {
    incident_state: String,
    affected_modules: Vec<String>,
    severity: String,
    summary: String,
    operator_guidance: String,
    runbook_url: String,
    owner: String,
    reason: String,
    next_update_at: String,
    active: Option<bool>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterCustomerPriorityOverrideRequest {
    item_id: Option<String>,
    customer: String,
    priority: String,
    expires_at: String,
    owner: String,
    reason: String,
    audit_reference: String,
    active: Option<bool>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterShiftCloseoutRequest {
    closeout_notes: String,
    next_shift_owner: String,
    unresolved_risk_accepted: bool,
    manager_signoff: bool,
    closeout_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterCreateLinkedTaskResponse {
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    task_id: String,
    task_route: String,
    task_state: String,
    task_owner: String,
    due_time: Option<String>,
    severity: String,
    next_action: String,
    reason: String,
    created_by: String,
    created_at: String,
    activity_recorded: bool,
    duplicate_prevention_key: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CommandCenterSelectedActivityResponse {
    item_id: String,
    record_id: String,
    module: String,
    activity: Vec<CommandCenterActivityEvent>,
    next_cursor: Option<i64>,
    next_page_path: Option<String>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CommandCenterActivityEvent {
    module: String,
    event_type: String,
    actor: String,
    route: String,
    source_route: String,
    record_type: String,
    record_id: String,
    title: String,
    message: String,
    occurred_at: String,
    redaction_state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CommandCenterSelectedAuditResponse {
    item_id: String,
    record_id: String,
    module: String,
    audit: Vec<CommandCenterAuditEvent>,
    next_cursor: Option<i64>,
    next_page_path: Option<String>,
    export_route: Option<String>,
    export_permitted: bool,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CommandCenterAuditEvent {
    actor: String,
    operation: String,
    route: String,
    record_type: String,
    record_id: String,
    old_values: serde_json::Value,
    new_values: serde_json::Value,
    reason: Option<String>,
    correlation_id: Option<String>,
    occurred_at: String,
    redaction_state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterRelatedRecordsResponse {
    item_id: String,
    record_id: String,
    module: String,
    related_records: Vec<CommandCenterRelatedRecord>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterRelatedRecord {
    group: String,
    record_type: String,
    record_id: String,
    label: String,
    browser_route: String,
    source: String,
    visibility: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterPermittedActionsResponse {
    item_id: String,
    record_id: String,
    module: String,
    actions: Vec<CommandCenterPermittedAction>,
    stale_selection: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterPermittedAction {
    action_key: String,
    label: String,
    state: String,
    method: String,
    route: String,
    route_kind: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterSourceSummaryResponse {
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    title: String,
    status: String,
    owner: String,
    due_time: Option<String>,
    severity: String,
    next_action: String,
    customer: Option<String>,
    carrier: Option<String>,
    linked_task_id: Option<String>,
    linked_task_route: Option<String>,
    redaction_state: String,
    stale_selection: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct CommandCenterSelectedHydration {
    item_id: String,
    source_summary: Option<CommandCenterSourceSummaryResponse>,
    related_records: Vec<CommandCenterRelatedRecord>,
    permitted_actions: Vec<CommandCenterPermittedAction>,
    activity: Vec<CommandCenterActivityEvent>,
    activity_next_page_path: Option<String>,
    audit: Vec<CommandCenterAuditEvent>,
    audit_next_page_path: Option<String>,
    audit_export_route: Option<String>,
    audit_export_permitted: bool,
    internal_comments: Vec<CommandCenterInternalComment>,
    internal_comments_redaction_state: String,
    partial_failure: bool,
    stale_selection: bool,
    redaction_state: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OperationsExportState {
    Idle,
    Pending,
    Ready,
    Failed,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationsExportControlState {
    dataset: &'static str,
    label: &'static str,
    state: OperationsExportState,
    download_url: Option<String>,
    filename: Option<String>,
    content_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OperationsWorkflowState {
    Idle,
    Pending,
    Ready,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationsWorkflowControlState {
    id: &'static str,
    label: &'static str,
    route: &'static str,
    mutation_route: Option<&'static str>,
    family: &'static str,
    admin_only: bool,
    mutation_only: bool,
    state: OperationsWorkflowState,
    summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperatorActionFeedback {
    state: &'static str,
    message: &'static str,
    retry_available: bool,
    blocked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CommandCenterBulkSelection {
    scope: String,
    filter_signature: String,
    selected_ids: BTreeSet<String>,
    skipped_count: usize,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterBulkReviewRequest {
    action: String,
    record_ids: Vec<String>,
    confirm: bool,
    reason: Option<String>,
    idempotency_key: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterBulkReviewResponse {
    route: String,
    action: String,
    confirmed: bool,
    reason: Option<String>,
    idempotency_key: String,
    audit_envelope_id: String,
    affected_count: i32,
    skipped_count: i32,
    blocked_count: i32,
    per_record_results: Vec<CommandCenterBulkReviewRecordResult>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterBulkReviewRecordResult {
    record_id: String,
    record_type: String,
    state: String,
    reason: String,
    next_action: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterBulkReviewModal {
    action: String,
    record_ids: Vec<String>,
    scope: String,
    skipped_count: usize,
    stale_ids: Vec<String>,
    reason: String,
    confirm: bool,
    idempotency_key: String,
    pending: bool,
    executing: bool,
    response: Option<CommandCenterBulkReviewResponse>,
    execution: Option<CommandCenterBulkExecutionSummary>,
    error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterBulkExecutionResult {
    record_id: String,
    action: String,
    state: String,
    reason: String,
    retryable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CommandCenterBulkExecutionSummary {
    succeeded_count: usize,
    skipped_count: usize,
    blocked_count: usize,
    failed_count: usize,
    stale_count: usize,
    results: Vec<CommandCenterBulkExecutionResult>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterRefreshSelection {
    selected: Option<CommandCenterItem>,
    cleared_reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CommandCenterAutoRefreshDecision {
    should_refresh: bool,
    pause_reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OperationsStandardState {
    kind: &'static str,
    label: &'static str,
    detail: &'static str,
    next_step: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct OperationsOwnershipFilters {
    search_text: String,
    owner: String,
    responsible_role: String,
    severity: String,
    due_window: String,
    blocker_state: String,
    assignment_state: String,
    assignment_source: String,
    customer_priority: String,
    blocked_state: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CommandCenterSlaPriorityItem {
    key: &'static str,
    label: &'static str,
    count: usize,
    route_filter: &'static str,
    degraded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CommandCenterOperationalMetric {
    key: &'static str,
    label: &'static str,
    count: usize,
    queue_filter: &'static str,
    sort: &'static str,
    degraded: bool,
    restricted_detail_redacted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterManagerWorkloadItem {
    owner: String,
    label: String,
    total: usize,
    unassigned: usize,
    blocked: usize,
    exceptions: usize,
    high_value: usize,
    customer_priority: usize,
    restricted_detail_redacted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterBlockerAgingSignal {
    age_minutes: Option<i64>,
    threshold_minutes: i64,
    aged: bool,
    escalation_owner: String,
    next_safe_action: String,
    stale_data: bool,
    label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CommandCenterKeyboardRowDecision {
    Ignore,
    MoveTo { row_id: String, focus_row: bool },
    Select { row_id: String, focus_row: bool },
    ClearSelection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommandCenterKeyboardShortcutAction {
    Refresh,
    OpenView,
    AssignOwner,
    Escalate,
    ClearSelection,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterKeyboardShortcutContext {
    selected: bool,
    can_assign_owner: bool,
    can_escalate: bool,
    refresh_pending: bool,
    editing: bool,
    modal_open: bool,
    form_active: bool,
    export_active: bool,
    bulk_review_active: bool,
}

#[component]
pub fn OperationsPage() -> impl IntoView {
    let navigate = use_navigate();
    let data = create_rw_signal(None::<CommandCenterResponse>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let sort = create_rw_signal(DEFAULT_SORT.to_string());
    let active_queue = create_rw_signal(COMMAND_CENTER_DEFAULT_QUEUE.to_string());
    let active_module = create_rw_signal(None::<String>);
    let selected_item = create_rw_signal(None::<CommandCenterItem>);
    let selected_hydration = create_rw_signal(None::<CommandCenterSelectedHydration>);
    let bulk_selection = create_rw_signal(CommandCenterBulkSelection::default());
    let bulk_review_modal = create_rw_signal(None::<CommandCenterBulkReviewModal>);
    let ownership_filters = create_rw_signal(OperationsOwnershipFilters::default());
    let refresh_version = create_rw_signal(0_u32);
    let refresh_trigger = create_rw_signal("initial".to_string());
    let refresh_pending = create_rw_signal(false);
    let auto_refresh_enabled = create_rw_signal(false);
    let auto_refresh_pause_reason = create_rw_signal(None::<&'static str>);
    let auto_refresh_editing = create_rw_signal(false);
    let auto_refresh_keyboard_navigation = create_rw_signal(false);
    let auto_refresh_interval = Rc::new(RefCell::new(None::<Interval>));
    let preferences_pending = create_rw_signal(false);
    let can_export_operations = create_rw_signal(false);
    let export_states = create_rw_signal(operations_export_initial_states());
    let operations_permissions = create_rw_signal(Vec::<String>::new());
    let workflow_states = create_rw_signal(operations_workflow_initial_states());
    let operator_feedback = create_rw_signal(None::<OperatorActionFeedback>);
    let saved_views = create_rw_signal(Vec::<OperationsSavedView>::new());
    let active_saved_view_id = create_rw_signal(Some(command_center_default_saved_view_id()));
    let saved_views_loaded = create_rw_signal(false);
    let saved_view_applied = create_rw_signal(None::<String>);
    let command_center_navigate = navigate.clone();
    let preferences_navigate = navigate.clone();
    let saved_views_navigate = navigate.clone();
    let session_navigate = navigate.clone();

    create_effect(move |_| {
        let has_existing_data = data.get_untracked().is_some();
        let active_sort = sort.get();
        let active_queue = active_queue.get();
        let active_module = active_module.get();
        let ownership_filters = ownership_filters.get();
        let filter_signature = command_center_filter_signature(
            &active_sort,
            &active_queue,
            active_module.as_deref(),
            &ownership_filters,
        );
        let _refresh_version = refresh_version.get();
        let refresh_trigger_value = refresh_trigger.get_untracked();
        let refresh_started_by_operator = refresh_trigger_value == "manual";
        let refresh_started_by_auto = refresh_trigger_value == "auto";
        if command_center_refresh_should_show_loading(
            refresh_started_by_operator || refresh_started_by_auto,
            has_existing_data,
        ) {
            loading.set(true);
        }
        error.set(None);
        spawn_local(async move {
            match Request::get(&command_center_route(
                &active_sort,
                &active_queue,
                active_module.as_deref(),
                &ownership_filters,
                None,
            ))
            .send()
            .await
            {
                Ok(response) if response.ok() => {
                    match response.json::<CommandCenterResponse>().await {
                        Ok(payload) => {
                            let selected_snapshot = selected_item.try_get_untracked().flatten();
                            let refreshed_selection = command_center_refresh_selected_item(
                                selected_snapshot.as_ref(),
                                &payload.queue,
                            );
                            let refreshed_selected = refreshed_selection.selected;
                            let cleared_reason = refreshed_selection.cleared_reason;
                            let _ = bulk_selection.try_update(|selection| {
                                *selection = command_center_reconcile_bulk_selection(
                                    selection,
                                    &payload.queue,
                                    &filter_signature,
                                );
                            });
                            let _ = data.try_set(Some(payload));
                            let _ = selected_item.try_set(refreshed_selected);
                            if let Some(reason) = cleared_reason {
                                let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                    "blocked", reason, false, true,
                                )));
                            }
                            if refresh_started_by_operator {
                                if cleared_reason.is_none() {
                                    let _ =
                                        operator_feedback.try_set(Some(operator_action_feedback(
                                            "saved",
                                            "Command center refreshed",
                                            false,
                                            false,
                                        )));
                                }
                            }
                            if refresh_started_by_auto {
                                let _ = auto_refresh_pause_reason.try_set(None);
                            }
                        }
                        Err(_) => {
                            if command_center_refresh_should_replace_error_state(has_existing_data)
                            {
                                let _ =
                                    error.try_set(Some("Command center unavailable".to_string()));
                            }
                            if refresh_started_by_operator {
                                let _ = operator_feedback.try_set(Some(
                                    command_center_refresh_error_feedback("response_failed"),
                                ));
                            }
                            if refresh_started_by_auto {
                                let _ = auto_refresh_pause_reason
                                    .try_set(Some("Last auto-refresh failed."));
                            }
                        }
                    }
                }
                Ok(response) => {
                    if command_center_refresh_should_replace_error_state(has_existing_data) {
                        let _ = error.try_set(Some(
                            operations_command_center_error_message(response.status()).to_string(),
                        ));
                    }
                    if refresh_started_by_operator {
                        let _ = operator_feedback
                            .try_set(Some(command_center_refresh_error_feedback("request_failed")));
                    }
                    if refresh_started_by_auto {
                        let _ = auto_refresh_pause_reason
                            .try_set(Some("Last auto-refresh failed."));
                    }
                }
                Err(_) => {
                    if command_center_refresh_should_replace_error_state(has_existing_data) {
                        let _ = error.try_set(Some("Command center unavailable".to_string()));
                    }
                    if refresh_started_by_operator {
                        let _ = operator_feedback.try_set(Some(
                            command_center_refresh_error_feedback("request_failed"),
                        ));
                    }
                    if refresh_started_by_auto {
                        let _ =
                            auto_refresh_pause_reason.try_set(Some("Last auto-refresh failed."));
                    }
                }
            }
            if command_center_refresh_should_show_loading(
                refresh_started_by_operator || refresh_started_by_auto,
                has_existing_data,
            ) {
                let _ = loading.try_set(false);
            }
            if refresh_started_by_operator || refresh_started_by_auto {
                let _ = refresh_pending.try_set(false);
                let _ = refresh_trigger.try_set("idle".to_string());
            }
        });
    });

    let auto_refresh_interval_for_effect = auto_refresh_interval.clone();
    let auto_refresh_interval_for_cleanup = auto_refresh_interval.clone();
    on_cleanup(move || {
        if let Some(handle) = auto_refresh_interval_for_cleanup.borrow_mut().take() {
            handle.cancel();
        }
    });
    create_effect(move |_| {
        if auto_refresh_enabled.get() {
            if let Some(handle) = auto_refresh_interval_for_effect.borrow_mut().take() {
                handle.cancel();
            }
            let handle = Interval::new(command_center_auto_refresh_interval_ms(), move || {
                let decision = command_center_auto_refresh_decision(
                    auto_refresh_enabled.try_get_untracked().unwrap_or(false),
                    refresh_pending.try_get_untracked().unwrap_or(false),
                    auto_refresh_editing.try_get_untracked().unwrap_or(false),
                    bulk_review_modal.try_get_untracked().flatten().is_some(),
                    auto_refresh_keyboard_navigation
                        .try_get_untracked()
                        .unwrap_or(false),
                );
                let _ = auto_refresh_pause_reason.try_set(decision.pause_reason);
                if decision.should_refresh {
                    let _ = refresh_trigger.try_set("auto".to_string());
                    let _ = refresh_pending.try_set(true);
                    let _ =
                        refresh_version.try_update(|version| *version = version.saturating_add(1));
                }
            });
            *auto_refresh_interval_for_effect.borrow_mut() = Some(handle);
        } else {
            if let Some(handle) = auto_refresh_interval_for_effect.borrow_mut().take() {
                handle.cancel();
            }
            let _ = auto_refresh_pause_reason.try_set(None);
        }
    });

    create_effect(move |_| {
        if !auto_refresh_enabled.get() {
            return;
        }
        if bulk_review_modal.get().is_some() {
            auto_refresh_pause_reason.set(Some("Paused during bulk review."));
        } else if auto_refresh_pause_reason.get_untracked() == Some("Paused during bulk review.") {
            auto_refresh_pause_reason.set(None);
        }
    });

    create_effect(move |_| {
        let auth_navigate = preferences_navigate.clone();
        spawn_local(async move {
            match Request::get(OPERATIONS_PREFERENCES_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(preferences) = response.json::<OperationsPreferences>().await {
                        let _ = sort.try_set(operations_sort_token(&preferences.sort).to_string());
                        let _ = active_saved_view_id.try_set(Some(
                            preferences
                                .default_view_id
                                .unwrap_or_else(command_center_default_saved_view_id),
                        ));
                    }
                }
                Ok(response) if matches!(response.status(), 401 | 403) => {
                    auth_navigate("/login", Default::default());
                }
                _ => {}
            }
        });
    });

    create_effect(move |_| {
        let auth_navigate = saved_views_navigate.clone();
        spawn_local(async move {
            match Request::get(OPERATIONS_SAVED_VIEWS_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(response) = response.json::<OperationsSavedViewsResponse>().await {
                        let _ =
                            saved_views.try_set(command_center_saved_views_from_response(response));
                        let _ = saved_views_loaded.try_set(true);
                    }
                }
                Ok(response) if matches!(response.status(), 401 | 403) => {
                    auth_navigate("/login", Default::default());
                }
                _ => {
                    let _ = saved_views.try_set(Vec::new());
                    let _ = saved_views_loaded.try_set(true);
                }
            }
        });
    });

    create_effect(move |_| {
        if !saved_views_loaded.get() {
            return;
        }
        let Some(view_id) = active_saved_view_id.get() else {
            return;
        };
        if saved_view_applied.get().as_deref() == Some(view_id.as_str()) {
            return;
        }
        let Some(view) = saved_views
            .get()
            .into_iter()
            .find(|view| view.view_id == view_id)
        else {
            return;
        };
        let selection = command_center_saved_view_selection(&view);
        sort.set(selection.sort);
        active_queue.set(selection.queue);
        active_module.set(selection.module);
        ownership_filters.set(selection.ownership_filters);
        saved_view_applied.set(Some(view_id));
    });

    create_effect(move |_| {
        let auth_navigate = session_navigate.clone();
        spawn_local(async move {
            match Request::get(OPERATIONS_SESSION_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(session) = response.json::<OperationsSessionResponse>().await {
                        if !session.authenticated {
                            auth_navigate("/login", Default::default());
                            return;
                        }
                        let permissions = session
                            .user
                            .map(|user| user.permissions)
                            .unwrap_or_default();
                        let _ = operations_permissions.try_set(permissions.clone());
                        let _ = can_export_operations
                            .try_set(operations_permissions_allow_export(&permissions));
                    }
                }
                Ok(response) if matches!(response.status(), 401 | 403) => {
                    auth_navigate("/login", Default::default());
                }
                _ => {
                    let _ = operations_permissions.try_set(Vec::new());
                    let _ = can_export_operations.try_set(false);
                }
            }
        });
    });

    create_effect(move |_| {
        let selected = selected_item.get();
        let Some(item) = selected else {
            selected_hydration.set(None);
            return;
        };
        let item_id = item.id.clone();
        selected_hydration.set(Some(CommandCenterSelectedHydration {
            item_id: item_id.clone(),
            redaction_state: "visible".to_string(),
            ..CommandCenterSelectedHydration::default()
        }));
        spawn_local(async move {
            let hydration = fetch_command_center_selected_hydration(&item_id).await;
            let _ = selected_hydration.try_update(|current| {
                if current
                    .as_ref()
                    .is_some_and(|active| active.item_id == hydration.item_id)
                {
                    *current = Some(hydration);
                }
            });
        });
    });

    view! {
        <section
            class="feature-page operations-visual-contract operations-command-center-cockpit enterprise-route-shell"
            on:focusin=move |event| {
                if command_center_focus_event_is_editing(&event) {
                    auto_refresh_editing.set(true);
                    auto_refresh_pause_reason.set(Some("Paused while editing."));
                }
            }
            on:focusout=move |event| {
                if command_center_focus_event_is_editing(&event) {
                    auto_refresh_editing.set(false);
                    if auto_refresh_pause_reason.get_untracked() == Some("Paused while editing.") {
                        auto_refresh_pause_reason.set(None);
                    }
                }
            }
            on:keydown=move |event| {
                let editing = command_center_keyboard_event_is_editing(&event);
                let form_active = command_center_form_target_active(&event);
                let shortcut_context = CommandCenterKeyboardShortcutContext {
                    selected: selected_item.get_untracked().is_some(),
                    can_assign_owner: operations_permissions_allow_owner_assignment(
                        &operations_permissions.get_untracked(),
                    ),
                    can_escalate: operations_permissions_allow_escalation(
                        &operations_permissions.get_untracked(),
                    ),
                    refresh_pending: refresh_pending.get_untracked(),
                    editing,
                    modal_open: bulk_review_modal.get_untracked().is_some(),
                    form_active,
                    export_active: export_states
                        .get_untracked()
                        .iter()
                        .any(|state| state.state == OperationsExportState::Pending),
                    bulk_review_active: bulk_review_modal.get_untracked().is_some(),
                };
                if let Some(action) =
                    command_center_keyboard_shortcut_action(&event.key(), &shortcut_context)
                {
                    event.prevent_default();
                    match action {
                        CommandCenterKeyboardShortcutAction::Refresh => {
                            operator_feedback.set(Some(operator_action_feedback(
                                "clicked",
                                "Refresh requested.",
                                false,
                                false,
                            )));
                            refresh_trigger.set("manual".to_string());
                            refresh_pending.set(true);
                            refresh_version.update(|version| *version = version.saturating_add(1));
                        }
                        CommandCenterKeyboardShortcutAction::OpenView => {
                            if let Some(item) = selected_item.get_untracked() {
                                navigate(&item.source_route, Default::default());
                            }
                        }
                        CommandCenterKeyboardShortcutAction::AssignOwner => {
                            command_center_focus_first_control(
                                ".command-center-owner-assignment input",
                            );
                        }
                        CommandCenterKeyboardShortcutAction::Escalate => {
                            command_center_focus_first_control(
                                ".command-center-escalation-action input, .command-center-escalation-action select",
                            );
                        }
                        CommandCenterKeyboardShortcutAction::ClearSelection => {
                            selected_item.set(None);
                        }
                    }
                }
                if command_center_keyboard_navigation_key(&event.key()) && !editing {
                    auto_refresh_keyboard_navigation.set(true);
                    auto_refresh_pause_reason.set(Some("Paused during keyboard navigation."));
                }
            }
            on:keyup=move |event| {
                if command_center_keyboard_navigation_key(&event.key())
                    && !command_center_keyboard_event_is_editing(&event)
                {
                    auto_refresh_keyboard_navigation.set(false);
                    if auto_refresh_pause_reason.get_untracked()
                        == Some("Paused during keyboard navigation.")
                    {
                        auto_refresh_pause_reason.set(None);
                    }
                }
            }
        >
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Command Center"</h1>
                </div>
                <div class="command-center-refresh-controls">
                    <button
                        class="primary-action operator-action-button"
                        type="button"
                        aria-label=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::Refresh)
                        title=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::Refresh)
                        data-action-state=move || operator_action_state(refresh_pending.get(), operator_feedback.get())
                        aria-busy=move || operator_action_busy_label(refresh_pending.get())
                        disabled=move || refresh_pending.get()
                        on:click=move |_| {
                            if !command_center_refresh_should_start(refresh_pending.get_untracked()) {
                                operator_feedback.set(Some(operator_action_feedback(
                                    "blocked",
                                    "Refresh already in progress.",
                                    false,
                                    true,
                                )));
                                return;
                            }
                            operator_feedback.set(Some(operator_action_feedback(
                                "clicked",
                                "Refresh requested.",
                                false,
                                false,
                            )));
                            refresh_trigger.set("manual".to_string());
                            refresh_pending.set(true);
                            operator_feedback.set(Some(operator_action_feedback(
                                "pending",
                                "Refreshing command center.",
                                false,
                                false,
                            )));
                            refresh_version.update(|version| *version = version.saturating_add(1));
                        }
                    >
                        {move || if refresh_pending.get() { "Refreshing" } else { "Refresh" }}
                    </button>
                    <button
                        class="secondary-action operator-action-button"
                        type="button"
                        data-action-state=move || if auto_refresh_enabled.get() { "saved" } else { "idle" }
                        aria-pressed=move || auto_refresh_enabled.get()
                        on:click=move |_| {
                            auto_refresh_enabled.update(|enabled| *enabled = !*enabled);
                            let enabled = auto_refresh_enabled.get_untracked();
                            operator_feedback.set(Some(operator_action_feedback(
                                if enabled { "saved" } else { "clicked" },
                                if enabled { "Auto-refresh enabled." } else { "Auto-refresh disabled." },
                                false,
                                false,
                            )));
                        }
                    >
                        {move || if auto_refresh_enabled.get() { "Auto on" } else { "Auto off" }}
                    </button>
                    <span
                        class="command-center-auto-refresh-status"
                        data-state=move || {
                            let freshness = data.get().map(|payload| payload.freshness);
                            command_center_auto_refresh_status_state(
                                auto_refresh_enabled.get(),
                                auto_refresh_pause_reason.get(),
                                freshness.as_ref(),
                            )
                        }
                    >
                        {move || {
                            let freshness = data.get().map(|payload| payload.freshness);
                            command_center_auto_refresh_status_text(
                                auto_refresh_enabled.get(),
                                auto_refresh_pause_reason.get(),
                                freshness.as_ref(),
                            )
                        }}
                    </span>
                </div>
            </header>
            <div class="operator-action-feedback-stack" aria-live="polite">
                {move || operator_feedback.get().map(operator_action_feedback_view)}
            </div>

            <div class="operations-cockpit-secondary-row">
                <details class="operations-secondary-surface enterprise-support-details">
                    <summary>"Export"</summary>
                    <section class="operations-export-controls" aria-label="Operations exports">
                        {move || export_states.get().into_iter().map(|control| {
                            operations_export_control_view(
                                control,
                                can_export_operations,
                                export_states,
                                operator_feedback,
                                sort,
                                active_queue,
                                active_module,
                                ownership_filters,
                                data,
                            )
                        }).collect_view()}
                    </section>
                </details>

                <details class="operations-secondary-surface enterprise-support-details">
                    <summary>"More"</summary>
                    <section class="operations-workflow-surface" aria-label="Operations workflows">
                        {move || workflow_states.get().into_iter().filter_map(|control| {
                            operations_workflow_control_view(
                                control,
                                operations_permissions,
                                workflow_states,
                                operator_feedback,
                            )
                        }).collect_view()}
                    </section>
                </details>
            </div>

            <section class="operations-kpi-strip enterprise-status-strip" aria-label="Operations module summary">
                {move || data.get().map(|payload| payload.modules.into_iter().map(|module| module_card(module, active_module)).collect_view()).unwrap_or_else(|| view! {
                    <div class="operations-module-kpi operations-module-card operations-module-card-static operations-state-loading">
                        <span>"Operations"</span>
                        <strong>{if loading.get() { "Loading" } else { "Unavailable" }}</strong>
                    </div>
                }.into_view())}
            </section>

            <section class="feature-layout operations-layout-stable operations-cockpit-main">
                <section class="work-area operations-work-area">
                    <nav class="queue-tabs operations-queue-tabs enterprise-saved-view-tabs" aria-label="Operations queues">
                        {move || operations_queue_tabs_for_permissions(&operations_permissions.get()).into_iter().map(|tab| {
                            let token = tab.token.to_string();
                            let token_for_active = token.clone();
                            let token_for_pressed = token.clone();
                            let token_for_click = token.clone();
                            let label = tab.label;
                            let sort_token = tab.sort_token.map(str::to_string);
                            view! {
                            <button
                                type="button"
                                class:active=move || active_queue.get() == token_for_active
                                aria-pressed=move || active_queue.get() == token_for_pressed
                                on:click=move |_| {
                                    active_queue.set(token_for_click.clone());
                                    if let Some(sort_token) = sort_token.clone() {
                                        sort.set(sort_token);
                                    }
                                }
                            >
                                {label}
                            </button>
                            }
                        }).collect_view()}
                    </nav>
                    {move || {
                        if active_queue.get() == "manager"
                            && operations_permissions_allow_manager_lane(&operations_permissions.get())
                        {
                            data.get()
                                .map(|payload| {
                                    command_center_manager_workload_strip_view(
                                        command_center_manager_workload_summary(&payload.queue),
                                    )
                                    .into_view()
                                })
                                .unwrap_or_else(|| {
                                    command_center_manager_workload_strip_view(Vec::new()).into_view()
                                })
                        } else {
                            view! {}.into_view()
                        }
                    }}
                    {move || {
                        data.get()
                            .map(|payload| command_center_freshness_header_view(payload.freshness).into_view())
                            .unwrap_or_else(|| view! {
                                <section class="command-center-freshness-header command-center-freshness-loading" data-state="loading" aria-label="Command Center data freshness">
                                    <div>
                                        <span>"Data"</span>
                                        <strong>{if loading.get() { "Loading" } else { "Unavailable" }}</strong>
                                        <small>{if loading.get() { "Checking source freshness." } else { "Freshness unavailable." }}</small>
                                    </div>
                                </section>
                            }.into_view())
                    }}
                    {move || {
                        data.get()
                            .filter(|payload| payload.feature_degradation.overall_state == "incident")
                            .map(|payload| command_center_incident_mode_banner_view(payload.feature_degradation).into_view())
                            .unwrap_or_else(|| view! {}.into_view())
                    }}
                    {move || {
                        data.get()
                            .map(|payload| {
                                let freshness_state = command_center_freshness_status(&payload.freshness);
                                command_center_operational_metrics_view(
                                    command_center_operational_metrics(
                                        &payload.queue,
                                        Some(freshness_state),
                                        &operations_permissions.get(),
                                    ),
                                    active_queue,
                                    sort,
                                ).into_view()
                            })
                            .unwrap_or_else(|| view! {
                                <section class="command-center-operational-metrics command-center-operational-metrics-loading" aria-label="Command Center operational metrics">
                                    <button type="button" disabled=true><span>"Total open"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Blockers"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Overdue"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Unassigned"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Stale"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Failed handoffs"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Missing documents"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Billing holds"</span><strong>"-"</strong></button>
                                </section>
                            }.into_view())
                    }}
                    {move || {
                        data.get()
                            .map(|payload| {
                                let freshness_state = command_center_freshness_status(&payload.freshness);
                                command_center_sla_priority_strip_view(
                                    command_center_sla_priority_strip(&payload.queue, Some(freshness_state)),
                                    active_queue,
                                    sort,
                                ).into_view()
                            })
                            .unwrap_or_else(|| view! {
                                <section class="command-center-sla-strip command-center-sla-strip-loading" aria-label="Command Center SLA priorities">
                                    <button type="button" disabled=true><span>"Overdue"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Due soon"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Current"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Stale"</span><strong>"-"</strong></button>
                                    <button type="button" disabled=true><span>"Blocked"</span><strong>"-"</strong></button>
                                </section>
                            }.into_view())
                    }}
                    <div class="grid-header operations-command-grid-header">
                        <h2>"Unified Work Queue"</h2>
                        <div class="grid-tools enterprise-filter-bar">
                            <div class="command-center-saved-view-toolbar" aria-label="Command Center saved view controls">
                                <span class="command-center-saved-view-active">
                                    {move || {
                                        let active_id = active_saved_view_id.get();
                                        let active_view = saved_views
                                            .get()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref());
                                        command_center_saved_view_toolbar_state(
                                            active_view.as_ref(),
                                            &operations_permissions.get(),
                                            preferences_pending.get(),
                                            saved_views_loaded.get(),
                                        )
                                        .active_label
                                    }}
                                </span>
                                <select
                                    aria-label="Command Center saved view"
                                    title="Command Center saved view"
                                    prop:value=move || active_saved_view_id.get().unwrap_or_else(command_center_default_saved_view_id)
                                    disabled=move || preferences_pending.get() || !saved_views_loaded.get()
                                    on:change=move |event| {
                                        let selected_view_id = event_target_value(&event);
                                        if preferences_pending.get_untracked() {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "blocked",
                                                "Saved view preference is already saving.",
                                                false,
                                                true,
                                            )));
                                            return;
                                        }
                                        let Some(view) = saved_views
                                            .get_untracked()
                                            .into_iter()
                                            .find(|view| view.view_id == selected_view_id)
                                        else {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                "Saved view not available.",
                                                true,
                                                false,
                                            )));
                                            return;
                                        };
                                        let selection = command_center_saved_view_selection(&view);
                                        active_saved_view_id.set(Some(selected_view_id.clone()));
                                        saved_view_applied.set(Some(selected_view_id.clone()));
                                        sort.set(selection.sort.clone());
                                        active_queue.set(selection.queue);
                                        active_module.set(selection.module);
                                        ownership_filters.set(selection.ownership_filters);
                                        preferences_pending.set(true);
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "pending",
                                            "Saving saved view preference.",
                                            false,
                                            false,
                                        )));
                                        spawn_local(async move {
                                            let payload = OperationsPreferences {
                                                sort: selection.sort,
                                                default_view_id: Some(selected_view_id),
                                            };
                                            if let Ok(request) = Request::put(OPERATIONS_PREFERENCES_ROUTE).json(&payload) {
                                                match request.send().await {
                                                    Ok(response) if response.ok() => {
                                                        let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                            "saved",
                                                            "Saved view preference saved.",
                                                            false,
                                                            false,
                                                        )));
                                                    }
                                                    _ => {
                                                        let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                            "failed",
                                                            "Saved view preference not saved. Retry available.",
                                                            true,
                                                            false,
                                                        )));
                                                    }
                                                }
                                            } else {
                                                let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                    "retry",
                                                    "Saved view preference not saved. Retry available.",
                                                    true,
                                                    false,
                                                )));
                                            }
                                            let _ = preferences_pending.try_set(false);
                                        });
                                    }
                                >
                                    {move || saved_views.get().into_iter().map(|view| {
                                        let label = command_center_saved_view_display_label(&view);
                                        view! {
                                            <option value=view.view_id>{label}</option>
                                        }
                                    }).collect_view()}
                                </select>
                                <button
                                    type="button"
                                    aria-label="Reset Command Center saved view"
                                    title="Reset saved view"
                                    disabled=move || {
                                        let active_id = active_saved_view_id.get();
                                        let active_view = saved_views
                                            .get()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref());
                                        !command_center_saved_view_toolbar_state(
                                            active_view.as_ref(),
                                            &operations_permissions.get(),
                                            preferences_pending.get(),
                                            saved_views_loaded.get(),
                                        ).reset_enabled
                                    }
                                    on:click=move |_| {
                                        let default_id = command_center_default_saved_view_id();
                                        let Some(view) = saved_views
                                            .get_untracked()
                                            .into_iter()
                                            .find(|view| view.view_id == default_id)
                                        else {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                "Default saved view not available.",
                                                true,
                                                false,
                                            )));
                                            return;
                                        };
                                        let selection = command_center_saved_view_selection(&view);
                                        active_saved_view_id.set(Some(default_id.clone()));
                                        saved_view_applied.set(Some(default_id.clone()));
                                        sort.set(selection.sort.clone());
                                        active_queue.set(selection.queue);
                                        active_module.set(selection.module);
                                        ownership_filters.set(selection.ownership_filters);
                                        preferences_pending.set(true);
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "pending",
                                            "Resetting saved view.",
                                            false,
                                            false,
                                        )));
                                        spawn_local(async move {
                                            let payload = OperationsPreferences {
                                                sort: selection.sort,
                                                default_view_id: Some(default_id),
                                            };
                                            if let Ok(request) = Request::put(OPERATIONS_PREFERENCES_ROUTE).json(&payload) {
                                                match request.send().await {
                                                    Ok(response) if response.ok() => {
                                                        let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                            "saved",
                                                            "Saved view reset.",
                                                            false,
                                                            false,
                                                        )));
                                                    }
                                                    _ => {
                                                        let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                            "failed",
                                                            "Saved view reset failed. Retry available.",
                                                            true,
                                                            false,
                                                        )));
                                                    }
                                                }
                                            }
                                            let _ = preferences_pending.try_set(false);
                                        });
                                    }
                                >
                                    "Reset"
                                </button>
                                <button
                                    type="button"
                                    aria-label="Save Command Center saved view"
                                    title="Save current view"
                                    disabled=move || {
                                        let active_id = active_saved_view_id.get();
                                        let active_view = saved_views
                                            .get()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref());
                                        !command_center_saved_view_toolbar_state(
                                            active_view.as_ref(),
                                            &operations_permissions.get(),
                                            preferences_pending.get(),
                                            saved_views_loaded.get(),
                                        ).save_enabled
                                    }
                                    on:click=move |_| {
                                        if preferences_pending.get_untracked() {
                                            return;
                                        }
                                        let Some(label) = web_sys::window()
                                            .and_then(|window| window.prompt_with_message("Name this Command Center view").ok().flatten())
                                            .map(|label| label.trim().to_string())
                                            .filter(|label| !label.is_empty())
                                        else {
                                            return;
                                        };
                                        let view_id = format!(
                                            "{}-{}",
                                            command_center_saved_view_slug(&label),
                                            js_sys::Date::now() as u64
                                        );
                                        let request_payload = command_center_saved_view_request(
                                            view_id.clone(),
                                            label,
                                            &sort.get_untracked(),
                                            &active_queue.get_untracked(),
                                            active_module.get_untracked().as_deref(),
                                            &ownership_filters.get_untracked(),
                                            None,
                                        );
                                        let idempotency_key = command_center_saved_view_idempotency_key("save", &view_id);
                                        preferences_pending.set(true);
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "pending",
                                            "Saving current view.",
                                            false,
                                            false,
                                        )));
                                        spawn_local(async move {
                                            if let Ok(request) = Request::put(OPERATIONS_SAVED_VIEWS_ROUTE)
                                                .header("idempotency-key", &idempotency_key)
                                                .json(&request_payload)
                                            {
                                                match request.send().await {
                                                    Ok(response) if response.ok() => {
                                                        match response.json::<OperationsSavedViewMutationResponse>().await {
                                                            Ok(payload) => {
                                                                let _ = saved_views.try_update(|views| {
                                                                    views.retain(|view| view.view_id != payload.view.view_id);
                                                                    views.push(payload.view.clone());
                                                                });
                                                                let _ = active_saved_view_id.try_set(Some(payload.view.view_id));
                                                                let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                                    "saved",
                                                                    "Saved view saved.",
                                                                    false,
                                                                    false,
                                                                )));
                                                            }
                                                            Err(_) => { let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                                "failed",
                                                                "Saved view response was unreadable.",
                                                                true,
                                                                false,
                                                            ))); },
                                                        }
                                                    }
                                                    _ => { let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                        "failed",
                                                        "Saved view not saved. Retry available.",
                                                        true,
                                                        false,
                                                    ))); },
                                                }
                                            }
                                            let _ = preferences_pending.try_set(false);
                                        });
                                    }
                                >
                                    "Save"
                                </button>
                                <button
                                    type="button"
                                    aria-label="Update Command Center active saved view"
                                    title="Update active view"
                                    disabled=move || {
                                        let active_id = active_saved_view_id.get();
                                        let active_view = saved_views
                                            .get()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref());
                                        !command_center_saved_view_toolbar_state(
                                            active_view.as_ref(),
                                            &operations_permissions.get(),
                                            preferences_pending.get(),
                                            saved_views_loaded.get(),
                                        ).update_enabled
                                    }
                                    on:click=move |_| {
                                        let active_id = active_saved_view_id.get_untracked();
                                        let Some(active_view) = saved_views
                                            .get_untracked()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref())
                                        else {
                                            return;
                                        };
                                        if !command_center_saved_view_can_mutate(&active_view, &operations_permissions.get_untracked()) {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "blocked",
                                                "Saved view update is not permitted.",
                                                false,
                                                true,
                                            )));
                                            return;
                                        }
                                        let request_payload = command_center_saved_view_request(
                                            active_view.view_id.clone(),
                                            active_view.label.clone(),
                                            &sort.get_untracked(),
                                            &active_queue.get_untracked(),
                                            active_module.get_untracked().as_deref(),
                                            &ownership_filters.get_untracked(),
                                            Some(&active_view),
                                        );
                                        let idempotency_key = command_center_saved_view_idempotency_key("update", &active_view.view_id);
                                        preferences_pending.set(true);
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "pending",
                                            "Updating active view.",
                                            false,
                                            false,
                                        )));
                                        spawn_local(async move {
                                            if let Ok(request) = Request::put(OPERATIONS_SAVED_VIEWS_ROUTE)
                                                .header("idempotency-key", &idempotency_key)
                                                .json(&request_payload)
                                            {
                                                match request.send().await {
                                                    Ok(response) if response.ok() => {
                                                        match response.json::<OperationsSavedViewMutationResponse>().await {
                                                            Ok(payload) => {
                                                                let _ = saved_views.try_update(|views| {
                                                                    views.retain(|view| view.view_id != payload.view.view_id);
                                                                    views.push(payload.view);
                                                                });
                                                                let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                                    "saved",
                                                                    "Saved view updated.",
                                                                    false,
                                                                    false,
                                                                )));
                                                            }
                                                            Err(_) => { let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                                "failed",
                                                                "Saved view response was unreadable.",
                                                                true,
                                                                false,
                                                            ))); },
                                                        }
                                                    }
                                                    _ => { let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                        "failed",
                                                        "Saved view not updated. Retry available.",
                                                        true,
                                                        false,
                                                    ))); },
                                                }
                                            }
                                            let _ = preferences_pending.try_set(false);
                                        });
                                    }
                                >
                                    "Update"
                                </button>
                                <button
                                    type="button"
                                    aria-label="Delete Command Center active saved view"
                                    title="Delete active view"
                                    disabled=move || {
                                        let active_id = active_saved_view_id.get();
                                        let active_view = saved_views
                                            .get()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref());
                                        !command_center_saved_view_toolbar_state(
                                            active_view.as_ref(),
                                            &operations_permissions.get(),
                                            preferences_pending.get(),
                                            saved_views_loaded.get(),
                                        ).delete_enabled
                                    }
                                    on:click=move |_| {
                                        let active_id = active_saved_view_id.get_untracked();
                                        let Some(active_view) = saved_views
                                            .get_untracked()
                                            .into_iter()
                                            .find(|view| Some(view.view_id.as_str()) == active_id.as_deref())
                                        else {
                                            return;
                                        };
                                        if !command_center_saved_view_can_mutate(&active_view, &operations_permissions.get_untracked()) {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "blocked",
                                                "Saved view delete is not permitted.",
                                                false,
                                                true,
                                            )));
                                            return;
                                        }
                                        let confirmed = web_sys::window()
                                            .and_then(|window| window.confirm_with_message("Delete the active Command Center saved view?").ok())
                                            .unwrap_or(false);
                                        if !confirmed {
                                            return;
                                        }
                                        let view_id = active_view.view_id.clone();
                                        let idempotency_key = command_center_saved_view_idempotency_key("delete", &view_id);
                                        preferences_pending.set(true);
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "pending",
                                            "Deleting saved view.",
                                            false,
                                            false,
                                        )));
                                        spawn_local(async move {
                                            let delete_route = format!("{OPERATIONS_SAVED_VIEWS_ROUTE}/{view_id}");
                                            match Request::delete(&delete_route)
                                                .header("idempotency-key", &idempotency_key)
                                                .send()
                                                .await
                                            {
                                                Ok(response) if response.ok() => {
                                                    let _ = response.json::<OperationsSavedViewDeleteResponse>().await;
                                                    let _ = saved_views.try_update(|views| views.retain(|view| view.view_id != view_id));
                                                    let _ = active_saved_view_id.try_set(Some(command_center_default_saved_view_id()));
                                                    let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                        "saved",
                                                        "Saved view deleted.",
                                                        false,
                                                        false,
                                                    )));
                                                }
                                                _ => { let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                    "failed",
                                                    "Saved view not deleted. Retry available.",
                                                    true,
                                                    false,
                                                ))); },
                                            }
                                            let _ = preferences_pending.try_set(false);
                                        });
                                    }
                                >
                                    "Delete"
                                </button>
                            </div>
                            <select
                                aria-label="Sort operations work"
                                prop:value=move || sort.get()
                                disabled=move || preferences_pending.get()
                                on:change=move |event| {
                                    let selected = operations_sort_token(&event_target_value(&event)).to_string();
                                    if preferences_pending.get_untracked() {
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "blocked",
                                            "Sort preference is already saving.",
                                            false,
                                            true,
                                        )));
                                        return;
                                    }
                                    operator_feedback.set(Some(operator_action_feedback(
                                        "clicked",
                                        "Sort change requested.",
                                        false,
                                        false,
                                    )));
                                    preferences_pending.set(true);
                                    operator_feedback.set(Some(operator_action_feedback(
                                        "pending",
                                        "Saving sort preference.",
                                        false,
                                        false,
                                    )));
                                    sort.set(selected.clone());
                                    spawn_local(async move {
                                        let payload = OperationsPreferences {
                                            sort: selected,
                                            default_view_id: active_saved_view_id
                                                .try_get_untracked()
                                                .flatten(),
                                        };
                                        if let Ok(request) = Request::put(OPERATIONS_PREFERENCES_ROUTE).json(&payload) {
                                            match request.send().await {
                                                Ok(response) if response.ok() => {
                                                    let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                        "saved",
                                                        "Sort preference saved.",
                                                        false,
                                                        false,
                                                    )));
                                                }
                                                _ => {
                                                    let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                        "failed",
                                                        "Sort preference not saved. Retry available.",
                                                        true,
                                                        false,
                                                    )));
                                                }
                                            }
                                        } else {
                                            let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                                "retry",
                                                "Sort preference not saved. Retry available.",
                                                true,
                                                false,
                                            )));
                                        }
                                        let _ = preferences_pending.try_set(false);
                                    });
                                }
                            >
                                <option value="priority_desc">"Priority"</option>
                                <option value="due_asc">"Due time"</option>
                                <option value="owner_asc">"Owner"</option>
                                <option value="customer_priority_desc">"Customer priority"</option>
                                <option value="revenue_desc">"Revenue"</option>
                                <option value="module_asc">"Module"</option>
                            </select>
                            <input
                                type="search"
                                aria-label="Search operations work"
                                placeholder="Search work"
                                prop:value=move || ownership_filters.get().search_text
                                on:input=move |event| {
                                    let selected = event_target_value(&event);
                                    ownership_filters.update(|filters| filters.search_text = selected);
                                }
                            />
                            <select
                                aria-label="Owner"
                                prop:value=move || ownership_filters.get().owner
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.owner = selected);
                                }
                            >
                                <option value="">"Owner"</option>
                                <option value="me">"Mine"</option>
                                <option value="unassigned">"Unassigned"</option>
                            </select>
                            <select
                                aria-label="Source module"
                                prop:value=move || active_module.get().unwrap_or_default()
                                on:change=move |event| {
                                    let selected = command_center_module_filter_token(&event_target_value(&event));
                                    active_module.set((!selected.is_empty()).then(|| selected.to_string()));
                                }
                            >
                                <option value="">"Module"</option>
                                <option value="loads">"Loads"</option>
                                <option value="tasks">"Tasks"</option>
                                <option value="tracking">"Tracking"</option>
                                <option value="load_boards">"Load Boards"</option>
                                <option value="documents">"Documents"</option>
                                <option value="edi_tenders">"EDI / Tenders"</option>
                                <option value="ltl_orders">"LTL Orders"</option>
                                <option value="billing">"Billing"</option>
                            </select>
                            <select
                                aria-label="Severity"
                                prop:value=move || ownership_filters.get().severity
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.severity = selected);
                                }
                            >
                                <option value="">"Severity"</option>
                                <option value="normal">"Normal"</option>
                                <option value="high">"High"</option>
                                <option value="critical">"Critical"</option>
                                <option value="failed_handoff">"Failed handoff"</option>
                            </select>
                            <select
                                aria-label="Due window"
                                prop:value=move || ownership_filters.get().due_window
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.due_window = selected);
                                }
                            >
                                <option value="">"Due"</option>
                                <option value="overdue">"Overdue"</option>
                                <option value="due_soon">"Due soon"</option>
                                <option value="today">"Today"</option>
                                <option value="late_risk">"Late risk"</option>
                                <option value="stale">"Stale"</option>
                            </select>
                            <select
                                aria-label="Blocker state"
                                prop:value=move || ownership_filters.get().blocker_state
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.blocker_state = selected);
                                }
                            >
                                <option value="">"Blocker"</option>
                                <option value="open">"Open"</option>
                                <option value="blocked">"Blocked"</option>
                                <option value="unresolved">"Unresolved"</option>
                                <option value="clear">"Clear"</option>
                            </select>
                            <select
                                aria-label="Responsible role"
                                prop:value=move || ownership_filters.get().responsible_role
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.responsible_role = selected);
                                }
                            >
                                <option value="">"Role"</option>
                                <option value="dispatcher">"Dispatcher"</option>
                                <option value="csr">"CSR"</option>
                                <option value="tracking">"Tracking"</option>
                                <option value="document_owner">"Documents"</option>
                                <option value="billing">"Billing"</option>
                                <option value="manager">"Manager"</option>
                            </select>
                            <select
                                aria-label="Assignment state"
                                prop:value=move || ownership_filters.get().assignment_state
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.assignment_state = selected);
                                }
                            >
                                <option value="">"Assignment"</option>
                                <option value="assigned">"Assigned"</option>
                                <option value="manual_assignment_required">"Needs owner"</option>
                            </select>
                            <select
                                aria-label="Assignment source"
                                prop:value=move || ownership_filters.get().assignment_source
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.assignment_source = selected);
                                }
                            >
                                <option value="">"Source"</option>
                                <option value="record_owner">"Record owner"</option>
                                <option value="module_default">"Module default"</option>
                                <option value="fallback_queue">"Fallback queue"</option>
                            </select>
                            <select
                                aria-label="Customer priority"
                                prop:value=move || ownership_filters.get().customer_priority
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.customer_priority = selected);
                                }
                            >
                                <option value="">"Customer"</option>
                                <option value="standard">"Standard"</option>
                                <option value="priority">"Priority"</option>
                                <option value="critical">"Critical"</option>
                            </select>
                            <select
                                aria-label="Ownership block state"
                                prop:value=move || ownership_filters.get().blocked_state
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.blocked_state = selected);
                                }
                            >
                                <option value="">"Ownership"</option>
                                <option value="clear">"Clear"</option>
                                <option value="ownership_blocked">"Blocked"</option>
                            </select>
                            <button
                                type="button"
                                aria-label="Clear Command Center filters"
                                on:click=move |_| {
                                    active_module.set(None);
                                    ownership_filters.set(OperationsOwnershipFilters::default());
                                }
                            >
                                "Clear"
                            </button>
                        </div>
                    </div>
                    {move || {
                        let visible_queue = data.get().map(|payload| payload.queue).unwrap_or_default();
                        let signature = command_center_filter_signature(
                            &sort.get(),
                            &active_queue.get(),
                            active_module.get().as_deref(),
                            &ownership_filters.get(),
                        );
                        command_center_bulk_selection_toolbar(
                            visible_queue,
                            bulk_selection,
                            bulk_review_modal,
                            signature,
                        )
                    }}
                    {move || command_center_table(
                        loading.get(),
                        error.get(),
                        data.get().map(|payload| payload.queue),
                        selected_item,
                        bulk_selection,
                        command_center_filter_signature(
                            &sort.get(),
                            &active_queue.get(),
                            active_module.get().as_deref(),
                            &ownership_filters.get(),
                        ),
                    )}
                    {move || {
                        bulk_review_modal.get().map(|modal| {
                            command_center_bulk_review_modal_view(
                                modal,
                                bulk_review_modal,
                                bulk_selection,
                                data,
                                selected_item,
                                selected_hydration,
                                operator_feedback,
                            )
                        })
                    }}
                </section>

                <aside class="inspector operations-inspector enterprise-right-inspector">
                    {move || operations_inspector(
                        selected_item,
                        selected_hydration,
                        data,
                        operations_permissions,
                        operator_feedback,
                        data.get().and_then(|payload| payload.next_cursor),
                    )}
                </aside>
            </section>
        </section>
    }
}

#[derive(Clone, Copy)]
struct OperationsQueueTab {
    token: &'static str,
    label: &'static str,
    sort_token: Option<&'static str>,
    manager_only: bool,
}

fn operations_queue_tabs() -> [OperationsQueueTab; 14] {
    [
        OperationsQueueTab {
            token: "my_work",
            label: "My Work",
            sort_token: Some("owner_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "unassigned_work",
            label: "Unassigned",
            sort_token: Some("owner_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "blocked",
            label: "Blocked",
            sort_token: None,
            manager_only: false,
        },
        OperationsQueueTab {
            token: "late_risk",
            label: "Late Risk",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "manager",
            label: "Manager Review",
            sort_token: Some("manager_priority"),
            manager_only: true,
        },
        OperationsQueueTab {
            token: "all",
            label: "All",
            sort_token: None,
            manager_only: false,
        },
        OperationsQueueTab {
            token: "exceptions",
            label: "Exceptions",
            sort_token: None,
            manager_only: false,
        },
        OperationsQueueTab {
            token: "blocker_aging",
            label: "Aging Blockers",
            sort_token: Some("blocker_age_desc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "stale",
            label: "Stale",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "failed_handoffs",
            label: "Failed Handoffs",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "missing_documents",
            label: "Missing Documents",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "billing_holds",
            label: "Billing Holds",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "data_quality",
            label: "Data Quality",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
        OperationsQueueTab {
            token: "supervisor_review",
            label: "Supervisor Review",
            sort_token: Some("due_asc"),
            manager_only: false,
        },
    ]
}

fn operations_queue_tabs_for_permissions(permissions: &[String]) -> Vec<OperationsQueueTab> {
    let manager_allowed = operations_permissions_allow_manager_lane(permissions);
    operations_queue_tabs()
        .into_iter()
        .filter(|tab| !tab.manager_only || manager_allowed)
        .collect()
}

fn command_center_route(
    sort: &str,
    queue: &str,
    module: Option<&str>,
    ownership_filters: &OperationsOwnershipFilters,
    cursor: Option<i64>,
) -> String {
    let sort = match queue {
        "manager" => "manager_priority",
        "unassigned_work" => "owner_asc",
        "blocker_aging" => "blocker_age_desc",
        _ => sort,
    };
    let mut route = format!(
        "{COMMAND_CENTER_BASE_ROUTE}&sort={}",
        operations_sort_token(sort)
    );
    match queue {
        "my_work" => route.push_str("&owner=me"),
        "unassigned_work" => route.push_str(
            "&owner=unassigned&assignment_state=manual_assignment_required&assignment_source=fallback_queue",
        ),
        "manager" => route.push_str("&manager_lane=true&assignment_state=manual_assignment_required&assignment_source=fallback_queue&unresolved_blockers=true&due_window=late_risk&customer_priority=critical&revenue_impact=high"),
        "exceptions" => route.push_str("&module=edi_tenders&unresolved_blockers=true"),
        "blocked" => route.push_str("&unresolved_blockers=true"),
        "blocker_aging" => route.push_str("&unresolved_blockers=true&blocker_age=aging"),
        "overdue" => route.push_str("&due_window=overdue"),
        "due_soon" => route.push_str("&due_window=due_soon"),
        "current" => route.push_str("&due_window=today"),
        "late_risk" => route.push_str("&due_window=late_risk"),
        "stale" => route.push_str("&due_window=stale"),
        "failed_handoffs" => route.push_str("&module=load_boards&severity=failed_handoff"),
        "missing_documents" => route.push_str("&module=documents&unresolved_blockers=true"),
        "billing_holds" => {
            route.push_str("&responsible_role=billing&blocked_state=ownership_blocked")
        }
        "data_quality" => route.push_str("&assignment_state=manual_assignment_required"),
        "supervisor_review" => route.push_str("&responsible_role=manager&unresolved_blockers=true"),
        _ => {}
    }
    if let Some(module) = module.filter(|module| !module.trim().is_empty()) {
        route.push_str("&module=");
        route.push_str(module.trim());
    }
    append_query_text_param(&mut route, "q", &ownership_filters.search_text);
    append_query_param(&mut route, "owner", &ownership_filters.owner);
    append_query_param(&mut route, "severity", &ownership_filters.severity);
    append_query_param(&mut route, "due_window", &ownership_filters.due_window);
    append_query_param(&mut route, "blocker_state", &ownership_filters.blocker_state);
    append_query_param(
        &mut route,
        "customer_priority",
        &ownership_filters.customer_priority,
    );
    append_query_param(
        &mut route,
        "responsible_role",
        &ownership_filters.responsible_role,
    );
    append_query_param(
        &mut route,
        "assignment_state",
        &ownership_filters.assignment_state,
    );
    append_query_param(
        &mut route,
        "assignment_source",
        &ownership_filters.assignment_source,
    );
    append_query_param(
        &mut route,
        "blocked_state",
        &ownership_filters.blocked_state,
    );
    if let Some(cursor) = cursor.filter(|cursor| *cursor > 0) {
        route.push_str("&cursor=");
        route.push_str(&cursor.to_string());
    }
    route
}

fn append_query_param(route: &mut String, key: &str, value: &str) {
    let value = ownership_filter_token(value);
    if !value.is_empty() {
        route.push('&');
        route.push_str(key);
        route.push('=');
        route.push_str(value);
    }
}

fn append_query_text_param(route: &mut String, key: &str, value: &str) {
    let value = command_center_query_text(value);
    if !value.is_empty() {
        route.push('&');
        route.push_str(key);
        route.push('=');
        route.push_str(&value);
    }
}

fn command_center_query_text(value: &str) -> String {
    value
        .trim()
        .chars()
        .take(80)
        .filter_map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' => Some(ch.to_string()),
            ' ' => Some("%20".to_string()),
            _ => None,
        })
        .collect()
}

fn command_center_module_filter_token(value: &str) -> &'static str {
    match value.trim().to_lowercase().as_str() {
        "loads" => "loads",
        "tasks" => "tasks",
        "tracking" => "tracking",
        "load_boards" => "load_boards",
        "documents" => "documents",
        "edi_tenders" => "edi_tenders",
        "ltl_orders" => "ltl_orders",
        "billing" => "billing",
        _ => "",
    }
}

fn ownership_filter_token(value: &str) -> &'static str {
    match value.trim().to_lowercase().as_str() {
        "me" => "me",
        "unassigned" => "unassigned",
        "normal" => "normal",
        "high" => "high",
        "critical" => "critical",
        "failed_handoff" => "failed_handoff",
        "overdue" => "overdue",
        "due_soon" => "due_soon",
        "today" => "today",
        "late_risk" => "late_risk",
        "stale" => "stale",
        "open" => "open",
        "blocked" => "blocked",
        "unresolved" => "unresolved",
        "standard" => "standard",
        "priority" => "priority",
        "dispatcher" => "dispatcher",
        "csr" => "csr",
        "tracking" => "tracking",
        "document_owner" => "document_owner",
        "billing" => "billing",
        "manager" => "manager",
        "admin" => "admin",
        "assigned" => "assigned",
        "manual_assignment_required" => "manual_assignment_required",
        "record_owner" => "record_owner",
        "module_default" => "module_default",
        "fallback_queue" => "fallback_queue",
        "clear" => "clear",
        "ownership_blocked" => "ownership_blocked",
        _ => "",
    }
}

fn operations_sort_token(value: &str) -> &'static str {
    match value.trim() {
        "due_asc" => "due_asc",
        "owner_asc" => "owner_asc",
        "manager_priority" => "manager_priority",
        "blocker_age_desc" => "blocker_age_desc",
        "customer_priority_desc" => "customer_priority_desc",
        "revenue_desc" => "revenue_desc",
        "module_asc" => "module_asc",
        _ => DEFAULT_SORT,
    }
}

fn command_center_sla_priority_queue_for_filter(filter: &str) -> Option<&'static str> {
    match filter {
        "overdue" => Some("overdue"),
        "due_soon" => Some("due_soon"),
        "today" | "current" => Some("current"),
        "stale" => Some("stale"),
        "blocked" => Some("blocked"),
        _ => None,
    }
}

fn command_center_sla_state(item: &CommandCenterItem) -> &'static str {
    match item.sla_timer_state.trim() {
        "overdue" => "overdue",
        "due_soon" | "at_risk" | "watch" => "due_soon",
        "stale" => "stale",
        "current" | "normal" | "clear" => "current",
        _ => match item.sla_risk.trim() {
            "overdue" => "overdue",
            "due_soon" | "at_risk" | "watch" => "due_soon",
            "stale" => "stale",
            _ => "current",
        },
    }
}

fn command_center_item_is_blocked(item: &CommandCenterItem) -> bool {
    matches!(
        item.blocking_state.trim(),
        "blocked" | "open_blocker" | "blocking" | "hold"
    ) || matches!(
        item.blocked_state.trim(),
        "blocked" | "ownership_blocked" | "compliance_blocked" | "billing_hold" | "hold"
    )
}

fn command_center_sla_priority_strip(
    items: &[CommandCenterItem],
    freshness_state: Option<&str>,
) -> Vec<CommandCenterSlaPriorityItem> {
    let overdue = items
        .iter()
        .filter(|item| command_center_sla_state(item) == "overdue")
        .count();
    let due_soon = items
        .iter()
        .filter(|item| command_center_sla_state(item) == "due_soon")
        .count();
    let current = items
        .iter()
        .filter(|item| command_center_sla_state(item) == "current")
        .count();
    let stale = items
        .iter()
        .filter(|item| command_center_sla_state(item) == "stale")
        .count();
    let blocked = items
        .iter()
        .filter(|item| command_center_item_is_blocked(item))
        .count();
    let degraded = matches!(freshness_state, Some("stale" | "degraded" | "failed"));
    vec![
        CommandCenterSlaPriorityItem {
            key: "overdue",
            label: "Overdue",
            count: overdue,
            route_filter: "overdue",
            degraded: false,
        },
        CommandCenterSlaPriorityItem {
            key: "due_soon",
            label: "Due soon",
            count: due_soon,
            route_filter: "due_soon",
            degraded: false,
        },
        CommandCenterSlaPriorityItem {
            key: "current",
            label: "Current",
            count: current,
            route_filter: "today",
            degraded: false,
        },
        CommandCenterSlaPriorityItem {
            key: "stale",
            label: "Stale",
            count: stale,
            route_filter: "stale",
            degraded,
        },
        CommandCenterSlaPriorityItem {
            key: "blocked",
            label: "Blocked",
            count: blocked,
            route_filter: "blocked",
            degraded: false,
        },
    ]
}

fn command_center_sla_priority_strip_view(
    items: Vec<CommandCenterSlaPriorityItem>,
    active_queue: RwSignal<String>,
    sort: RwSignal<String>,
) -> impl IntoView {
    view! {
        <section class="command-center-sla-strip" aria-label="Command Center SLA priorities">
            {items.into_iter().map(|item| {
                let queue = command_center_sla_priority_queue_for_filter(item.route_filter)
                    .unwrap_or("all")
                    .to_string();
                let queue_for_active = queue.clone();
                let queue_for_click = queue.clone();
                view! {
                    <button
                        type="button"
                        class:active=move || active_queue.get() == queue_for_active
                        data-sla-priority=item.key
                        data-degraded=item.degraded.to_string()
                        aria-label=format!("{} SLA priority, {} records", item.label, item.count)
                        aria-pressed=move || active_queue.get() == queue
                        on:click=move |_| {
                            active_queue.set(queue_for_click.clone());
                            sort.set("due_asc".to_string());
                        }
                    >
                        <span>{item.label}</span>
                        <strong>{item.count}</strong>
                    </button>
                }
            }).collect_view()}
        </section>
    }
}

fn command_center_operational_metric_queue(metric: &str) -> Option<&'static str> {
    match metric {
        "total_open" => Some("all"),
        "blockers" => Some("blocked"),
        "overdue" => Some("overdue"),
        "unassigned" => Some("unassigned_work"),
        "stale" => Some("stale"),
        "failed_handoffs" => Some("failed_handoffs"),
        "missing_documents" => Some("missing_documents"),
        "billing_holds" => Some("billing_holds"),
        _ => None,
    }
}

fn command_center_operational_metrics(
    items: &[CommandCenterItem],
    freshness_state: Option<&str>,
    permissions: &[String],
) -> Vec<CommandCenterOperationalMetric> {
    let restricted_detail_redacted = !operations_permissions_allow_admin(permissions);
    let degraded = matches!(freshness_state, Some("stale" | "degraded" | "failed"));
    let total_open = items
        .iter()
        .filter(|item| command_center_item_is_open(item))
        .count();
    let blockers = items
        .iter()
        .filter(|item| command_center_item_is_blocked(item))
        .count();
    let overdue = items
        .iter()
        .filter(|item| command_center_sla_state(item) == "overdue")
        .count();
    let unassigned = items
        .iter()
        .filter(|item| command_center_manager_item_unassigned(item))
        .count();
    let stale = items
        .iter()
        .filter(|item| command_center_sla_state(item) == "stale")
        .count();
    let failed_handoffs = items
        .iter()
        .filter(|item| command_center_item_is_failed_handoff(item))
        .count();
    let missing_documents = items
        .iter()
        .filter(|item| command_center_item_is_missing_document(item))
        .count();
    let billing_holds = items
        .iter()
        .filter(|item| command_center_item_is_billing_hold(item))
        .count();

    vec![
        CommandCenterOperationalMetric {
            key: "total_open",
            label: "Total open",
            count: total_open,
            queue_filter: "all",
            sort: DEFAULT_SORT,
            degraded: false,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "blockers",
            label: "Blockers",
            count: blockers,
            queue_filter: "blocked",
            sort: DEFAULT_SORT,
            degraded: false,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "overdue",
            label: "Overdue",
            count: overdue,
            queue_filter: "overdue",
            sort: "due_asc",
            degraded: false,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "unassigned",
            label: "Unassigned",
            count: unassigned,
            queue_filter: "unassigned_work",
            sort: "owner_asc",
            degraded: false,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "stale",
            label: "Stale",
            count: stale,
            queue_filter: "stale",
            sort: "due_asc",
            degraded,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "failed_handoffs",
            label: "Failed handoffs",
            count: failed_handoffs,
            queue_filter: "failed_handoffs",
            sort: "due_asc",
            degraded: false,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "missing_documents",
            label: "Missing documents",
            count: missing_documents,
            queue_filter: "missing_documents",
            sort: "due_asc",
            degraded: false,
            restricted_detail_redacted,
        },
        CommandCenterOperationalMetric {
            key: "billing_holds",
            label: "Billing holds",
            count: billing_holds,
            queue_filter: "billing_holds",
            sort: "due_asc",
            degraded: false,
            restricted_detail_redacted,
        },
    ]
}

fn command_center_operational_metrics_view(
    metrics: Vec<CommandCenterOperationalMetric>,
    active_queue: RwSignal<String>,
    sort: RwSignal<String>,
) -> impl IntoView {
    view! {
        <section class="command-center-operational-metrics" aria-label="Command Center operational metrics">
            {metrics.into_iter().map(|metric| {
                let queue = command_center_operational_metric_queue(metric.key)
                    .unwrap_or(metric.queue_filter)
                    .to_string();
                let queue_for_active = queue.clone();
                let queue_for_click = queue.clone();
                let metric_sort = metric.sort.to_string();
                view! {
                    <button
                        type="button"
                        class:active=move || active_queue.get() == queue_for_active
                        data-operational-metric=metric.key
                        data-degraded=metric.degraded.to_string()
                        data-redacted=metric.restricted_detail_redacted.to_string()
                        aria-label=format!("{} operational metric, {} records", metric.label, metric.count)
                        aria-pressed=move || active_queue.get() == queue
                        on:click=move |_| {
                            active_queue.set(queue_for_click.clone());
                            sort.set(metric_sort.clone());
                        }
                    >
                        <span>{metric.label}</span>
                        <strong>{metric.count}</strong>
                    </button>
                }
            }).collect_view()}
        </section>
    }
}

fn command_center_item_is_open(item: &CommandCenterItem) -> bool {
    !matches!(
        item.status.trim(),
        "closed" | "resolved" | "cancelled" | "canceled" | "archived"
    ) && !matches!(
        item.resolution_state.trim(),
        "resolved" | "closed" | "cancelled" | "canceled"
    )
}

fn command_center_item_is_failed_handoff(item: &CommandCenterItem) -> bool {
    (item.module == "load_boards" && item.severity == "failed_handoff")
        || item.handoff_retry_state == "failed"
        || item.status == "failed_handoff"
}

fn command_center_item_is_missing_document(item: &CommandCenterItem) -> bool {
    item.module == "documents"
        && (command_center_item_is_blocked(item)
            || matches!(
                item.severity.trim(),
                "missing_document" | "missing_documents" | "document_missing"
            ))
}

fn command_center_item_is_billing_hold(item: &CommandCenterItem) -> bool {
    (item.module == "billing" || item.responsible_role == "billing")
        && matches!(
            item.blocked_state.trim(),
            "ownership_blocked" | "billing_hold" | "hold" | "blocked"
        )
}

fn command_center_manager_workload_summary(
    items: &[CommandCenterItem],
) -> Vec<CommandCenterManagerWorkloadItem> {
    let mut workloads = BTreeMap::<String, CommandCenterManagerWorkloadItem>::new();
    for item in items {
        let owner = command_center_manager_owner_label(item);
        let entry =
            workloads
                .entry(owner.clone())
                .or_insert_with(|| CommandCenterManagerWorkloadItem {
                    owner: owner.clone(),
                    label: owner.clone(),
                    total: 0,
                    unassigned: 0,
                    blocked: 0,
                    exceptions: 0,
                    high_value: 0,
                    customer_priority: 0,
                    restricted_detail_redacted: true,
                });

        entry.total += 1;
        if command_center_manager_item_unassigned(item) {
            entry.unassigned += 1;
        }
        if command_center_item_is_blocked(item) {
            entry.blocked += 1;
        }
        if command_center_manager_item_exception(item) {
            entry.exceptions += 1;
        }
        if command_center_manager_item_high_value(item) {
            entry.high_value += 1;
        }
        if command_center_manager_item_customer_priority(item) {
            entry.customer_priority += 1;
        }
    }

    let mut workloads = workloads.into_values().collect::<Vec<_>>();
    workloads.sort_by(|left, right| {
        right
            .total
            .cmp(&left.total)
            .then_with(|| right.blocked.cmp(&left.blocked))
            .then_with(|| left.owner.cmp(&right.owner))
    });
    workloads
}

fn command_center_manager_owner_label(item: &CommandCenterItem) -> String {
    let owner = item.assigned_owner.trim();
    if owner.is_empty()
        || owner.eq_ignore_ascii_case("unassigned")
        || command_center_manager_item_unassigned(item)
    {
        "Unassigned".to_string()
    } else {
        owner.to_string()
    }
}

fn command_center_manager_item_unassigned(item: &CommandCenterItem) -> bool {
    item.assigned_owner.trim().is_empty()
        || item.assigned_owner.eq_ignore_ascii_case("unassigned")
        || item.assignment_state == "manual_assignment_required"
        || item.assignment_source == "fallback_queue"
}

fn command_center_unassigned_lane_assignment_available(
    queue: &str,
    item: &CommandCenterItem,
    permissions: &[String],
) -> bool {
    queue == "unassigned_work"
        && command_center_manager_item_unassigned(item)
        && operations_permissions_allow_owner_assignment(permissions)
}

fn command_center_blocker_aging_signal(
    item: &CommandCenterItem,
    now: DateTime<Utc>,
    freshness_state: Option<&str>,
) -> CommandCenterBlockerAgingSignal {
    let threshold_minutes = item
        .blocker_policy_threshold_minutes
        .filter(|value| *value > 0)
        .unwrap_or_else(|| command_center_blocker_policy_threshold_minutes(&item.module));
    let age_minutes = item.blocker_age_minutes.or_else(|| {
        item.blocker_started_at
            .as_deref()
            .and_then(command_center_parse_rfc3339)
            .map(|started_at| now.signed_duration_since(started_at).num_minutes().max(0))
    });
    let aged = command_center_item_is_blocked(item)
        && age_minutes
            .map(|age_minutes| age_minutes >= threshold_minutes)
            .unwrap_or(false);
    let escalation_owner = item
        .escalation_owner
        .clone()
        .filter(|owner| !owner.trim().is_empty())
        .unwrap_or_else(|| "Not assigned".to_string());
    let next_safe_action = item
        .next_action
        .trim()
        .is_empty()
        .then(|| "Review blocker owner".to_string())
        .unwrap_or_else(|| item.next_action.clone());
    let stale_data = matches!(
        freshness_state,
        Some("stale" | "degraded" | "failed" | "partial")
    ) || command_center_sla_state(item) == "stale";
    let age_label = age_minutes
        .map(|age_minutes| format!("{age_minutes} min blocked"))
        .unwrap_or_else(|| "Age unavailable".to_string());
    let label = format!("{age_label} / {threshold_minutes} min policy / {escalation_owner}");

    CommandCenterBlockerAgingSignal {
        age_minutes,
        threshold_minutes,
        aged,
        escalation_owner,
        next_safe_action,
        stale_data,
        label,
    }
}

fn command_center_blocker_policy_threshold_minutes(module: &str) -> i64 {
    match module.trim() {
        "tracking" | "load_boards" => 60,
        "edi_tenders" => 45,
        "billing" => 90,
        "loads" => 120,
        "tasks" => 180,
        "documents" => 240,
        _ => 120,
    }
}

fn command_center_manager_item_exception(item: &CommandCenterItem) -> bool {
    item.module == "edi_tenders"
        || item.severity == "exception"
        || item.status == "exception"
        || item.blocking_state == "exception"
}

fn command_center_manager_item_high_value(item: &CommandCenterItem) -> bool {
    item.revenue_impact
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect::<String>()
        .parse::<i64>()
        .map(|value| value >= 250_000)
        .unwrap_or(false)
        || matches!(
            item.revenue_impact.trim().to_ascii_lowercase().as_str(),
            "high" | "restricted" | "high_value"
        )
}

fn command_center_manager_item_customer_priority(item: &CommandCenterItem) -> bool {
    matches!(
        item.customer_priority.trim().to_ascii_lowercase().as_str(),
        "critical" | "vip" | "expedite" | "high"
    )
}

fn command_center_manager_workload_strip_view(
    workloads: Vec<CommandCenterManagerWorkloadItem>,
) -> impl IntoView {
    view! {
        <section class="command-center-manager-workload" aria-label="Manager owner workload">
            {if workloads.is_empty() {
                view! {
                    <div class="command-center-manager-workload-empty">
                        <span>"Owner workload"</span>
                        <strong>"No records"</strong>
                    </div>
                }.into_view()
            } else {
                workloads.into_iter().take(6).map(|item| {
                    view! {
                        <div class="command-center-manager-workload-item">
                            <span>{item.label}</span>
                            <strong>{item.total}</strong>
                            <small>{format!(
                                "{} unassigned / {} blocked / {} exceptions",
                                item.unassigned,
                                item.blocked,
                                item.exceptions
                            )}</small>
                        </div>
                    }
                }).collect_view()
            }}
        </section>
    }
}

fn operator_action_feedback(
    state: &'static str,
    message: &'static str,
    retry_available: bool,
    blocked: bool,
) -> OperatorActionFeedback {
    debug_assert!(operator_action_feedback_is_plain_english(message));
    OperatorActionFeedback {
        state,
        message,
        retry_available,
        blocked,
    }
}

fn operator_action_feedback_is_plain_english(message: &str) -> bool {
    !message.contains("/api/")
        && !message.contains("::")
        && !message.contains('{')
        && !message.contains('}')
        && !message.split_whitespace().any(|part| {
            let trimmed = part.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_');
            trimmed.contains('_') && trimmed.chars().any(|ch| ch.is_ascii_alphabetic())
        })
}

fn operator_action_state(pending: bool, feedback: Option<OperatorActionFeedback>) -> &'static str {
    if pending {
        "pending"
    } else {
        feedback.map(|feedback| feedback.state).unwrap_or("idle")
    }
}

fn operator_action_busy_label(pending: bool) -> &'static str {
    if pending {
        "true"
    } else {
        "false"
    }
}

fn operator_action_feedback_view(feedback: OperatorActionFeedback) -> impl IntoView {
    view! {
        <p
            class="operator-action-feedback"
            data-state=feedback.state
            data-retry=feedback.retry_available.to_string()
            data-blocked=feedback.blocked.to_string()
            role="status"
        >
            {feedback.message}
        </p>
    }
}

fn operations_workflow_initial_states() -> Vec<OperationsWorkflowControlState> {
    vec![
        operations_workflow_control(
            "exceptions",
            "Review exceptions",
            OPERATIONS_EXCEPTIONS_ROUTE,
            None,
            "Exceptions",
            false,
            false,
        ),
        operations_workflow_control(
            "saved_views",
            "Saved views",
            OPERATIONS_SAVED_VIEWS_ROUTE,
            None,
            "Saved views",
            false,
            false,
        ),
        operations_workflow_control(
            "sla_rules",
            "SLA rules",
            OPERATIONS_SLA_RULES_ROUTE,
            None,
            "SLA rules",
            false,
            false,
        ),
        operations_workflow_control(
            "reason_codes",
            "Reason codes",
            OPERATIONS_REASON_CODES_ROUTE,
            None,
            "Reason codes",
            false,
            false,
        ),
        operations_workflow_control(
            "severity_policies",
            "Severity policies",
            OPERATIONS_COMMAND_CENTER_SEVERITY_POLICIES_ROUTE,
            Some(OPERATIONS_COMMAND_CENTER_SEVERITY_POLICIES_ROUTE),
            "Severity policies",
            true,
            false,
        ),
        operations_workflow_control(
            "incident_mode",
            "Incident mode",
            OPERATIONS_COMMAND_CENTER_INCIDENT_MODE_ROUTE,
            Some(OPERATIONS_COMMAND_CENTER_INCIDENT_MODE_ROUTE),
            "Incident mode",
            true,
            false,
        ),
        operations_workflow_control(
            "customer_priority_override",
            "Priority override",
            OPERATIONS_COMMAND_CENTER_CUSTOMER_PRIORITY_OVERRIDE_ROUTE,
            Some(OPERATIONS_COMMAND_CENTER_CUSTOMER_PRIORITY_OVERRIDE_ROUTE),
            "Priority override",
            true,
            false,
        ),
        operations_workflow_control(
            "workload_balancing",
            "Workload balancing",
            OPERATIONS_COMMAND_CENTER_WORKLOAD_BALANCING_ROUTE,
            Some(OPERATIONS_COMMAND_CENTER_WORKLOAD_BALANCING_ROUTE),
            "Workload balancing",
            true,
            false,
        ),
        operations_workflow_control(
            "shift_closeout",
            "Shift closeout",
            OPERATIONS_COMMAND_CENTER_SHIFT_CLOSEOUT_ROUTE,
            Some(OPERATIONS_COMMAND_CENTER_SHIFT_CLOSEOUT_ROUTE),
            "Shift closeout",
            true,
            false,
        ),
        operations_workflow_control(
            "handoffs",
            "Handoffs",
            OPERATIONS_HANDOFFS_ROUTE,
            None,
            "Handoffs",
            false,
            false,
        ),
        operations_workflow_control(
            "supervisor_reviews",
            "Supervisor reviews",
            OPERATIONS_SUPERVISOR_REVIEWS_ROUTE,
            None,
            "Supervisor reviews",
            false,
            false,
        ),
        operations_workflow_control(
            "data_quality",
            "Data quality",
            OPERATIONS_DATA_QUALITY_ROUTE,
            None,
            "Data quality",
            false,
            false,
        ),
        operations_workflow_control(
            "legal_holds",
            "Legal hold policy",
            OPERATIONS_RETENTION_POLICY_ROUTE,
            Some(OPERATIONS_LEGAL_HOLDS_ROUTE),
            "Legal holds",
            true,
            false,
        ),
        operations_workflow_control(
            "activity",
            "Activity",
            OPERATIONS_ACTIVITY_ROUTE,
            None,
            "Activity",
            false,
            false,
        ),
        operations_workflow_control(
            "visibility",
            "Visibility contract",
            OPERATIONS_VISIBILITY_CONTRACT_ROUTE,
            None,
            "Visibility",
            true,
            false,
        ),
        operations_workflow_control(
            "observability",
            "Observability",
            OPERATIONS_OBSERVABILITY_ROUTE,
            None,
            "Observability",
            true,
            false,
        ),
        operations_workflow_control(
            "audit",
            "Audit",
            OPERATIONS_AUDIT_ROUTE,
            None,
            "Audit",
            true,
            false,
        ),
        operations_workflow_control(
            "bulk_review",
            "Bulk review",
            OPERATIONS_BULK_REVIEW_ROUTE,
            Some(OPERATIONS_BULK_REVIEW_ROUTE),
            "Bulk review",
            true,
            true,
        ),
    ]
}

fn operations_workflow_control(
    id: &'static str,
    label: &'static str,
    route: &'static str,
    mutation_route: Option<&'static str>,
    family: &'static str,
    admin_only: bool,
    mutation_only: bool,
) -> OperationsWorkflowControlState {
    OperationsWorkflowControlState {
        id,
        label,
        route,
        mutation_route,
        family,
        admin_only,
        mutation_only,
        state: OperationsWorkflowState::Idle,
        summary: "Ready".to_string(),
    }
}

fn operations_workflow_control_view(
    control: OperationsWorkflowControlState,
    permissions: RwSignal<Vec<String>>,
    workflow_states: RwSignal<Vec<OperationsWorkflowControlState>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
) -> Option<View> {
    let permission_snapshot = permissions.get();
    let allowed = operations_workflow_control_allowed(&control, &permission_snapshot);
    if operations_workflow_control_hidden(&control, &permission_snapshot) {
        return None;
    }

    let id = control.id;
    let route = control.route;
    let family = control.family;
    let state = control.state.clone();
    let disabled = matches!(state, OperationsWorkflowState::Pending)
        || (control.mutation_only && allowed)
        || !allowed;
    let title = operations_workflow_unavailable_reason(&control, allowed);

    Some(
        view! {
            <article
                class="operations-workflow-control"
                data-workflow-family=control.id
                data-workflow-state=operations_workflow_state_token(&state)
            >
                <button
                    class="operations-workflow-button operator-action-button"
                    type="button"
                    disabled=disabled
                    title=title
                    data-workflow-route=route
                    data-mutation-route=control.mutation_route.unwrap_or("")
                    data-action-state=operations_workflow_action_state(&state)
                    on:click=move |_| {
                        if disabled {
                            operator_feedback.set(Some(operator_action_feedback(
                                "blocked",
                                if allowed { "Select records before bulk review." } else { "Workflow not available." },
                                false,
                                true,
                            )));
                            return;
                        }
                        operations_workflow_set_state(
                            workflow_states,
                            id,
                            OperationsWorkflowState::Pending,
                            "Loading",
                        );
                        operator_feedback.set(Some(operator_action_feedback(
                            "pending",
                            "Loading workflow.",
                            false,
                            false,
                        )));
                        spawn_local(async move {
                            let result = get_operations_workflow_summary(route, family).await;
                            match result {
                                Ok(summary) => {
                                    operations_workflow_set_state(
                                        workflow_states,
                                        id,
                                        OperationsWorkflowState::Ready,
                                        &summary,
                                    );
                                    let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                        "saved",
                                        "Workflow loaded.",
                                        false,
                                        false,
                                    )));
                                }
                                Err(_) => {
                                    operations_workflow_set_state(
                                        workflow_states,
                                        id,
                                        OperationsWorkflowState::Failed,
                                        "Retry",
                                    );
                                    let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                        "failed",
                                        "Workflow failed. Retry available.",
                                        true,
                                        false,
                                    )));
                                }
                            }
                        });
                    }
                >
                    {control.label}
                </button>
                <span class="operations-workflow-family">{control.family}</span>
                <span class="operations-workflow-status" data-workflow-state=operations_workflow_state_token(&state)>
                    {control.summary}
                </span>
            </article>
        }
        .into_view(),
    )
}

async fn get_operations_workflow_summary(
    route: &'static str,
    family: &'static str,
) -> Result<String, String> {
    let response = Request::get(route)
        .send()
        .await
        .map_err(|_| "operations_workflow_request_failed".to_string())?;
    if !response.ok() {
        return Err("operations_workflow_request_failed".to_string());
    }
    let payload = response
        .json::<serde_json::Value>()
        .await
        .map_err(|_| "operations_workflow_response_invalid".to_string())?;
    Ok(operations_workflow_summary_label(family, &payload))
}

fn operations_workflow_summary_label(family: &str, payload: &serde_json::Value) -> String {
    let count = [
        "exceptions",
        "views",
        "rules",
        "reason_codes",
        "handoffs",
        "reviews",
        "issues",
        "activity",
        "audit",
        "metrics",
        "alerts",
    ]
    .iter()
    .find_map(|key| {
        payload
            .get(key)
            .and_then(|value| value.as_array())
            .map(Vec::len)
    });

    match count {
        Some(1) => format!("{family}: 1 item"),
        Some(value) => format!("{family}: {value} items"),
        None => format!("{family}: ready"),
    }
}

fn operations_workflow_control_allowed(
    control: &OperationsWorkflowControlState,
    permissions: &[String],
) -> bool {
    if control.mutation_only {
        return operations_permissions_allow_admin(permissions)
            || operations_permissions_contain(permissions, "operations.bulk_review")
            || operations_permissions_contain(permissions, "operations.bulk_actions");
    }
    if control.admin_only {
        return operations_permissions_allow_admin(permissions)
            || match control.id {
                "legal_holds" => {
                    operations_permissions_contain(permissions, "operations.legal_hold")
                }
                "visibility" => {
                    operations_permissions_contain(permissions, "operations.visibility")
                }
                "observability" => {
                    operations_permissions_contain(permissions, "operations.observability")
                }
                "audit" => operations_permissions_contain(permissions, "operations.audit"),
                "severity_policies" => operations_permissions_contain(
                    permissions,
                    "operations.command_center.severity_policies.write",
                ),
                "incident_mode" => operations_permissions_contain(
                    permissions,
                    "operations.command_center.incident_mode.write",
                ),
                "customer_priority_override" => operations_permissions_contain(
                    permissions,
                    "operations.command_center.customer_priority_override.write",
                ),
                "workload_balancing" => operations_permissions_contain(
                    permissions,
                    "operations.command_center.workload_balancing",
                ),
                "shift_closeout" => operations_permissions_contain(
                    permissions,
                    "operations.command_center.shift_closeout.write",
                ),
                _ => false,
            };
    }
    operations_permissions_allow_read(permissions)
}

fn operations_workflow_control_hidden(
    control: &OperationsWorkflowControlState,
    permissions: &[String],
) -> bool {
    control.admin_only && !operations_workflow_control_allowed(control, permissions)
}

fn operations_workflow_unavailable_reason(
    control: &OperationsWorkflowControlState,
    allowed: bool,
) -> &'static str {
    if !allowed {
        "Workflow not available"
    } else if control.mutation_only {
        "Select records before bulk review"
    } else {
        ""
    }
}

fn operations_permissions_allow_read(permissions: &[String]) -> bool {
    operations_permissions_allow_admin(permissions)
        || operations_permissions_contain(permissions, "search.read")
        || operations_permissions_contain(permissions, "operations.read")
}

fn operations_permissions_allow_admin(permissions: &[String]) -> bool {
    operations_permissions_contain(permissions, "operations.admin")
        || operations_permissions_contain(permissions, "search.admin")
}

fn operations_permissions_allow_manager_lane(permissions: &[String]) -> bool {
    operations_permissions_allow_admin(permissions)
        || operations_permissions_contain(permissions, "operations.manager")
        || operations_permissions_contain(permissions, "operations.command_center.manager")
}

fn operations_permissions_contain(permissions: &[String], needle: &str) -> bool {
    permissions
        .iter()
        .any(|permission| permission.as_str() == needle)
}

fn operations_workflow_set_state(
    workflow_states: RwSignal<Vec<OperationsWorkflowControlState>>,
    id: &'static str,
    state: OperationsWorkflowState,
    summary: &str,
) {
    let _ = workflow_states.try_update(|controls| {
        if let Some(control) = controls.iter_mut().find(|control| control.id == id) {
            control.state = state;
            control.summary = summary.to_string();
        }
    });
}

fn operations_workflow_state_token(state: &OperationsWorkflowState) -> &'static str {
    match state {
        OperationsWorkflowState::Idle => "idle",
        OperationsWorkflowState::Pending => "pending",
        OperationsWorkflowState::Ready => "success",
        OperationsWorkflowState::Failed => "failure",
    }
}

fn operations_workflow_action_state(state: &OperationsWorkflowState) -> &'static str {
    match state {
        OperationsWorkflowState::Pending => "pending",
        OperationsWorkflowState::Ready => "saved",
        OperationsWorkflowState::Failed => "retry",
        OperationsWorkflowState::Idle => "idle",
    }
}

fn operations_export_initial_states() -> Vec<OperationsExportControlState> {
    vec![
        OperationsExportControlState {
            dataset: "command_center",
            label: "command center",
            state: OperationsExportState::Idle,
            download_url: None,
            filename: None,
            content_type: None,
        },
        OperationsExportControlState {
            dataset: "exceptions",
            label: "exceptions",
            state: OperationsExportState::Idle,
            download_url: None,
            filename: None,
            content_type: None,
        },
        OperationsExportControlState {
            dataset: "data_quality",
            label: "data quality",
            state: OperationsExportState::Idle,
            download_url: None,
            filename: None,
            content_type: None,
        },
    ]
}

fn operations_export_control_view(
    control: OperationsExportControlState,
    can_export_operations: RwSignal<bool>,
    export_states: RwSignal<Vec<OperationsExportControlState>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
    sort: RwSignal<String>,
    active_queue: RwSignal<String>,
    active_module: RwSignal<Option<String>>,
    ownership_filters: RwSignal<OperationsOwnershipFilters>,
    data: RwSignal<Option<CommandCenterResponse>>,
) -> impl IntoView {
    let dataset = control.dataset;
    let label = control.label;
    let state = control.state;
    let download_url = control.download_url;
    let filename = control.filename;
    let content_type = control.content_type;
    let button_dataset = dataset;
    let button_state = state.clone();
    let button_disabled_state = state.clone();
    let status_state = state.clone();
    let can_export_for_title = can_export_operations;
    let can_export_for_click = can_export_operations;
    let can_export_for_disabled = can_export_operations;
    let export_states_for_click = export_states;
    let operator_feedback_for_click = operator_feedback;

    view! {
        <div
            class="operations-export-control"
            data-export-dataset=dataset
            data-export-state=operations_export_state_token(&status_state)
        >
            <button
                class="operations-export-button operator-action-button"
                type="button"
                data-export-dataset=dataset
                data-export-state=operations_export_state_token(&button_state)
                data-action-state=operations_export_action_state(&button_state)
                title=move || operations_export_permission_denied_message(can_export_for_title.get()).unwrap_or("")
                disabled=move || !can_export_for_disabled.get() || matches!(button_disabled_state, OperationsExportState::Pending)
                on:click=move |_| {
                    if !can_export_for_click.get_untracked() {
                        operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Denied, None);
                        operator_feedback_for_click.set(Some(operator_action_feedback(
                            "blocked",
                            "Export not available.",
                            false,
                            true,
                        )));
                        return;
                    }

                    operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Pending, None);
                    operator_feedback_for_click.set(Some(operator_action_feedback(
                        "pending",
                        "Preparing export.",
                        false,
                        false,
                    )));
                    let payload = operations_export_payload_for_state(
                        button_dataset,
                        "csv",
                        75,
                        &sort.get_untracked(),
                        &active_queue.get_untracked(),
                        active_module.get_untracked(),
                        &ownership_filters.get_untracked(),
                        data.get_untracked(),
                    );
                    spawn_local(async move {
                        let result = post_operations_export(payload).await;
                        match result {
                            Ok(export) => {
                                operations_export_set_state(
                                    export_states_for_click,
                                    button_dataset,
                                    OperationsExportState::Ready,
                                    Some(export.clone()),
                                );
                                let _ = operator_feedback_for_click.try_set(Some(operator_action_feedback(
                                    "saved",
                                    "Download ready.",
                                    false,
                                    false,
                                )));
                            }
                            Err(code) if code == "operations_export_not_permitted" => {
                                operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Denied, None);
                                let _ = operator_feedback_for_click.try_set(Some(operator_action_feedback(
                                    "blocked",
                                    "Export not available.",
                                    false,
                                    true,
                                )));
                            }
                            Err(_) => {
                                operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Failed, None);
                                let _ = operator_feedback_for_click.try_set(Some(operator_action_feedback(
                                    "failed",
                                    "Export failed. Retry available.",
                                    true,
                                    false,
                                )));
                            }
                        }
                    });
                }
            >
                {operations_export_control_button_label(label, &state)}
            </button>
            <span class="operations-export-status" data-export-state=operations_export_state_token(&state)>
                {operations_export_status_label(&state)}
            </span>
            {download_url.map(|href| view! {
                <a
                    class="operations-export-download"
                    href=href
                    download=filename.clone().unwrap_or_else(|| "saber-operations-export.csv".to_string())
                    data-content-type=content_type.unwrap_or_else(|| "text/csv; charset=utf-8".to_string())
                >
                    "Download"
                </a>
            })}
        </div>
    }
}

async fn post_operations_export(
    payload: OperationsExportRequest,
) -> Result<OperationsExportResponse, String> {
    let idempotency_key = operations_export_idempotency_key(&payload);
    let request = Request::post(OPERATIONS_EXPORTS_ROUTE)
        .header("idempotency-key", &idempotency_key)
        .json(&payload)
        .map_err(|_| "operations_export_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_export_request_failed".to_string())?;

    if response.ok() {
        response
            .json::<OperationsExportResponse>()
            .await
            .map_err(|_| "operations_export_response_invalid".to_string())
    } else if response.status() == 403 {
        Err("operations_export_not_permitted".to_string())
    } else {
        Err("operations_export_request_failed".to_string())
    }
}

fn operations_export_idempotency_key(payload: &OperationsExportRequest) -> String {
    operations_export_idempotency_key_with_timestamp(payload, operations_export_timestamp_millis())
}

fn operations_export_timestamp_millis() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Utc::now().timestamp_millis().max(0) as u64
    }
}

fn operations_export_idempotency_key_with_timestamp(
    payload: &OperationsExportRequest,
    timestamp_millis: u64,
) -> String {
    format!(
        "operations-export:{}:{}:{}:{}",
        operations_export_dataset_token(&payload.dataset),
        operations_export_format_token(&payload.format),
        payload.limit.unwrap_or_default().clamp(0, 1000),
        timestamp_millis
    )
}

fn operations_export_payload(dataset: &str, format: &str, limit: i64) -> OperationsExportRequest {
    OperationsExportRequest {
        dataset: operations_export_dataset_token(dataset).to_string(),
        format: operations_export_format_token(format).to_string(),
        filters: serde_json::json!({}),
        selected_record_ids: Vec::new(),
        limit: Some(limit.clamp(1, 1000)),
        reason: "Operations panel export".to_string(),
    }
}

fn operations_export_payload_for_state(
    dataset: &str,
    format: &str,
    limit: i64,
    sort: &str,
    queue: &str,
    module: Option<String>,
    ownership_filters: &OperationsOwnershipFilters,
    data: Option<CommandCenterResponse>,
) -> OperationsExportRequest {
    let mut payload = operations_export_payload(dataset, format, limit);
    payload.filters = serde_json::json!({
        "sort": operations_sort_token(sort),
        "queue": operations_queue_token(queue),
        "module": module.unwrap_or_default(),
        "q": ownership_filters.search_text.trim(),
        "owner": ownership_filter_token(&ownership_filters.owner),
        "responsible_role": ownership_filter_token(&ownership_filters.responsible_role),
        "severity": ownership_filter_token(&ownership_filters.severity),
        "due_window": ownership_filter_token(&ownership_filters.due_window),
        "blocker_state": ownership_filter_token(&ownership_filters.blocker_state),
        "assignment_state": ownership_filter_token(&ownership_filters.assignment_state),
        "assignment_source": ownership_filter_token(&ownership_filters.assignment_source),
        "customer_priority": ownership_filter_token(&ownership_filters.customer_priority),
        "blocked_state": ownership_filter_token(&ownership_filters.blocked_state),
    });
    payload.selected_record_ids = data
        .map(|payload| {
            payload
                .queue
                .into_iter()
                .map(|item| item.id.trim().to_string())
                .filter(|id| !id.is_empty())
                .take(100)
                .collect()
        })
        .unwrap_or_default();
    payload
}

fn operations_export_dataset_token(value: &str) -> &'static str {
    match value.trim() {
        "exceptions" => "exceptions",
        "data_quality" => "data_quality",
        _ => "command_center",
    }
}

fn operations_export_format_token(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "json" => "json",
        "excel" | "xls" | "xlsx" => "excel",
        _ => "csv",
    }
}

fn operations_queue_token(value: &str) -> &'static str {
    match value.trim() {
        "blocked" => "blocked",
        "due_soon" => "due_soon",
        "unassigned" | "unassigned_work" => "unassigned_work",
        "revenue" => "revenue",
        _ => "all",
    }
}

fn operations_permissions_allow_export(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.export" | "operations.admin" | "search.admin"
        )
    })
}

fn operations_permissions_allow_shared_saved_views(permissions: &[String]) -> bool {
    permissions
        .iter()
        .any(|permission| matches!(permission.as_str(), "operations.admin" | "search.admin"))
}

fn command_center_default_saved_view_id() -> String {
    "all_operations-default".to_string()
}

fn command_center_role_saved_view_roles() -> [&'static str; 7] {
    [
        "dispatcher",
        "tracking",
        "documents",
        "billing",
        "manager",
        "my_work",
        "all_operations",
    ]
}

fn command_center_saved_view_scope_allowed(scope: &str, permissions: &[String]) -> bool {
    scope != "company" || operations_permissions_allow_shared_saved_views(permissions)
}

fn command_center_saved_views_from_response(
    response: OperationsSavedViewsResponse,
) -> Vec<OperationsSavedView> {
    response
        .default_views
        .into_iter()
        .chain(response.custom_views)
        .collect()
}

fn command_center_saved_view_role_label(role: &str) -> &'static str {
    match role {
        "dispatcher" => "Dispatcher",
        "tracking" => "Tracking",
        "documents" | "document" => "Documents",
        "billing" => "Billing",
        "manager" => "Manager",
        "my_work" => "My Work",
        "all_operations" => "All Operations",
        _ => "Operations",
    }
}

fn command_center_saved_view_display_label(view: &OperationsSavedView) -> String {
    format!(
        "{} - {}",
        command_center_saved_view_role_label(&view.role),
        view.label.trim()
    )
}

fn command_center_saved_view_is_default(view: &OperationsSavedView) -> bool {
    view.scope == "default" || view.view_id.ends_with("-default")
}

fn command_center_saved_view_can_mutate(
    view: &OperationsSavedView,
    permissions: &[String],
) -> bool {
    !command_center_saved_view_is_default(view)
        && command_center_saved_view_scope_allowed(&view.scope, permissions)
}

fn command_center_saved_view_toolbar_state(
    active_view: Option<&OperationsSavedView>,
    permissions: &[String],
    pending: bool,
    loaded: bool,
) -> CommandCenterSavedViewToolbarState {
    let active_label = active_view
        .map(command_center_saved_view_display_label)
        .unwrap_or_else(|| "All Operations - All Operations".to_string());
    let can_mutate_active = active_view
        .map(|view| command_center_saved_view_can_mutate(view, permissions))
        .unwrap_or(false);
    let enabled = loaded && !pending;
    CommandCenterSavedViewToolbarState {
        active_label,
        reset_enabled: enabled,
        save_enabled: enabled,
        update_enabled: enabled && can_mutate_active,
        delete_enabled: enabled && can_mutate_active,
        reset_label: "Reset saved view",
        save_label: "Save current view",
        update_label: "Update active view",
        delete_label: "Delete active view",
    }
}

fn command_center_saved_view_current_filters(
    queue: &str,
    module: Option<&str>,
    ownership_filters: &OperationsOwnershipFilters,
) -> serde_json::Value {
    let mut filters = serde_json::Map::new();
    if !queue.trim().is_empty() && queue != "all" {
        filters.insert("queue".to_string(), serde_json::json!(queue.trim()));
    }
    if let Some(module) = module.map(str::trim).filter(|module| !module.is_empty()) {
        filters.insert("module".to_string(), serde_json::json!(module));
    }
    let search_text = ownership_filters.search_text.trim();
    if !search_text.is_empty() {
        filters.insert("q".to_string(), serde_json::json!(search_text));
    }
    for (key, value) in [
        ("owner", ownership_filters.owner.as_str()),
        (
            "responsible_role",
            ownership_filters.responsible_role.as_str(),
        ),
        ("severity", ownership_filters.severity.as_str()),
        ("due_window", ownership_filters.due_window.as_str()),
        ("blocker_state", ownership_filters.blocker_state.as_str()),
        (
            "assignment_state",
            ownership_filters.assignment_state.as_str(),
        ),
        (
            "assignment_source",
            ownership_filters.assignment_source.as_str(),
        ),
        (
            "customer_priority",
            ownership_filters.customer_priority.as_str(),
        ),
        ("blocked_state", ownership_filters.blocked_state.as_str()),
    ] {
        let value = ownership_filter_token(value);
        if !value.is_empty() {
            filters.insert(key.to_string(), serde_json::json!(value));
        }
    }
    serde_json::Value::Object(filters)
}

fn command_center_saved_view_slug(label: &str) -> String {
    let slug = label
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "command-center-view".to_string()
    } else {
        slug.chars().take(48).collect()
    }
}

fn command_center_saved_view_idempotency_key(action: &str, view_id: &str) -> String {
    format!(
        "command-center-saved-view:{}:{}",
        action,
        view_id
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
            .take(80)
            .collect::<String>()
    )
}

fn command_center_saved_view_request(
    view_id: String,
    label: String,
    sort: &str,
    queue: &str,
    module: Option<&str>,
    ownership_filters: &OperationsOwnershipFilters,
    existing: Option<&OperationsSavedView>,
) -> OperationsSavedViewMutationRequest {
    let filters = command_center_saved_view_current_filters(queue, module, ownership_filters);
    OperationsSavedViewMutationRequest {
        view_id,
        role: existing
            .map(|view| view.role.clone())
            .unwrap_or_else(|| "all_operations".to_string()),
        label: label.trim().to_string(),
        scope: existing
            .map(|view| view.scope.clone())
            .unwrap_or_else(|| "user".to_string()),
        module: module
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| existing.map(|view| view.module.clone()))
            .unwrap_or_else(|| "all".to_string()),
        filters,
        sort: operations_sort_token(sort).to_string(),
        columns: existing
            .map(|view| view.columns.clone())
            .filter(|columns| !columns.is_empty())
            .unwrap_or_else(|| {
                vec![
                    "module".to_string(),
                    "customer".to_string(),
                    "owner".to_string(),
                    "next_action".to_string(),
                ]
            }),
        density: existing
            .map(|view| view.density.clone())
            .filter(|density| !density.trim().is_empty())
            .unwrap_or_else(|| "compact".to_string()),
        inspector_state: existing
            .map(|view| view.inspector_state.clone())
            .unwrap_or_else(|| serde_json::json!({ "open": true })),
    }
}

fn command_center_saved_view_string_filter(
    filters: &serde_json::Value,
    key: &str,
) -> Option<String> {
    filters
        .get(key)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn command_center_saved_view_selection(
    view: &OperationsSavedView,
) -> CommandCenterSavedViewSelection {
    let queue = command_center_saved_view_string_filter(&view.filters, "queue")
        .unwrap_or_else(|| "all".to_string());
    let module = command_center_saved_view_string_filter(&view.filters, "module").or_else(|| {
        (view.module != "all" && view.module != "billing").then(|| view.module.clone())
    });
    CommandCenterSavedViewSelection {
        sort: operations_sort_token(&view.sort).to_string(),
        queue,
        module,
        ownership_filters: OperationsOwnershipFilters {
            search_text: command_center_saved_view_string_filter(&view.filters, "q")
                .unwrap_or_default(),
            owner: command_center_saved_view_string_filter(&view.filters, "owner")
                .unwrap_or_default(),
            responsible_role: command_center_saved_view_string_filter(
                &view.filters,
                "responsible_role",
            )
            .unwrap_or_default(),
            severity: command_center_saved_view_string_filter(&view.filters, "severity")
                .unwrap_or_default(),
            due_window: command_center_saved_view_string_filter(&view.filters, "due_window")
                .unwrap_or_default(),
            blocker_state: command_center_saved_view_string_filter(&view.filters, "blocker_state")
                .unwrap_or_default(),
            assignment_state: command_center_saved_view_string_filter(
                &view.filters,
                "assignment_state",
            )
            .unwrap_or_default(),
            assignment_source: command_center_saved_view_string_filter(
                &view.filters,
                "assignment_source",
            )
            .unwrap_or_default(),
            customer_priority: command_center_saved_view_string_filter(
                &view.filters,
                "customer_priority",
            )
            .unwrap_or_default(),
            blocked_state: command_center_saved_view_string_filter(&view.filters, "blocked_state")
                .unwrap_or_default(),
        },
    }
}

fn command_center_saved_view_route_query(view: &OperationsSavedView) -> String {
    let selection = command_center_saved_view_selection(view);
    command_center_route(
        &selection.sort,
        &selection.queue,
        selection.module.as_deref(),
        &selection.ownership_filters,
        None,
    )
}

fn operations_permissions_allow_owner_assignment(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.assign_owner"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_mark_reviewed(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.mark_reviewed"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_escalation(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.escalate"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_snooze(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.snooze"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_request_update(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.request_update"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_resolve_exception(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.resolve_exception"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_retry_handoff(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.retry_handoff"
                | "operations.handoffs.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_exception_handoff(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.exception_handoff"
                | "operations.handoffs.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_internal_comments(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.comments"
                | "operations.comments.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_create_linked_task(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.create_linked_task"
                | "tasks.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn command_center_assign_owner_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/assign-owner",
        command_center_path_segment(item_id)
    )
}

fn command_center_escalate_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/escalate",
        command_center_path_segment(item_id)
    )
}

fn command_center_snooze_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/snooze",
        command_center_path_segment(item_id)
    )
}

fn command_center_request_update_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/request-update",
        command_center_path_segment(item_id)
    )
}

fn command_center_resolve_exception_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/resolve-exception",
        command_center_path_segment(item_id)
    )
}

fn command_center_retry_handoff_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/retry-handoff",
        command_center_path_segment(item_id)
    )
}

fn command_center_exception_handoff_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/exception-handoff",
        command_center_path_segment(item_id)
    )
}

fn command_center_exception_handoff_decision_route(item_id: &str, handoff_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/exception-handoff/{}/decision",
        command_center_path_segment(item_id),
        command_center_path_segment(handoff_id)
    )
}

fn command_center_internal_comments_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/internal-comments",
        command_center_path_segment(item_id)
    )
}

fn command_center_create_linked_task_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/create-linked-task",
        command_center_path_segment(item_id)
    )
}

fn command_center_selected_activity_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/activity?limit=5",
        command_center_path_segment(item_id)
    )
}

fn command_center_selected_audit_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/audit?limit=5",
        command_center_path_segment(item_id)
    )
}

fn command_center_selected_audit_export_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/audit/export",
        command_center_path_segment(item_id)
    )
}

fn command_center_selected_related_records_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/related-records",
        command_center_path_segment(item_id)
    )
}

fn command_center_selected_permitted_actions_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/permitted-actions",
        command_center_path_segment(item_id)
    )
}

fn command_center_selected_source_summary_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/source-summary",
        command_center_path_segment(item_id)
    )
}

fn command_center_mark_reviewed_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/mark-reviewed",
        command_center_path_segment(item_id)
    )
}

fn command_center_path_segment(value: &str) -> String {
    value
        .trim()
        .replace('%', "%25")
        .replace('/', "%2F")
        .replace('?', "%3F")
        .replace('#', "%23")
}

fn command_center_assign_owner_payload(
    item: &CommandCenterItem,
    owner: &str,
    reason: &str,
) -> CommandCenterAssignOwnerRequest {
    CommandCenterAssignOwnerRequest {
        owner: owner.trim().to_string(),
        reason: reason.trim().to_string(),
        expected_owner: Some(item.assigned_owner.clone()),
    }
}

fn command_center_mark_reviewed_payload(
    item: &CommandCenterItem,
    reason: &str,
) -> CommandCenterMarkReviewedRequest {
    CommandCenterMarkReviewedRequest {
        reason: reason.trim().to_string(),
        expected_source_hash: item.review_source_hash.trim().to_string(),
    }
}

fn command_center_escalation_payload(
    manager_queue: &str,
    reason_code: &str,
    reason: &str,
    severity: &str,
    next_action: &str,
    due_time: &str,
) -> CommandCenterEscalationRequest {
    CommandCenterEscalationRequest {
        manager_queue: manager_queue.trim().to_string(),
        reason_code: reason_code.trim().to_string(),
        reason: reason.trim().to_string(),
        severity: severity.trim().to_string(),
        next_action: next_action.trim().to_string(),
        due_time: due_time.trim().to_string(),
    }
}

fn command_center_snooze_payload(snoozed_until: &str, reason: &str) -> CommandCenterSnoozeRequest {
    CommandCenterSnoozeRequest {
        snoozed_until: snoozed_until.trim().to_string(),
        reason: reason.trim().to_string(),
    }
}

fn command_center_request_update_payload(
    channel: &str,
    requested_party: &str,
    due_time: &str,
    message_template: &str,
    reason: &str,
) -> CommandCenterRequestUpdateRequest {
    CommandCenterRequestUpdateRequest {
        channel: channel.trim().to_string(),
        requested_party: requested_party.trim().to_string(),
        due_time: due_time.trim().to_string(),
        message_template: message_template.trim().to_string(),
        reason: reason.trim().to_string(),
    }
}

fn command_center_resolve_exception_payload(
    reason: &str,
    resolution_note: &str,
    evidence_link: &str,
) -> CommandCenterResolveExceptionRequest {
    let evidence_link = evidence_link
        .trim()
        .is_empty()
        .then(|| None)
        .unwrap_or_else(|| Some(evidence_link.trim().to_string()));
    CommandCenterResolveExceptionRequest {
        reason: reason.trim().to_string(),
        resolution_note: resolution_note.trim().to_string(),
        evidence_link,
    }
}

fn command_center_retry_handoff_payload(reason: &str) -> CommandCenterRetryHandoffRequest {
    CommandCenterRetryHandoffRequest {
        reason: reason.trim().to_string(),
    }
}

fn command_center_exception_handoff_payload(
    from_owner: &str,
    to_owner: &str,
    due_time: &str,
    current_blocker_state: &str,
    next_action: &str,
    reason: &str,
) -> CommandCenterExceptionHandoffRequest {
    CommandCenterExceptionHandoffRequest {
        from_owner: from_owner.trim().to_string(),
        to_owner: to_owner.trim().to_string(),
        due_time: due_time.trim().to_string(),
        current_blocker_state: current_blocker_state.trim().to_string(),
        next_action: next_action.trim().to_string(),
        reason: reason.trim().to_string(),
    }
}

fn command_center_exception_handoff_decision_payload(
    decision: &str,
    reason: &str,
) -> CommandCenterExceptionHandoffDecisionRequest {
    CommandCenterExceptionHandoffDecisionRequest {
        decision: decision.trim().to_string(),
        reason: reason.trim().to_string(),
    }
}

fn command_center_internal_comment_payload(body: &str) -> CommandCenterInternalCommentRequest {
    CommandCenterInternalCommentRequest {
        body: body.trim().to_string(),
    }
}

fn command_center_create_linked_task_payload(
    owner: &str,
    due_time: &str,
    severity: &str,
    next_action: &str,
    reason: &str,
) -> CommandCenterCreateLinkedTaskRequest {
    CommandCenterCreateLinkedTaskRequest {
        reason: reason.trim().to_string(),
        owner: optional_trimmed_string(owner),
        due_time: optional_trimmed_string(due_time),
        severity: optional_trimmed_string(severity),
        next_action: optional_trimmed_string(next_action),
    }
}

#[allow(clippy::too_many_arguments)]
fn command_center_severity_policy_payload(
    customer: &str,
    module: &str,
    sla_type: &str,
    revenue_priority: &str,
    blocker_type: &str,
    source_route: &str,
    escalation_rule: &str,
    severity: &str,
    priority_boost: &str,
    effective_at: &str,
    owner: &str,
    reason: &str,
    rollback_note: &str,
) -> CommandCenterSeverityPolicyRequest {
    CommandCenterSeverityPolicyRequest {
        customer: optional_trimmed_string(customer),
        module: optional_trimmed_string(module),
        sla_type: optional_trimmed_string(sla_type),
        revenue_priority: optional_trimmed_string(revenue_priority),
        blocker_type: optional_trimmed_string(blocker_type),
        source_route: optional_trimmed_string(source_route),
        escalation_rule: optional_trimmed_string(escalation_rule),
        severity: severity.trim().to_string(),
        priority_boost: priority_boost.trim().parse::<i32>().unwrap_or(0),
        effective_at: effective_at.trim().to_string(),
        owner: owner.trim().to_string(),
        reason: reason.trim().to_string(),
        rollback_note: rollback_note.trim().to_string(),
        active: Some(true),
    }
}

#[allow(clippy::too_many_arguments)]
fn command_center_incident_mode_payload(
    incident_state: &str,
    affected_modules: &str,
    severity: &str,
    summary: &str,
    operator_guidance: &str,
    runbook_url: &str,
    owner: &str,
    reason: &str,
    next_update_at: &str,
) -> CommandCenterIncidentModeRequest {
    CommandCenterIncidentModeRequest {
        incident_state: incident_state.trim().to_string(),
        affected_modules: affected_modules
            .split(',')
            .map(str::trim)
            .filter(|module| !module.is_empty())
            .map(ToOwned::to_owned)
            .collect(),
        severity: severity.trim().to_string(),
        summary: summary.trim().to_string(),
        operator_guidance: operator_guidance.trim().to_string(),
        runbook_url: runbook_url.trim().to_string(),
        owner: owner.trim().to_string(),
        reason: reason.trim().to_string(),
        next_update_at: next_update_at.trim().to_string(),
        active: Some(true),
    }
}

#[allow(clippy::too_many_arguments)]
fn command_center_customer_priority_override_payload(
    item_id: &str,
    customer: &str,
    priority: &str,
    expires_at: &str,
    owner: &str,
    reason: &str,
    audit_reference: &str,
) -> CommandCenterCustomerPriorityOverrideRequest {
    CommandCenterCustomerPriorityOverrideRequest {
        item_id: optional_trimmed_string(item_id),
        customer: customer.trim().to_string(),
        priority: priority.trim().to_string(),
        expires_at: expires_at.trim().to_string(),
        owner: owner.trim().to_string(),
        reason: reason.trim().to_string(),
        audit_reference: audit_reference.trim().to_string(),
        active: Some(true),
    }
}

fn command_center_shift_closeout_payload(
    closeout_notes: &str,
    next_shift_owner: &str,
    unresolved_risk_accepted: bool,
    manager_signoff: bool,
    closeout_at: &str,
) -> CommandCenterShiftCloseoutRequest {
    CommandCenterShiftCloseoutRequest {
        closeout_notes: closeout_notes.trim().to_string(),
        next_shift_owner: next_shift_owner.trim().to_string(),
        unresolved_risk_accepted,
        manager_signoff,
        closeout_at: closeout_at.trim().to_string(),
    }
}

fn optional_trimmed_string(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

async fn post_command_center_owner_assignment(
    item_id: &str,
    payload: CommandCenterAssignOwnerRequest,
) -> Result<CommandCenterAssignOwnerResponse, String> {
    let request = Request::post(&command_center_assign_owner_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_ASSIGN_OWNER_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-owner-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_owner_assignment_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_owner_assignment_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterAssignOwnerResponse>()
            .await
            .map_err(|_| "operations_command_center_owner_assignment_response_failed".to_string())
    } else {
        Err(command_center_assignment_error_code(response.status()))
    }
}

async fn post_command_center_mark_reviewed(
    item_id: &str,
    payload: CommandCenterMarkReviewedRequest,
) -> Result<CommandCenterMarkReviewedResponse, String> {
    let request = Request::post(&command_center_mark_reviewed_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_MARK_REVIEWED_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-review-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_review_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_review_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterMarkReviewedResponse>()
            .await
            .map_err(|_| "operations_command_center_review_response_failed".to_string())
    } else {
        Err(command_center_review_error_code(response.status()))
    }
}

async fn post_command_center_escalation(
    item_id: &str,
    payload: CommandCenterEscalationRequest,
) -> Result<CommandCenterEscalationResponse, String> {
    let request = Request::post(&command_center_escalate_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_ESCALATE_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-escalate-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_escalation_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_escalation_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterEscalationResponse>()
            .await
            .map_err(|_| "operations_command_center_escalation_response_failed".to_string())
    } else {
        Err(command_center_escalation_error_code(response.status()))
    }
}

async fn post_command_center_snooze(
    item_id: &str,
    payload: CommandCenterSnoozeRequest,
) -> Result<CommandCenterSnoozeResponse, String> {
    let request = Request::post(&command_center_snooze_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_SNOOZE_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-snooze-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_snooze_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_snooze_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterSnoozeResponse>()
            .await
            .map_err(|_| "operations_command_center_snooze_response_failed".to_string())
    } else {
        Err(command_center_snooze_error_code(response.status()))
    }
}

async fn post_command_center_request_update(
    item_id: &str,
    payload: CommandCenterRequestUpdateRequest,
) -> Result<CommandCenterRequestUpdateResponse, String> {
    let request = Request::post(&command_center_request_update_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_REQUEST_UPDATE_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-request-update-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_request_update_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_request_update_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterRequestUpdateResponse>()
            .await
            .map_err(|_| "operations_command_center_request_update_response_failed".to_string())
    } else {
        Err(command_center_request_update_error_code(response.status()))
    }
}

async fn post_command_center_resolve_exception(
    item_id: &str,
    payload: CommandCenterResolveExceptionRequest,
) -> Result<CommandCenterResolveExceptionResponse, String> {
    let request = Request::post(&command_center_resolve_exception_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_RESOLVE_EXCEPTION_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-resolve-exception-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_resolution_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_resolution_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterResolveExceptionResponse>()
            .await
            .map_err(|_| "operations_command_center_resolution_response_failed".to_string())
    } else {
        Err(command_center_resolve_exception_error_code(
            response.status(),
        ))
    }
}

async fn post_command_center_retry_handoff(
    item_id: &str,
    payload: CommandCenterRetryHandoffRequest,
) -> Result<CommandCenterRetryHandoffResponse, String> {
    let request = Request::post(&command_center_retry_handoff_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_RETRY_HANDOFF_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-retry-handoff-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_retry_handoff_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_retry_handoff_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterRetryHandoffResponse>()
            .await
            .map_err(|_| "operations_command_center_retry_handoff_response_failed".to_string())
    } else {
        Err(command_center_retry_handoff_error_code(response.status()))
    }
}

async fn post_command_center_exception_handoff(
    item_id: &str,
    payload: CommandCenterExceptionHandoffRequest,
) -> Result<CommandCenterExceptionHandoffResponse, String> {
    let request = Request::post(&command_center_exception_handoff_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_EXCEPTION_HANDOFF_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-exception-handoff-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_exception_handoff_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_exception_handoff_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterExceptionHandoffResponse>()
            .await
            .map_err(|_| "operations_command_center_exception_handoff_response_failed".to_string())
    } else {
        Err(command_center_exception_handoff_error_code(
            response.status(),
        ))
    }
}

async fn post_command_center_exception_handoff_decision(
    item_id: &str,
    handoff_id: &str,
    payload: CommandCenterExceptionHandoffDecisionRequest,
) -> Result<CommandCenterExceptionHandoffDecisionResponse, String> {
    let request = Request::post(&command_center_exception_handoff_decision_route(
        item_id, handoff_id,
    ))
    .header(
        "x-sabertms-csrf",
        COMMAND_CENTER_EXCEPTION_HANDOFF_DECISION_CSRF,
    )
    .header(
        "idempotency-key",
        &format!(
            "command-center-exception-handoff-decision-{}-{}-{}",
            command_center_path_segment(item_id),
            command_center_path_segment(handoff_id),
            js_sys::Date::now() as i64
        ),
    )
    .json(&payload)
    .map_err(|_| {
        "operations_command_center_exception_handoff_decision_request_failed".to_string()
    })?;
    let response = request.send().await.map_err(|_| {
        "operations_command_center_exception_handoff_decision_request_failed".to_string()
    })?;
    if response.ok() {
        response
            .json::<CommandCenterExceptionHandoffDecisionResponse>()
            .await
            .map_err(|_| {
                "operations_command_center_exception_handoff_decision_response_failed".to_string()
            })
    } else {
        Err(command_center_exception_handoff_error_code(
            response.status(),
        ))
    }
}

async fn post_command_center_internal_comment(
    item_id: &str,
    payload: CommandCenterInternalCommentRequest,
) -> Result<CommandCenterInternalCommentMutationResponse, String> {
    let request = Request::post(&command_center_internal_comments_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_INTERNAL_COMMENTS_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-comment-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_comment_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_comment_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterInternalCommentMutationResponse>()
            .await
            .map_err(|_| "operations_command_center_comment_response_failed".to_string())
    } else {
        Err(command_center_internal_comment_error_code(
            response.status(),
        ))
    }
}

async fn post_command_center_create_linked_task(
    item_id: &str,
    payload: CommandCenterCreateLinkedTaskRequest,
) -> Result<CommandCenterCreateLinkedTaskResponse, String> {
    let request = Request::post(&command_center_create_linked_task_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_CREATE_LINKED_TASK_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-create-task-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_linked_task_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_linked_task_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterCreateLinkedTaskResponse>()
            .await
            .map_err(|_| "operations_command_center_linked_task_response_failed".to_string())
    } else {
        Err(command_center_create_linked_task_error_code(
            response.status(),
        ))
    }
}

async fn fetch_command_center_selected_hydration(item_id: &str) -> CommandCenterSelectedHydration {
    let mut hydration = CommandCenterSelectedHydration {
        item_id: item_id.to_string(),
        redaction_state: "visible".to_string(),
        ..CommandCenterSelectedHydration::default()
    };

    match fetch_command_center_source_summary(item_id).await {
        Ok(response) => {
            hydration.stale_selection |= response.stale_selection;
            hydration.redaction_state = command_center_merge_redaction(
                &hydration.redaction_state,
                &response.redaction_state,
            );
            hydration.source_summary = Some(response);
        }
        Err(CommandCenterHydrationError::Stale) => hydration.stale_selection = true,
        Err(CommandCenterHydrationError::Failed) => hydration.partial_failure = true,
    }
    match fetch_command_center_related_records(item_id).await {
        Ok(response) => {
            hydration.stale_selection |= response.stale_selection;
            hydration.redaction_state = command_center_merge_redaction(
                &hydration.redaction_state,
                &response.redaction_state,
            );
            hydration.related_records = response.related_records;
        }
        Err(CommandCenterHydrationError::Stale) => hydration.stale_selection = true,
        Err(CommandCenterHydrationError::Failed) => hydration.partial_failure = true,
    }
    match fetch_command_center_permitted_actions(item_id).await {
        Ok(response) => {
            hydration.stale_selection |= response.stale_selection;
            hydration.permitted_actions = response.actions;
        }
        Err(CommandCenterHydrationError::Stale) => hydration.stale_selection = true,
        Err(CommandCenterHydrationError::Failed) => hydration.partial_failure = true,
    }
    match fetch_command_center_activity(item_id).await {
        Ok(response) => {
            hydration.stale_selection |= response.stale_selection;
            hydration.redaction_state = command_center_merge_redaction(
                &hydration.redaction_state,
                &response.redaction_state,
            );
            hydration.activity_next_page_path = response.next_page_path;
            hydration.activity = response.activity;
        }
        Err(CommandCenterHydrationError::Stale) => hydration.stale_selection = true,
        Err(CommandCenterHydrationError::Failed) => hydration.partial_failure = true,
    }
    match fetch_command_center_audit(item_id).await {
        Ok(response) => {
            hydration.stale_selection |= response.stale_selection;
            hydration.redaction_state = command_center_merge_redaction(
                &hydration.redaction_state,
                &response.redaction_state,
            );
            hydration.audit_next_page_path = response.next_page_path;
            hydration.audit_export_route = response.export_route;
            hydration.audit_export_permitted = response.export_permitted;
            hydration.audit = response.audit;
        }
        Err(CommandCenterHydrationError::Stale) => hydration.stale_selection = true,
        Err(CommandCenterHydrationError::Failed) => hydration.partial_failure = true,
    }
    match fetch_command_center_internal_comments(item_id).await {
        Ok(response) => {
            hydration.stale_selection |= response.stale_selection;
            hydration.redaction_state = command_center_merge_redaction(
                &hydration.redaction_state,
                &response.redaction_state,
            );
            hydration.internal_comments_redaction_state = response.redaction_state;
            hydration.internal_comments = response.comments;
        }
        Err(CommandCenterHydrationError::Stale) => hydration.stale_selection = true,
        Err(CommandCenterHydrationError::Failed) => hydration.partial_failure = true,
    }

    hydration
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommandCenterHydrationError {
    Stale,
    Failed,
}

async fn fetch_command_center_source_summary(
    item_id: &str,
) -> Result<CommandCenterSourceSummaryResponse, CommandCenterHydrationError> {
    fetch_command_center_json(&command_center_selected_source_summary_route(item_id)).await
}

async fn fetch_command_center_related_records(
    item_id: &str,
) -> Result<CommandCenterRelatedRecordsResponse, CommandCenterHydrationError> {
    fetch_command_center_json(&command_center_selected_related_records_route(item_id)).await
}

async fn fetch_command_center_permitted_actions(
    item_id: &str,
) -> Result<CommandCenterPermittedActionsResponse, CommandCenterHydrationError> {
    fetch_command_center_json(&command_center_selected_permitted_actions_route(item_id)).await
}

async fn fetch_command_center_activity(
    item_id: &str,
) -> Result<CommandCenterSelectedActivityResponse, CommandCenterHydrationError> {
    fetch_command_center_json(&command_center_selected_activity_route(item_id)).await
}

async fn fetch_command_center_audit(
    item_id: &str,
) -> Result<CommandCenterSelectedAuditResponse, CommandCenterHydrationError> {
    fetch_command_center_json(&command_center_selected_audit_route(item_id)).await
}

async fn fetch_command_center_internal_comments(
    item_id: &str,
) -> Result<CommandCenterInternalCommentsResponse, CommandCenterHydrationError> {
    fetch_command_center_json(&command_center_internal_comments_route(item_id)).await
}

async fn fetch_command_center_json<T: for<'de> Deserialize<'de>>(
    route: &str,
) -> Result<T, CommandCenterHydrationError> {
    let response = Request::get(route)
        .send()
        .await
        .map_err(|_| CommandCenterHydrationError::Failed)?;
    if response.status() == 404 {
        return Err(CommandCenterHydrationError::Stale);
    }
    if !response.ok() {
        return Err(CommandCenterHydrationError::Failed);
    }
    response
        .json::<T>()
        .await
        .map_err(|_| CommandCenterHydrationError::Failed)
}

fn command_center_merge_redaction(current: &str, next: &str) -> String {
    if current == "restricted" || next == "restricted" {
        "restricted".to_string()
    } else {
        "visible".to_string()
    }
}

fn apply_command_center_assignment_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterAssignOwnerResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_assignment_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_assignment_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_assignment_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterAssignOwnerResponse,
) {
    item.assigned_owner = response.assigned_owner.clone();
    item.assignment_state = response.assignment_state.clone();
    item.assignment_source = response.assignment_source.clone();
    item.blocked_state = response.blocked_state.clone();
}

fn apply_command_center_review_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterMarkReviewedResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_review_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_review_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_review_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterMarkReviewedResponse,
) {
    item.review_state = response.review_state.clone();
    item.reviewed_by = Some(response.reviewed_by.clone());
    item.reviewed_at = Some(response.reviewed_at.clone());
    item.review_reason = Some(response.reason.clone());
    item.review_source_hash = response.source_hash.clone();
}

fn apply_command_center_escalation_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterEscalationResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_escalation_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_escalation_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_escalation_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterEscalationResponse,
) {
    item.escalation_state = response.escalation_state.clone();
    item.escalation_owner = response.escalation_owner.clone();
    item.escalation_reason_code = Some(response.reason_code.clone());
    item.escalation_reason = Some(response.reason.clone());
    item.escalation_due_time = Some(response.due_time.clone());
    item.severity = response.severity.clone();
    item.next_action = response.next_action.clone();
}

fn apply_command_center_snooze_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterSnoozeResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_snooze_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_snooze_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_snooze_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterSnoozeResponse,
) {
    item.snooze_state = response.snooze_state.clone();
    item.snoozed_by = Some(response.snoozed_by.clone());
    item.snoozed_until = Some(response.snoozed_until.clone());
    item.snooze_reason = Some(response.reason.clone());
}

fn apply_command_center_request_update_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterRequestUpdateResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_request_update_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_request_update_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_request_update_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterRequestUpdateResponse,
) {
    item.update_request_state = response.update_request_state.clone();
    item.last_update_requested_party = Some(response.requested_party.clone());
    item.last_update_request_channel = Some(response.channel.clone());
    item.last_update_request_due_time = Some(response.due_time.clone());
    item.last_update_request_template = Some(response.message_template.clone());
    item.last_update_requested_by = Some(response.requested_by.clone());
    item.last_update_requested_at = Some(response.requested_at.clone());
}

fn apply_command_center_resolution_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterResolveExceptionResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_resolution_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_resolution_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_resolution_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterResolveExceptionResponse,
) {
    item.resolution_state = response.resolution_state.clone();
    item.resolved_by = Some(response.resolved_by.clone());
    item.resolved_at = Some(response.resolved_at.clone());
    item.resolution_reason = Some(response.reason.clone());
    item.resolution_note = Some(response.resolution_note.clone());
    item.resolution_evidence_link = response.evidence_link.clone();
    item.status = response.status.clone();
    item.blocking_state = response.blocking_state.clone();
    item.blocked_state = response.blocked_state.clone();
    item.next_action = response.next_action.clone();
}

fn apply_command_center_retry_handoff_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterRetryHandoffResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_retry_handoff_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_retry_handoff_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_retry_handoff_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterRetryHandoffResponse,
) {
    item.handoff_retry_state = response.retry_state.clone();
    item.handoff_retry_eligible = response.retry_eligible;
    item.handoff_retry_skipped_reason = response.skipped_reason.clone();
    item.handoff_retry_blocked_reason = response.blocked_reason.clone();
    item.handoff_retry_requested_by = Some(response.retry_requested_by.clone());
    item.handoff_retry_requested_at = Some(response.retry_requested_at.clone());
    item.handoff_retry_locked_until = response.retry_locked_until.clone();
    item.status = response.status.clone();
    item.next_action = response.next_action.clone();
}

fn apply_command_center_exception_handoff_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterExceptionHandoffResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_exception_handoff_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_exception_handoff_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_exception_handoff_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterExceptionHandoffResponse,
) {
    item.exception_handoff_state = response.handoff_state.clone();
    item.exception_handoff_id = Some(response.handoff_id.clone());
    item.exception_handoff_from_owner = Some(response.from_owner.clone());
    item.exception_handoff_to_owner = Some(response.to_owner.clone());
    item.exception_handoff_due_time = Some(response.due_time.clone());
    item.exception_handoff_blocker_state = Some(response.current_blocker_state.clone());
    item.exception_handoff_next_action = Some(response.next_action.clone());
    item.exception_handoff_reason = Some(response.reason.clone());
    item.exception_handoff_created_by = Some(response.created_by.clone());
    item.exception_handoff_created_at = Some(response.created_at.clone());
    item.assigned_owner = response.to_owner.clone();
    item.assignment_state = "handoff_pending".to_string();
    item.assignment_source = "command_center_exception_handoff".to_string();
    item.blocked_state = response.current_blocker_state.clone();
    item.next_action = response.next_action.clone();
}

fn apply_command_center_exception_handoff_decision_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterExceptionHandoffDecisionResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_exception_handoff_decision_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_exception_handoff_decision_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_exception_handoff_decision_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterExceptionHandoffDecisionResponse,
) {
    item.exception_handoff_state = response.handoff_state.clone();
    if response.handoff_state != "pending" {
        item.exception_handoff_id = None;
    }
    item.assigned_owner = response.assigned_owner.clone();
    item.next_action = response.next_action.clone();
}

fn apply_command_center_internal_comment_to_hydration(
    selected_hydration: RwSignal<Option<CommandCenterSelectedHydration>>,
    response: &CommandCenterInternalCommentMutationResponse,
) {
    let _ = selected_hydration.try_update(|hydration| {
        if let Some(hydration) = hydration {
            if hydration.item_id == response.item_id {
                hydration
                    .internal_comments
                    .insert(0, response.comment.clone());
                hydration.internal_comments.truncate(5);
                hydration.internal_comments_redaction_state = "visible".to_string();
            }
        }
    });
}

fn apply_command_center_create_linked_task_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterCreateLinkedTaskResponse,
) {
    let _ = data.try_update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_create_linked_task_to_item(item, response);
                }
            }
        }
    });
    let _ = selected_item.try_update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_create_linked_task_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_create_linked_task_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterCreateLinkedTaskResponse,
) {
    item.linked_task_state = response.task_state.clone();
    item.linked_task_id = Some(response.task_id.clone());
    item.linked_task_route = Some(response.task_route.clone());
    item.linked_task_owner = Some(response.task_owner.clone());
    item.linked_task_due_time = response.due_time.clone();
    item.linked_task_reason = Some(response.reason.clone());
    item.linked_task_created_by = Some(response.created_by.clone());
    item.linked_task_created_at = Some(response.created_at.clone());
}

fn command_center_resolution_blocked(item: &CommandCenterItem) -> bool {
    !command_center_block_state_clear(&item.blocking_state)
        || !command_center_block_state_clear(&item.blocked_state)
}

fn command_center_block_state_clear(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "clear" | "none" | "resolved" | "not_blocked" | "no_blockers"
    )
}

fn command_center_snooze_blocked(item: &CommandCenterItem) -> bool {
    let module = item.module.trim().to_ascii_lowercase();
    let role = item.responsible_role.trim().to_ascii_lowercase();
    let blocked_state = item.blocked_state.trim().to_ascii_lowercase();
    matches!(module.as_str(), "safety" | "compliance" | "security")
        || item.severity.trim().eq_ignore_ascii_case("critical")
        || matches!(
            item.customer_priority.trim().to_ascii_lowercase().as_str(),
            "critical" | "expedite" | "vip"
        )
        || ((module == "billing" || role == "billing")
            && matches!(
                blocked_state.as_str(),
                "ownership_blocked" | "billing_hold" | "hold"
            ))
}

fn command_center_resolve_exception_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_resolution_not_permitted",
        404 => "operations_command_center_item_not_found",
        422 => "operations_command_center_resolution_blockers_open",
        _ => "operations_command_center_resolution_failed",
    }
    .to_string()
}

fn command_center_resolve_exception_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_resolution_blockers_open" => {
            "Resolve the open blockers before closing this work."
        }
        "operations_command_center_resolution_not_permitted" => "Resolve action is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Resolve action failed.",
    }
}

fn command_center_retry_handoff_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_retry_handoff_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_retry_handoff_locked",
        _ => "operations_command_center_retry_handoff_failed",
    }
    .to_string()
}

fn command_center_retry_handoff_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_retry_handoff_locked" => {
            "Retry is already queued for this handoff."
        }
        "operations_command_center_retry_handoff_not_permitted" => "Retry action is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Retry action failed.",
    }
}

fn command_center_exception_handoff_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_exception_handoff_not_permitted",
        404 => "operations_command_center_exception_handoff_not_found",
        409 => "operations_command_center_exception_handoff_duplicate_unresolved",
        _ => "operations_command_center_exception_handoff_failed",
    }
    .to_string()
}

fn command_center_exception_handoff_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_exception_handoff_duplicate_unresolved" => {
            "An unresolved ownership handoff already exists."
        }
        "operations_command_center_exception_handoff_not_permitted" => {
            "Handoff action is not permitted."
        }
        "operations_command_center_exception_handoff_not_found" => {
            "Selected handoff is no longer available."
        }
        _ => "Handoff action failed.",
    }
}

fn command_center_internal_comment_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_comments_not_permitted",
        404 => "operations_command_center_item_not_found",
        400 => "operations_command_center_comment_invalid",
        _ => "operations_command_center_comments_failed",
    }
    .to_string()
}

fn command_center_internal_comment_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_comments_not_permitted" => {
            "Internal comments are not permitted."
        }
        "operations_command_center_comment_invalid" => {
            "Comment cannot include restricted or customer-visible data."
        }
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Internal comment failed.",
    }
}

fn command_center_create_linked_task_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_linked_task_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_linked_task_duplicate_open",
        422 => "operations_command_center_linked_task_reason_required",
        _ => "operations_command_center_linked_task_failed",
    }
    .to_string()
}

fn command_center_create_linked_task_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_linked_task_duplicate_open" => {
            "An open task already exists for this source and reason."
        }
        "operations_command_center_linked_task_not_permitted" => "Task creation is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        "operations_command_center_linked_task_reason_required" => {
            "Add a reason before creating the task."
        }
        _ => "Task could not be created.",
    }
}

fn command_center_snooze_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_snooze_not_permitted",
        404 => "operations_command_center_item_not_found",
        422 => "operations_command_center_snooze_blocked",
        _ => "operations_command_center_snooze_failed",
    }
    .to_string()
}

fn command_center_snooze_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_snooze_blocked" => {
            "This work cannot be snoozed because policy requires active review."
        }
        "operations_command_center_snooze_not_permitted" => "Snooze is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Snooze failed. Retry available.",
    }
}

fn command_center_request_update_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_request_update_not_permitted",
        404 => "operations_command_center_item_not_found",
        429 => "operations_command_center_request_update_rate_limited",
        _ => "operations_command_center_request_update_failed",
    }
    .to_string()
}

fn command_center_request_update_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_request_update_rate_limited" => {
            "An update was already requested recently."
        }
        "operations_command_center_request_update_not_permitted" => {
            "Request update is not permitted."
        }
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Update request failed. Retry available.",
    }
}

fn command_center_escalation_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_escalation_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_escalation_duplicate",
        _ => "operations_command_center_escalation_failed",
    }
    .to_string()
}

fn command_center_escalation_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_escalation_duplicate" => {
            "An active escalation already exists for this work."
        }
        "operations_command_center_escalation_not_permitted" => "Escalation is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        "operations_command_center_escalation_stale" => {
            "Work changed since selection. Refresh and escalate again."
        }
        _ => "Escalation failed. Retry available.",
    }
}

fn command_center_review_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_review_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_review_stale",
        422 => "operations_command_center_review_blocked",
        _ => "operations_command_center_review_failed",
    }
    .to_string()
}

fn command_center_review_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_review_stale" => {
            "Work changed since selection. Refresh and review again."
        }
        "operations_command_center_review_not_permitted" => "Review action is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        "operations_command_center_review_blocked" => "This source must be handled in its module.",
        _ => "Review action failed. Retry available.",
    }
}

fn command_center_assignment_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_owner_assignment_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_owner_assignment_stale",
        _ => "operations_command_center_owner_assignment_failed",
    }
    .to_string()
}

fn command_center_assignment_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_owner_assignment_stale" => {
            "Owner changed since selection. Refresh and retry."
        }
        "operations_command_center_owner_assignment_not_permitted" => {
            "Owner assignment is not permitted."
        }
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Owner assignment failed. Retry available.",
    }
}

fn operations_export_permission_denied_message(can_export: bool) -> Option<&'static str> {
    if can_export {
        None
    } else {
        Some("Export not available")
    }
}

fn operations_export_set_state(
    export_states: RwSignal<Vec<OperationsExportControlState>>,
    dataset: &'static str,
    state: OperationsExportState,
    response: Option<OperationsExportResponse>,
) {
    let _ = export_states.try_update(|controls| {
        if let Some(control) = controls
            .iter_mut()
            .find(|control| control.dataset == dataset)
        {
            control.state = state;
            control.download_url = response
                .as_ref()
                .map(|response| response.download_url.clone());
            control.filename = response.as_ref().map(|response| response.filename.clone());
            control.content_type = response.map(|response| response.content_type);
        }
    });
}

fn operations_export_button_label(title_case: bool, state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Pending => "Exporting",
        OperationsExportState::Ready => "Download ready",
        OperationsExportState::Failed => "Retry export",
        OperationsExportState::Denied => "Export not available",
        OperationsExportState::Idle if title_case => "Export Command Center",
        OperationsExportState::Idle => "Export command center",
    }
}

fn operations_export_control_button_label(
    label: &'static str,
    state: &OperationsExportState,
) -> String {
    match state {
        OperationsExportState::Idle => format!("Export {label}"),
        _ => operations_export_button_label(false, state).to_string(),
    }
}

fn operations_export_status_label(state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Pending => "Pending",
        OperationsExportState::Ready => "Ready",
        OperationsExportState::Failed => "Failed",
        OperationsExportState::Denied => "Denied",
        OperationsExportState::Idle => "Ready",
    }
}

fn operations_export_state_token(state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Idle => "idle",
        OperationsExportState::Pending => "pending",
        OperationsExportState::Ready => "success",
        OperationsExportState::Failed => "failure",
        OperationsExportState::Denied => "disabled",
    }
}

fn operations_export_action_state(state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Pending => "pending",
        OperationsExportState::Failed => "retry",
        OperationsExportState::Denied => "blocked",
        OperationsExportState::Ready => "saved",
        OperationsExportState::Idle => "idle",
    }
}

fn operations_standard_state_kind(message: Option<&str>, has_filters: bool) -> &'static str {
    let normalized = message.unwrap_or_default().to_ascii_lowercase();
    if normalized.contains("authentication")
        || normalized.contains("permission")
        || normalized.contains("denied")
        || normalized.contains("unauthorized")
        || normalized.contains("forbidden")
    {
        "denied"
    } else if normalized.contains("degraded")
        || normalized.contains("partial")
        || normalized.contains("stale")
    {
        "degraded"
    } else if normalized.contains("unavailable") || normalized.contains("failed") {
        "error"
    } else if has_filters {
        "no-results"
    } else {
        "empty"
    }
}

fn operations_command_center_error_message(status: u16) -> &'static str {
    match status {
        401 => "Authentication required",
        403 => "Permission denied",
        429 => "Rate limited",
        _ => "Command center unavailable",
    }
}

fn operations_standard_state(kind: &'static str) -> OperationsStandardState {
    match kind {
        "loading" => OperationsStandardState {
            kind: "loading",
            label: "Loading",
            detail: "Loading current work.",
            next_step: "Keep this view open.",
        },
        "degraded" => OperationsStandardState {
            kind: "degraded",
            label: "Degraded",
            detail: "Some data is partially available.",
            next_step: "Use current rows and retry paused actions later.",
        },
        "denied" => OperationsStandardState {
            kind: "denied",
            label: "Permission denied",
            detail: "This work is not available for your account.",
            next_step: "Ask an administrator to review access.",
        },
        "no-results" => OperationsStandardState {
            kind: "no-results",
            label: "No matching results",
            detail: "No records match the current filters.",
            next_step: "Adjust filters or clear the selected module.",
        },
        "error" => OperationsStandardState {
            kind: "error",
            label: "Request failed",
            detail: "The work queue could not be refreshed.",
            next_step: "Retry when the service is available.",
        },
        _ => OperationsStandardState {
            kind: "empty",
            label: "No records",
            detail: "No work is waiting in this view.",
            next_step: "Refresh or switch queues.",
        },
    }
}

fn operations_empty_production_account_state() -> OperationsStandardState {
    operations_standard_state("empty")
}

fn command_center_default_freshness() -> CommandCenterFreshnessSummary {
    CommandCenterFreshnessSummary {
        overall_state: "fresh".to_string(),
        generated_at: String::new(),
        stale_sources: Vec::new(),
        degraded_sources: Vec::new(),
        failed_sources: Vec::new(),
        sources: Vec::new(),
    }
}

fn command_center_freshness_label(state: &str) -> &'static str {
    match state.trim() {
        "fresh" => "Current",
        "stale" => "Stale",
        "degraded" => "Degraded",
        "failed" => "Failed",
        "partial" => "Partial",
        _ => "Unknown",
    }
}

fn command_center_freshness_status(freshness: &CommandCenterFreshnessSummary) -> &'static str {
    if !freshness.failed_sources.is_empty() {
        "failed"
    } else if !freshness.degraded_sources.is_empty() {
        "degraded"
    } else if !freshness.stale_sources.is_empty() {
        "stale"
    } else {
        match freshness.overall_state.as_str() {
            "partial" => "partial",
            "failed" => "failed",
            "degraded" => "degraded",
            "stale" => "stale",
            _ => "fresh",
        }
    }
}

fn command_center_freshness_source_summary(sources: &[String]) -> String {
    if sources.is_empty() {
        "None".to_string()
    } else {
        sources
            .iter()
            .map(|source| command_center_freshness_source_label(source))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn command_center_freshness_source_label(source: &str) -> String {
    match source {
        "load_boards" => "Load Boards".to_string(),
        "edi_tenders" => "EDI / Tenders".to_string(),
        "ltl_orders" => "LTL Orders".to_string(),
        _ => operator_label(source),
    }
}

fn command_center_freshness_last_refreshed(freshness: &CommandCenterFreshnessSummary) -> String {
    if freshness.generated_at.trim().is_empty() {
        "Unknown".to_string()
    } else {
        compact_datetime(&freshness.generated_at)
    }
}

fn command_center_freshness_short_copy(freshness: &CommandCenterFreshnessSummary) -> String {
    let state = command_center_freshness_status(freshness);
    let affected = freshness.failed_sources.len()
        + freshness.degraded_sources.len()
        + freshness.stale_sources.len();
    let noun = if affected == 1 { "source" } else { "sources" };
    match state {
        "fresh" => "All sources current.".to_string(),
        "stale" => format!("{affected} {noun} stale; rows remain usable."),
        "degraded" => format!("{affected} {noun} delayed; use current rows carefully."),
        "failed" => format!("{affected} {noun} need attention."),
        "partial" => "Partially refreshed.".to_string(),
        _ => "Freshness unknown.".to_string(),
    }
}

fn command_center_freshness_header_view(freshness: CommandCenterFreshnessSummary) -> impl IntoView {
    let status = command_center_freshness_status(&freshness);
    let label = command_center_freshness_label(status);
    let last_refreshed = command_center_freshness_last_refreshed(&freshness);
    let short_copy = command_center_freshness_short_copy(&freshness);
    let stale = command_center_freshness_source_summary(&freshness.stale_sources);
    let degraded = command_center_freshness_source_summary(&freshness.degraded_sources);
    let failed = command_center_freshness_source_summary(&freshness.failed_sources);
    let class_name = format!("command-center-freshness-header command-center-freshness-{status}");

    view! {
        <section class=class_name data-state=status aria-label="Command Center data freshness">
            <div>
                <span>"Data"</span>
                <strong>{label}</strong>
                <small>{short_copy}</small>
            </div>
            <dl>
                <div><dt>"Refreshed"</dt><dd>{last_refreshed}</dd></div>
                <div><dt>"Stale"</dt><dd>{stale}</dd></div>
                <div><dt>"Delayed"</dt><dd>{degraded}</dd></div>
                <div><dt>"Failed"</dt><dd>{failed}</dd></div>
            </dl>
        </section>
    }
}

fn command_center_incident_mode_label(
    policy: &CommandCenterFeatureDegradationPolicy,
) -> &'static str {
    match policy.incident_state.as_str() {
        "active" => "Incident active",
        "monitoring" => "Incident monitoring",
        "recovered" => "Incident recovered",
        _ => "No incident",
    }
}

fn command_center_incident_mode_summary(policy: &CommandCenterFeatureDegradationPolicy) -> String {
    let label = command_center_incident_mode_label(policy);
    let mut summary = if policy.message.trim().is_empty() {
        label.to_string()
    } else {
        format!("{label}: {}", policy.message.trim())
    };
    if let Some(next_update) = policy.next_update_at.as_deref() {
        if !next_update.trim().is_empty() {
            summary.push_str(&format!(" Next update {}", compact_datetime(next_update)));
        }
    }
    summary
}

fn command_center_incident_mode_banner_view(
    policy: CommandCenterFeatureDegradationPolicy,
) -> impl IntoView {
    let label = command_center_incident_mode_label(&policy);
    let summary = command_center_incident_mode_summary(&policy);
    let runbook = policy.runbook_url.clone().unwrap_or_default();
    view! {
        <section class="command-center-incident-mode" data-state=policy.incident_state aria-label="Command Center incident mode">
            <div>
                <span>"Incident"</span>
                <strong>{label}</strong>
                <small>{summary}</small>
            </div>
            {(!runbook.is_empty()).then(|| view! {
                <a class="table-link" href=runbook>"Runbook"</a>
            })}
        </section>
    }
}

fn operations_empty_module_summary_cards() -> Vec<CommandCenterModule> {
    [
        ("loads", "Loads"),
        ("tasks", "Tasks"),
        ("edi_tenders", "EDI / Tenders"),
        ("tracking", "Tracking"),
        ("documents", "Documents"),
        ("load_boards", "Load Boards"),
        ("ltl_orders", "LTL Orders"),
    ]
    .into_iter()
    .map(|(module, label)| CommandCenterModule {
        module: module.to_string(),
        label: label.to_string(),
        count: 0,
        blockers: 0,
        freshness: CommandCenterSourceFreshness {
            source: module.to_string(),
            state: "fresh".to_string(),
            message: format!("{module} data is current."),
            threshold_minutes: 60,
            ..CommandCenterSourceFreshness::default()
        },
    })
    .collect()
}

fn operations_empty_production_account_is_safe(payload: &CommandCenterResponse) -> bool {
    payload.queue.is_empty()
        && payload.next_cursor.is_none()
        && payload.modules.len() == operations_empty_module_summary_cards().len()
        && payload
            .modules
            .iter()
            .all(|module| module.count == 0 && module.blockers == 0)
        && operations_standard_state_copy_is_safe(operations_empty_production_account_state())
}

fn operations_large_data_contract_payload(row_count: usize) -> CommandCenterResponse {
    let modules = operations_empty_module_summary_cards()
        .into_iter()
        .enumerate()
        .map(|(index, mut module)| {
            let base = row_count / 7;
            let extra = usize::from(index < row_count % 7);
            module.count = base + extra;
            module.blockers = module.count / 4;
            module
        })
        .collect::<Vec<_>>();
    let module_tokens = [
        ("loads", "Loads"),
        ("tasks", "Tasks"),
        ("edi_tenders", "EDI / Tenders"),
        ("tracking", "Tracking"),
        ("documents", "Documents"),
        ("load_boards", "Load Boards"),
        ("ltl_orders", "LTL Orders"),
    ];
    let queue = (0..row_count)
        .map(|index| {
            let (module, label) = module_tokens[index % module_tokens.len()];
            CommandCenterItem {
                id: format!("ops-{index:03}"),
                record_id: format!("record-{index:03}"),
                module: module.to_string(),
                label: label.to_string(),
                source_route: format!("/{module}"),
                title: format!("Production work item {index:03}"),
                status: if index % 4 == 0 { "blocked" } else { "open" }.to_string(),
                urgency: if index % 5 == 0 { "high" } else { "normal" }.to_string(),
                sla_risk: if index % 3 == 0 { "due_soon" } else { "watch" }.to_string(),
                customer_priority: if index % 6 == 0 {
                    "critical"
                } else {
                    "standard"
                }
                .to_string(),
                revenue_impact: "restricted".to_string(),
                assigned_owner: if index % 8 == 0 {
                    "Unassigned"
                } else {
                    "Operations"
                }
                .to_string(),
                due_time: Some(format!(
                    "2026-06-{:02}T{:02}:00:00Z",
                    (index % 28) + 1,
                    index % 24
                )),
                blocking_state: if index % 4 == 0 { "blocked" } else { "clear" }.to_string(),
                customer: Some("Production Customer".to_string()),
                carrier: Some("Assigned Carrier".to_string()),
                severity: if index % 4 == 0 { "high" } else { "normal" }.to_string(),
                next_action: "Review".to_string(),
                responsible_role: "dispatcher".to_string(),
                assignment_state: if index % 8 == 0 {
                    "manual_assignment_required"
                } else {
                    "assigned"
                }
                .to_string(),
                assignment_source: if index % 8 == 0 {
                    "fallback_queue"
                } else {
                    "record_owner"
                }
                .to_string(),
                blocked_state: if index % 4 == 0 {
                    "ownership_blocked"
                } else {
                    "clear"
                }
                .to_string(),
                blocker_started_at: None,
                blocker_age_minutes: None,
                blocker_policy_threshold_minutes: None,
                blocker_policy_source: String::new(),
                escalation_owner: None,
                escalation_reason_code: None,
                escalation_reason: None,
                escalation_due_time: None,
                sla_timer_kind: "operations_deadline".to_string(),
                sla_timer_state: if index % 3 == 0 {
                    "due_soon"
                } else {
                    "scheduled"
                }
                .to_string(),
                sla_timer_due_time: Some(format!(
                    "2026-06-{:02}T{:02}:30:00Z",
                    (index % 28) + 1,
                    index % 24
                )),
                sla_timer_minutes_remaining: None,
                sla_timer_threshold_minutes: None,
                sla_timer_business_calendar: "America/Chicago".to_string(),
                sla_timer_customer_rule: String::new(),
                sla_timer_reason_code: String::new(),
                escalation_state: if index % 8 == 0 {
                    "supervisor_review"
                } else {
                    "not_required"
                }
                .to_string(),
                review_state: "not_reviewed".to_string(),
                reviewed_by: None,
                reviewed_at: None,
                review_reason: None,
                review_source_hash:
                    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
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
                exception_handoff_state: "none".to_string(),
                exception_handoff_id: None,
                exception_handoff_from_owner: None,
                exception_handoff_to_owner: None,
                exception_handoff_due_time: None,
                exception_handoff_blocker_state: None,
                exception_handoff_next_action: None,
                exception_handoff_reason: None,
                exception_handoff_created_by: None,
                exception_handoff_created_at: None,
                linked_task_state: "none".to_string(),
                linked_task_id: None,
                linked_task_route: None,
                linked_task_owner: None,
                linked_task_due_time: None,
                linked_task_reason: None,
                linked_task_created_by: None,
                linked_task_created_at: None,
                duplicate_group_key: String::new(),
                duplicate_group_role: "none".to_string(),
                duplicate_group_count: 1,
                duplicate_suppression_reason: None,
                duplicate_secondary_records: Vec::new(),
                customer_priority_override_state: "none".to_string(),
                customer_priority_override_id: None,
                customer_priority_override_owner: None,
                customer_priority_override_expires_at: None,
                customer_priority_override_redaction_state: "visible".to_string(),
            }
        })
        .collect::<Vec<_>>();

    CommandCenterResponse {
        modules,
        queue,
        freshness: command_center_default_freshness(),
        feature_degradation: CommandCenterFeatureDegradationPolicy::default(),
        next_cursor: (row_count >= 75).then_some(row_count as i64),
    }
}

fn operations_large_data_contract_is_stable(
    payload: &CommandCenterResponse,
    selected_id: &str,
) -> bool {
    payload.queue.len() >= 75
        && payload.modules.iter().all(|module| module.count > 0)
        && payload
            .queue
            .iter()
            .any(|item| item.id == selected_id && !item.title.trim().is_empty())
        && payload.next_cursor.is_some()
        && payload.queue.iter().all(|item| {
            !item.id.trim().is_empty()
                && !item.label.trim().is_empty()
                && !item.next_action.trim().is_empty()
                && operations_standard_state_copy_is_safe(OperationsStandardState {
                    kind: "large-data",
                    label: "Large data",
                    detail: "Production rows stay in the route-owned scroll container.",
                    next_step: "Use filters, sort, and next page without losing selection.",
                })
        })
}

fn operations_standard_state_copy_is_safe(state: OperationsStandardState) -> bool {
    [state.label, state.detail, state.next_step]
        .into_iter()
        .all(|text| {
            !text.contains("/api/")
                && !text.contains("::")
                && !text.to_ascii_lowercase().contains("sql")
                && !text.to_ascii_lowercase().contains("stack")
                && !text.split_whitespace().any(|part| {
                    let trimmed =
                        part.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_');
                    trimmed.contains('_') && trimmed.chars().any(|ch| ch.is_ascii_alphabetic())
                })
        })
}

fn operations_standard_state_view(state: OperationsStandardState) -> impl IntoView {
    debug_assert!(operations_standard_state_copy_is_safe(state));
    let class_name = format!("operations-state-standard operations-state-{}", state.kind);
    view! {
        <div class=class_name data-state=state.kind role="status">
            <strong>{state.label}</strong>
            <span>{state.detail}</span>
            <small>{state.next_step}</small>
        </div>
    }
}

fn module_card(
    module: CommandCenterModule,
    active_module: RwSignal<Option<String>>,
) -> impl IntoView {
    let module_key = module.module;
    let module_key_for_active = module_key.clone();
    let module_key_for_click = module_key.clone();
    let label = module.label;
    let count = module.count;
    let blockers = module.blockers;
    let class_name = if blockers > 0 {
        "operations-module-kpi operations-module-card has-blockers"
    } else {
        "operations-module-kpi operations-module-card"
    };
    view! {
        <button
            class=class_name
            class:active=move || active_module.get().as_deref() == Some(module_key_for_active.as_str())
            type="button"
            data-module=module_key.clone()
            aria-pressed=move || active_module.get().as_deref() == Some(module_key.as_str())
            on:click=move |_| {
                active_module.update(|active| {
                    if active.as_deref() == Some(module_key_for_click.as_str()) {
                        *active = None;
                    } else {
                        *active = Some(module_key_for_click.clone());
                    }
                });
            }
            >
            <span>{label}</span>
            <strong>{count}</strong>
            <small>{blocker_label(blockers)}</small>
            <em class="operations-module-severity">{module_severity_label(blockers)}</em>
        </button>
    }
}

fn blocker_label(blockers: usize) -> String {
    match blockers {
        0 => "No blockers".to_string(),
        1 => "1 blocker".to_string(),
        count => format!("{count} blockers"),
    }
}

fn module_severity_label(blockers: usize) -> &'static str {
    if blockers == 0 {
        "Clear"
    } else {
        "Blocked"
    }
}

fn command_center_bulk_selection_toolbar(
    visible_queue: Vec<CommandCenterItem>,
    bulk_selection: RwSignal<CommandCenterBulkSelection>,
    bulk_review_modal: RwSignal<Option<CommandCenterBulkReviewModal>>,
    filter_signature: String,
) -> impl IntoView {
    let visible_count = visible_queue.len();
    let visible_ids = command_center_visible_ids(&visible_queue);
    let visible_ids_for_review = visible_ids.clone();
    let visible_ids_for_visible = visible_ids.clone();
    let visible_ids_for_filter = visible_ids;
    let filter_signature_for_visible = filter_signature.clone();
    let filter_signature_for_filter = filter_signature;
    view! {
        <div class="command-center-bulk-toolbar" aria-label="Command Center bulk selection">
            <span>{move || command_center_bulk_selection_summary(&bulk_selection.get())}</span>
            <span>{move || command_center_bulk_selection_scope_label(&bulk_selection.get())}</span>
            <span>{move || format!("Skipped {}", bulk_selection.get().skipped_count)}</span>
            <button
                type="button"
                disabled=visible_count == 0
                on:click=move |_| {
                    bulk_selection.update(|selection| {
                        command_center_select_visible(selection, &visible_ids_for_visible, &filter_signature_for_visible);
                    });
                }
            >
                "Select visible"
            </button>
            <button
                type="button"
                disabled=visible_count == 0
                on:click=move |_| {
                    bulk_selection.update(|selection| {
                        command_center_select_filter_scope(selection, &visible_ids_for_filter, &filter_signature_for_filter);
                    });
                }
            >
                "Select filter"
            </button>
            <button
                type="button"
                disabled=move || bulk_selection.get().selected_ids.is_empty()
                on:click=move |_| bulk_selection.set(CommandCenterBulkSelection::default())
            >
                "Clear"
            </button>
            {command_center_bulk_review_actions().into_iter().map(|action| {
                let visible_ids_for_action = visible_ids_for_review.clone();
                view! {
                    <button
                        type="button"
                        disabled=move || bulk_selection.get().selected_ids.is_empty()
                        on:click=move |_| {
                            let selection = bulk_selection.get_untracked();
                            bulk_review_modal.set(Some(command_center_bulk_review_modal(
                                action,
                                &selection,
                                &visible_ids_for_action,
                            )));
                        }
                    >
                        {format!("Review {}", command_center_bulk_review_action_label(action))}
                    </button>
                }
            }).collect_view()}
        </div>
    }
}

fn command_center_filter_signature(
    sort: &str,
    queue: &str,
    module: Option<&str>,
    ownership_filters: &OperationsOwnershipFilters,
) -> String {
    command_center_route(sort, queue, module, ownership_filters, None)
}

fn command_center_visible_ids(queue: &[CommandCenterItem]) -> BTreeSet<String> {
    queue.iter().map(|item| item.id.clone()).collect()
}

fn command_center_refresh_selected_item(
    selected: Option<&CommandCenterItem>,
    queue: &[CommandCenterItem],
) -> CommandCenterRefreshSelection {
    let Some(selected) = selected else {
        return CommandCenterRefreshSelection {
            selected: None,
            cleared_reason: None,
        };
    };
    if let Some(refreshed) = queue.iter().find(|item| {
        item.id == selected.id
            || (!selected.record_id.trim().is_empty() && item.record_id == selected.record_id)
    }) {
        CommandCenterRefreshSelection {
            selected: Some(refreshed.clone()),
            cleared_reason: None,
        }
    } else {
        CommandCenterRefreshSelection {
            selected: None,
            cleared_reason: Some("Selection cleared because the row is no longer in this view."),
        }
    }
}

fn command_center_refresh_should_start(refresh_pending: bool) -> bool {
    !refresh_pending
}

fn command_center_refresh_should_show_loading(
    refresh_started_by_operator: bool,
    has_existing_data: bool,
) -> bool {
    !refresh_started_by_operator || !has_existing_data
}

fn command_center_refresh_should_replace_error_state(has_existing_data: bool) -> bool {
    !has_existing_data
}

fn command_center_refresh_error_feedback(code: &str) -> OperatorActionFeedback {
    let retry_available = !matches!(code, "authentication_required" | "forbidden");
    operator_action_feedback(
        if retry_available { "retry" } else { "failed" },
        "Refresh failed. Retry available.",
        retry_available,
        false,
    )
}

fn command_center_auto_refresh_interval_ms() -> u32 {
    60_000
}

fn command_center_auto_refresh_decision(
    enabled: bool,
    refresh_pending: bool,
    editing: bool,
    bulk_review_open: bool,
    keyboard_navigation_active: bool,
) -> CommandCenterAutoRefreshDecision {
    if !enabled {
        CommandCenterAutoRefreshDecision {
            should_refresh: false,
            pause_reason: Some("Auto-refresh is off."),
        }
    } else if refresh_pending {
        CommandCenterAutoRefreshDecision {
            should_refresh: false,
            pause_reason: Some("Refresh already in progress."),
        }
    } else if editing {
        CommandCenterAutoRefreshDecision {
            should_refresh: false,
            pause_reason: Some("Paused while editing."),
        }
    } else if bulk_review_open {
        CommandCenterAutoRefreshDecision {
            should_refresh: false,
            pause_reason: Some("Paused during bulk review."),
        }
    } else if keyboard_navigation_active {
        CommandCenterAutoRefreshDecision {
            should_refresh: false,
            pause_reason: Some("Paused during keyboard navigation."),
        }
    } else {
        CommandCenterAutoRefreshDecision {
            should_refresh: true,
            pause_reason: None,
        }
    }
}

fn command_center_auto_refresh_status_state(
    enabled: bool,
    pause_reason: Option<&str>,
    freshness: Option<&CommandCenterFreshnessSummary>,
) -> &'static str {
    if !enabled {
        "off"
    } else if pause_reason.is_some() {
        "paused"
    } else if freshness
        .map(|freshness| {
            matches!(
                command_center_freshness_status(freshness),
                "stale" | "degraded" | "failed"
            )
        })
        .unwrap_or(false)
    {
        "degraded"
    } else {
        "on"
    }
}

fn command_center_auto_refresh_status_text(
    enabled: bool,
    pause_reason: Option<&str>,
    freshness: Option<&CommandCenterFreshnessSummary>,
) -> String {
    match command_center_auto_refresh_status_state(enabled, pause_reason, freshness) {
        "off" => "Auto-refresh off".to_string(),
        "paused" => pause_reason.unwrap_or("Auto-refresh paused.").to_string(),
        "degraded" => "Auto-refresh on; source freshness degraded.".to_string(),
        _ => "Auto-refresh on".to_string(),
    }
}

fn command_center_keyboard_navigation_key(key: &str) -> bool {
    matches!(
        key,
        "ArrowUp"
            | "ArrowDown"
            | "ArrowLeft"
            | "ArrowRight"
            | "Home"
            | "End"
            | "PageUp"
            | "PageDown"
            | "Enter"
            | " "
            | "Escape"
    )
}

fn command_center_editing_target_tag(tag: &str, content_editable: bool) -> bool {
    content_editable || matches!(tag, "INPUT" | "SELECT" | "TEXTAREA")
}

fn command_center_focus_event_is_editing(event: &ev::FocusEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|target| {
            command_center_editing_target_tag(
                &target.tag_name(),
                target
                    .get_attribute("contenteditable")
                    .is_some_and(|value| value != "false"),
            )
        })
        .unwrap_or(false)
}

fn command_center_keyboard_event_is_editing(event: &ev::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|target| {
            command_center_editing_target_tag(
                &target.tag_name(),
                target
                    .get_attribute("contenteditable")
                    .is_some_and(|value| value != "false"),
            )
        })
        .unwrap_or(false)
}

fn command_center_keyboard_row_decision(
    key: &str,
    selected_id: Option<&str>,
    row_ids: &[String],
    editing_target: bool,
) -> CommandCenterKeyboardRowDecision {
    if editing_target || row_ids.is_empty() {
        return CommandCenterKeyboardRowDecision::Ignore;
    }

    let current_index = selected_id
        .and_then(|selected_id| row_ids.iter().position(|row_id| row_id == selected_id))
        .unwrap_or(0);
    let last_index = row_ids.len().saturating_sub(1);
    match key {
        "ArrowDown" => CommandCenterKeyboardRowDecision::MoveTo {
            row_id: row_ids[(current_index + 1).min(last_index)].clone(),
            focus_row: true,
        },
        "ArrowUp" => CommandCenterKeyboardRowDecision::MoveTo {
            row_id: row_ids[current_index.saturating_sub(1)].clone(),
            focus_row: true,
        },
        "Home" => CommandCenterKeyboardRowDecision::MoveTo {
            row_id: row_ids[0].clone(),
            focus_row: true,
        },
        "End" => CommandCenterKeyboardRowDecision::MoveTo {
            row_id: row_ids[last_index].clone(),
            focus_row: true,
        },
        "Enter" | " " => CommandCenterKeyboardRowDecision::Select {
            row_id: selected_id
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| row_ids[current_index].clone()),
            focus_row: false,
        },
        "Escape" => CommandCenterKeyboardRowDecision::ClearSelection,
        _ => CommandCenterKeyboardRowDecision::Ignore,
    }
}

fn command_center_focus_return_row_id(
    selected_id: Option<&str>,
    row_ids: &[String],
) -> Option<String> {
    selected_id
        .filter(|selected_id| row_ids.iter().any(|row_id| row_id == selected_id))
        .map(ToOwned::to_owned)
        .or_else(|| row_ids.first().cloned())
}

fn command_center_focus_row_by_id(row_id: &str) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let rows = document.get_elements_by_class_name("command-center-row");
    for index in 0..rows.length() {
        let Some(row) = rows.item(index) else {
            continue;
        };
        if row.get_attribute("data-record-id").as_deref() == Some(row_id) {
            if let Ok(element) = row.dyn_into::<web_sys::HtmlElement>() {
                let _ = element.focus();
            }
            break;
        }
    }
}

fn command_center_keyboard_shortcut_action(
    key: &str,
    context: &CommandCenterKeyboardShortcutContext,
) -> Option<CommandCenterKeyboardShortcutAction> {
    if context.editing
        || context.modal_open
        || context.form_active
        || context.export_active
        || context.bulk_review_active
        || context.refresh_pending
    {
        return None;
    }

    match key {
        "r" | "R" => Some(CommandCenterKeyboardShortcutAction::Refresh),
        "o" | "O" if context.selected => Some(CommandCenterKeyboardShortcutAction::OpenView),
        "a" | "A" if context.selected && context.can_assign_owner => {
            Some(CommandCenterKeyboardShortcutAction::AssignOwner)
        }
        "e" | "E" if context.selected && context.can_escalate => {
            Some(CommandCenterKeyboardShortcutAction::Escalate)
        }
        "Escape" if context.selected => Some(CommandCenterKeyboardShortcutAction::ClearSelection),
        _ => None,
    }
}

fn command_center_keyboard_shortcut_label(
    action: CommandCenterKeyboardShortcutAction,
) -> &'static str {
    match action {
        CommandCenterKeyboardShortcutAction::Refresh => "Refresh (R)",
        CommandCenterKeyboardShortcutAction::OpenView => "Open view (O)",
        CommandCenterKeyboardShortcutAction::AssignOwner => "Assign owner (A)",
        CommandCenterKeyboardShortcutAction::Escalate => "Escalate (E)",
        CommandCenterKeyboardShortcutAction::ClearSelection => "Clear selection (Esc)",
    }
}

fn command_center_form_target_active(event: &ev::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .and_then(|target| target.closest("form").ok().flatten())
        .is_some()
}

fn command_center_focus_first_control(selector: &str) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(Some(element)) = document.query_selector(selector) else {
        return;
    };
    if let Ok(element) = element.dyn_into::<web_sys::HtmlElement>() {
        let _ = element.focus();
    }
}

fn command_center_select_visible(
    selection: &mut CommandCenterBulkSelection,
    visible_ids: &BTreeSet<String>,
    filter_signature: &str,
) {
    selection.scope = "visible".to_string();
    selection.filter_signature = filter_signature.to_string();
    selection.selected_ids = visible_ids.clone();
    selection.skipped_count = 0;
}

fn command_center_select_filter_scope(
    selection: &mut CommandCenterBulkSelection,
    visible_ids: &BTreeSet<String>,
    filter_signature: &str,
) {
    selection.scope = "filter".to_string();
    selection.filter_signature = filter_signature.to_string();
    selection.selected_ids.extend(visible_ids.iter().cloned());
    selection.skipped_count = 0;
}

fn command_center_toggle_bulk_row_for_filter(
    selection: &mut CommandCenterBulkSelection,
    item_id: &str,
    filter_signature: &str,
) {
    selection.scope = "explicit".to_string();
    selection.filter_signature = filter_signature.to_string();
    if !selection.selected_ids.remove(item_id) {
        selection.selected_ids.insert(item_id.to_string());
    }
    selection.skipped_count = 0;
}

fn command_center_reconcile_bulk_selection(
    selection: &CommandCenterBulkSelection,
    visible_queue: &[CommandCenterItem],
    filter_signature: &str,
) -> CommandCenterBulkSelection {
    let visible_ids = command_center_visible_ids(visible_queue);
    if selection.selected_ids.is_empty() {
        return CommandCenterBulkSelection::default();
    }
    if selection.filter_signature != filter_signature {
        return CommandCenterBulkSelection {
            skipped_count: selection.selected_ids.len(),
            ..CommandCenterBulkSelection::default()
        };
    }
    let mut selected_ids = if selection.scope == "filter" {
        let mut ids = selection.selected_ids.clone();
        ids.extend(visible_ids.iter().cloned());
        ids
    } else {
        selection
            .selected_ids
            .intersection(&visible_ids)
            .cloned()
            .collect()
    };
    let skipped_count = selection
        .selected_ids
        .len()
        .saturating_sub(selected_ids.len());
    if selected_ids.is_empty() {
        return CommandCenterBulkSelection {
            skipped_count,
            ..CommandCenterBulkSelection::default()
        };
    }
    CommandCenterBulkSelection {
        scope: selection.scope.clone(),
        filter_signature: filter_signature.to_string(),
        selected_ids: {
            let mut normalized = BTreeSet::new();
            normalized.append(&mut selected_ids);
            normalized
        },
        skipped_count,
    }
}

fn command_center_bulk_selection_summary(selection: &CommandCenterBulkSelection) -> String {
    format!("Selected {}", selection.selected_ids.len())
}

fn command_center_bulk_selection_scope_label(
    selection: &CommandCenterBulkSelection,
) -> &'static str {
    match selection.scope.as_str() {
        "filter" => "Scope: all matching filter",
        "visible" => "Scope: visible rows",
        "explicit" => "Scope: selected rows",
        _ => "Scope: none",
    }
}

fn command_center_bulk_review_actions() -> [&'static str; 6] {
    [
        "assign_owner",
        "escalate",
        "resolve_exceptions",
        "retry_handoff",
        "request_update",
        "create_task",
    ]
}

fn command_center_bulk_review_action_label(action: &str) -> &'static str {
    match action {
        "assign_owner" => "assign",
        "escalate" => "escalate",
        "resolve_exceptions" => "resolve",
        "retry_handoff" => "retry",
        "request_update" => "request update",
        "create_task" => "create task",
        _ => "action",
    }
}

fn command_center_bulk_review_action_requires_reason(action: &str) -> bool {
    matches!(
        action,
        "assign_owner"
            | "escalate"
            | "resolve_exceptions"
            | "retry_handoff"
            | "request_update"
            | "create_task"
    )
}

fn command_center_bulk_review_action_is_risky(action: &str) -> bool {
    matches!(action, "assign_owner" | "escalate" | "resolve_exceptions")
}

fn command_center_bulk_review_modal(
    action: &str,
    selection: &CommandCenterBulkSelection,
    visible_ids: &BTreeSet<String>,
) -> CommandCenterBulkReviewModal {
    let record_ids = selection.selected_ids.iter().cloned().collect::<Vec<_>>();
    let stale_ids = if selection.scope == "filter" {
        Vec::new()
    } else {
        selection
            .selected_ids
            .difference(visible_ids)
            .cloned()
            .collect()
    };
    CommandCenterBulkReviewModal {
        action: action.to_string(),
        record_ids,
        scope: selection.scope.clone(),
        skipped_count: selection.skipped_count,
        stale_ids,
        reason: String::new(),
        confirm: false,
        idempotency_key: command_center_bulk_review_idempotency_key(
            action,
            &selection.selected_ids,
            &selection.filter_signature,
        ),
        pending: false,
        executing: false,
        response: None,
        execution: None,
        error: None,
    }
}

fn command_center_bulk_review_idempotency_key(
    action: &str,
    selected_ids: &BTreeSet<String>,
    filter_signature: &str,
) -> String {
    let mut source = format!("{action}:{}:", filter_signature.len());
    for id in selected_ids {
        source.push_str(id);
        source.push(':');
    }
    let token = source
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
        .take(96)
        .collect::<String>();
    format!("command-center-bulk-review:{token}")
}

fn command_center_bulk_review_request(
    modal: &CommandCenterBulkReviewModal,
) -> CommandCenterBulkReviewRequest {
    CommandCenterBulkReviewRequest {
        action: modal.action.trim().to_string(),
        record_ids: modal.record_ids.clone(),
        confirm: modal.confirm,
        reason: modal
            .reason
            .trim()
            .is_empty()
            .then_some(None)
            .unwrap_or_else(|| Some(modal.reason.trim().to_string())),
        idempotency_key: modal.idempotency_key.clone(),
    }
}

fn command_center_bulk_review_submit_disabled(modal: &CommandCenterBulkReviewModal) -> bool {
    modal.pending
        || modal.record_ids.is_empty()
        || (command_center_bulk_review_action_is_risky(&modal.action) && !modal.confirm)
        || (command_center_bulk_review_action_requires_reason(&modal.action)
            && modal.reason.trim().is_empty())
}

fn command_center_bulk_review_result_count(
    response: Option<&CommandCenterBulkReviewResponse>,
    state: &str,
) -> i32 {
    response
        .map(|response| {
            response
                .per_record_results
                .iter()
                .filter(|result| result.state == state)
                .count() as i32
        })
        .unwrap_or(0)
}

fn command_center_bulk_review_executable_record_ids(
    modal: &CommandCenterBulkReviewModal,
) -> Vec<String> {
    modal
        .response
        .as_ref()
        .map(|response| {
            response
                .per_record_results
                .iter()
                .filter(|result| result.state == "affected")
                .map(|result| result.record_id.clone())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn command_center_bulk_execution_summary(
    results: Vec<CommandCenterBulkExecutionResult>,
) -> CommandCenterBulkExecutionSummary {
    CommandCenterBulkExecutionSummary {
        succeeded_count: results
            .iter()
            .filter(|result| result.state == "succeeded")
            .count(),
        skipped_count: results
            .iter()
            .filter(|result| result.state == "skipped")
            .count(),
        blocked_count: results
            .iter()
            .filter(|result| result.state == "blocked")
            .count(),
        failed_count: results
            .iter()
            .filter(|result| result.state == "failed")
            .count(),
        stale_count: results
            .iter()
            .filter(|result| result.state == "stale")
            .count(),
        results,
    }
}

fn command_center_bulk_execution_result(
    record_id: &str,
    action: &str,
    state: &str,
    reason: impl Into<String>,
    retryable: bool,
) -> CommandCenterBulkExecutionResult {
    CommandCenterBulkExecutionResult {
        record_id: record_id.to_string(),
        action: action.to_string(),
        state: state.to_string(),
        reason: reason.into(),
        retryable,
    }
}

fn command_center_bulk_execution_error_state(code: &str) -> (&'static str, bool) {
    if code.contains("_not_permitted") || code.contains("authentication_required") {
        ("blocked", false)
    } else if code.contains("_stale") || code.contains("_item_not_found") {
        ("stale", true)
    } else if code.contains("_duplicate") || code.contains("_blocked") {
        ("skipped", false)
    } else {
        ("failed", true)
    }
}

fn command_center_bulk_execution_success_message(action: &str) -> &'static str {
    match action {
        "assign_owner" => "Owner assignment route applied.",
        "escalate" => "Escalation route applied.",
        "resolve_exceptions" => "Resolution route applied.",
        "retry_handoff" => "Retry handoff route applied.",
        "request_update" => "Request update route applied.",
        "create_task" => "Create linked task route applied.",
        _ => "Mutation route applied.",
    }
}

fn command_center_bulk_execution_result_label(result: &CommandCenterBulkExecutionResult) -> String {
    let retry = if result.retryable { " / retryable" } else { "" };
    format!("{}{}", operator_label(&result.state), retry)
}

fn command_center_find_bulk_item(
    data: RwSignal<Option<CommandCenterResponse>>,
    record_id: &str,
) -> Option<CommandCenterItem> {
    data.try_get_untracked().flatten().and_then(|payload| {
        payload
            .queue
            .into_iter()
            .find(|item| item.id == record_id || item.record_id == record_id)
    })
}

fn command_center_bulk_execution_default_due(item: &CommandCenterItem) -> String {
    item.due_time
        .clone()
        .or_else(|| item.sla_timer_due_time.clone())
        .or_else(|| item.escalation_due_time.clone())
        .unwrap_or_else(|| "2026-06-12T15:00:00Z".to_string())
}

fn command_center_bulk_execution_default_party(item: &CommandCenterItem) -> String {
    item.carrier
        .clone()
        .or_else(|| item.customer.clone())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| item.assigned_owner.clone())
}

fn command_center_bulk_execution_default_owner(item: &CommandCenterItem) -> String {
    item.escalation_owner
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| item.assigned_owner.clone())
}

async fn execute_command_center_bulk_action(
    action: String,
    reason: String,
    record_ids: Vec<String>,
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    selected_hydration: RwSignal<Option<CommandCenterSelectedHydration>>,
) -> CommandCenterBulkExecutionSummary {
    let mut results = Vec::new();
    let reason = reason.trim().to_string();

    for record_id in record_ids {
        let Some(item) = command_center_find_bulk_item(data, &record_id) else {
            results.push(command_center_bulk_execution_result(
                &record_id,
                &action,
                "stale",
                "Record is no longer visible in the current queue.",
                true,
            ));
            continue;
        };

        let item_id = item.id.clone();
        let result = match action.as_str() {
            "assign_owner" => {
                let payload = command_center_assign_owner_payload(
                    &item,
                    &command_center_bulk_execution_default_owner(&item),
                    &reason,
                );
                match post_command_center_owner_assignment(&item_id, payload).await {
                    Ok(response) => {
                        apply_command_center_assignment_response(data, selected_item, &response);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            "succeeded",
                            command_center_bulk_execution_success_message(&action),
                            false,
                        )
                    }
                    Err(code) => {
                        let (state, retryable) = command_center_bulk_execution_error_state(&code);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            state,
                            command_center_assignment_error_message(&code),
                            retryable,
                        )
                    }
                }
            }
            "escalate" => {
                let manager_queue = command_center_bulk_execution_default_owner(&item);
                let reason_code = item
                    .escalation_reason_code
                    .clone()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or_else(|| "bulk_review".to_string());
                let payload = command_center_escalation_payload(
                    &manager_queue,
                    &reason_code,
                    &reason,
                    &item.severity,
                    &item.next_action,
                    &command_center_bulk_execution_default_due(&item),
                );
                match post_command_center_escalation(&item_id, payload).await {
                    Ok(response) => {
                        apply_command_center_escalation_response(data, selected_item, &response);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            "succeeded",
                            command_center_bulk_execution_success_message(&action),
                            false,
                        )
                    }
                    Err(code) => {
                        let (state, retryable) = command_center_bulk_execution_error_state(&code);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            state,
                            command_center_escalation_error_message(&code),
                            retryable,
                        )
                    }
                }
            }
            "resolve_exceptions" => {
                let payload = command_center_resolve_exception_payload(&reason, &reason, "");
                match post_command_center_resolve_exception(&item_id, payload).await {
                    Ok(response) => {
                        apply_command_center_resolution_response(data, selected_item, &response);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            "succeeded",
                            command_center_bulk_execution_success_message(&action),
                            false,
                        )
                    }
                    Err(code) => {
                        let (state, retryable) = command_center_bulk_execution_error_state(&code);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            state,
                            command_center_resolve_exception_error_message(&code),
                            retryable,
                        )
                    }
                }
            }
            "retry_handoff" => {
                let payload = command_center_retry_handoff_payload(&reason);
                match post_command_center_retry_handoff(&item_id, payload).await {
                    Ok(response) => {
                        apply_command_center_retry_handoff_response(data, selected_item, &response);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            "succeeded",
                            command_center_bulk_execution_success_message(&action),
                            false,
                        )
                    }
                    Err(code) => {
                        let (state, retryable) = command_center_bulk_execution_error_state(&code);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            state,
                            command_center_retry_handoff_error_message(&code),
                            retryable,
                        )
                    }
                }
            }
            "request_update" => {
                let due_time = command_center_bulk_execution_default_due(&item);
                let requested_party = command_center_bulk_execution_default_party(&item);
                let payload = command_center_request_update_payload(
                    "email",
                    &requested_party,
                    &due_time,
                    "Please send current status and next action.",
                    &reason,
                );
                match post_command_center_request_update(&item_id, payload).await {
                    Ok(response) => {
                        apply_command_center_request_update_response(
                            data,
                            selected_item,
                            &response,
                        );
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            "succeeded",
                            command_center_bulk_execution_success_message(&action),
                            false,
                        )
                    }
                    Err(code) => {
                        let (state, retryable) = command_center_bulk_execution_error_state(&code);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            state,
                            command_center_request_update_error_message(&code),
                            retryable,
                        )
                    }
                }
            }
            "create_task" => {
                let due_time = item.due_time.clone().unwrap_or_default();
                let payload = command_center_create_linked_task_payload(
                    &item.assigned_owner,
                    &due_time,
                    &item.severity,
                    &item.next_action,
                    &reason,
                );
                match post_command_center_create_linked_task(&item_id, payload).await {
                    Ok(response) => {
                        apply_command_center_create_linked_task_response(
                            data,
                            selected_item,
                            &response,
                        );
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            "succeeded",
                            command_center_bulk_execution_success_message(&action),
                            false,
                        )
                    }
                    Err(code) => {
                        let (state, retryable) = command_center_bulk_execution_error_state(&code);
                        command_center_bulk_execution_result(
                            &record_id,
                            &action,
                            state,
                            command_center_create_linked_task_error_message(&code),
                            retryable,
                        )
                    }
                }
            }
            _ => command_center_bulk_execution_result(
                &record_id,
                &action,
                "skipped",
                "This reviewed action is not executable.",
                false,
            ),
        };
        results.push(result);
    }

    if selected_item.get_untracked().is_some() {
        selected_hydration.set(None);
        selected_item.set(selected_item.get_untracked());
    }

    command_center_bulk_execution_summary(results)
}

async fn post_command_center_bulk_review(
    request: &CommandCenterBulkReviewRequest,
) -> Result<CommandCenterBulkReviewResponse, String> {
    let builder = Request::post(OPERATIONS_BULK_REVIEW_ROUTE)
        .header("idempotency-key", &request.idempotency_key)
        .json(request)
        .map_err(|_| "operations_bulk_review_request_failed".to_string())?;
    let response = builder
        .send()
        .await
        .map_err(|_| "operations_bulk_review_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterBulkReviewResponse>()
            .await
            .map_err(|_| "operations_bulk_review_response_failed".to_string())
    } else {
        Err(command_center_bulk_review_error_code(response.status()))
    }
}

fn command_center_bulk_review_error_code(status: u16) -> String {
    match status {
        400 => "operations_bulk_review_validation_failed",
        401 => "authentication_required",
        403 => "operations_bulk_review_not_permitted",
        409 => "operations_idempotency_conflict",
        _ => "operations_bulk_review_failed",
    }
    .to_string()
}

fn command_center_bulk_review_error_message(code: &str) -> &'static str {
    match code {
        "operations_bulk_review_validation_failed" => "Review details are incomplete.",
        "operations_bulk_review_not_permitted" => "Bulk review is not permitted.",
        "operations_idempotency_conflict" => "This review key was already used differently.",
        "authentication_required" => "Sign in to continue.",
        _ => "Bulk review could not be prepared.",
    }
}

fn command_center_bulk_review_modal_view(
    modal: CommandCenterBulkReviewModal,
    bulk_review_modal: RwSignal<Option<CommandCenterBulkReviewModal>>,
    bulk_selection: RwSignal<CommandCenterBulkSelection>,
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    selected_hydration: RwSignal<Option<CommandCenterSelectedHydration>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
) -> View {
    let action_label = command_center_bulk_review_action_label(&modal.action);
    let requires_confirmation = command_center_bulk_review_action_is_risky(&modal.action);
    let requires_reason = command_center_bulk_review_action_requires_reason(&modal.action);
    let reason_value = modal.reason.clone();
    let confirm_value = modal.confirm;
    let submit_disabled = command_center_bulk_review_submit_disabled(&modal);
    let response_for_counts = modal.response.clone();
    let affected_count = response_for_counts
        .as_ref()
        .map(|response| response.affected_count)
        .unwrap_or(0);
    let skipped_count = modal.skipped_count as i32
        + response_for_counts
            .as_ref()
            .map(|response| response.skipped_count)
            .unwrap_or(0);
    let blocked_count = response_for_counts
        .as_ref()
        .map(|response| response.blocked_count)
        .unwrap_or(0);
    let permission_denied_count =
        command_center_bulk_review_permission_denied_count(response_for_counts.as_ref());
    let stale_count = modal.stale_ids.len();
    let error = modal.error.clone();
    let results = response_for_counts
        .map(|response| response.per_record_results)
        .unwrap_or_default();
    let executable_record_ids = command_center_bulk_review_executable_record_ids(&modal);
    let execute_disabled = modal.pending || modal.executing || executable_record_ids.is_empty();
    let executing = modal.executing;
    let execution = modal.execution.clone();
    let execution_counts = execution.clone();

    view! {
        <div class="operations-modal-backdrop" role="presentation">
            <section class="operations-modal" role="dialog" aria-modal="true" aria-labelledby="command-center-bulk-review-title">
                <header>
                    <h3 id="command-center-bulk-review-title">{format!("Review {action_label}")}</h3>
                    <button
                        type="button"
                        aria-label="Close bulk review"
                        on:click=move |_| bulk_review_modal.set(None)
                    >
                        "Close"
                    </button>
                </header>
                <dl class="inspector-list">
                    <div><dt>"Selected"</dt><dd>{modal.record_ids.len()}</dd></div>
                    <div><dt>"Affected"</dt><dd>{affected_count}</dd></div>
                    <div><dt>"Skipped"</dt><dd>{skipped_count}</dd></div>
                    <div><dt>"Blocked"</dt><dd>{blocked_count}</dd></div>
                    <div><dt>"Permission denied"</dt><dd>{permission_denied_count}</dd></div>
                    <div><dt>"Stale"</dt><dd>{stale_count}</dd></div>
                    {execution_counts.map(|summary| view! {
                        <>
                            <div><dt>"Executed"</dt><dd>{summary.succeeded_count}</dd></div>
                            <div><dt>"Failed"</dt><dd>{summary.failed_count}</dd></div>
                        </>
                    })}
                    <div><dt>"Scope"</dt><dd>{command_center_bulk_review_scope_label(&modal.scope)}</dd></div>
                </dl>
                <label>
                    <span>{if requires_reason { "Reason" } else { "Reason (optional)" }}</span>
                    <textarea
                        prop:value=reason_value
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            bulk_review_modal.update(|current| {
                                if let Some(current) = current {
                                    current.reason = value;
                                    current.error = None;
                                }
                            });
                        }
                    />
                </label>
                {if requires_confirmation {
                    view! {
                        <label class="command-center-confirm-row">
                            <input
                                type="checkbox"
                                prop:checked=confirm_value
                                on:change=move |event| {
                                    let checked = event_target_checked(&event);
                                    bulk_review_modal.update(|current| {
                                        if let Some(current) = current {
                                            current.confirm = checked;
                                            current.error = None;
                                        }
                                    });
                                }
                            />
                            <span>"Confirm review for this risky bulk action"</span>
                        </label>
                    }.into_view()
                } else {
                    view! { <span class="muted-line">"Confirmation is not required for this review."</span> }.into_view()
                }}
                {error.map(|message| view! {
                    <p class="form-feedback failed">{message}</p>
                })}
                <div class="modal-actions">
                    <button
                        type="button"
                        disabled=submit_disabled
                        on:click=move |_| {
                            let Some(current) = bulk_review_modal.get_untracked() else {
                                return;
                            };
                            let request = command_center_bulk_review_request(&current);
                            bulk_review_modal.update(|modal| {
                                if let Some(modal) = modal {
                                    modal.pending = true;
                                    modal.error = None;
                                }
                            });
                            spawn_local(async move {
                                match post_command_center_bulk_review(&request).await {
                                    Ok(response) => {
                                        let _ = bulk_review_modal.try_update(|modal| {
                                            if let Some(modal) = modal {
                                                modal.pending = false;
                                                modal.response = Some(response);
                                            }
                                        });
                                        let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                            "saved",
                                            "Bulk review prepared",
                                            false,
                                            false,
                                        )));
                                    }
                                    Err(code) => {
                                        let message = command_center_bulk_review_error_message(&code).to_string();
                                        let _ = bulk_review_modal.try_update(|modal| {
                                            if let Some(modal) = modal {
                                                modal.pending = false;
                                                modal.error = Some(message);
                                            }
                                        });
                                        let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                            "failed",
                                            "Bulk review could not be prepared.",
                                            true,
                                            false,
                                        )));
                                    }
                                }
                            });
                        }
                    >
                        "Prepare review"
                    </button>
                    <button
                        type="button"
                        disabled=execute_disabled
                        on:click=move |_| {
                            let Some(current) = bulk_review_modal.get_untracked() else {
                                return;
                            };
                            let record_ids = command_center_bulk_review_executable_record_ids(&current);
                            if record_ids.is_empty() {
                                return;
                            }
                            let action = current.action.clone();
                            let reason = current.reason.clone();
                            bulk_review_modal.update(|modal| {
                                if let Some(modal) = modal {
                                    modal.executing = true;
                                    modal.execution = None;
                                    modal.error = None;
                                }
                            });
                            spawn_local(async move {
                                let summary = execute_command_center_bulk_action(
                                    action,
                                    reason,
                                    record_ids,
                                    data,
                                    selected_item,
                                    selected_hydration,
                                )
                                .await;
                                let succeeded_ids = summary
                                    .results
                                    .iter()
                                    .filter(|result| result.state == "succeeded")
                                    .map(|result| result.record_id.clone())
                                    .collect::<BTreeSet<_>>();
                                let _ = bulk_selection.try_update(|selection| {
                                    for record_id in &succeeded_ids {
                                        selection.selected_ids.remove(record_id);
                                    }
                                    if selection.selected_ids.is_empty() {
                                        selection.scope.clear();
                                    }
                                });
                                let failed = summary.failed_count;
                                let blocked = summary.blocked_count;
                                let stale = summary.stale_count;
                                let _ = bulk_review_modal.try_update(|modal| {
                                    if let Some(modal) = modal {
                                        modal.executing = false;
                                        modal.execution = Some(summary);
                                    }
                                });
                                let message = if failed == 0 && blocked == 0 && stale == 0 {
                                    "Bulk action executed"
                                } else {
                                    "Bulk action partially executed"
                                };
                                let _ = operator_feedback.try_set(Some(operator_action_feedback(
                                    "saved",
                                    message,
                                    failed > 0 || stale > 0,
                                    blocked > 0,
                                )));
                            });
                        }
                    >
                        {if executing { "Executing" } else { "Execute reviewed action" }}
                    </button>
                    <button
                        type="button"
                        on:click=move |_| {
                            bulk_selection.set(CommandCenterBulkSelection::default());
                            bulk_review_modal.set(None);
                        }
                    >
                        "Clear selection"
                    </button>
                </div>
                <ul class="command-center-detail-preview">
                    {results.into_iter().map(|result| view! {
                        <li>
                            <strong>{format!("{} / {}", operator_label(&result.record_type), result.record_id)}</strong>
                            <span>{operator_label(&result.state)}</span>
                            <span>{result.reason}</span>
                            <span>{result.next_action}</span>
                        </li>
                    }).collect_view()}
                    {modal.stale_ids.into_iter().map(|record_id| view! {
                        <li>
                            <strong>{record_id}</strong>
                            <span>"Stale"</span>
                            <span>"Record is not visible in the current selected page."</span>
                            <span>"Refresh or change filters before execution."</span>
                        </li>
                    }).collect_view()}
                </ul>
                {execution.map(|summary| view! {
                    <ul class="command-center-detail-preview">
                        {summary.results.into_iter().map(|result| view! {
                            <li>
                                <strong>{format!("{} / {}", command_center_bulk_review_action_label(&result.action), result.record_id)}</strong>
                                <span>{command_center_bulk_execution_result_label(&result)}</span>
                                <span>{result.reason}</span>
                                <span>{if result.retryable { "Retry after refresh or route recovery." } else { "No retry needed from this batch." }}</span>
                            </li>
                        }).collect_view()}
                    </ul>
                })}
            </section>
        </div>
    }.into_view()
}

fn command_center_bulk_review_scope_label(scope: &str) -> &'static str {
    match scope {
        "filter" => "All matching filter",
        "visible" => "Visible rows",
        "explicit" => "Selected rows",
        _ => "Selected rows",
    }
}

fn command_center_bulk_review_permission_denied_count(
    response: Option<&CommandCenterBulkReviewResponse>,
) -> i32 {
    response
        .map(|response| {
            response
                .per_record_results
                .iter()
                .filter(|result| result.reason.eq_ignore_ascii_case("Permission denied"))
                .count() as i32
        })
        .unwrap_or(0)
}

fn command_center_table(
    loading: bool,
    error: Option<String>,
    queue: Option<Vec<CommandCenterItem>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    bulk_selection: RwSignal<CommandCenterBulkSelection>,
    filter_signature: String,
) -> impl IntoView {
    if loading {
        return operations_standard_state_view(operations_standard_state("loading")).into_view();
    }
    if let Some(message) = error {
        let kind = operations_standard_state_kind(Some(&message), false);
        return operations_standard_state_view(operations_standard_state(kind)).into_view();
    }
    let queue = queue.unwrap_or_default();
    if queue.is_empty() {
        return operations_standard_state_view(operations_standard_state("empty")).into_view();
    }
    let visible_items = queue.clone();
    let row_ids = visible_items
        .iter()
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();

    view! {
        <div class="table-wrap operations-table-scroll enterprise-work-table-region">
            <table class="command-center-table enterprise-work-table">
                <colgroup>
                    <col class="command-center-col-select" />
                    <col class="command-center-col-urgency" />
                    <col class="command-center-col-module" />
                    <col class="command-center-col-work" />
                    <col class="command-center-col-customer" />
                    <col class="command-center-col-owner" />
                    <col class="command-center-col-due" />
                    <col class="command-center-col-action" />
                </colgroup>
                <thead>
                    <tr>
                        <th>"Select"</th>
                        <th>"Priority"</th>
                        <th>"Module"</th>
                        <th>"Work"</th>
                        <th>"Customer / Carrier"</th>
                        <th>"Owner"</th>
                        <th>"Due"</th>
                        <th>"Next Action"</th>
                    </tr>
                </thead>
                <tbody>
                    {queue.into_iter().enumerate().map(|(_row_index, item)| {
                        let selected_for_click = item.clone();
                        let selected_record_id_for_class = item.id.clone();
                        let selected_record_id_for_aria = item.id.clone();
                        let record_id = item.id.clone();
                        let module = item.module.clone();
                        let label = item.label.clone();
                        let source_route = item.source_route.clone();
                        let title = item.title.clone();
                        let status = operator_label(&item.status);
                        let urgency = operator_label(&item.urgency);
                        let sla = operator_label(&item.sla_risk);
                        let severity = operator_label(&item.severity);
                        let owner = item.assigned_owner.clone();
                        let ownership_detail = ownership_detail_label(
                            &item.responsible_role,
                            &item.assignment_state,
                            &item.assignment_source,
                            &item.blocked_state,
                        );
                        let due = optional_text(item.due_time.clone());
                        let business_sla = command_center_business_sla_label(&item);
                        let compact_due = if item.sla_timer_due_time.is_some() {
                            business_sla.text.clone()
                        } else {
                            compact_datetime(&due)
                        };
                        let customer = optional_text(item.customer.clone());
                        let carrier = optional_text(item.carrier.clone());
                        let priority = operator_label(&item.customer_priority);
                        let revenue = item.revenue_impact.clone();
                        let blocker = operator_label(&item.blocking_state);
                        let next_action = item.next_action.clone();
                        let duplicate_group_label = command_center_duplicate_group_label(&item);
                        let title_for_select = title.clone();
                        let item_id_for_checked = item.id.clone();
                        let item_id_for_toggle = item.id.clone();
                        let filter_signature_for_toggle = filter_signature.clone();
                        let row_ids_for_key = row_ids.clone();
                        let visible_items_for_key = visible_items.clone();

                        view! {
                            <tr
                                class="command-center-row"
                                class:command-center-row-selected=move || selected_item.get().as_ref().map(|selected| selected.id.as_str()) == Some(selected_record_id_for_class.as_str())
                                data-record-id=record_id
                                data-module=module.clone()
                                tabindex="0"
                                aria-selected=move || selected_item.get().as_ref().map(|selected| selected.id.as_str()) == Some(selected_record_id_for_aria.as_str())
                                on:click=move |_| selected_item.set(Some(selected_for_click.clone()))
                                on:keydown=move |event| {
                                    let decision = command_center_keyboard_row_decision(
                                        &event.key(),
                                        selected_item.get_untracked().as_ref().map(|item| item.id.as_str()),
                                        &row_ids_for_key,
                                        command_center_keyboard_event_is_editing(&event),
                                    );
                                    match decision {
                                        CommandCenterKeyboardRowDecision::MoveTo { row_id, focus_row } => {
                                            event.prevent_default();
                                            if let Some(item) = visible_items_for_key.iter().find(|item| item.id == row_id) {
                                                selected_item.set(Some(item.clone()));
                                            }
                                            if focus_row {
                                                command_center_focus_row_by_id(&row_id);
                                            }
                                        }
                                        CommandCenterKeyboardRowDecision::Select { row_id, focus_row } => {
                                            event.prevent_default();
                                            if let Some(item) = visible_items_for_key.iter().find(|item| item.id == row_id) {
                                                selected_item.set(Some(item.clone()));
                                            }
                                            if focus_row {
                                                command_center_focus_row_by_id(&row_id);
                                            }
                                        }
                                        CommandCenterKeyboardRowDecision::ClearSelection => {
                                            event.prevent_default();
                                            selected_item.set(None);
                                        }
                                        CommandCenterKeyboardRowDecision::Ignore => {}
                                    }
                                }
                            >
                                <td class="command-center-cell command-center-select-cell">
                                    <input
                                        type="checkbox"
                                        aria-label=format!("Select {}", title_for_select)
                                        prop:checked=move || bulk_selection.get().selected_ids.contains(&item_id_for_checked)
                                        on:click=move |event| event.stop_propagation()
                                        on:change=move |_| {
                                            bulk_selection.update(|selection| {
                                                command_center_toggle_bulk_row_for_filter(
                                                    selection,
                                                    &item_id_for_toggle,
                                                    &filter_signature_for_toggle,
                                                );
                                            });
                                        }
                                    />
                                </td>
                                <td class="command-center-cell command-center-urgency-cell" title=format!("{urgency} - {sla} - {severity}")>
                                    <span>{urgency}</span>
                                    <span class="muted-line">{format!("{sla} / {severity}")}</span>
                                </td>
                                <td class="command-center-cell command-center-module-cell" title=label.clone()>{label}</td>
                                <td class="command-center-cell command-center-work-cell" title=format!("{title} - {status}")>
                                    <a class="table-link" href=source_route>{title}</a>
                                    <span class="muted-line">{status}</span>
                                </td>
                                <td class="command-center-cell command-center-customer-cell" title=format!("{customer} - {carrier}")>
                                    <span>{customer}</span>
                                    <span class="muted-line">{carrier}</span>
                                </td>
                                <td class="command-center-cell command-center-owner-cell" title=format!("{owner} - {ownership_detail}")>
                                    <span>{owner}</span>
                                    <span class="muted-line">{ownership_detail}</span>
                                </td>
                                <td class="command-center-cell" title=compact_due.clone()>{compact_due}</td>
                                <td class="command-center-cell command-center-action-cell" title=format!("{next_action} - {priority} - {revenue} - {blocker}")>
                                    <span>{next_action}</span>
                                    <span class="muted-line">{format!("{priority} / {blocker}")}</span>
                                    {(
                                        item.duplicate_group_role == "primary"
                                            && item.duplicate_group_count > 1
                                    ).then(|| view! {
                                        <span class="muted-line">{duplicate_group_label}</span>
                                    })}
                                </td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }.into_view()
}

fn operations_inspector(
    selected_item: RwSignal<Option<CommandCenterItem>>,
    selected_hydration: RwSignal<Option<CommandCenterSelectedHydration>>,
    data: RwSignal<Option<CommandCenterResponse>>,
    permissions: RwSignal<Vec<String>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
    next_cursor: Option<i64>,
) -> View {
    if let Some(item) = selected_item.get() {
        let status = operator_label(&item.status);
        let urgency = operator_label(&item.urgency);
        let sla = operator_label(&item.sla_risk);
        let priority = operator_label(&item.customer_priority);
        let blocker = operator_label(&item.blocking_state);
        let due = optional_text(item.due_time.clone());
        let customer = optional_text(item.customer.clone());
        let carrier = optional_text(item.carrier.clone());
        let record_id = if item.record_id.trim().is_empty() {
            item.id.clone()
        } else {
            item.record_id.clone()
        };
        let source_route = item.source_route.clone();
        let source_module = item.label.clone();
        let hydration = selected_hydration
            .get()
            .filter(|hydration| hydration.item_id == item.id);
        let hydration_state = command_center_hydration_state_label(hydration.as_ref());
        let source_summary = hydration
            .as_ref()
            .and_then(|hydration| hydration.source_summary.clone());
        let mut hydrated_related_records = hydration
            .as_ref()
            .map(|hydration| hydration.related_records.clone())
            .unwrap_or_default();
        hydrated_related_records.extend(command_center_duplicate_related_records(&item));
        let hydrated_permitted_actions = hydration
            .as_ref()
            .map(|hydration| hydration.permitted_actions.clone())
            .unwrap_or_default();
        let hydrated_activity = hydration
            .as_ref()
            .map(|hydration| hydration.activity.clone())
            .unwrap_or_default();
        let activity_next_page_path = hydration
            .as_ref()
            .and_then(|hydration| hydration.activity_next_page_path.clone());
        let hydrated_audit = hydration
            .as_ref()
            .map(|hydration| hydration.audit.clone())
            .unwrap_or_default();
        let audit_next_page_path = hydration
            .as_ref()
            .and_then(|hydration| hydration.audit_next_page_path.clone());
        let audit_export_route = hydration
            .as_ref()
            .and_then(|hydration| hydration.audit_export_route.clone());
        let audit_export_permitted = hydration
            .as_ref()
            .map(|hydration| hydration.audit_export_permitted)
            .unwrap_or(false);
        let hydrated_internal_comments = hydration
            .as_ref()
            .map(|hydration| hydration.internal_comments.clone())
            .unwrap_or_default();
        let internal_comments_redaction_state = hydration
            .as_ref()
            .map(|hydration| hydration.internal_comments_redaction_state.clone())
            .unwrap_or_default();
        let sla_timer = command_center_business_sla_label(&item).text;
        let sla_explanation = command_center_sla_explanation(&item);
        let freshness_state = data
            .get()
            .as_ref()
            .map(|payload| command_center_freshness_status(&payload.freshness).to_string());
        let blocker_aging =
            command_center_blocker_aging_signal(&item, Utc::now(), freshness_state.as_deref());
        let escalation = operator_label(&item.escalation_state);
        let ownership_detail = ownership_detail_label(
            &item.responsible_role,
            &item.assignment_state,
            &item.assignment_source,
            &item.blocked_state,
        );
        let can_assign_owner = operations_permissions_allow_owner_assignment(&permissions.get());
        let can_mark_reviewed = operations_permissions_allow_mark_reviewed(&permissions.get());
        let can_escalate = operations_permissions_allow_escalation(&permissions.get());
        let can_snooze = operations_permissions_allow_snooze(&permissions.get());
        let can_request_update = operations_permissions_allow_request_update(&permissions.get());
        let can_resolve_exception =
            operations_permissions_allow_resolve_exception(&permissions.get());
        let can_retry_handoff = operations_permissions_allow_retry_handoff(&permissions.get());
        let can_exception_handoff =
            operations_permissions_allow_exception_handoff(&permissions.get());
        let can_create_linked_task =
            operations_permissions_allow_create_linked_task(&permissions.get());
        let owner_input = create_rw_signal(item.assigned_owner.clone());
        let reason_input = create_rw_signal(String::new());
        let assignment_pending = create_rw_signal(false);
        let assignment_item = item.clone();
        let assignment_disabled = move || {
            assignment_pending.get()
                || owner_input.get().trim().is_empty()
                || reason_input.get().trim().is_empty()
        };
        let review_reason_input = create_rw_signal(String::new());
        let review_pending = create_rw_signal(false);
        let review_source_hash_for_disabled = item.review_source_hash.clone();
        let review_state_for_disabled = item.review_state.clone();
        let review_disabled = move || {
            review_pending.get()
                || review_reason_input.get().trim().is_empty()
                || review_source_hash_for_disabled.trim().is_empty()
                || review_state_for_disabled == "reviewed"
        };
        let review_item = item.clone();
        let review_label = if item.review_state == "reviewed" {
            "Reviewed"
        } else {
            "Not reviewed"
        };
        let review_meta = match (&item.reviewed_by, &item.reviewed_at) {
            (Some(by), Some(at)) if !by.trim().is_empty() && !at.trim().is_empty() => {
                format!("{} / {}", by, compact_datetime(at))
            }
            _ => "-".to_string(),
        };
        let escalation_manager_input = create_rw_signal(
            item.escalation_owner
                .clone()
                .unwrap_or_else(|| "Operations Manager".to_string()),
        );
        let escalation_reason_code_input = create_rw_signal(
            item.escalation_reason_code
                .clone()
                .unwrap_or_else(|| "manager_review".to_string()),
        );
        let escalation_reason_input = create_rw_signal(String::new());
        let escalation_severity_input = create_rw_signal(if item.severity.trim().is_empty() {
            "high".to_string()
        } else {
            item.severity.clone()
        });
        let escalation_next_action_input = create_rw_signal(item.next_action.clone());
        let escalation_due_input = create_rw_signal(String::new());
        let escalation_pending = create_rw_signal(false);
        let escalation_item = item.clone();
        let escalation_disabled = move || {
            escalation_pending.get()
                || escalation_manager_input.get().trim().is_empty()
                || escalation_reason_code_input.get().trim().is_empty()
                || escalation_reason_input.get().trim().is_empty()
                || escalation_severity_input.get().trim().is_empty()
                || escalation_next_action_input.get().trim().is_empty()
                || escalation_due_input.get().trim().is_empty()
        };
        let snooze_until_input = create_rw_signal(String::new());
        let snooze_reason_input = create_rw_signal(String::new());
        let snooze_pending = create_rw_signal(false);
        let snooze_item = item.clone();
        let snooze_policy_blocked = command_center_snooze_blocked(&item);
        let snooze_disabled = move || {
            snooze_pending.get()
                || snooze_policy_blocked
                || snooze_until_input.get().trim().is_empty()
                || snooze_reason_input.get().trim().is_empty()
        };
        let snooze_label = if item.snooze_state == "snoozed" {
            "Snoozed"
        } else {
            "Active"
        };
        let snooze_meta = match (&item.snoozed_by, &item.snoozed_until) {
            (Some(by), Some(until)) if !by.trim().is_empty() && !until.trim().is_empty() => {
                format!("{} until {}", by, compact_datetime(until))
            }
            _ => "-".to_string(),
        };
        let update_request_party_input = create_rw_signal(
            item.carrier
                .clone()
                .or_else(|| item.customer.clone())
                .unwrap_or_else(|| item.assigned_owner.clone()),
        );
        let update_request_channel_input = create_rw_signal("email".to_string());
        let update_request_due_input = create_rw_signal(String::new());
        let update_request_template_input =
            create_rw_signal("Please send the current status and next action.".to_string());
        let update_request_reason_input = create_rw_signal(String::new());
        let update_request_pending = create_rw_signal(false);
        let update_request_item = item.clone();
        let update_request_disabled = move || {
            update_request_pending.get()
                || update_request_party_input.get().trim().is_empty()
                || update_request_channel_input.get().trim().is_empty()
                || update_request_due_input.get().trim().is_empty()
                || update_request_template_input.get().trim().is_empty()
                || update_request_reason_input.get().trim().is_empty()
        };
        let update_request_label = if item.update_request_state == "requested" {
            "Requested"
        } else {
            "No active request"
        };
        let update_request_meta = match (
            &item.last_update_requested_party,
            &item.last_update_request_channel,
            &item.last_update_request_due_time,
        ) {
            (Some(party), Some(channel), Some(due))
                if !party.trim().is_empty()
                    && !channel.trim().is_empty()
                    && !due.trim().is_empty() =>
            {
                format!(
                    "{} by {} due {}",
                    party,
                    operator_label(channel),
                    compact_datetime(due)
                )
            }
            _ => "-".to_string(),
        };
        let resolution_reason_input = create_rw_signal(String::new());
        let resolution_note_input = create_rw_signal(String::new());
        let resolution_evidence_input = create_rw_signal(String::new());
        let resolution_pending = create_rw_signal(false);
        let resolution_item = item.clone();
        let resolution_policy_blocked = command_center_resolution_blocked(&item);
        let resolution_disabled = move || {
            resolution_pending.get()
                || resolution_policy_blocked
                || resolution_reason_input.get().trim().is_empty()
                || resolution_note_input.get().trim().is_empty()
        };
        let resolution_label = if item.resolution_state == "resolved" {
            "Resolved"
        } else {
            "Open"
        };
        let resolution_meta = match (&item.resolved_by, &item.resolved_at) {
            (Some(by), Some(at)) if !by.trim().is_empty() && !at.trim().is_empty() => {
                format!("{} at {}", by, compact_datetime(at))
            }
            _ => "-".to_string(),
        };
        let retry_handoff_reason_input = create_rw_signal(String::new());
        let retry_handoff_pending = create_rw_signal(false);
        let retry_handoff_item = item.clone();
        let retry_handoff_blocked = item.handoff_retry_blocked_reason.is_some();
        let retry_handoff_disabled = move || {
            retry_handoff_pending.get()
                || retry_handoff_blocked
                || retry_handoff_reason_input.get().trim().is_empty()
        };
        let retry_handoff_label = operator_label(&item.handoff_retry_state);
        let retry_handoff_meta = match (
            &item.handoff_retry_requested_by,
            &item.handoff_retry_requested_at,
        ) {
            (Some(by), Some(at)) if !by.trim().is_empty() && !at.trim().is_empty() => {
                format!("{} at {}", by, compact_datetime(at))
            }
            _ => "-".to_string(),
        };
        let retry_handoff_reason = item
            .handoff_retry_blocked_reason
            .clone()
            .or_else(|| item.handoff_retry_skipped_reason.clone())
            .unwrap_or_else(|| {
                if item.handoff_retry_eligible {
                    "Ready for backend retry review".to_string()
                } else {
                    "Backend will review eligibility".to_string()
                }
            });
        let exception_handoff_from_owner_input = create_rw_signal(item.assigned_owner.clone());
        let exception_handoff_to_owner_input = create_rw_signal("Tracking".to_string());
        let exception_handoff_due_input =
            create_rw_signal(item.due_time.clone().unwrap_or_default());
        let exception_handoff_blocker_input =
            create_rw_signal(if item.blocked_state.trim().is_empty() {
                "open_blocker".to_string()
            } else {
                item.blocked_state.clone()
            });
        let exception_handoff_next_action_input = create_rw_signal(item.next_action.clone());
        let exception_handoff_reason_input = create_rw_signal(String::new());
        let exception_handoff_decision_reason_input = create_rw_signal(String::new());
        let exception_handoff_pending = create_rw_signal(false);
        let exception_handoff_decision_pending = create_rw_signal(false);
        let exception_handoff_create_item = item.clone();
        let exception_handoff_decision_item = item.clone();
        let exception_handoff_has_pending = item.exception_handoff_state == "pending"
            && item
                .exception_handoff_id
                .as_deref()
                .is_some_and(|handoff_id| !handoff_id.trim().is_empty());
        let exception_handoff_disabled = move || {
            exception_handoff_pending.get()
                || exception_handoff_has_pending
                || exception_handoff_from_owner_input.get().trim().is_empty()
                || exception_handoff_to_owner_input.get().trim().is_empty()
                || exception_handoff_due_input.get().trim().is_empty()
                || exception_handoff_blocker_input.get().trim().is_empty()
                || exception_handoff_next_action_input.get().trim().is_empty()
                || exception_handoff_reason_input.get().trim().is_empty()
        };
        let exception_handoff_decision_disabled = move || {
            exception_handoff_decision_pending.get()
                || !exception_handoff_has_pending
                || exception_handoff_decision_reason_input
                    .get()
                    .trim()
                    .is_empty()
        };
        let exception_handoff_label = if item.exception_handoff_state == "pending" {
            "Pending"
        } else {
            "No active handoff"
        };
        let exception_handoff_meta = match (
            &item.exception_handoff_from_owner,
            &item.exception_handoff_to_owner,
            &item.exception_handoff_created_at,
        ) {
            (Some(from), Some(to), Some(at))
                if !from.trim().is_empty() && !to.trim().is_empty() && !at.trim().is_empty() =>
            {
                format!("{} to {} at {}", from, to, compact_datetime(at))
            }
            _ => "-".to_string(),
        };
        let create_task_owner_input = create_rw_signal(item.assigned_owner.clone());
        let create_task_due_input = create_rw_signal(item.due_time.clone().unwrap_or_default());
        let create_task_severity_input = create_rw_signal(item.severity.clone());
        let create_task_next_action_input = create_rw_signal(item.next_action.clone());
        let create_task_reason_input = create_rw_signal(String::new());
        let create_task_pending = create_rw_signal(false);
        let create_task_item = item.clone();
        let create_task_disabled = move || {
            create_task_pending.get()
                || create_task_owner_input.get().trim().is_empty()
                || create_task_severity_input.get().trim().is_empty()
                || create_task_next_action_input.get().trim().is_empty()
                || create_task_reason_input.get().trim().is_empty()
        };
        let linked_task_label =
            if item.linked_task_state.trim().is_empty() || item.linked_task_state == "none" {
                "No linked task".to_string()
            } else {
                operator_label(&item.linked_task_state)
            };
        let linked_task_meta = match (
            &item.linked_task_id,
            &item.linked_task_owner,
            &item.linked_task_created_at,
        ) {
            (Some(task_id), Some(owner), Some(created_at))
                if !task_id.trim().is_empty()
                    && !owner.trim().is_empty()
                    && !created_at.trim().is_empty() =>
            {
                format!("{} / {} / {}", task_id, owner, compact_datetime(created_at))
            }
            _ => "-".to_string(),
        };
        let internal_comment_body_input = create_rw_signal(String::new());
        let internal_comment_pending = create_rw_signal(false);
        let internal_comment_item = item.clone();
        let can_internal_comments =
            operations_permissions_allow_internal_comments(&permissions.get());
        let internal_comment_disabled = move || {
            internal_comment_pending.get() || internal_comment_body_input.get().trim().is_empty()
        };

        return view! {
            <div class="operations-inspector-active">
                <div class="inspector-header">
                    <p class="eyebrow">"Inspector"</p>
                    <h2>{item.title}</h2>
                </div>
                <section class="operations-inspector-section">
                    <h3>"Summary"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Module"</dt><dd>{source_module.clone()}</dd></div>
                        <div><dt>"Status"</dt><dd>{status}</dd></div>
                        <div><dt>"Customer"</dt><dd>{customer}</dd></div>
                        <div><dt>"Carrier"</dt><dd>{carrier}</dd></div>
                        <div><dt>"Hydration"</dt><dd>{hydration_state}</dd></div>
                    </dl>
                </section>
                {source_summary.map(|summary| view! {
                    <section class="operations-inspector-section command-center-source-summary">
                        <h3>"Source Summary"</h3>
                        <dl class="inspector-list">
                            <div><dt>"Title"</dt><dd>{summary.title}</dd></div>
                            <div><dt>"Status"</dt><dd>{operator_label(&summary.status)}</dd></div>
                            <div><dt>"Owner"</dt><dd>{summary.owner}</dd></div>
                            <div><dt>"Severity"</dt><dd>{operator_label(&summary.severity)}</dd></div>
                            <div><dt>"Due"</dt><dd>{optional_text(summary.due_time)}</dd></div>
                            <div><dt>"Task"</dt><dd>{optional_text(summary.linked_task_id)}</dd></div>
                        </dl>
                    </section>
                })}
                <section class="operations-inspector-section">
                    <h3>"Next Action"</h3>
                    <p>{item.next_action}</p>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Assignment"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Owner"</dt><dd>{item.assigned_owner.clone()}</dd></div>
                        <div><dt>"Ownership"</dt><dd>{ownership_detail}</dd></div>
                        <div><dt>"Role"</dt><dd>{operator_label(&item.responsible_role)}</dd></div>
                    </dl>
                    {can_assign_owner.then(|| view! {
                        <form
                            class="command-center-owner-assignment"
                            data-assignment-route=command_center_assign_owner_route(&assignment_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if assignment_pending.get()
                                    || owner_input.get().trim().is_empty()
                                    || reason_input.get().trim().is_empty()
                                {
                                    return;
                                }
                                assignment_pending.set(true);
                                let item_snapshot = assignment_item.clone();
                                let payload = command_center_assign_owner_payload(
                                    &item_snapshot,
                                    &owner_input.get(),
                                    &reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_owner_assignment(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_assignment_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Owner assignment saved",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_assignment_error_message(&code),
                                                true,
                                                code == "operations_command_center_owner_assignment_stale",
                                            )));
                                        }
                                    }
                                    assignment_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="New owner"
                                prop:value=move || owner_input.get()
                                on:input=move |event| owner_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Assignment reason"
                                prop:value=move || reason_input.get()
                                on:input=move |event| reason_input.set(event_target_value(&event))
                            />
                            <button
                                type="submit"
                                disabled=assignment_disabled
                                title=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::AssignOwner)
                                aria-label=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::AssignOwner)
                            >
                                "Assign"
                            </button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Review"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{review_label}</dd></div>
                        <div><dt>"Reviewed by"</dt><dd>{review_meta}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.review_reason.clone())}</dd></div>
                    </dl>
                    {can_mark_reviewed.then(|| view! {
                        <form
                            class="command-center-review-action"
                            data-review-route=command_center_mark_reviewed_route(&review_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if review_pending.get()
                                    || review_reason_input.get().trim().is_empty()
                                    || review_item.review_source_hash.trim().is_empty()
                                    || review_item.review_state == "reviewed"
                                {
                                    return;
                                }
                                review_pending.set(true);
                                let item_snapshot = review_item.clone();
                                let payload = command_center_mark_reviewed_payload(
                                    &item_snapshot,
                                    &review_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_mark_reviewed(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_review_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Work marked reviewed",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_review_error_message(&code),
                                                true,
                                                code == "operations_command_center_review_stale",
                                            )));
                                        }
                                    }
                                    review_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Review reason"
                                prop:value=move || review_reason_input.get()
                                on:input=move |event| review_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=review_disabled>"Mark reviewed"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Request Update"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{update_request_label}</dd></div>
                        <div><dt>"Last request"</dt><dd>{update_request_meta}</dd></div>
                        <div><dt>"Requested by"</dt><dd>{optional_text(item.last_update_requested_by.clone())}</dd></div>
                        <div><dt>"Template"</dt><dd>{optional_text(item.last_update_request_template.clone())}</dd></div>
                    </dl>
                    {can_request_update.then(|| view! {
                        <form
                            class="command-center-request-update-action"
                            data-request-update-route=command_center_request_update_route(&update_request_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if update_request_disabled() {
                                    return;
                                }
                                update_request_pending.set(true);
                                let item_snapshot = update_request_item.clone();
                                let payload = command_center_request_update_payload(
                                    &update_request_channel_input.get(),
                                    &update_request_party_input.get(),
                                    &update_request_due_input.get(),
                                    &update_request_template_input.get(),
                                    &update_request_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_request_update(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_request_update_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Update requested",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_request_update_error_message(&code),
                                                true,
                                                code == "operations_command_center_request_update_rate_limited",
                                            )));
                                        }
                                    }
                                    update_request_pending.set(false);
                                });
                            }
                        >
                            <select
                                aria-label="Update channel"
                                prop:value=move || update_request_channel_input.get()
                                on:change=move |event| update_request_channel_input.set(event_target_value(&event))
                            >
                                <option value="email">"Email"</option>
                                <option value="phone">"Phone"</option>
                                <option value="sms">"SMS"</option>
                                <option value="portal">"Portal"</option>
                                <option value="edi">"EDI"</option>
                                <option value="internal">"Internal"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Requested party"
                                prop:value=move || update_request_party_input.get()
                                on:input=move |event| update_request_party_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Update due time"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || update_request_due_input.get()
                                on:input=move |event| update_request_due_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Message template"
                                prop:value=move || update_request_template_input.get()
                                on:input=move |event| update_request_template_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Request reason"
                                prop:value=move || update_request_reason_input.get()
                                on:input=move |event| update_request_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=update_request_disabled>"Request update"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Resolve Exception"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{resolution_label}</dd></div>
                        <div><dt>"Resolved by"</dt><dd>{resolution_meta}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.resolution_reason.clone())}</dd></div>
                        <div><dt>"Evidence"</dt><dd>{optional_text(item.resolution_evidence_link.clone())}</dd></div>
                    </dl>
                    {can_resolve_exception.then(|| view! {
                        <form
                            class="command-center-resolve-exception-action"
                            data-resolution-route=command_center_resolve_exception_route(&resolution_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if resolution_disabled() {
                                    return;
                                }
                                resolution_pending.set(true);
                                let item_snapshot = resolution_item.clone();
                                let payload = command_center_resolve_exception_payload(
                                    &resolution_reason_input.get(),
                                    &resolution_note_input.get(),
                                    &resolution_evidence_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_resolve_exception(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_resolution_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Exception resolved",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_resolve_exception_error_message(&code),
                                                true,
                                                code == "operations_command_center_resolution_blockers_open",
                                            )));
                                        }
                                    }
                                    resolution_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Resolution reason"
                                prop:value=move || resolution_reason_input.get()
                                on:input=move |event| resolution_reason_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Resolution note"
                                prop:value=move || resolution_note_input.get()
                                on:input=move |event| resolution_note_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Evidence link"
                                placeholder="https://..."
                                prop:value=move || resolution_evidence_input.get()
                                on:input=move |event| resolution_evidence_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=resolution_disabled>"Resolve"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Retry Handoff"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{retry_handoff_label}</dd></div>
                        <div><dt>"Last retry"</dt><dd>{retry_handoff_meta}</dd></div>
                        <div><dt>"Eligibility"</dt><dd>{retry_handoff_reason}</dd></div>
                        <div><dt>"Lock"</dt><dd>{optional_text(item.handoff_retry_locked_until.clone())}</dd></div>
                    </dl>
                    {can_retry_handoff.then(|| view! {
                        <form
                            class="command-center-retry-handoff-action"
                            data-retry-handoff-route=command_center_retry_handoff_route(&retry_handoff_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if retry_handoff_disabled() {
                                    return;
                                }
                                retry_handoff_pending.set(true);
                                let item_snapshot = retry_handoff_item.clone();
                                let payload = command_center_retry_handoff_payload(&retry_handoff_reason_input.get());
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_retry_handoff(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_retry_handoff_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            let message = match response.retry_state.as_str() {
                                                "retry_submitted" => "Retry submitted",
                                                "skipped" => "Retry skipped",
                                                "blocked" => "Retry blocked",
                                                _ => "Retry reviewed",
                                            };
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                message,
                                                false,
                                                response.retry_state != "retry_submitted",
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_retry_handoff_error_message(&code),
                                                true,
                                                code == "operations_command_center_retry_handoff_locked",
                                            )));
                                        }
                                    }
                                    retry_handoff_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Retry reason"
                                prop:value=move || retry_handoff_reason_input.get()
                                on:input=move |event| retry_handoff_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=retry_handoff_disabled>"Retry"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Ownership Handoff"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{exception_handoff_label}</dd></div>
                        <div><dt>"Handoff"</dt><dd>{exception_handoff_meta}</dd></div>
                        <div><dt>"Due"</dt><dd>{optional_text(item.exception_handoff_due_time.clone())}</dd></div>
                        <div><dt>"Blocker"</dt><dd>{optional_text(item.exception_handoff_blocker_state.clone())}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.exception_handoff_reason.clone())}</dd></div>
                    </dl>
                    {can_exception_handoff.then(|| view! {
                        <form
                            class="command-center-exception-handoff-action"
                            data-exception-handoff-route=command_center_exception_handoff_route(&exception_handoff_create_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if exception_handoff_disabled() {
                                    return;
                                }
                                exception_handoff_pending.set(true);
                                let item_snapshot = exception_handoff_create_item.clone();
                                let payload = command_center_exception_handoff_payload(
                                    &exception_handoff_from_owner_input.get(),
                                    &exception_handoff_to_owner_input.get(),
                                    &exception_handoff_due_input.get(),
                                    &exception_handoff_blocker_input.get(),
                                    &exception_handoff_next_action_input.get(),
                                    &exception_handoff_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_exception_handoff(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_exception_handoff_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Ownership handoff created",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_exception_handoff_error_message(&code),
                                                true,
                                                code == "operations_command_center_exception_handoff_duplicate_unresolved",
                                            )));
                                        }
                                    }
                                    exception_handoff_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="From owner"
                                prop:value=move || exception_handoff_from_owner_input.get()
                                on:input=move |event| exception_handoff_from_owner_input.set(event_target_value(&event))
                            />
                            <select
                                aria-label="To owner"
                                prop:value=move || exception_handoff_to_owner_input.get()
                                on:change=move |event| exception_handoff_to_owner_input.set(event_target_value(&event))
                            >
                                <option value="Dispatch">"Dispatch"</option>
                                <option value="Tracking">"Tracking"</option>
                                <option value="Documents">"Documents"</option>
                                <option value="Billing">"Billing"</option>
                                <option value="Manager">"Manager"</option>
                                <option value="Compliance">"Compliance"</option>
                                <option value="Customer Operations">"Customer Operations"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Handoff due time"
                                placeholder="2026-06-12T16:00:00Z"
                                prop:value=move || exception_handoff_due_input.get()
                                on:input=move |event| exception_handoff_due_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Current blocker state"
                                prop:value=move || exception_handoff_blocker_input.get()
                                on:input=move |event| exception_handoff_blocker_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Handoff next action"
                                prop:value=move || exception_handoff_next_action_input.get()
                                on:input=move |event| exception_handoff_next_action_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Handoff reason"
                                prop:value=move || exception_handoff_reason_input.get()
                                on:input=move |event| exception_handoff_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=exception_handoff_disabled>"Create handoff"</button>
                        </form>
                        {item.exception_handoff_id.clone().map(|handoff_id| view! {
                            <form
                                class="command-center-exception-handoff-decision-action"
                                data-exception-handoff-decision-route=command_center_exception_handoff_decision_route(&exception_handoff_decision_item.id, &handoff_id)
                                on:submit=move |event| event.prevent_default()
                            >
                                <input
                                    type="text"
                                    aria-label="Decision reason"
                                    prop:value=move || exception_handoff_decision_reason_input.get()
                                    on:input=move |event| exception_handoff_decision_reason_input.set(event_target_value(&event))
                                />
                                <button
                                    type="button"
                                    disabled=exception_handoff_decision_disabled
                                    on:click={
                                        let item_snapshot = exception_handoff_decision_item.clone();
                                        let handoff_id = handoff_id.clone();
                                        move |_| {
                                            if exception_handoff_decision_disabled() {
                                                return;
                                            }
                                            exception_handoff_decision_pending.set(true);
                                            let payload = command_center_exception_handoff_decision_payload(
                                                "accept",
                                                &exception_handoff_decision_reason_input.get(),
                                            );
                                            let selected_item = selected_item;
                                            let data = data;
                                            let operator_feedback = operator_feedback;
                                            let item_snapshot = item_snapshot.clone();
                                            let handoff_id = handoff_id.clone();
                                            spawn_local(async move {
                                                match post_command_center_exception_handoff_decision(&item_snapshot.id, &handoff_id, payload).await {
                                                    Ok(response) => {
                                                        apply_command_center_exception_handoff_decision_response(data, selected_item, &response);
                                                        command_center_focus_row_by_id(&response.item_id);
                                                        operator_feedback.set(Some(operator_action_feedback(
                                                            "saved",
                                                            "Handoff accepted",
                                                            false,
                                                            false,
                                                        )));
                                                    }
                                                    Err(code) => {
                                                        operator_feedback.set(Some(operator_action_feedback(
                                                            "failed",
                                                            command_center_exception_handoff_error_message(&code),
                                                            true,
                                                            false,
                                                        )));
                                                    }
                                                }
                                                exception_handoff_decision_pending.set(false);
                                            });
                                        }
                                    }
                                >"Accept"</button>
                                <button
                                    type="button"
                                    disabled=exception_handoff_decision_disabled
                                    on:click={
                                        let item_snapshot = exception_handoff_decision_item.clone();
                                        let handoff_id = handoff_id.clone();
                                        move |_| {
                                            if exception_handoff_decision_disabled() {
                                                return;
                                            }
                                            exception_handoff_decision_pending.set(true);
                                            let payload = command_center_exception_handoff_decision_payload(
                                                "reject",
                                                &exception_handoff_decision_reason_input.get(),
                                            );
                                            let selected_item = selected_item;
                                            let data = data;
                                            let operator_feedback = operator_feedback;
                                            let item_snapshot = item_snapshot.clone();
                                            let handoff_id = handoff_id.clone();
                                            spawn_local(async move {
                                                match post_command_center_exception_handoff_decision(&item_snapshot.id, &handoff_id, payload).await {
                                                    Ok(response) => {
                                                        apply_command_center_exception_handoff_decision_response(data, selected_item, &response);
                                                        command_center_focus_row_by_id(&response.item_id);
                                                        operator_feedback.set(Some(operator_action_feedback(
                                                            "saved",
                                                            "Handoff rejected",
                                                            false,
                                                            false,
                                                        )));
                                                    }
                                                    Err(code) => {
                                                        operator_feedback.set(Some(operator_action_feedback(
                                                            "failed",
                                                            command_center_exception_handoff_error_message(&code),
                                                            true,
                                                            false,
                                                        )));
                                                    }
                                                }
                                                exception_handoff_decision_pending.set(false);
                                            });
                                        }
                                    }
                                >"Reject"</button>
                            </form>
                        })}
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Create Task"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{linked_task_label}</dd></div>
                        <div><dt>"Task"</dt><dd>{linked_task_meta}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.linked_task_reason.clone())}</dd></div>
                        <div><dt>"Due"</dt><dd>{optional_text(item.linked_task_due_time.clone())}</dd></div>
                    </dl>
                    {can_create_linked_task.then(|| view! {
                        <form
                            class="command-center-create-linked-task-action"
                            data-create-linked-task-route=command_center_create_linked_task_route(&create_task_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if create_task_disabled() {
                                    return;
                                }
                                create_task_pending.set(true);
                                let item_snapshot = create_task_item.clone();
                                let payload = command_center_create_linked_task_payload(
                                    &create_task_owner_input.get(),
                                    &create_task_due_input.get(),
                                    &create_task_severity_input.get(),
                                    &create_task_next_action_input.get(),
                                    &create_task_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_create_linked_task(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_create_linked_task_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Task created",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_create_linked_task_error_message(&code),
                                                true,
                                                code == "operations_command_center_linked_task_duplicate_open",
                                            )));
                                        }
                                    }
                                    create_task_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Task owner"
                                prop:value=move || create_task_owner_input.get()
                                on:input=move |event| create_task_owner_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Task due time"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || create_task_due_input.get()
                                on:input=move |event| create_task_due_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Task severity"
                                prop:value=move || create_task_severity_input.get()
                                on:input=move |event| create_task_severity_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Task next action"
                                prop:value=move || create_task_next_action_input.get()
                                on:input=move |event| create_task_next_action_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Task reason"
                                prop:value=move || create_task_reason_input.get()
                                on:input=move |event| create_task_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=create_task_disabled>"Create task"</button>
                        </form>
                    })}
                </section>
                <details class="operations-inspector-section enterprise-support-details command-center-support-details">
                    <summary>"Support details"</summary>
                    {if can_internal_comments {
                        view! {
                            <div>
                                <h3>"Support details"</h3>
                                {command_center_internal_comments_view(
                                    hydrated_internal_comments,
                                    internal_comments_redaction_state,
                                )}
                                <form
                                    class="command-center-internal-comment-action"
                                    data-internal-comments-route=command_center_internal_comments_route(&internal_comment_item.id)
                                    on:submit=move |event| {
                                        event.prevent_default();
                                        if internal_comment_disabled() {
                                            return;
                                        }
                                        internal_comment_pending.set(true);
                                        let item_snapshot = internal_comment_item.clone();
                                        let payload = command_center_internal_comment_payload(
                                            &internal_comment_body_input.get(),
                                        );
                                        let selected_hydration = selected_hydration;
                                        let operator_feedback = operator_feedback;
                                        spawn_local(async move {
                                            match post_command_center_internal_comment(&item_snapshot.id, payload).await {
                                                Ok(response) => {
                                                    apply_command_center_internal_comment_to_hydration(
                                                        selected_hydration,
                                                        &response,
                                                    );
                                                    operator_feedback.set(Some(operator_action_feedback(
                                                        "saved",
                                                        "Support note added",
                                                        false,
                                                        false,
                                                    )));
                                                }
                                                Err(code) => {
                                                    operator_feedback.set(Some(operator_action_feedback(
                                                        "failed",
                                                        command_center_internal_comment_error_message(&code),
                                                        true,
                                                        false,
                                                    )));
                                                }
                                            }
                                            internal_comment_pending.set(false);
                                        });
                                    }
                                >
                                    <input
                                        type="text"
                                        aria-label="Support note"
                                        prop:value=move || internal_comment_body_input.get()
                                        on:input=move |event| internal_comment_body_input.set(event_target_value(&event))
                                    />
                                    <button type="submit" disabled=internal_comment_disabled>"Add note"</button>
                                </form>
                            </div>
                        }.into_view()
                    } else {
                        view! {
                            <p>"Support details require additional permission. Restricted diagnostics are hidden."</p>
                        }.into_view()
                    }}
                </details>
                <section class="operations-inspector-section">
                    <h3>"Snooze"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{snooze_label}</dd></div>
                        <div><dt>"Until"</dt><dd>{snooze_meta}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.snooze_reason.clone())}</dd></div>
                    </dl>
                    {can_snooze.then(|| view! {
                        <form
                            class="command-center-snooze-action"
                            data-snooze-route=command_center_snooze_route(&snooze_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if snooze_disabled() {
                                    return;
                                }
                                snooze_pending.set(true);
                                let item_snapshot = snooze_item.clone();
                                let payload = command_center_snooze_payload(
                                    &snooze_until_input.get(),
                                    &snooze_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_snooze(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_snooze_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Work snoozed",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_snooze_error_message(&code),
                                                true,
                                                code == "operations_command_center_snooze_blocked",
                                            )));
                                        }
                                    }
                                    snooze_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Snooze until"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || snooze_until_input.get()
                                on:input=move |event| snooze_until_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Snooze reason"
                                prop:value=move || snooze_reason_input.get()
                                on:input=move |event| snooze_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=snooze_disabled>"Snooze"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"SLA Timer"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Due"</dt><dd>{compact_datetime(&due)}</dd></div>
                        <div><dt>"State"</dt><dd>{sla}</dd></div>
                        <div><dt>"Timer"</dt><dd>{sla_timer}</dd></div>
                        <div><dt>"Why"</dt><dd>{sla_explanation.text}</dd></div>
                    </dl>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Blockers"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Urgency"</dt><dd>{urgency}</dd></div>
                        <div><dt>"Priority"</dt><dd>{priority}</dd></div>
                        <div><dt>"Blocker"</dt><dd>{blocker}</dd></div>
                        <div><dt>"Age"</dt><dd>{blocker_aging.label.clone()}</dd></div>
                        <div><dt>"Escalation"</dt><dd>{escalation}</dd></div>
                        <div><dt>"Manager"</dt><dd>{optional_text(item.escalation_owner.clone())}</dd></div>
                        <div><dt>"Safe Action"</dt><dd>{blocker_aging.next_safe_action.clone()}</dd></div>
                        <div><dt>"Due"</dt><dd>{compact_datetime(&optional_text(item.escalation_due_time.clone()))}</dd></div>
                    </dl>
                    {can_escalate.then(|| view! {
                        <form
                            class="command-center-escalation-action"
                            data-escalation-route=command_center_escalate_route(&escalation_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if escalation_disabled() {
                                    return;
                                }
                                escalation_pending.set(true);
                                let item_snapshot = escalation_item.clone();
                                let payload = command_center_escalation_payload(
                                    &escalation_manager_input.get(),
                                    &escalation_reason_code_input.get(),
                                    &escalation_reason_input.get(),
                                    &escalation_severity_input.get(),
                                    &escalation_next_action_input.get(),
                                    &escalation_due_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_escalation(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_escalation_response(data, selected_item, &response);
                                            command_center_focus_row_by_id(&response.item_id);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Escalation sent",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_escalation_error_message(&code),
                                                true,
                                                code == "operations_command_center_escalation_duplicate",
                                            )));
                                        }
                                    }
                                    escalation_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Manager queue"
                                prop:value=move || escalation_manager_input.get()
                                on:input=move |event| escalation_manager_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation reason code"
                                prop:value=move || escalation_reason_code_input.get()
                                on:input=move |event| escalation_reason_code_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation reason"
                                prop:value=move || escalation_reason_input.get()
                                on:input=move |event| escalation_reason_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation severity"
                                prop:value=move || escalation_severity_input.get()
                                on:input=move |event| escalation_severity_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation next action"
                                prop:value=move || escalation_next_action_input.get()
                                on:input=move |event| escalation_next_action_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation due time"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || escalation_due_input.get()
                                on:input=move |event| escalation_due_input.set(event_target_value(&event))
                            />
                            <button
                                type="submit"
                                disabled=escalation_disabled
                                title=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::Escalate)
                                aria-label=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::Escalate)
                            >
                                "Escalate"
                            </button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Related Records"</h3>
                    {command_center_related_records_view(hydrated_related_records, record_id, source_module)}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Audit"</h3>
                    {command_center_audit_preview_view(
                        hydrated_audit,
                        audit_next_page_path,
                        audit_export_route,
                        audit_export_permitted,
                    )}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Activity"</h3>
                    {command_center_activity_preview_view(hydrated_activity, activity_next_page_path)}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Permitted Actions"</h3>
                    {command_center_permitted_actions_view(hydrated_permitted_actions, source_route)}
                </section>
            </div>
        }
        .into_view();
    }

    view! {
        <div class="operations-inspector-empty">
            <div class="inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>"No work selected"</h2>
                <p>"Select a work row to review details, blockers, allowed actions, related records, activity, audit evidence, and support details."</p>
            </div>
            <dl class="inspector-list">
                <div><dt>"Scope"</dt><dd>"Company"</dd></div>
                <div><dt>"Queue"</dt><dd>"Operations"</dd></div>
                <div><dt>"Next Page"</dt><dd>{next_cursor.map(|cursor| cursor.to_string()).unwrap_or_else(|| "-".to_string())}</dd></div>
            </dl>
        </div>
    }.into_view()
}

fn command_center_hydration_state_label(
    hydration: Option<&CommandCenterSelectedHydration>,
) -> &'static str {
    match hydration {
        None => "Loading detail",
        Some(hydration) if hydration.stale_selection => "Selection changed",
        Some(hydration) if hydration.partial_failure => "Partially loaded",
        Some(hydration) if hydration.redaction_state == "restricted" => "Loaded with redaction",
        Some(_) => "Loaded",
    }
}

fn command_center_related_records_view(
    records: Vec<CommandCenterRelatedRecord>,
    fallback_record_id: String,
    fallback_module: String,
) -> View {
    if records.is_empty() {
        return view! {
            <dl class="inspector-list">
                <div><dt>"Record"</dt><dd>{fallback_record_id}</dd></div>
                <div><dt>"Source Module"</dt><dd>{fallback_module}</dd></div>
            </dl>
        }
        .into_view();
    }

    let grouped = command_center_group_related_records(records);
    view! {
        <div class="command-center-related-records">
            {grouped.into_iter().map(|(group, records)| {
                view! {
                    <section class="command-center-related-group">
                        <h4>{group}</h4>
                        <ul>
                            {records.into_iter().map(|record| {
                                let label = format!("{} / {}", operator_label(&record.record_type), record.label);
                                if record.visibility == "visible" && command_center_is_browser_route(&record.browser_route) {
                                    view! {
                                        <li>
                                            <a href=record.browser_route>{label}</a>
                                            <span>{operator_label(&record.source)}</span>
                                        </li>
                                    }.into_view()
                                } else {
                                    view! {
                                        <li>
                                            <span>{label}</span>
                                            <span>"Restricted"</span>
                                        </li>
                                    }.into_view()
                                }
                            }).collect_view()}
                        </ul>
                    </section>
                }
            }).collect_view()}
        </div>
    }
    .into_view()
}

fn command_center_permitted_actions_view(
    actions: Vec<CommandCenterPermittedAction>,
    fallback_source_route: String,
) -> View {
    if actions.is_empty() {
        if !command_center_is_browser_route(&fallback_source_route) {
            return view! {
                <ul class="command-center-detail-preview">
                    <li>
                        <strong>"Open view"</strong>
                        <span>"Unavailable"</span>
                        <span>"Source route is not available for this selection."</span>
                    </li>
                </ul>
            }
            .into_view();
        }
        return view! {
            <ul class="command-center-detail-preview">
                <li>
                    <a
                        class="inspector-action"
                        href=fallback_source_route
                        title=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::OpenView)
                        aria-label=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::OpenView)
                    >
                        "Open view"
                    </a>
                    <span>"Available"</span>
                </li>
            </ul>
        }
        .into_view();
    }

    view! {
        <ul class="command-center-detail-preview">
            {actions.into_iter().map(|action| {
                let state = command_center_action_state_label(&action.state);
                let reason = optional_text(Some(action.reason.clone()));
                if action.route_kind == "browser"
                    && action.state == "allowed"
                    && command_center_is_browser_route(&action.route)
                {
                    view! {
                        <li>
                            <a
                                class="inspector-action"
                                href=action.route
                                title=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::OpenView)
                                aria-label=command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::OpenView)
                            >
                                {action.label}
                            </a>
                            <span>{state}</span>
                            <span>{reason}</span>
                        </li>
                    }.into_view()
                } else {
                    view! {
                        <li>
                            <strong>{action.label}</strong>
                            <span>{state}</span>
                            <span>{reason}</span>
                        </li>
                    }.into_view()
                }
            }).collect_view()}
        </ul>
    }
    .into_view()
}

fn command_center_action_state_label(state: &str) -> &'static str {
    match state {
        "allowed" => "Available",
        "disabled" => "Blocked",
        _ => "Unavailable",
    }
}

fn command_center_group_related_records(
    records: Vec<CommandCenterRelatedRecord>,
) -> Vec<(String, Vec<CommandCenterRelatedRecord>)> {
    let mut grouped = BTreeMap::<usize, (String, Vec<CommandCenterRelatedRecord>)>::new();
    for record in records {
        let group = if record.group.trim().is_empty() {
            operator_label(&record.record_type)
        } else {
            record.group.clone()
        };
        let order = command_center_related_group_order(&group);
        grouped
            .entry(order)
            .or_insert_with(|| (group, Vec::new()))
            .1
            .push(record);
    }
    grouped.into_values().collect()
}

fn command_center_duplicate_group_label(item: &CommandCenterItem) -> String {
    if item.duplicate_group_count > 1 && item.duplicate_group_role == "primary" {
        format!("{} linked records", item.duplicate_group_count)
    } else {
        "No linked duplicates".to_string()
    }
}

fn command_center_duplicate_related_records(
    item: &CommandCenterItem,
) -> Vec<CommandCenterRelatedRecord> {
    item.duplicate_secondary_records
        .iter()
        .map(|record| CommandCenterRelatedRecord {
            group: "Suppressed Duplicates".to_string(),
            record_type: "suppressed_duplicate".to_string(),
            record_id: record.record_id.clone(),
            label: format!("{} / {}", record.label, record.title),
            browser_route: if command_center_is_browser_route(&record.source_route) {
                record.source_route.clone()
            } else {
                String::new()
            },
            source: "duplicate_suppression".to_string(),
            visibility: if command_center_is_browser_route(&record.source_route) {
                "visible".to_string()
            } else {
                "redacted".to_string()
            },
        })
        .collect()
}

fn command_center_related_group_order(group: &str) -> usize {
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
        "Suppressed Duplicates" => 12,
        _ => 99,
    }
}

fn command_center_is_browser_route(route: &str) -> bool {
    route.starts_with('/') && !route.starts_with("/api/")
}

fn command_center_activity_preview_view(
    activity: Vec<CommandCenterActivityEvent>,
    next_page_path: Option<String>,
) -> View {
    if activity.is_empty() {
        return view! { <p>"No recent activity found for this selection."</p> }.into_view();
    }

    view! {
        <div class="command-center-activity-section">
            <ul class="command-center-detail-preview">
                {activity.into_iter().take(5).map(|event| {
                    let detail = format!(
                        "{} by {} at {}",
                        operator_label(&event.event_type),
                        event.actor,
                        compact_datetime(&event.occurred_at)
                    );
                    let source = format!(
                        "{} / {}",
                        operator_label(&event.module),
                        operator_label(&event.record_type)
                    );
                    let linked_record = format!("{} {}", operator_label(&event.record_type), event.record_id);
                    view! {
                        <li>
                            <strong>{event.title}</strong>
                            <span>{detail}</span>
                            <span>{source}</span>
                            {if command_center_is_browser_route(&event.source_route) {
                                view! { <a href=event.source_route>"Open source"</a> }.into_view()
                            } else {
                                view! { <span>"Source route restricted"</span> }.into_view()
                            }}
                            <span>{linked_record}</span>
                        </li>
                    }
                }).collect_view()}
            </ul>
            {next_page_path.map(|path| view! {
                <p class="inspector-support-note" data-next-page-path=path>"More activity is available through the selected-row activity route."</p>
            })}
        </div>
    }
    .into_view()
}

fn command_center_internal_comments_view(
    comments: Vec<CommandCenterInternalComment>,
    redaction_state: String,
) -> View {
    if comments.is_empty() {
        return view! { <p>"No internal comments for this selection."</p> }.into_view();
    }
    let redacted = redaction_state == "restricted";
    view! {
        <div class="command-center-internal-comments-section">
            <ul class="command-center-detail-preview">
                {comments.into_iter().take(5).map(|comment| {
                    let detail = format!(
                        "{} at {}",
                        comment.created_by,
                        compact_datetime(&comment.created_at)
                    );
                    let body = if comment.redaction_state == "restricted" {
                        "Restricted".to_string()
                    } else {
                        comment.body
                    };
                    view! {
                        <li>
                            <strong>{detail}</strong>
                            <span>{body}</span>
                            <span>{format!("Source: {} {}", operator_label(&comment.module), comment.record_id)}</span>
                        </li>
                    }
                }).collect_view()}
            </ul>
            {redacted.then(|| view! { <p>"Restricted comment bodies hidden."</p> })}
        </div>
    }.into_view()
}

fn command_center_audit_preview_view(
    audit: Vec<CommandCenterAuditEvent>,
    next_page_path: Option<String>,
    export_route: Option<String>,
    export_permitted: bool,
) -> View {
    view! {
        <div class="command-center-audit-section">
            {if audit.is_empty() {
                view! { <p>"No audit evidence found for this selection."</p> }.into_view()
            } else {
                view! {
                    <ul class="command-center-detail-preview">
                        {audit.into_iter().take(5).map(|event| {
                            let heading = format!(
                                "{} by {} at {}",
                                operator_label(&event.operation),
                                event.actor,
                                compact_datetime(&event.occurred_at)
                            );
                            let route = event.route.clone();
                            let changed_fields = command_center_audit_changed_fields(&event);
                            let reason = optional_text(event.reason.clone());
                            let correlation_id = optional_text(event.correlation_id.clone());
                            let redaction = if event.redaction_state == "restricted" {
                                "Redacted"
                            } else {
                                "Visible"
                            };
                            view! {
                                <li>
                                    <strong>{heading}</strong>
                                    <span>{format!("Route: {route}")}</span>
                                    <span>{format!("Changed fields: {changed_fields}")}</span>
                                    <span>{format!("Reason: {reason}")}</span>
                                    <span>{format!("Correlation: {correlation_id}")}</span>
                                    <span>{redaction}</span>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_view()
            }}
            {next_page_path.map(|path| view! {
                <p class="inspector-support-note" data-next-page-path=path>"More audit evidence is available through the selected-row audit route."</p>
            })}
            {if export_permitted {
                export_route.map(|path| view! {
                    <div class="inspector-action-row">
                        <a class="inspector-action" href=command_center_audit_export_path(&path, "csv")>"Export audit CSV"</a>
                        <a class="inspector-action" href=command_center_audit_export_path(&path, "pdf")>"PDF-ready audit"</a>
                    </div>
                })
            } else {
                None
            }}
        </div>
    }
    .into_view()
}

fn command_center_audit_changed_fields(event: &CommandCenterAuditEvent) -> String {
    if event.redaction_state == "restricted" {
        return "Restricted".to_string();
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
        fields
            .into_iter()
            .map(|field| operator_label(&field))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn command_center_audit_export_path(route: &str, format: &str) -> String {
    let separator = if route.contains('?') { '&' } else { '?' };
    format!("{route}{separator}format={format}")
}

fn optional_text(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn event_target_checked(event: &ev::Event) -> bool {
    event_target::<web_sys::HtmlInputElement>(event).checked()
}

fn compact_datetime(value: &str) -> String {
    if value == "-" {
        return value.to_string();
    }

    let value = value.trim_end_matches('Z');
    let Some((date, time)) = value.split_once('T') else {
        return value.to_string();
    };
    let time = time.split('.').next().unwrap_or(time);
    let time = time.split(':').take(2).collect::<Vec<_>>().join(":");

    if time.is_empty() {
        date.to_string()
    } else {
        format!("{date} {time}")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterBusinessSlaLabel {
    text: String,
    missing_timezone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandCenterSlaExplanation {
    text: String,
    redacted: bool,
}

fn command_center_business_sla_label(item: &CommandCenterItem) -> CommandCenterBusinessSlaLabel {
    let (timezone, missing_timezone) = command_center_sla_timezone(item);
    let kind = command_center_sla_kind_label(&item.sla_timer_kind);
    let state = operator_label(&item.sla_timer_state).to_lowercase();
    let due = item
        .sla_timer_due_time
        .as_deref()
        .and_then(command_center_parse_rfc3339)
        .map(|due| command_center_format_business_time(due, timezone))
        .or_else(|| {
            item.sla_timer_due_time
                .as_deref()
                .map(compact_datetime)
                .filter(|value| !value.trim().is_empty() && value != "-")
        });

    let text = if let Some(due) = due {
        format!("{kind} {state} {due}")
    } else {
        format!("{kind} {state}")
    };

    CommandCenterBusinessSlaLabel {
        text,
        missing_timezone,
    }
}

fn command_center_sla_explanation(item: &CommandCenterItem) -> CommandCenterSlaExplanation {
    let kind = command_center_sla_kind_label(&item.sla_timer_kind);
    let state = operator_label(&item.sla_timer_state);
    let (timezone, _) = command_center_sla_timezone(item);
    let due = item
        .sla_timer_due_time
        .as_deref()
        .and_then(command_center_parse_rfc3339)
        .map(|due| command_center_format_business_time(due, timezone));
    let calendar_source = command_center_sla_calendar_source(item);
    let source_module = command_center_sla_source_module_label(item);
    let blocker = command_center_sla_blocker_label(item);
    let reason = item
        .sla_timer_reason_code
        .trim()
        .is_empty()
        .then(String::new)
        .unwrap_or_else(|| operator_label(&item.sla_timer_reason_code));
    let billing_redacted = command_center_sla_restricted_billing_redacted(item);

    let mut sentences = Vec::new();
    if !kind.trim().is_empty() && !state.trim().is_empty() {
        match due {
            Some(due) => sentences.push(format!(
                "{state} from {kind} due at {due} using {calendar_source} calendar."
            )),
            None => sentences.push(format!("{state} from {kind}.")),
        }
    }
    if let Some(source_module) = source_module {
        sentences.push(format!("Source module is {source_module}."));
    }
    if let Some(blocker) = blocker {
        sentences.push(format!("Blocked by {blocker}."));
    }
    if !reason.is_empty() {
        sentences.push(format!("Reason is {reason}."));
    }
    if billing_redacted {
        sentences.push("Restricted billing detail redacted.".to_string());
    }

    CommandCenterSlaExplanation {
        text: if sentences.is_empty() {
            "SLA explanation unavailable.".to_string()
        } else {
            sentences.join(" ")
        },
        redacted: billing_redacted,
    }
}

fn command_center_sla_calendar_source(item: &CommandCenterItem) -> &'static str {
    for rule in [
        item.sla_timer_customer_rule.as_str(),
        item.sla_timer_business_calendar.as_str(),
    ] {
        let normalized = rule.trim().to_ascii_lowercase();
        if normalized.starts_with("customer:") || normalized.starts_with("customer=") {
            return "customer";
        }
        if normalized.starts_with("facility:") || normalized.starts_with("facility=") {
            return "facility";
        }
        if normalized.starts_with("company:") || normalized.starts_with("company=") {
            return "company";
        }
    }

    "company"
}

fn command_center_sla_source_module_label(item: &CommandCenterItem) -> Option<String> {
    let label = item.label.trim();
    if !label.is_empty() {
        return Some(operator_label(label));
    }
    let module = item.module.trim();
    if module.is_empty() {
        None
    } else {
        Some(operator_label(module))
    }
}

fn command_center_sla_blocker_label(item: &CommandCenterItem) -> Option<String> {
    let mut blockers = Vec::new();
    for blocker in [item.blocking_state.as_str(), item.blocked_state.as_str()] {
        let normalized = blocker.trim();
        if normalized.is_empty()
            || matches!(
                normalized,
                "clear" | "none" | "not_blocked" | "no_blocker" | "resolved"
            )
        {
            continue;
        }
        blockers.push(operator_label(normalized));
    }

    if blockers.is_empty() {
        None
    } else {
        Some(blockers.join(" / "))
    }
}

fn command_center_sla_restricted_billing_redacted(item: &CommandCenterItem) -> bool {
    let billing_context = item.module == "billing"
        || item.responsible_role == "billing"
        || item.sla_timer_kind.contains("billing");
    billing_context && !item.revenue_impact.trim().is_empty() && item.revenue_impact != "-"
}

fn command_center_sla_kind_label(kind: &str) -> String {
    match kind {
        "pickup" | "pickup_risk" => "Pickup risk".to_string(),
        "delivery" | "delivery_risk" => "Delivery risk".to_string(),
        "tender" | "tender_response" => "Tender response".to_string(),
        "document" | "document_deadline" => "Document deadline".to_string(),
        "billing" | "billing_packet" | "billing_packet_deadline" => {
            "Billing packet deadline".to_string()
        }
        "carrier" | "carrier_response" => "Carrier response".to_string(),
        _ => operator_label(kind),
    }
}

fn command_center_sla_timezone(item: &CommandCenterItem) -> (Tz, bool) {
    for candidate in [
        item.sla_timer_customer_rule.as_str(),
        item.sla_timer_business_calendar.as_str(),
    ] {
        if let Some(timezone) = command_center_parse_timezone_rule(candidate) {
            return (timezone, false);
        }
    }

    (chrono_tz::UTC, true)
}

fn command_center_parse_timezone_rule(rule: &str) -> Option<Tz> {
    let trimmed = rule.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Ok(timezone) = trimmed.parse::<Tz>() {
        return Some(timezone);
    }

    for delimiter in [':', '='] {
        if let Some((prefix, value)) = trimmed.split_once(delimiter) {
            if matches!(
                prefix.trim().to_ascii_lowercase().as_str(),
                "customer" | "facility" | "company" | "timezone" | "tz"
            ) {
                if let Some(timezone) = command_center_parse_timezone_rule(value) {
                    return Some(timezone);
                }
            }
        }
    }

    match trimmed
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "america_chicago" | "central" | "central_time" | "us_central" | "us_operations"
        | "company" | "standard" => Some(chrono_tz::America::Chicago),
        "america_new_york" | "eastern" | "eastern_time" | "us_eastern" | "customer_eastern" => {
            Some(chrono_tz::America::New_York)
        }
        "america_denver" | "mountain" | "mountain_time" | "us_mountain" | "facility_mountain" => {
            Some(chrono_tz::America::Denver)
        }
        "america_los_angeles" | "pacific" | "pacific_time" | "us_pacific" | "facility_pacific" => {
            Some(chrono_tz::America::Los_Angeles)
        }
        "utc" | "z" => Some(chrono_tz::UTC),
        _ => None,
    }
}

fn command_center_parse_rfc3339(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|due| due.with_timezone(&Utc))
        .ok()
}

fn command_center_format_business_time(due: DateTime<Utc>, timezone: Tz) -> String {
    let local = due.with_timezone(&timezone);
    let hour = local
        .format("%I")
        .to_string()
        .trim_start_matches('0')
        .to_string();
    let hour = if hour.is_empty() { "12" } else { &hour };

    format!(
        "{}:{} {} {}",
        hour,
        local.format("%M"),
        local.format("%p"),
        local.format("%Z")
    )
}

fn ownership_detail_label(
    responsible_role: &str,
    assignment_state: &str,
    assignment_source: &str,
    blocked_state: &str,
) -> String {
    let mut parts = vec![operator_label(responsible_role)];
    if assignment_state == "manual_assignment_required" {
        parts.push("Needs Owner".to_string());
    }
    if assignment_source == "fallback_queue" {
        parts.push("Fallback Queue".to_string());
    }
    if blocked_state == "ownership_blocked" {
        parts.push("Ownership Blocked".to_string());
    }

    parts
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn operator_label(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command_center_test_item() -> CommandCenterItem {
        CommandCenterItem {
            id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            label: "Loads".to_string(),
            source_route: "/loads/42".to_string(),
            title: "Load 42".to_string(),
            status: "blocked".to_string(),
            urgency: "high".to_string(),
            sla_risk: "due_soon".to_string(),
            customer_priority: "standard".to_string(),
            revenue_impact: "1200.00".to_string(),
            assigned_owner: "Dispatcher One".to_string(),
            due_time: None,
            blocking_state: "blocked".to_string(),
            customer: Some("Atlas".to_string()),
            carrier: Some("Blue Ridge".to_string()),
            severity: "normal".to_string(),
            next_action: "Assign owner".to_string(),
            responsible_role: "dispatcher".to_string(),
            assignment_state: "manual_assignment_required".to_string(),
            assignment_source: "fallback_queue".to_string(),
            blocked_state: "ownership_blocked".to_string(),
            blocker_started_at: None,
            blocker_age_minutes: None,
            blocker_policy_threshold_minutes: None,
            blocker_policy_source: String::new(),
            sla_timer_kind: "pickup".to_string(),
            sla_timer_state: "due_soon".to_string(),
            sla_timer_due_time: None,
            sla_timer_minutes_remaining: None,
            sla_timer_threshold_minutes: None,
            sla_timer_business_calendar: String::new(),
            sla_timer_customer_rule: String::new(),
            sla_timer_reason_code: String::new(),
            escalation_state: "clear".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            review_state: "not_reviewed".to_string(),
            reviewed_by: None,
            reviewed_at: None,
            review_reason: None,
            review_source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                .to_string(),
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
            exception_handoff_state: "none".to_string(),
            exception_handoff_id: None,
            exception_handoff_from_owner: None,
            exception_handoff_to_owner: None,
            exception_handoff_due_time: None,
            exception_handoff_blocker_state: None,
            exception_handoff_next_action: None,
            exception_handoff_reason: None,
            exception_handoff_created_by: None,
            exception_handoff_created_at: None,
            linked_task_state: "none".to_string(),
            linked_task_id: None,
            linked_task_route: None,
            linked_task_owner: None,
            linked_task_due_time: None,
            linked_task_reason: None,
            linked_task_created_by: None,
            linked_task_created_at: None,
            duplicate_group_key: String::new(),
            duplicate_group_role: "none".to_string(),
            duplicate_group_count: 1,
            duplicate_suppression_reason: None,
            duplicate_secondary_records: Vec::new(),
            customer_priority_override_state: "none".to_string(),
            customer_priority_override_id: None,
            customer_priority_override_owner: None,
            customer_priority_override_expires_at: None,
            customer_priority_override_redaction_state: "visible".to_string(),
        }
    }

    #[test]
    fn command_center_route_targets_operations_api() {
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "all",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc"
        );
    }

    #[test]
    fn command_center_owner_assignment_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_assign_owner_route(&item.id),
            "/api/operations/command-center/loads:42/assign-owner"
        );
        assert_eq!(
            command_center_assign_owner_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/assign-owner"
        );

        let payload =
            command_center_assign_owner_payload(&item, " Dispatch Lead ", " Shift coverage ");
        assert_eq!(payload.owner, "Dispatch Lead");
        assert_eq!(payload.reason, "Shift coverage");
        assert_eq!(payload.expected_owner.as_deref(), Some("Dispatcher One"));

        let read_only = vec!["search.read".to_string()];
        let assignee = vec!["operations.command_center.assign_owner".to_string()];
        assert!(!operations_permissions_allow_owner_assignment(&read_only));
        assert!(operations_permissions_allow_owner_assignment(&assignee));
    }

    #[test]
    fn command_center_owner_assignment_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterAssignOwnerResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            previous_owner: item.assigned_owner.clone(),
            assigned_owner: "Dispatch Lead".to_string(),
            assignment_state: "assigned".to_string(),
            assignment_source: "command_center_override".to_string(),
            blocked_state: "clear".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_assignment_to_item(&mut item, &response);

        assert_eq!(item.assigned_owner, "Dispatch Lead");
        assert_eq!(item.assignment_state, "assigned");
        assert_eq!(item.assignment_source, "command_center_override");
        assert_eq!(item.blocked_state, "clear");
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_owner_assignment_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_assignment_error_code(409),
            "operations_command_center_owner_assignment_stale"
        );
        assert_eq!(
            command_center_assignment_error_message(
                "operations_command_center_owner_assignment_stale"
            ),
            "Owner changed since selection. Refresh and retry."
        );
        assert_eq!(
            command_center_assignment_error_message("unknown"),
            "Owner assignment failed. Retry available."
        );
    }

    #[test]
    fn command_center_mark_reviewed_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_mark_reviewed_route(&item.id),
            "/api/operations/command-center/loads:42/mark-reviewed"
        );
        assert_eq!(
            command_center_mark_reviewed_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/mark-reviewed"
        );

        let payload = command_center_mark_reviewed_payload(&item, " Reviewed source record ");
        assert_eq!(payload.reason, "Reviewed source record");
        assert_eq!(
            payload.expected_source_hash,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );

        let read_only = vec!["search.read".to_string()];
        let reviewer = vec!["operations.command_center.mark_reviewed".to_string()];
        assert!(!operations_permissions_allow_mark_reviewed(&read_only));
        assert!(operations_permissions_allow_mark_reviewed(&reviewer));
    }

    #[test]
    fn command_center_mark_reviewed_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterMarkReviewedResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            source_route: item.source_route.clone(),
            review_state: "reviewed".to_string(),
            reviewed_by: "ops@example.com".to_string(),
            reviewed_at: "2026-06-11T14:30:00Z".to_string(),
            reason: "Reviewed source record".to_string(),
            source_hash: item.review_source_hash.clone(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_review_to_item(&mut item, &response);

        assert_eq!(item.review_state, "reviewed");
        assert_eq!(item.reviewed_by.as_deref(), Some("ops@example.com"));
        assert_eq!(
            item.review_reason.as_deref(),
            Some("Reviewed source record")
        );
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_mark_reviewed_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_review_error_code(409),
            "operations_command_center_review_stale"
        );
        assert_eq!(
            command_center_review_error_message("operations_command_center_review_stale"),
            "Work changed since selection. Refresh and review again."
        );
        assert_eq!(
            command_center_review_error_message("operations_command_center_review_blocked"),
            "This source must be handled in its module."
        );
        assert_eq!(
            command_center_review_error_message("unknown"),
            "Review action failed. Retry available."
        );
    }

    #[test]
    fn command_center_escalation_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_escalate_route(&item.id),
            "/api/operations/command-center/loads:42/escalate"
        );
        assert_eq!(
            command_center_escalate_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/escalate"
        );

        let payload = command_center_escalation_payload(
            " Dispatch Manager ",
            " pickup_at_risk ",
            " Pickup appointment is at risk ",
            " critical ",
            " Manager to call carrier ",
            "2026-06-11T15:00:00Z",
        );
        assert_eq!(payload.manager_queue, "Dispatch Manager");
        assert_eq!(payload.reason_code, "pickup_at_risk");
        assert_eq!(payload.reason, "Pickup appointment is at risk");
        assert_eq!(payload.severity, "critical");
        assert_eq!(payload.next_action, "Manager to call carrier");

        let read_only = vec!["search.read".to_string()];
        let escalator = vec!["operations.command_center.escalate".to_string()];
        assert!(!operations_permissions_allow_escalation(&read_only));
        assert!(operations_permissions_allow_escalation(&escalator));
    }

    #[test]
    fn command_center_escalation_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterEscalationResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            escalation_state: "escalated".to_string(),
            escalation_owner: Some("Dispatch Manager".to_string()),
            reason_code: "pickup_at_risk".to_string(),
            reason: "Pickup appointment is at risk".to_string(),
            severity: "critical".to_string(),
            next_action: "Manager to call carrier".to_string(),
            due_time: "2026-06-11T15:00:00Z".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_escalation_to_item(&mut item, &response);

        assert_eq!(item.escalation_state, "escalated");
        assert_eq!(item.escalation_owner.as_deref(), Some("Dispatch Manager"));
        assert_eq!(
            item.escalation_reason.as_deref(),
            Some("Pickup appointment is at risk")
        );
        assert_eq!(item.severity, "critical");
        assert_eq!(item.next_action, "Manager to call carrier");
        assert_eq!(
            item.escalation_due_time.as_deref(),
            Some("2026-06-11T15:00:00Z")
        );
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_escalation_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_escalation_error_code(409),
            "operations_command_center_escalation_duplicate"
        );
        assert_eq!(
            command_center_escalation_error_message(
                "operations_command_center_escalation_duplicate"
            ),
            "An active escalation already exists for this work."
        );
        assert_eq!(
            command_center_escalation_error_message("operations_command_center_escalation_stale"),
            "Work changed since selection. Refresh and escalate again."
        );
        assert_eq!(
            command_center_escalation_error_message("unknown"),
            "Escalation failed. Retry available."
        );
    }

    #[test]
    fn command_center_snooze_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_snooze_route(&item.id),
            "/api/operations/command-center/loads:42/snooze"
        );
        assert_eq!(
            command_center_snooze_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/snooze"
        );

        let payload =
            command_center_snooze_payload("2026-06-11T15:00:00Z", " Waiting for callback ");
        assert_eq!(payload.snoozed_until, "2026-06-11T15:00:00Z");
        assert_eq!(payload.reason, "Waiting for callback");

        let read_only = vec!["search.read".to_string()];
        let snoozer = vec!["operations.command_center.snooze".to_string()];
        assert!(!operations_permissions_allow_snooze(&read_only));
        assert!(operations_permissions_allow_snooze(&snoozer));
        assert!(!command_center_snooze_blocked(&item));

        let mut blocked = item.clone();
        blocked.customer_priority = "critical".to_string();
        assert!(command_center_snooze_blocked(&blocked));
    }

    #[test]
    fn command_center_snooze_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterSnoozeResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            snooze_state: "snoozed".to_string(),
            snoozed_by: "ops@example.com".to_string(),
            snoozed_until: "2026-06-11T15:00:00Z".to_string(),
            reason: "Waiting for callback".to_string(),
            manager_visible: true,
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_snooze_to_item(&mut item, &response);

        assert_eq!(item.snooze_state, "snoozed");
        assert_eq!(item.snoozed_by.as_deref(), Some("ops@example.com"));
        assert_eq!(item.snooze_reason.as_deref(), Some("Waiting for callback"));
        assert_eq!(item.snoozed_until.as_deref(), Some("2026-06-11T15:00:00Z"));
        assert!(response.manager_visible);
    }

    #[test]
    fn command_center_snooze_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_snooze_error_code(422),
            "operations_command_center_snooze_blocked"
        );
        assert_eq!(
            command_center_snooze_error_message("operations_command_center_snooze_blocked"),
            "This work cannot be snoozed because policy requires active review."
        );
        assert_eq!(
            command_center_snooze_error_message("unknown"),
            "Snooze failed. Retry available."
        );
    }

    #[test]
    fn command_center_request_update_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_request_update_route(&item.id),
            "/api/operations/command-center/loads:42/request-update"
        );
        assert_eq!(
            command_center_request_update_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/request-update"
        );

        let payload = command_center_request_update_payload(
            " email ",
            " Carrier dispatch ",
            "2026-06-11T15:00:00Z",
            " Please send ETA and location. ",
            " Tracking is stale. ",
        );
        assert_eq!(payload.channel, "email");
        assert_eq!(payload.requested_party, "Carrier dispatch");
        assert_eq!(payload.due_time, "2026-06-11T15:00:00Z");
        assert_eq!(payload.message_template, "Please send ETA and location.");
        assert_eq!(payload.reason, "Tracking is stale.");

        let read_only = vec!["search.read".to_string()];
        let requester = vec!["operations.command_center.request_update".to_string()];
        assert!(!operations_permissions_allow_request_update(&read_only));
        assert!(operations_permissions_allow_request_update(&requester));
    }

    #[test]
    fn command_center_request_update_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterRequestUpdateResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            update_request_state: "requested".to_string(),
            requested_party: "Carrier dispatch".to_string(),
            channel: "email".to_string(),
            due_time: "2026-06-11T15:00:00Z".to_string(),
            message_template: "Please send ETA and location.".to_string(),
            requested_by: "ops@example.com".to_string(),
            requested_at: "2026-06-11T14:30:00Z".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_request_update_to_item(&mut item, &response);

        assert_eq!(item.update_request_state, "requested");
        assert_eq!(
            item.last_update_requested_party.as_deref(),
            Some("Carrier dispatch")
        );
        assert_eq!(item.last_update_request_channel.as_deref(), Some("email"));
        assert_eq!(
            item.last_update_request_template.as_deref(),
            Some("Please send ETA and location.")
        );
        assert_eq!(
            item.last_update_request_due_time.as_deref(),
            Some("2026-06-11T15:00:00Z")
        );
    }

    #[test]
    fn command_center_request_update_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_request_update_error_code(429),
            "operations_command_center_request_update_rate_limited"
        );
        assert_eq!(
            command_center_request_update_error_message(
                "operations_command_center_request_update_rate_limited"
            ),
            "An update was already requested recently."
        );
        assert_eq!(
            command_center_request_update_error_message(
                "operations_command_center_request_update_not_permitted"
            ),
            "Request update is not permitted."
        );
        assert_eq!(
            command_center_request_update_error_message("unknown"),
            "Update request failed. Retry available."
        );
    }

    #[test]
    fn command_center_resolve_exception_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_resolve_exception_route(&item.id),
            "/api/operations/command-center/loads:42/resolve-exception"
        );
        assert_eq!(
            command_center_resolve_exception_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/resolve-exception"
        );

        let payload = command_center_resolve_exception_payload(
            " Carrier confirmed recovery ",
            " Signed delivery confirmation is attached. ",
            " https://evidence.example.com/doc ",
        );
        assert_eq!(payload.reason, "Carrier confirmed recovery");
        assert_eq!(
            payload.resolution_note,
            "Signed delivery confirmation is attached."
        );
        assert_eq!(
            payload.evidence_link.as_deref(),
            Some("https://evidence.example.com/doc")
        );

        let read_only = vec!["search.read".to_string()];
        let resolver = vec!["operations.command_center.resolve_exception".to_string()];
        assert!(!operations_permissions_allow_resolve_exception(&read_only));
        assert!(operations_permissions_allow_resolve_exception(&resolver));
        assert!(command_center_resolution_blocked(&CommandCenterItem {
            blocking_state: "blocked".to_string(),
            blocked_state: "open_blocker".to_string(),
            ..item.clone()
        }));
    }

    #[test]
    fn command_center_resolve_exception_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        item.status = "failed".to_string();
        item.blocking_state = "blocked".to_string();
        item.blocked_state = "open_blocker".to_string();
        let response = CommandCenterResolveExceptionResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            resolution_state: "resolved".to_string(),
            resolved_by: "ops@example.com".to_string(),
            resolved_at: "2026-06-11T16:00:00Z".to_string(),
            reason: "Carrier confirmed recovery".to_string(),
            resolution_note: "Signed confirmation on file".to_string(),
            evidence_link: Some("https://evidence.example.com/doc".to_string()),
            status: "resolved".to_string(),
            blocking_state: "clear".to_string(),
            blocked_state: "clear".to_string(),
            next_action: "Resolution recorded".to_string(),
            activity_recorded: true,
            source_module_synced: true,
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_resolution_to_item(&mut item, &response);

        assert_eq!(item.status, "resolved");
        assert_eq!(item.blocking_state, "clear");
        assert_eq!(item.blocked_state, "clear");
        assert_eq!(item.next_action, "Resolution recorded");
        assert_eq!(item.resolution_state, "resolved");
    }

    #[test]
    fn command_center_resolve_exception_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_resolve_exception_error_code(422),
            "operations_command_center_resolution_blockers_open"
        );
        assert_eq!(
            command_center_resolve_exception_error_message(
                "operations_command_center_resolution_blockers_open"
            ),
            "Resolve the open blockers before closing this work."
        );
        assert_eq!(
            command_center_resolve_exception_error_message("unknown"),
            "Resolve action failed."
        );
    }

    #[test]
    fn command_center_retry_handoff_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_retry_handoff_route(&item.id),
            "/api/operations/command-center/loads:42/retry-handoff"
        );
        assert_eq!(
            command_center_retry_handoff_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/retry-handoff"
        );

        let payload = command_center_retry_handoff_payload(" Provider recovered ");
        assert_eq!(payload.reason, "Provider recovered");

        let read_only = vec!["search.read".to_string()];
        let retrier = vec!["operations.command_center.retry_handoff".to_string()];
        assert!(!operations_permissions_allow_retry_handoff(&read_only));
        assert!(operations_permissions_allow_retry_handoff(&retrier));
    }

    #[test]
    fn command_center_retry_handoff_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        item.status = "failed_handoff".to_string();
        item.next_action = "Retry provider handoff".to_string();
        let response = CommandCenterRetryHandoffResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            retry_state: "retry_submitted".to_string(),
            retry_eligible: true,
            skipped_reason: None,
            blocked_reason: None,
            retry_requested_by: "ops@example.com".to_string(),
            retry_requested_at: "2026-06-11T17:00:00Z".to_string(),
            retry_locked_until: Some("2026-06-11T17:10:00Z".to_string()),
            status: "retrying".to_string(),
            next_action: "Retry submitted".to_string(),
            activity_recorded: true,
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_retry_handoff_to_item(&mut item, &response);

        assert_eq!(item.status, "retrying");
        assert_eq!(item.next_action, "Retry submitted");
        assert_eq!(item.handoff_retry_state, "retry_submitted");
        assert!(item.handoff_retry_eligible);
        assert_eq!(
            item.handoff_retry_locked_until.as_deref(),
            Some("2026-06-11T17:10:00Z")
        );
    }

    #[test]
    fn command_center_retry_handoff_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_retry_handoff_error_code(409),
            "operations_command_center_retry_handoff_locked"
        );
        assert_eq!(
            command_center_retry_handoff_error_message(
                "operations_command_center_retry_handoff_locked"
            ),
            "Retry is already queued for this handoff."
        );
        assert_eq!(
            command_center_retry_handoff_error_message("unknown"),
            "Retry action failed."
        );
    }

    #[test]
    fn command_center_exception_handoff_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_exception_handoff_route(&item.id),
            "/api/operations/command-center/loads:42/exception-handoff"
        );
        assert_eq!(
            command_center_exception_handoff_decision_route(&item.id, "handoff/1?x"),
            "/api/operations/command-center/loads:42/exception-handoff/handoff%2F1%3Fx/decision"
        );

        let payload = command_center_exception_handoff_payload(
            " Dispatch ",
            " Tracking ",
            "2026-06-12T16:00:00Z",
            " open_blocker ",
            " Call carrier ",
            " Tracking owns recovery ",
        );
        assert_eq!(payload.from_owner, "Dispatch");
        assert_eq!(payload.to_owner, "Tracking");
        assert_eq!(payload.due_time, "2026-06-12T16:00:00Z");
        assert_eq!(payload.current_blocker_state, "open_blocker");
        assert_eq!(payload.next_action, "Call carrier");
        assert_eq!(payload.reason, "Tracking owns recovery");

        let decision =
            command_center_exception_handoff_decision_payload(" accept ", " Accepted recovery ");
        assert_eq!(decision.decision, "accept");
        assert_eq!(decision.reason, "Accepted recovery");

        let read_only = vec!["search.read".to_string()];
        let handoff = vec!["operations.command_center.exception_handoff".to_string()];
        let handoffs_write = vec!["operations.handoffs.write".to_string()];
        assert!(!operations_permissions_allow_exception_handoff(&read_only));
        assert!(operations_permissions_allow_exception_handoff(&handoff));
        assert!(operations_permissions_allow_exception_handoff(
            &handoffs_write
        ));
    }

    #[test]
    fn command_center_exception_handoff_responses_update_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterExceptionHandoffResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            source_route: item.source_route.clone(),
            handoff_id: "handoff-1".to_string(),
            handoff_state: "pending".to_string(),
            from_owner: "Dispatch".to_string(),
            to_owner: "Tracking".to_string(),
            reason: "Tracking owns recovery".to_string(),
            due_time: "2026-06-12T16:00:00Z".to_string(),
            current_blocker_state: "open_blocker".to_string(),
            next_action: "Call carrier".to_string(),
            created_by: "ops@example.com".to_string(),
            created_at: "2026-06-12T14:00:00Z".to_string(),
            activity_recorded: true,
            duplicate_prevention_key: "loads:42:dispatch:tracking".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };
        apply_command_center_exception_handoff_to_item(&mut item, &response);
        assert_eq!(item.exception_handoff_state, "pending");
        assert_eq!(item.exception_handoff_id.as_deref(), Some("handoff-1"));
        assert_eq!(item.assigned_owner, "Tracking");
        assert_eq!(item.assignment_state, "handoff_pending");
        assert_eq!(item.blocked_state, "open_blocker");
        assert_eq!(item.next_action, "Call carrier");

        let decision = CommandCenterExceptionHandoffDecisionResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            handoff_id: "handoff-1".to_string(),
            handoff_state: "accepted".to_string(),
            decision: "accept".to_string(),
            reason: "Accepted recovery".to_string(),
            decided_by: "tracking@example.com".to_string(),
            decided_at: "2026-06-12T14:15:00Z".to_string(),
            assigned_owner: "Tracking".to_string(),
            next_action: "Call carrier".to_string(),
            activity_recorded: true,
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };
        apply_command_center_exception_handoff_decision_to_item(&mut item, &decision);
        assert_eq!(item.exception_handoff_state, "accepted");
        assert!(item.exception_handoff_id.is_none());
        assert_eq!(item.assigned_owner, "Tracking");
    }

    #[test]
    fn command_center_exception_handoff_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_exception_handoff_error_code(409),
            "operations_command_center_exception_handoff_duplicate_unresolved"
        );
        assert_eq!(
            command_center_exception_handoff_error_message(
                "operations_command_center_exception_handoff_duplicate_unresolved"
            ),
            "An unresolved ownership handoff already exists."
        );
        assert_eq!(
            command_center_exception_handoff_error_message("unknown"),
            "Handoff action failed."
        );
    }

    #[test]
    fn command_center_internal_comment_route_payload_permission_and_error_copy_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_internal_comments_route(&item.id),
            "/api/operations/command-center/loads:42/internal-comments"
        );
        assert_eq!(
            command_center_internal_comments_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/internal-comments"
        );

        let payload = command_center_internal_comment_payload("  Call tracking at 15:00.  ");
        assert_eq!(payload.body, "Call tracking at 15:00.");

        let read_only = vec!["search.read".to_string()];
        let comments = vec!["operations.command_center.comments".to_string()];
        assert!(!operations_permissions_allow_internal_comments(&read_only));
        assert!(operations_permissions_allow_internal_comments(&comments));

        assert_eq!(
            command_center_internal_comment_error_code(403),
            "operations_command_center_comments_not_permitted"
        );
        assert_eq!(
            command_center_internal_comment_error_message(
                "operations_command_center_comment_invalid"
            ),
            "Comment cannot include restricted or customer-visible data."
        );
    }

    #[test]
    fn command_center_internal_comments_redaction_and_hydration_update_are_stable() {
        let comment = CommandCenterInternalComment {
            id: "comment-1".to_string(),
            item_id: "loads:42".to_string(),
            module: "loads".to_string(),
            record_id: "42".to_string(),
            source_route: "/loads/42".to_string(),
            body: "Call tracking at 15:00.".to_string(),
            comment_state: "visible".to_string(),
            created_by: "ops@example.com".to_string(),
            created_at: "2026-06-12T14:00:00Z".to_string(),
            correlation_id: Some("corr-comment".to_string()),
            redaction_state: "visible".to_string(),
        };
        let response = CommandCenterInternalCommentMutationResponse {
            item_id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            source_route: "/loads/42".to_string(),
            comment: comment.clone(),
            activity_recorded: true,
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };
        let hydration = create_rw_signal(Some(CommandCenterSelectedHydration {
            item_id: "loads:42".to_string(),
            ..CommandCenterSelectedHydration::default()
        }));
        apply_command_center_internal_comment_to_hydration(hydration, &response);
        let updated = hydration.get_untracked().expect("hydration present");
        assert_eq!(updated.internal_comments.len(), 1);
        assert_eq!(updated.internal_comments[0], comment);
        assert_eq!(updated.internal_comments_redaction_state, "visible");

        let redacted = CommandCenterInternalComment {
            body: "Restricted".to_string(),
            redaction_state: "restricted".to_string(),
            ..updated.internal_comments[0].clone()
        };
        assert_eq!(redacted.body, "Restricted");
        assert_eq!(redacted.redaction_state, "restricted");
    }

    #[test]
    fn command_center_create_linked_task_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_create_linked_task_route(&item.id),
            "/api/operations/command-center/loads:42/create-linked-task"
        );
        assert_eq!(
            command_center_create_linked_task_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/create-linked-task"
        );

        let payload = command_center_create_linked_task_payload(
            " Dispatch ",
            "2026-06-11T15:00:00Z",
            " high ",
            " Call carrier ",
            " Customer asked for follow-up ",
        );
        assert_eq!(payload.owner.as_deref(), Some("Dispatch"));
        assert_eq!(payload.due_time.as_deref(), Some("2026-06-11T15:00:00Z"));
        assert_eq!(payload.severity.as_deref(), Some("high"));
        assert_eq!(payload.next_action.as_deref(), Some("Call carrier"));
        assert_eq!(payload.reason, "Customer asked for follow-up");

        let read_only = vec!["search.read".to_string()];
        let creator = vec!["operations.command_center.create_linked_task".to_string()];
        let task_writer = vec!["tasks.write".to_string()];
        assert!(!operations_permissions_allow_create_linked_task(&read_only));
        assert!(operations_permissions_allow_create_linked_task(&creator));
        assert!(operations_permissions_allow_create_linked_task(
            &task_writer
        ));
    }

    #[test]
    fn command_center_create_linked_task_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterCreateLinkedTaskResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            source_route: item.source_route.clone(),
            task_id: "task-1".to_string(),
            task_route: "/tasks/task-1".to_string(),
            task_state: "open".to_string(),
            task_owner: "Dispatcher One".to_string(),
            due_time: Some("2026-06-11T15:00:00Z".to_string()),
            severity: "high".to_string(),
            next_action: "Call carrier".to_string(),
            reason: "Customer asked for follow-up".to_string(),
            created_by: "ops@example.com".to_string(),
            created_at: "2026-06-11T14:30:00Z".to_string(),
            activity_recorded: true,
            duplicate_prevention_key: "loads:42:customer asked for follow-up".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_create_linked_task_to_item(&mut item, &response);

        assert_eq!(item.linked_task_state, "open");
        assert_eq!(item.linked_task_id.as_deref(), Some("task-1"));
        assert_eq!(item.linked_task_route.as_deref(), Some("/tasks/task-1"));
        assert_eq!(item.linked_task_owner.as_deref(), Some("Dispatcher One"));
        assert_eq!(
            item.linked_task_due_time.as_deref(),
            Some("2026-06-11T15:00:00Z")
        );
        assert_eq!(
            item.linked_task_reason.as_deref(),
            Some("Customer asked for follow-up")
        );
        assert!(response.activity_recorded);
        assert_eq!(
            response.duplicate_prevention_key,
            "loads:42:customer asked for follow-up"
        );
    }

    #[test]
    fn command_center_create_linked_task_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_create_linked_task_error_code(409),
            "operations_command_center_linked_task_duplicate_open"
        );
        assert_eq!(
            command_center_create_linked_task_error_message(
                "operations_command_center_linked_task_duplicate_open"
            ),
            "An open task already exists for this source and reason."
        );
        assert_eq!(
            command_center_create_linked_task_error_message("unknown"),
            "Task could not be created."
        );
    }

    #[test]
    fn command_center_selected_row_hydration_routes_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_selected_activity_route(&item.id),
            "/api/operations/command-center/loads:42/activity?limit=5"
        );
        assert_eq!(
            command_center_selected_audit_route(&item.id),
            "/api/operations/command-center/loads:42/audit?limit=5"
        );
        assert_eq!(
            command_center_selected_audit_export_route(&item.id),
            "/api/operations/command-center/loads:42/audit/export"
        );
        assert_eq!(
            command_center_selected_related_records_route(&item.id),
            "/api/operations/command-center/loads:42/related-records"
        );
        assert_eq!(
            command_center_selected_permitted_actions_route(&item.id),
            "/api/operations/command-center/loads:42/permitted-actions"
        );
        assert_eq!(
            command_center_selected_source_summary_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/source-summary"
        );
        assert_eq!(
            command_center_internal_comments_route(&item.id),
            "/api/operations/command-center/loads:42/internal-comments"
        );
    }

    #[test]
    fn command_center_selected_row_hydration_state_tracks_partial_stale_and_redacted() {
        assert_eq!(command_center_hydration_state_label(None), "Loading detail");
        assert_eq!(
            command_center_hydration_state_label(Some(&CommandCenterSelectedHydration {
                item_id: "loads:42".to_string(),
                stale_selection: true,
                ..CommandCenterSelectedHydration::default()
            })),
            "Selection changed"
        );
        assert_eq!(
            command_center_hydration_state_label(Some(&CommandCenterSelectedHydration {
                item_id: "loads:42".to_string(),
                partial_failure: true,
                ..CommandCenterSelectedHydration::default()
            })),
            "Partially loaded"
        );
        assert_eq!(
            command_center_hydration_state_label(Some(&CommandCenterSelectedHydration {
                item_id: "loads:42".to_string(),
                redaction_state: "restricted".to_string(),
                ..CommandCenterSelectedHydration::default()
            })),
            "Loaded with redaction"
        );
        assert_eq!(
            command_center_merge_redaction("visible", "restricted"),
            "restricted"
        );
    }

    #[test]
    fn command_center_batch5_inspector_hydration_is_safe_and_route_backed() {
        let source = include_str!("operations.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "fetch_command_center_selected_hydration",
            "fetch_command_center_source_summary",
            "fetch_command_center_related_records",
            "fetch_command_center_permitted_actions",
            "fetch_command_center_activity",
            "fetch_command_center_audit",
            "command_center_selected_source_summary_route",
            "command_center_selected_related_records_route",
            "command_center_selected_permitted_actions_route",
            "command_center_selected_activity_route",
            "command_center_selected_audit_route",
            "command_center_selected_audit_export_route",
            "No work selected",
            "Support details",
            "enterprise-support-details command-center-support-details",
            "Support details require additional permission. Restricted diagnostics are hidden.",
            "Source route restricted",
            "More activity is available through the selected-row activity route.",
            "More audit evidence is available through the selected-row audit route.",
            "command_center_is_browser_route(&event.source_route)",
            "command_center_is_browser_route(&fallback_source_route)",
        ] {
            assert!(
                source.contains(required),
                "missing Batch 5 inspector source guardrail {required}"
            );
        }

        for forbidden in [
            "<a class=\"inspector-action\" href=path>\"More activity\"</a>",
            "<a class=\"inspector-action\" href=path>\"More audit\"</a>",
            "<h2>\"No selection\"</h2>",
            "<h3>\"Internal Comments\"</h3>",
        ] {
            assert!(
                !source.contains(forbidden),
                "Batch 5 inspector leaked unsafe source marker {forbidden}"
            );
        }

        assert!(command_center_is_browser_route("/loads/42"));
        assert!(command_center_is_browser_route("/tasks/task-1"));
        assert!(command_center_is_browser_route("/documents/doc-1"));
        assert!(command_center_is_browser_route("/load-boards/post-1"));
        assert!(!command_center_is_browser_route("/api/operations/command-center/loads:42/activity"));
        assert!(!command_center_is_browser_route("POST /api/operations/command-center/:item_id/resolve-exception"));

        for required_doc in [
            "Command Center Batch 5 selected-work inspector hydration contract",
            "/operations",
            "/loads/:load_id",
            "/tasks/:task_id",
            "/documents/:document_id",
            "/load-boards/:post_id",
            "GET /api/operations/command-center/:item_id/source-summary",
            "GET /api/operations/command-center/:item_id/related-records",
            "GET /api/operations/command-center/:item_id/permitted-actions",
            "GET /api/operations/command-center/:item_id/activity",
            "GET /api/operations/command-center/:item_id/audit",
            "GET /api/operations/command-center/:item_id/audit/export",
            "GET /api/operations/command-center/:item_id/internal-comments",
        ] {
            assert!(
                docs.contains(required_doc),
                "apiroutes.md missing Batch 5 route doc {required_doc}"
            );
        }
    }

    #[test]
    fn command_center_permitted_actions_track_allowed_blocked_and_hidden_states() {
        let actions = vec![
            CommandCenterPermittedAction {
                action_key: "open_view".to_string(),
                label: "Open view".to_string(),
                state: "allowed".to_string(),
                method: "GET".to_string(),
                route: "/loads/42".to_string(),
                route_kind: "browser".to_string(),
                reason: "Open the selected source record.".to_string(),
            },
            CommandCenterPermittedAction {
                action_key: "resolve_exception".to_string(),
                label: "Resolve exception".to_string(),
                state: "disabled".to_string(),
                method: "POST".to_string(),
                route: "POST /api/operations/command-center/:item_id/resolve-exception".to_string(),
                route_kind: "api".to_string(),
                reason: "Resolve open blockers before resolving this exception.".to_string(),
            },
        ];
        let response = CommandCenterPermittedActionsResponse {
            item_id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            actions: actions.clone(),
            stale_selection: false,
        };
        assert_eq!(response.actions.len(), 2);
        assert_eq!(command_center_action_state_label("allowed"), "Available");
        assert_eq!(command_center_action_state_label("disabled"), "Blocked");
        assert!(command_center_is_browser_route(&response.actions[0].route));
        assert!(!command_center_is_browser_route(&response.actions[1].route));
        assert_eq!(response.actions[1].state, "disabled");
        assert!(response.actions[1].reason.contains("Resolve open blockers"));

        let hydration = CommandCenterSelectedHydration {
            item_id: "loads:42".to_string(),
            permitted_actions: actions,
            ..CommandCenterSelectedHydration::default()
        };
        assert!(hydration
            .permitted_actions
            .iter()
            .any(|action| action.action_key == "open_view"));
        assert!(!hydration
            .permitted_actions
            .iter()
            .any(|action| action.action_key == "assign_owner"));
    }

    #[test]
    fn command_center_selected_row_related_records_are_browser_links_only() {
        let records = vec![
            CommandCenterRelatedRecord {
                group: "Loads".to_string(),
                record_type: "load".to_string(),
                record_id: "42".to_string(),
                label: "Load 42".to_string(),
                browser_route: "/loads/42".to_string(),
                source: "source_record".to_string(),
                visibility: "visible".to_string(),
            },
            CommandCenterRelatedRecord {
                group: "Tasks".to_string(),
                record_type: "task".to_string(),
                record_id: "task-1".to_string(),
                label: "Linked task".to_string(),
                browser_route: "/tasks/task-1".to_string(),
                source: "linked_task".to_string(),
                visibility: "visible".to_string(),
            },
        ];
        assert!(records
            .iter()
            .all(|record| !record.browser_route.starts_with("/api/")));
        assert!(records.iter().any(|record| record.record_type == "load"));
        assert!(records.iter().any(|record| record.record_type == "task"));
        let grouped = command_center_group_related_records(records);
        assert_eq!(grouped[0].0, "Loads");
        assert_eq!(grouped[1].0, "Tasks");
        assert!(command_center_is_browser_route("/loads/42"));
        assert!(!command_center_is_browser_route(
            "/api/operations/command-center/loads:42"
        ));
    }

    #[test]
    fn command_center_selected_row_related_records_group_and_redact_links() {
        let records = vec![
            CommandCenterRelatedRecord {
                group: "Locations".to_string(),
                record_type: "location".to_string(),
                record_id: "restricted".to_string(),
                label: "Restricted".to_string(),
                browser_route: String::new(),
                source: "location_context".to_string(),
                visibility: "redacted".to_string(),
            },
            CommandCenterRelatedRecord {
                group: "Documents".to_string(),
                record_type: "document".to_string(),
                record_id: "doc-1".to_string(),
                label: "POD".to_string(),
                browser_route: "/documents/doc-1".to_string(),
                source: "document_context".to_string(),
                visibility: "visible".to_string(),
            },
            CommandCenterRelatedRecord {
                group: "EDI / Tenders".to_string(),
                record_type: "tender".to_string(),
                record_id: "tender-1".to_string(),
                label: "Tender".to_string(),
                browser_route: "/edi?record_id=tender-1".to_string(),
                source: "tender_context".to_string(),
                visibility: "visible".to_string(),
            },
        ];
        let grouped = command_center_group_related_records(records);
        assert_eq!(grouped[0].0, "Documents");
        assert_eq!(grouped[1].0, "EDI / Tenders");
        assert_eq!(grouped[2].0, "Locations");
        assert_eq!(grouped[2].1[0].visibility, "redacted");
        assert!(grouped[2].1[0].browser_route.is_empty());
    }

    #[test]
    fn command_center_duplicate_suppression_metadata_links_secondaries() {
        let mut item = command_center_test_item();
        item.duplicate_group_key =
            "atlas|blue ridge|dispatch|due_soon|ownership_blocked|assign owner".to_string();
        item.duplicate_group_role = "primary".to_string();
        item.duplicate_group_count = 3;
        item.duplicate_suppression_reason = Some("same_action".to_string());
        item.duplicate_secondary_records = vec![
            CommandCenterDuplicateRecord {
                item_id: "tracking:42".to_string(),
                module: "tracking".to_string(),
                label: "Tracking".to_string(),
                record_id: "trk-42".to_string(),
                title: "Tracking 42".to_string(),
                source_route: "/tracking/42".to_string(),
                status: "blocked".to_string(),
                assigned_owner: "Dispatcher One".to_string(),
                sla_risk: "due_soon".to_string(),
                blocking_state: "ownership_blocked".to_string(),
                next_action: "Assign owner".to_string(),
            },
            CommandCenterDuplicateRecord {
                item_id: "documents:42".to_string(),
                module: "documents".to_string(),
                label: "Documents".to_string(),
                record_id: "doc-42".to_string(),
                title: "Document 42".to_string(),
                source_route: "/documents/42".to_string(),
                status: "blocked".to_string(),
                assigned_owner: "Dispatcher One".to_string(),
                sla_risk: "due_soon".to_string(),
                blocking_state: "ownership_blocked".to_string(),
                next_action: "Assign owner".to_string(),
            },
        ];

        assert_eq!(
            command_center_duplicate_group_label(&item),
            "3 linked records"
        );
        let records = command_center_duplicate_related_records(&item);
        assert_eq!(records.len(), 2);
        assert!(records
            .iter()
            .all(|record| !record.browser_route.starts_with("/api/")));
        assert_eq!(records[0].group, "Suppressed Duplicates");
        assert_eq!(records[0].source, "duplicate_suppression");
    }

    #[test]
    fn command_center_severity_policy_editor_route_payload_and_permission_are_stable() {
        assert_eq!(
            OPERATIONS_COMMAND_CENTER_SEVERITY_POLICIES_ROUTE,
            "/api/operations/command-center/severity-policies"
        );
        let controls = operations_workflow_initial_states();
        let control = controls
            .iter()
            .find(|control| control.id == "severity_policies")
            .expect("severity policy workflow control");
        assert_eq!(
            control.route,
            "/api/operations/command-center/severity-policies"
        );
        assert_eq!(control.family, "Severity policies");
        assert!(control.admin_only);

        let reader = vec!["search.read".to_string()];
        let policy_admin = vec!["operations.command_center.severity_policies.write".to_string()];
        assert!(!operations_workflow_control_allowed(control, &reader));
        assert!(operations_workflow_control_allowed(control, &policy_admin));

        let payload = command_center_severity_policy_payload(
            " Atlas ",
            " loads ",
            " pickup ",
            " high ",
            " ownership_blocked ",
            " /loads ",
            " manager_review ",
            " critical ",
            " 80 ",
            "2026-06-13T00:00:00Z",
            " Ops Manager ",
            " Customer launch ",
            " Restore standard policy ",
        );
        assert_eq!(payload.customer.as_deref(), Some("Atlas"));
        assert_eq!(payload.module.as_deref(), Some("loads"));
        assert_eq!(payload.severity, "critical");
        assert_eq!(payload.priority_boost, 80);
        assert_eq!(payload.reason, "Customer launch");
        assert_eq!(payload.rollback_note, "Restore standard policy");
    }

    #[test]
    fn command_center_incident_mode_route_payload_and_banner_are_stable() {
        assert_eq!(
            OPERATIONS_COMMAND_CENTER_INCIDENT_MODE_ROUTE,
            "/api/operations/command-center/incident-mode"
        );
        let controls = operations_workflow_initial_states();
        let control = controls
            .iter()
            .find(|control| control.id == "incident_mode")
            .expect("incident mode workflow control");
        assert_eq!(
            control.route,
            "/api/operations/command-center/incident-mode"
        );
        assert_eq!(control.family, "Incident mode");
        assert!(control.admin_only);

        let reader = vec!["search.read".to_string()];
        let incident_manager = vec!["operations.command_center.incident_mode.write".to_string()];
        assert!(!operations_workflow_control_allowed(control, &reader));
        assert!(operations_workflow_control_allowed(
            control,
            &incident_manager
        ));

        let payload = command_center_incident_mode_payload(
            "active",
            " tracking, load_boards ",
            "critical",
            "Provider status delayed",
            "Use manual checks.",
            "/runbooks/provider-delay",
            "Ops Manager",
            "Provider outage",
            "2026-06-13T00:15:00Z",
        );
        assert_eq!(payload.affected_modules, vec!["tracking", "load_boards"]);
        assert_eq!(payload.severity, "critical");
        assert_eq!(payload.runbook_url, "/runbooks/provider-delay");

        let policy = CommandCenterFeatureDegradationPolicy {
            overall_state: "incident".to_string(),
            message: "Incident active: Provider status delayed".to_string(),
            incident_state: "active".to_string(),
            runbook_url: Some("/runbooks/provider-delay".to_string()),
            next_update_at: Some("2026-06-13T00:15:00Z".to_string()),
            ..CommandCenterFeatureDegradationPolicy::default()
        };
        assert_eq!(
            command_center_incident_mode_label(&policy),
            "Incident active"
        );
        assert!(command_center_incident_mode_summary(&policy).contains("Provider status delayed"));
    }

    #[test]
    fn command_center_customer_priority_override_route_payload_and_permission_are_stable() {
        assert_eq!(
            OPERATIONS_COMMAND_CENTER_CUSTOMER_PRIORITY_OVERRIDE_ROUTE,
            "/api/operations/command-center/customer-priority-override"
        );
        let controls = operations_workflow_initial_states();
        let control = controls
            .iter()
            .find(|control| control.id == "customer_priority_override")
            .expect("customer priority override workflow control");
        assert_eq!(
            control.route,
            "/api/operations/command-center/customer-priority-override"
        );
        assert_eq!(control.family, "Priority override");
        assert!(control.admin_only);

        let reader = vec!["search.read".to_string()];
        let priority_manager =
            vec!["operations.command_center.customer_priority_override.write".to_string()];
        assert!(!operations_workflow_control_allowed(control, &reader));
        assert!(operations_workflow_control_allowed(
            control,
            &priority_manager
        ));

        let payload = command_center_customer_priority_override_payload(
            " loads:42 ",
            " Atlas Foods ",
            " critical ",
            "2026-06-13T00:00:00Z",
            " Ops Manager ",
            " Customer launch shipment ",
            " AUD-2026-0042 ",
        );
        assert_eq!(payload.item_id.as_deref(), Some("loads:42"));
        assert_eq!(payload.customer, "Atlas Foods");
        assert_eq!(payload.priority, "critical");
        assert_eq!(payload.owner, "Ops Manager");
        assert_eq!(payload.reason, "Customer launch shipment");
        assert_eq!(payload.audit_reference, "AUD-2026-0042");
        assert_eq!(payload.active, Some(true));
    }

    #[test]
    fn command_center_workload_balancing_route_permission_and_summary_are_stable() {
        assert_eq!(
            OPERATIONS_COMMAND_CENTER_WORKLOAD_BALANCING_ROUTE,
            "/api/operations/command-center/workload-balancing"
        );
        let controls = operations_workflow_initial_states();
        let control = controls
            .iter()
            .find(|control| control.id == "workload_balancing")
            .expect("workload balancing workflow control");
        assert_eq!(
            control.route,
            "/api/operations/command-center/workload-balancing"
        );
        assert_eq!(control.family, "Workload balancing");
        assert!(control.admin_only);

        let reader = vec!["search.read".to_string()];
        let manager = vec!["operations.command_center.workload_balancing".to_string()];
        assert!(!operations_workflow_control_allowed(control, &reader));
        assert!(operations_workflow_control_allowed(control, &manager));

        let mut overloaded = command_center_test_item();
        overloaded.assigned_owner = "Dispatcher One".to_string();
        overloaded.assignment_state = "assigned".to_string();
        overloaded.assignment_source = "record_owner".to_string();
        overloaded.blocking_state = "blocked".to_string();
        overloaded.blocked_state = "ownership_blocked".to_string();
        overloaded.customer_priority = "critical".to_string();

        let mut second = overloaded.clone();
        second.id = "tasks:blocker".to_string();
        second.module = "tasks".to_string();
        second.severity = "exception".to_string();

        let workload = command_center_manager_workload_summary(&[overloaded, second]);
        assert_eq!(workload[0].owner, "Dispatcher One");
        assert_eq!(workload[0].total, 2);
        assert_eq!(workload[0].blocked, 2);
        assert_eq!(workload[0].exceptions, 1);
        assert_eq!(workload[0].customer_priority, 2);
        assert!(workload[0].restricted_detail_redacted);
    }

    #[test]
    fn command_center_shift_closeout_route_payload_and_permission_are_stable() {
        assert_eq!(
            OPERATIONS_COMMAND_CENTER_SHIFT_CLOSEOUT_ROUTE,
            "/api/operations/command-center/shift-closeout"
        );
        let controls = operations_workflow_initial_states();
        let control = controls
            .iter()
            .find(|control| control.id == "shift_closeout")
            .expect("shift closeout workflow control");
        assert_eq!(
            control.route,
            "/api/operations/command-center/shift-closeout"
        );
        assert_eq!(control.family, "Shift closeout");
        assert!(control.admin_only);

        let reader = vec!["search.read".to_string()];
        let closer = vec!["operations.command_center.shift_closeout.write".to_string()];
        assert!(!operations_workflow_control_allowed(control, &reader));
        assert!(operations_workflow_control_allowed(control, &closer));

        let payload = command_center_shift_closeout_payload(
            " Overnight risks accepted ",
            " Night Ops Lead ",
            true,
            true,
            "2026-06-13T00:00:00Z",
        );
        assert_eq!(payload.closeout_notes, "Overnight risks accepted");
        assert_eq!(payload.next_shift_owner, "Night Ops Lead");
        assert!(payload.unresolved_risk_accepted);
        assert!(payload.manager_signoff);
        assert_eq!(payload.closeout_at, "2026-06-13T00:00:00Z");
    }

    #[test]
    fn command_center_final_release_acceptance_gate_is_documented_repeatable_and_blocking() {
        use std::fs;
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("frontend crate has a repo root");
        let gate_doc =
            fs::read_to_string(root.join("docs/command-center-final-release-acceptance-gate.md"))
                .expect("missing Command Center final release acceptance gate doc");
        let gate_script = fs::read_to_string(
            root.join("scripts/command-center-final-release-acceptance-gate.ps1"),
        )
        .expect("missing Command Center final release acceptance gate script");
        let route_docs = fs::read_to_string(root.join("apiroutes.md")).expect("missing route docs");
        let package_json =
            fs::read_to_string(root.join("package.json")).expect("missing package.json");

        for required in [
            "Command Center Final Release Acceptance Gate",
            "production-ready gate",
            "route documentation",
            "route-backed actions",
            "exports",
            "post-deploy smoke",
            "permissions",
            "performance",
            "accessibility",
            "audit evidence",
            "rollback evidence",
            "no demo data",
            "no raw API codes",
            "no unreachable buttons",
            "evidence freshness",
            "signoff_owner",
            "release_blockers",
            "release is blocked",
        ] {
            assert!(
                gate_doc.contains(required),
                "missing Command Center release gate doc term {required}"
            );
        }

        for required in [
            "Command Center final release acceptance gate passed.",
            "command_center_final_release_acceptance_gate",
            "command_center_release_blockers",
            "command_center_evidence_freshness_days",
            "command_center_required_route_docs",
            "command_center_signoff_owner",
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
            "scripts/operations-post-deploy-browser-smoke-check.ps1",
            "docs/command-center-final-release-acceptance-gate.md",
        ] {
            assert!(
                gate_script.contains(required),
                "missing Command Center release gate script term {required}"
            );
        }

        for route in [
            "GET /api/operations/command-center",
            "POST /api/operations/command-center/:item_id/assign-owner",
            "POST /api/operations/command-center/:item_id/mark-reviewed",
            "POST /api/operations/command-center/:item_id/escalate",
            "POST /api/operations/command-center/:item_id/snooze",
            "POST /api/operations/command-center/:item_id/request-update",
            "POST /api/operations/command-center/:item_id/resolve-exception",
            "POST /api/operations/command-center/:item_id/retry-handoff",
            "POST /api/operations/command-center/:item_id/exception-handoff",
            "POST /api/operations/command-center/:item_id/create-linked-task",
            "GET /api/operations/command-center/workload-balancing",
            "GET /api/operations/command-center/shift-closeout",
            "POST /api/operations/command-center/shift-closeout",
            "POST /api/operations/exports",
        ] {
            assert!(
                gate_doc.contains(route) && gate_script.contains(route),
                "missing Command Center release gate route {route}"
            );
        }

        assert!(route_docs.contains("Command Center final release acceptance gate"));
        assert!(route_docs.contains("scripts/command-center-final-release-acceptance-gate.ps1"));
        assert!(route_docs.contains("No backend route, browser route, API route, migration"));
        assert!(package_json.contains("\"test:command-center:release-gate\""));
    }

    #[test]
    fn command_center_activity_section_uses_operator_copy_and_next_page_path() {
        let activity = CommandCenterActivityEvent {
            module: "loads".to_string(),
            event_type: "command_center_owner_assigned".to_string(),
            actor: "ops@example.com".to_string(),
            route: "POST /api/operations/command-center/:item_id/assign-owner".to_string(),
            source_route: "/loads/42".to_string(),
            record_type: "load".to_string(),
            record_id: "42".to_string(),
            title: "Owner assigned".to_string(),
            message: "Owner assigned by ops@example.com".to_string(),
            occurred_at: "2026-06-11T12:00:00Z".to_string(),
            redaction_state: "restricted".to_string(),
        };
        let hydration = CommandCenterSelectedHydration {
            item_id: "loads:42".to_string(),
            activity: vec![activity],
            activity_next_page_path: Some(
                "/api/operations/command-center/loads:42/activity?limit=5&cursor=5".to_string(),
            ),
            redaction_state: "restricted".to_string(),
            ..CommandCenterSelectedHydration::default()
        };

        assert_eq!(hydration.activity.len(), 1);
        assert_eq!(
            hydration.activity_next_page_path.as_deref(),
            Some("/api/operations/command-center/loads:42/activity?limit=5&cursor=5")
        );
        assert_eq!(
            operator_label(&hydration.activity[0].event_type),
            "Command Center Owner Assigned"
        );
        assert_eq!(hydration.activity[0].source_route, "/loads/42");
        assert_eq!(hydration.activity[0].record_type, "load");
        assert!(!hydration.activity[0].message.contains('{'));
    }

    #[test]
    fn command_center_activity_section_handles_empty_and_partial_states() {
        let empty = CommandCenterSelectedHydration {
            item_id: "loads:42".to_string(),
            activity: Vec::new(),
            partial_failure: true,
            ..CommandCenterSelectedHydration::default()
        };
        assert!(empty.activity.is_empty());
        assert_eq!(
            command_center_hydration_state_label(Some(&empty)),
            "Partially loaded"
        );

        let response = CommandCenterSelectedActivityResponse {
            item_id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            activity: Vec::new(),
            next_cursor: None,
            next_page_path: None,
            redaction_state: "restricted".to_string(),
            stale_selection: false,
        };
        assert!(response.activity.is_empty());
        assert!(response.next_page_path.is_none());
        assert_eq!(response.redaction_state, "restricted");
    }

    #[test]
    fn command_center_audit_section_tracks_evidence_redaction_and_export_gate() {
        let visible = CommandCenterAuditEvent {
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
            occurred_at: "2026-06-11T12:00:00Z".to_string(),
            redaction_state: "visible".to_string(),
        };
        assert_eq!(
            command_center_audit_changed_fields(&visible),
            "Margin, Owner, Private Note"
        );

        let redacted = CommandCenterAuditEvent {
            old_values: serde_json::json!({}),
            new_values: serde_json::json!({}),
            redaction_state: "restricted".to_string(),
            ..visible.clone()
        };
        assert_eq!(command_center_audit_changed_fields(&redacted), "Restricted");

        let hydration = CommandCenterSelectedHydration {
            item_id: "loads:42".to_string(),
            audit: vec![redacted],
            audit_next_page_path: Some(
                "/api/operations/command-center/loads:42/audit?limit=5&cursor=5".to_string(),
            ),
            audit_export_route: Some(
                "/api/operations/command-center/loads:42/audit/export".to_string(),
            ),
            audit_export_permitted: true,
            redaction_state: "restricted".to_string(),
            ..CommandCenterSelectedHydration::default()
        };
        assert_eq!(hydration.audit.len(), 1);
        assert!(hydration.audit_export_permitted);
        assert_eq!(
            hydration.audit_next_page_path.as_deref(),
            Some("/api/operations/command-center/loads:42/audit?limit=5&cursor=5")
        );
        assert_eq!(
            hydration.audit_export_route.as_deref(),
            Some("/api/operations/command-center/loads:42/audit/export")
        );
        assert_eq!(
            command_center_audit_export_path(
                hydration.audit_export_route.as_deref().unwrap(),
                "csv"
            ),
            "/api/operations/command-center/loads:42/audit/export?format=csv"
        );
        assert_eq!(
            command_center_audit_export_path(
                hydration.audit_export_route.as_deref().unwrap(),
                "pdf"
            ),
            "/api/operations/command-center/loads:42/audit/export?format=pdf"
        );

        let denied_response = CommandCenterSelectedAuditResponse {
            item_id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            audit: Vec::new(),
            next_cursor: None,
            next_page_path: None,
            export_route: None,
            export_permitted: false,
            redaction_state: "restricted".to_string(),
            stale_selection: false,
        };
        assert!(!denied_response.export_permitted);
        assert!(denied_response.export_route.is_none());

        let empty_exportable = CommandCenterSelectedHydration {
            item_id: "loads:42".to_string(),
            audit: Vec::new(),
            audit_export_route: Some(
                "/api/operations/command-center/loads:42/audit/export".to_string(),
            ),
            audit_export_permitted: true,
            ..CommandCenterSelectedHydration::default()
        };
        assert!(empty_exportable.audit.is_empty());
        assert!(empty_exportable.audit_export_permitted);
    }

    #[test]
    fn command_center_sort_route_uses_supported_sort_token() {
        assert_eq!(
            command_center_route(
                "owner_asc",
                "all",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=owner_asc"
        );
        assert_eq!(
            command_center_route(
                "bad_sort",
                "all",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc"
        );
    }

    #[test]
    fn command_center_bulk_selection_tracks_visible_filter_clear_and_skipped_counts() {
        let filter_signature = command_center_filter_signature(
            DEFAULT_SORT,
            "all",
            None,
            &OperationsOwnershipFilters::default(),
        );
        let queue = vec![command_center_test_item()];
        let visible_ids = command_center_visible_ids(&queue);
        let mut selection = CommandCenterBulkSelection::default();

        command_center_select_visible(&mut selection, &visible_ids, &filter_signature);
        assert_eq!(selection.scope, "visible");
        assert_eq!(
            command_center_bulk_selection_summary(&selection),
            "Selected 1"
        );
        assert_eq!(
            command_center_bulk_selection_scope_label(&selection),
            "Scope: visible rows"
        );
        assert_eq!(selection.skipped_count, 0);

        let refreshed =
            command_center_reconcile_bulk_selection(&selection, &queue, &filter_signature);
        assert_eq!(refreshed.selected_ids.len(), 1);
        assert_eq!(refreshed.skipped_count, 0);

        let empty_refresh =
            command_center_reconcile_bulk_selection(&selection, &Vec::new(), &filter_signature);
        assert!(empty_refresh.selected_ids.is_empty());
        assert_eq!(empty_refresh.skipped_count, 1);

        let cleared = CommandCenterBulkSelection::default();
        assert!(cleared.selected_ids.is_empty());
        assert_eq!(
            command_center_bulk_selection_scope_label(&cleared),
            "Scope: none"
        );
    }

    #[test]
    fn command_center_bulk_selection_preserves_filter_scope_across_pagination_and_filter_changes() {
        let filter_signature = command_center_filter_signature(
            DEFAULT_SORT,
            "blocked",
            Some("loads"),
            &OperationsOwnershipFilters::default(),
        );
        let mut first = command_center_test_item();
        first.id = "loads:1".to_string();
        let mut second = command_center_test_item();
        second.id = "loads:2".to_string();
        let mut selection = CommandCenterBulkSelection::default();
        command_center_select_filter_scope(
            &mut selection,
            &command_center_visible_ids(&[first.clone()]),
            &filter_signature,
        );
        assert_eq!(
            command_center_bulk_selection_scope_label(&selection),
            "Scope: all matching filter"
        );

        let paged = command_center_reconcile_bulk_selection(
            &selection,
            &[second.clone()],
            &filter_signature,
        );
        assert!(paged.selected_ids.contains("loads:1"));
        assert!(paged.selected_ids.contains("loads:2"));
        assert_eq!(paged.skipped_count, 0);

        let changed_filter = command_center_filter_signature(
            DEFAULT_SORT,
            "late_risk",
            Some("loads"),
            &OperationsOwnershipFilters::default(),
        );
        let filtered_out =
            command_center_reconcile_bulk_selection(&paged, &[second], &changed_filter);
        assert!(filtered_out.selected_ids.is_empty());
        assert_eq!(filtered_out.skipped_count, 2);
    }

    #[test]
    fn command_center_bulk_row_toggle_preserves_filter_signature() {
        let filter_signature = command_center_filter_signature(
            DEFAULT_SORT,
            "all",
            None,
            &OperationsOwnershipFilters::default(),
        );
        let mut selection = CommandCenterBulkSelection::default();
        command_center_toggle_bulk_row_for_filter(&mut selection, "loads:42", &filter_signature);
        assert_eq!(selection.scope, "explicit");
        assert_eq!(selection.filter_signature, filter_signature);
        assert!(selection.selected_ids.contains("loads:42"));

        command_center_toggle_bulk_row_for_filter(&mut selection, "loads:42", &filter_signature);
        assert!(selection.selected_ids.is_empty());
    }

    #[test]
    fn command_center_refresh_preserves_selected_row_when_it_still_exists() {
        let selected = command_center_test_item();
        let mut refreshed = command_center_test_item();
        refreshed.title = "Load 42 refreshed".to_string();
        refreshed.next_action = "Review refreshed row".to_string();
        let mut other = command_center_test_item();
        other.id = "tasks:99".to_string();
        other.record_id = "99".to_string();

        let result =
            command_center_refresh_selected_item(Some(&selected), &[other, refreshed.clone()]);

        assert_eq!(
            result.selected.as_ref().map(|item| item.id.as_str()),
            Some("loads:42")
        );
        assert_eq!(
            result.selected.as_ref().map(|item| item.title.as_str()),
            Some("Load 42 refreshed")
        );
        assert!(result.cleared_reason.is_none());
    }

    #[test]
    fn command_center_refresh_clears_selected_row_when_missing_or_filtered_out() {
        let selected = command_center_test_item();
        let mut refreshed = command_center_test_item();
        refreshed.id = "tasks:99".to_string();
        refreshed.record_id = "99".to_string();

        let result = command_center_refresh_selected_item(Some(&selected), &[refreshed]);

        assert!(result.selected.is_none());
        assert_eq!(
            result.cleared_reason,
            Some("Selection cleared because the row is no longer in this view.")
        );
    }

    #[test]
    fn command_center_refresh_pending_guard_prevents_duplicate_requests() {
        assert!(command_center_refresh_should_start(false));
        assert!(!command_center_refresh_should_start(true));
        assert!(!command_center_refresh_should_show_loading(true, true));
        assert!(command_center_refresh_should_show_loading(true, false));
        assert!(command_center_refresh_should_show_loading(false, true));
    }

    #[test]
    fn command_center_refresh_error_recovery_preserves_existing_queue_context() {
        assert!(!command_center_refresh_should_replace_error_state(true));
        assert!(command_center_refresh_should_replace_error_state(false));

        let feedback = command_center_refresh_error_feedback("request_failed");
        assert_eq!(feedback.state, "retry");
        assert_eq!(feedback.message, "Refresh failed. Retry available.");
        assert!(feedback.retry_available);
        assert!(!feedback.blocked);
    }

    fn command_center_test_saved_view(
        view_id: &str,
        role: &str,
        module: &str,
        filters: serde_json::Value,
        sort: &str,
    ) -> OperationsSavedView {
        OperationsSavedView {
            view_id: view_id.to_string(),
            role: role.to_string(),
            label: command_center_saved_view_role_label(role).to_string(),
            scope: "default".to_string(),
            module: module.to_string(),
            filters,
            sort: sort.to_string(),
            columns: vec!["module".to_string(), "next_action".to_string()],
            density: "compact".to_string(),
            inspector_state: serde_json::json!({ "open": true }),
        }
    }

    #[test]
    fn command_center_role_saved_views_cover_required_defaults_and_restore_selection() {
        assert_eq!(
            command_center_role_saved_view_roles(),
            [
                "dispatcher",
                "tracking",
                "documents",
                "billing",
                "manager",
                "my_work",
                "all_operations"
            ]
        );
        assert_eq!(
            command_center_default_saved_view_id(),
            "all_operations-default"
        );

        let response = OperationsSavedViewsResponse {
            route: "GET /api/operations/saved-views".to_string(),
            default_views: vec![command_center_test_saved_view(
                "dispatcher-default",
                "dispatcher",
                "loads",
                serde_json::json!({
                    "queue": "blocked",
                    "responsible_role": "dispatcher",
                    "blocked_state": "ownership_blocked"
                }),
                "due_asc",
            )],
            custom_views: vec![command_center_test_saved_view(
                "my-work-default",
                "my_work",
                "tasks",
                serde_json::json!({ "queue": "my_work", "assignment_state": "assigned" }),
                "priority_desc",
            )],
            reset_route: "DELETE /api/operations/saved-views/:view_id".to_string(),
        };

        let views = command_center_saved_views_from_response(response);
        assert_eq!(views.len(), 2);
        let restored = views
            .iter()
            .find(|view| view.view_id == "dispatcher-default")
            .map(command_center_saved_view_selection)
            .expect("dispatcher default view exists");
        assert_eq!(restored.sort, "due_asc");
        assert_eq!(restored.queue, "blocked");
        assert_eq!(restored.module.as_deref(), Some("loads"));
        assert_eq!(restored.ownership_filters.responsible_role, "dispatcher");
        assert_eq!(
            restored.ownership_filters.blocked_state,
            "ownership_blocked"
        );
    }

    #[test]
    fn command_center_role_saved_views_prevent_shared_changes_without_permission() {
        let read_only = vec!["search.read".to_string()];
        let admin = vec!["operations.admin".to_string()];

        assert!(!operations_permissions_allow_shared_saved_views(&read_only));
        assert!(operations_permissions_allow_shared_saved_views(&admin));
        assert!(!command_center_saved_view_scope_allowed(
            "company", &read_only
        ));
        assert!(command_center_saved_view_scope_allowed("company", &admin));
        assert!(command_center_saved_view_scope_allowed("user", &read_only));
    }

    #[test]
    fn command_center_role_saved_views_reset_to_all_operations_default() {
        let preferences = OperationsPreferences {
            sort: "due_asc".to_string(),
            default_view_id: None,
        };
        let restored = preferences
            .default_view_id
            .unwrap_or_else(command_center_default_saved_view_id);
        assert_eq!(restored, "all_operations-default");
        assert_eq!(
            command_center_saved_view_role_label("all_operations"),
            "All Operations"
        );
    }

    #[test]
    fn command_center_role_saved_views_build_route_queries_from_filters() {
        let view = command_center_test_saved_view(
            "tracking-default",
            "tracking",
            "tracking",
            serde_json::json!({
                "queue": "late_risk",
                "module": "tracking",
                "responsible_role": "tracking",
                "assignment_state": "assigned"
            }),
            "due_asc",
        );

        assert_eq!(
            command_center_saved_view_route_query(&view),
            "/api/operations/command-center?limit=75&sort=due_asc&due_window=late_risk&module=tracking&responsible_role=tracking&assignment_state=assigned"
        );
    }

    #[test]
    fn command_center_saved_view_toolbar_state_exposes_visible_permission_safe_actions() {
        let default_view = command_center_test_saved_view(
            "dispatcher-default",
            "dispatcher",
            "loads",
            serde_json::json!({ "queue": "blocked" }),
            "due_asc",
        );
        let mut custom_view = command_center_test_saved_view(
            "dispatch-hot-list",
            "dispatcher",
            "loads",
            serde_json::json!({ "queue": "late_risk" }),
            "priority_desc",
        );
        custom_view.scope = "user".to_string();
        custom_view.label = "Dispatch Hot List".to_string();

        let read_permissions = vec!["search.read".to_string()];
        let custom_state = command_center_saved_view_toolbar_state(
            Some(&custom_view),
            &read_permissions,
            false,
            true,
        );
        assert_eq!(custom_state.active_label, "Dispatcher - Dispatch Hot List");
        assert!(custom_state.reset_enabled);
        assert!(custom_state.save_enabled);
        assert!(custom_state.update_enabled);
        assert!(custom_state.delete_enabled);
        assert_eq!(custom_state.update_label, "Update active view");
        assert_eq!(custom_state.delete_label, "Delete active view");

        let default_state = command_center_saved_view_toolbar_state(
            Some(&default_view),
            &read_permissions,
            false,
            true,
        );
        assert_eq!(default_state.active_label, "Dispatcher - Dispatcher");
        assert!(default_state.reset_enabled);
        assert!(default_state.save_enabled);
        assert!(!default_state.update_enabled);
        assert!(!default_state.delete_enabled);

        let mut shared_view = custom_view.clone();
        shared_view.scope = "company".to_string();
        let shared_without_admin = command_center_saved_view_toolbar_state(
            Some(&shared_view),
            &read_permissions,
            false,
            true,
        );
        assert!(!shared_without_admin.update_enabled);
        assert!(!shared_without_admin.delete_enabled);

        let admin_permissions = vec!["operations.admin".to_string()];
        let shared_with_admin = command_center_saved_view_toolbar_state(
            Some(&shared_view),
            &admin_permissions,
            false,
            true,
        );
        assert!(shared_with_admin.update_enabled);
        assert!(shared_with_admin.delete_enabled);

        let pending_state = command_center_saved_view_toolbar_state(
            Some(&custom_view),
            &admin_permissions,
            true,
            true,
        );
        assert!(!pending_state.reset_enabled);
        assert!(!pending_state.save_enabled);
        assert!(!pending_state.update_enabled);
        assert!(!pending_state.delete_enabled);
    }

    #[test]
    fn command_center_saved_view_toolbar_builds_route_backed_save_and_update_payloads() {
        let ownership_filters = OperationsOwnershipFilters {
            responsible_role: "dispatcher".to_string(),
            assignment_state: "assigned".to_string(),
            assignment_source: "record_owner".to_string(),
            blocked_state: "ownership_blocked".to_string(),
            ..OperationsOwnershipFilters::default()
        };
        let save_request = command_center_saved_view_request(
            "dispatch-hot-list".to_string(),
            " Dispatch Hot List ".to_string(),
            "due_asc",
            "blocked",
            Some("loads"),
            &ownership_filters,
            None,
        );
        assert_eq!(save_request.view_id, "dispatch-hot-list");
        assert_eq!(save_request.label, "Dispatch Hot List");
        assert_eq!(save_request.scope, "user");
        assert_eq!(save_request.module, "loads");
        assert_eq!(save_request.sort, "due_asc");
        assert_eq!(save_request.filters["queue"], "blocked");
        assert_eq!(save_request.filters["responsible_role"], "dispatcher");
        assert_eq!(save_request.filters["assignment_state"], "assigned");
        assert_eq!(save_request.filters["assignment_source"], "record_owner");
        assert_eq!(save_request.filters["blocked_state"], "ownership_blocked");
        assert!(save_request.columns.contains(&"next_action".to_string()));

        let mut existing = command_center_test_saved_view(
            "shared-hot-list",
            "manager",
            "all",
            serde_json::json!({ "queue": "all" }),
            "priority_desc",
        );
        existing.scope = "company".to_string();
        existing.columns = vec!["customer".to_string(), "owner".to_string()];
        existing.density = "comfortable".to_string();
        let update_request = command_center_saved_view_request(
            existing.view_id.clone(),
            existing.label.clone(),
            "owner_asc",
            "my_work",
            None,
            &OperationsOwnershipFilters::default(),
            Some(&existing),
        );
        assert_eq!(update_request.view_id, "shared-hot-list");
        assert_eq!(update_request.role, "manager");
        assert_eq!(update_request.scope, "company");
        assert_eq!(update_request.module, "all");
        assert_eq!(update_request.sort, "owner_asc");
        assert_eq!(update_request.filters["queue"], "my_work");
        assert_eq!(update_request.columns, existing.columns);
        assert_eq!(update_request.density, "comfortable");
        assert_eq!(
            command_center_saved_view_slug(" Dispatch Hot List! "),
            "dispatch-hot-list"
        );
        assert_eq!(
            command_center_saved_view_idempotency_key("save", "dispatch hot/list"),
            "command-center-saved-view:save:dispatchhotlist"
        );
    }

    #[test]
    fn command_center_sla_priority_strip_counts_backend_rows_and_uses_route_filters() {
        let mut overdue = command_center_test_item();
        overdue.id = "loads:overdue".to_string();
        overdue.sla_timer_state = "overdue".to_string();
        overdue.sla_risk = "overdue".to_string();

        let mut due_soon = command_center_test_item();
        due_soon.id = "tasks:soon".to_string();
        due_soon.sla_timer_state = "due_soon".to_string();
        due_soon.sla_risk = "due_soon".to_string();
        due_soon.blocking_state = "clear".to_string();
        due_soon.blocked_state = "clear".to_string();

        let mut current = command_center_test_item();
        current.id = "tracking:current".to_string();
        current.sla_timer_state = "current".to_string();
        current.sla_risk = "normal".to_string();
        current.blocking_state = "clear".to_string();
        current.blocked_state = "clear".to_string();

        let mut stale = command_center_test_item();
        stale.id = "tracking:stale".to_string();
        stale.sla_timer_state = "stale".to_string();
        stale.sla_risk = "watch".to_string();
        stale.blocking_state = "clear".to_string();
        stale.blocked_state = "clear".to_string();

        let items = vec![overdue, due_soon, current, stale];
        let strip = command_center_sla_priority_strip(&items, Some("stale"));
        assert_eq!(
            strip
                .iter()
                .map(|item| (item.key, item.count))
                .collect::<Vec<_>>(),
            vec![
                ("overdue", 1),
                ("due_soon", 1),
                ("current", 1),
                ("stale", 1),
                ("blocked", 1)
            ]
        );
        assert_eq!(
            strip
                .iter()
                .map(|item| item.route_filter)
                .collect::<Vec<_>>(),
            vec!["overdue", "due_soon", "today", "stale", "blocked"]
        );
        assert!(strip
            .iter()
            .any(|item| item.key == "stale" && item.degraded));
        assert_eq!(
            command_center_sla_priority_queue_for_filter("blocked"),
            Some("blocked")
        );
        assert_eq!(
            command_center_sla_priority_queue_for_filter("due_soon"),
            Some("due_soon")
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "due_soon",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&due_window=due_soon"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "overdue",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&due_window=overdue"
        );

        let empty = command_center_sla_priority_strip(&[], None);
        assert!(empty.iter().all(|item| item.count == 0));
        assert!(empty.iter().all(|item| !item.degraded));
    }

    #[test]
    fn command_center_operational_metrics_count_backend_rows_and_apply_route_filters() {
        let mut open = command_center_test_item();
        open.id = "loads:open".to_string();
        open.status = "open".to_string();
        open.resolution_state = "open".to_string();
        open.sla_timer_state = "current".to_string();
        open.sla_risk = "normal".to_string();
        open.assignment_state = "assigned".to_string();
        open.assignment_source = "record_owner".to_string();
        open.blocking_state = "clear".to_string();
        open.blocked_state = "clear".to_string();

        let mut blocked = command_center_test_item();
        blocked.id = "tasks:blocker".to_string();
        blocked.status = "blocked".to_string();
        blocked.resolution_state = "open".to_string();
        blocked.assignment_state = "assigned".to_string();
        blocked.assignment_source = "record_owner".to_string();
        blocked.sla_timer_state = "current".to_string();
        blocked.sla_risk = "normal".to_string();

        let mut overdue = command_center_test_item();
        overdue.id = "tracking:overdue".to_string();
        overdue.status = "open".to_string();
        overdue.resolution_state = "open".to_string();
        overdue.sla_timer_state = "overdue".to_string();
        overdue.sla_risk = "overdue".to_string();
        overdue.assignment_state = "assigned".to_string();
        overdue.assignment_source = "record_owner".to_string();
        overdue.blocking_state = "clear".to_string();
        overdue.blocked_state = "clear".to_string();

        let mut unassigned = command_center_test_item();
        unassigned.id = "loads:unassigned".to_string();
        unassigned.status = "open".to_string();
        unassigned.resolution_state = "open".to_string();
        unassigned.assigned_owner = "Unassigned".to_string();
        unassigned.sla_timer_state = "current".to_string();
        unassigned.sla_risk = "normal".to_string();
        unassigned.blocking_state = "clear".to_string();
        unassigned.blocked_state = "clear".to_string();

        let mut stale = command_center_test_item();
        stale.id = "tracking:stale".to_string();
        stale.status = "open".to_string();
        stale.resolution_state = "open".to_string();
        stale.sla_timer_state = "stale".to_string();
        stale.sla_risk = "stale".to_string();
        stale.assignment_state = "assigned".to_string();
        stale.assignment_source = "record_owner".to_string();
        stale.blocking_state = "clear".to_string();
        stale.blocked_state = "clear".to_string();

        let mut failed_handoff = command_center_test_item();
        failed_handoff.id = "load_boards:failed".to_string();
        failed_handoff.module = "load_boards".to_string();
        failed_handoff.status = "open".to_string();
        failed_handoff.resolution_state = "open".to_string();
        failed_handoff.severity = "failed_handoff".to_string();
        failed_handoff.assignment_state = "assigned".to_string();
        failed_handoff.assignment_source = "record_owner".to_string();
        failed_handoff.sla_timer_state = "current".to_string();
        failed_handoff.sla_risk = "normal".to_string();
        failed_handoff.blocking_state = "clear".to_string();
        failed_handoff.blocked_state = "clear".to_string();

        let mut missing_documents = command_center_test_item();
        missing_documents.id = "documents:missing".to_string();
        missing_documents.module = "documents".to_string();
        missing_documents.status = "open".to_string();
        missing_documents.resolution_state = "open".to_string();
        missing_documents.assignment_state = "assigned".to_string();
        missing_documents.assignment_source = "record_owner".to_string();
        missing_documents.sla_timer_state = "current".to_string();
        missing_documents.sla_risk = "normal".to_string();

        let mut billing_hold = command_center_test_item();
        billing_hold.id = "billing:hold".to_string();
        billing_hold.module = "billing".to_string();
        billing_hold.status = "open".to_string();
        billing_hold.resolution_state = "open".to_string();
        billing_hold.responsible_role = "billing".to_string();
        billing_hold.assignment_state = "assigned".to_string();
        billing_hold.assignment_source = "record_owner".to_string();
        billing_hold.sla_timer_state = "current".to_string();
        billing_hold.sla_risk = "normal".to_string();

        let permissions = vec!["operations.read".to_string()];
        let metrics = command_center_operational_metrics(
            &[
                open,
                blocked,
                overdue,
                unassigned,
                stale,
                failed_handoff,
                missing_documents,
                billing_hold,
            ],
            Some("stale"),
            &permissions,
        );
        assert_eq!(
            metrics
                .iter()
                .map(|item| (item.key, item.count, item.queue_filter))
                .collect::<Vec<_>>(),
            vec![
                ("total_open", 8, "all"),
                ("blockers", 3, "blocked"),
                ("overdue", 1, "overdue"),
                ("unassigned", 1, "unassigned_work"),
                ("stale", 1, "stale"),
                ("failed_handoffs", 1, "failed_handoffs"),
                ("missing_documents", 1, "missing_documents"),
                ("billing_holds", 1, "billing_holds"),
            ]
        );
        assert!(metrics
            .iter()
            .any(|item| item.key == "stale" && item.degraded));
        assert!(metrics.iter().all(|item| item.restricted_detail_redacted));

        let admin_permissions = vec!["operations.admin".to_string()];
        let admin_metrics = command_center_operational_metrics(&[], None, &admin_permissions);
        assert!(admin_metrics.iter().all(|item| item.count == 0));
        assert!(admin_metrics
            .iter()
            .all(|item| !item.restricted_detail_redacted));
        assert_eq!(
            command_center_operational_metric_queue("billing_holds"),
            Some("billing_holds")
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "unassigned_work",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=owner_asc&owner=unassigned&assignment_state=manual_assignment_required&assignment_source=fallback_queue"
        );
    }

    #[test]
    fn command_center_business_hours_sla_labels_convert_timezones_and_fallback() {
        let mut pickup = command_center_test_item();
        pickup.sla_timer_kind = "pickup_risk".to_string();
        pickup.sla_timer_state = "due_soon".to_string();
        pickup.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        pickup.sla_timer_business_calendar = "America/Chicago".to_string();
        assert_eq!(
            command_center_business_sla_label(&pickup).text,
            "Pickup risk due soon 10:30 AM CDT"
        );

        let mut delivery = command_center_test_item();
        delivery.sla_timer_kind = "delivery_risk".to_string();
        delivery.sla_timer_state = "overdue".to_string();
        delivery.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        delivery.sla_timer_business_calendar = "customer:America/New_York".to_string();
        assert_eq!(
            command_center_business_sla_label(&delivery).text,
            "Delivery risk overdue 11:30 AM EDT"
        );

        let mut tender = command_center_test_item();
        tender.sla_timer_kind = "tender_response".to_string();
        tender.sla_timer_state = "current".to_string();
        tender.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        tender.sla_timer_business_calendar = "facility:America/Denver".to_string();
        assert_eq!(
            command_center_business_sla_label(&tender).text,
            "Tender response current 9:30 AM MDT"
        );

        let mut document = command_center_test_item();
        document.sla_timer_kind = "document_deadline".to_string();
        document.sla_timer_state = "due_soon".to_string();
        document.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        let document_label = command_center_business_sla_label(&document);
        assert_eq!(
            document_label.text,
            "Document deadline due soon 3:30 PM UTC"
        );
        assert!(document_label.missing_timezone);

        let mut billing = command_center_test_item();
        billing.sla_timer_kind = "billing_packet_deadline".to_string();
        billing.sla_timer_state = "overdue".to_string();
        billing.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        billing.sla_timer_business_calendar = "company:America/Los_Angeles".to_string();
        assert_eq!(
            command_center_business_sla_label(&billing).text,
            "Billing packet deadline overdue 8:30 AM PDT"
        );

        let mut carrier = command_center_test_item();
        carrier.sla_timer_kind = "carrier_response".to_string();
        carrier.sla_timer_state = "current".to_string();
        carrier.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        carrier.sla_timer_business_calendar = "America/Phoenix".to_string();
        assert_eq!(
            command_center_business_sla_label(&carrier).text,
            "Carrier response current 8:30 AM MST"
        );
    }

    #[test]
    fn command_center_sla_explanation_uses_safe_selected_row_signals() {
        let mut item = command_center_test_item();
        item.module = "billing".to_string();
        item.label = "Billing".to_string();
        item.sla_timer_kind = "billing_packet_deadline".to_string();
        item.sla_timer_state = "overdue".to_string();
        item.sla_timer_due_time = Some("2026-06-11T15:30:00Z".to_string());
        item.sla_timer_business_calendar = "company:America/Los_Angeles".to_string();
        item.sla_timer_reason_code = "missing_packet".to_string();
        item.blocking_state = "blocked".to_string();
        item.blocked_state = "ownership_blocked".to_string();
        item.customer = Some("Sensitive Customer".to_string());
        item.carrier = Some("Sensitive Carrier".to_string());
        item.revenue_impact = "2500.00".to_string();

        let explanation = command_center_sla_explanation(&item);

        assert_eq!(
            explanation.text,
            "Overdue from Billing packet deadline due at 8:30 AM PDT using company calendar. Source module is Billing. Blocked by Blocked / Ownership Blocked. Reason is Missing Packet. Restricted billing detail redacted."
        );
        assert!(explanation.redacted);
        assert!(!explanation.text.contains("Sensitive Customer"));
        assert!(!explanation.text.contains("Sensitive Carrier"));
        assert!(!explanation.text.contains("2500.00"));
    }

    #[test]
    fn command_center_sla_explanation_handles_missing_signals() {
        let mut item = command_center_test_item();
        item.module = String::new();
        item.label = String::new();
        item.sla_timer_kind = String::new();
        item.sla_timer_state = String::new();
        item.sla_timer_due_time = None;
        item.sla_timer_business_calendar = String::new();
        item.sla_timer_customer_rule = String::new();
        item.sla_timer_reason_code = String::new();
        item.blocking_state = String::new();
        item.blocked_state = String::new();
        item.customer = Some("Hidden Customer".to_string());
        item.carrier = Some("Hidden Carrier".to_string());

        let explanation = command_center_sla_explanation(&item);

        assert_eq!(explanation.text, "SLA explanation unavailable.");
        assert!(!explanation.redacted);
        assert!(!explanation.text.contains("Hidden Customer"));
        assert!(!explanation.text.contains("Hidden Carrier"));
    }

    #[test]
    fn command_center_auto_refresh_pauses_for_editing_bulk_review_and_keyboard_navigation() {
        assert_eq!(
            command_center_auto_refresh_decision(true, false, true, false, false),
            CommandCenterAutoRefreshDecision {
                should_refresh: false,
                pause_reason: Some("Paused while editing."),
            }
        );
        assert_eq!(
            command_center_auto_refresh_decision(true, false, false, true, false),
            CommandCenterAutoRefreshDecision {
                should_refresh: false,
                pause_reason: Some("Paused during bulk review."),
            }
        );
        assert_eq!(
            command_center_auto_refresh_decision(true, false, false, false, true),
            CommandCenterAutoRefreshDecision {
                should_refresh: false,
                pause_reason: Some("Paused during keyboard navigation."),
            }
        );
        assert!(command_center_editing_target_tag("INPUT", false));
        assert!(command_center_editing_target_tag("SELECT", false));
        assert!(command_center_editing_target_tag("TEXTAREA", false));
        assert!(command_center_editing_target_tag("DIV", true));
        assert!(!command_center_editing_target_tag("BUTTON", false));
        assert!(command_center_keyboard_navigation_key("ArrowDown"));
        assert!(command_center_keyboard_navigation_key("Enter"));
        assert!(command_center_keyboard_navigation_key("Escape"));
    }

    #[test]
    fn command_center_keyboard_row_navigation_moves_selects_clears_and_preserves_input_safety() {
        let row_ids = vec![
            "loads:1".to_string(),
            "tasks:2".to_string(),
            "tracking:3".to_string(),
        ];

        assert_eq!(
            command_center_keyboard_row_decision("ArrowDown", Some("loads:1"), &row_ids, false),
            CommandCenterKeyboardRowDecision::MoveTo {
                row_id: "tasks:2".to_string(),
                focus_row: true
            }
        );
        assert_eq!(
            command_center_keyboard_row_decision("ArrowUp", Some("loads:1"), &row_ids, false),
            CommandCenterKeyboardRowDecision::MoveTo {
                row_id: "loads:1".to_string(),
                focus_row: true
            }
        );
        assert_eq!(
            command_center_keyboard_row_decision("End", Some("loads:1"), &row_ids, false),
            CommandCenterKeyboardRowDecision::MoveTo {
                row_id: "tracking:3".to_string(),
                focus_row: true
            }
        );
        assert_eq!(
            command_center_keyboard_row_decision("Home", Some("tracking:3"), &row_ids, false),
            CommandCenterKeyboardRowDecision::MoveTo {
                row_id: "loads:1".to_string(),
                focus_row: true
            }
        );
        assert_eq!(
            command_center_keyboard_row_decision("Enter", Some("tasks:2"), &row_ids, false),
            CommandCenterKeyboardRowDecision::Select {
                row_id: "tasks:2".to_string(),
                focus_row: false
            }
        );
        assert_eq!(
            command_center_keyboard_row_decision(" ", Some("tasks:2"), &row_ids, false),
            CommandCenterKeyboardRowDecision::Select {
                row_id: "tasks:2".to_string(),
                focus_row: false
            }
        );
        assert_eq!(
            command_center_keyboard_row_decision("Escape", Some("tasks:2"), &row_ids, false),
            CommandCenterKeyboardRowDecision::ClearSelection
        );
        assert_eq!(
            command_center_keyboard_row_decision("ArrowDown", Some("loads:1"), &row_ids, true),
            CommandCenterKeyboardRowDecision::Ignore
        );
        assert_eq!(
            command_center_focus_return_row_id(Some("tasks:2"), &row_ids),
            Some("tasks:2".to_string())
        );
    }

    #[test]
    fn command_center_keyboard_action_shortcuts_are_permission_safe_and_gated() {
        let allowed = CommandCenterKeyboardShortcutContext {
            selected: true,
            can_assign_owner: true,
            can_escalate: true,
            refresh_pending: false,
            editing: false,
            modal_open: false,
            form_active: false,
            export_active: false,
            bulk_review_active: false,
        };

        assert_eq!(
            command_center_keyboard_shortcut_action("r", &allowed),
            Some(CommandCenterKeyboardShortcutAction::Refresh)
        );
        assert_eq!(
            command_center_keyboard_shortcut_action("O", &allowed),
            Some(CommandCenterKeyboardShortcutAction::OpenView)
        );
        assert_eq!(
            command_center_keyboard_shortcut_action("a", &allowed),
            Some(CommandCenterKeyboardShortcutAction::AssignOwner)
        );
        assert_eq!(
            command_center_keyboard_shortcut_action("e", &allowed),
            Some(CommandCenterKeyboardShortcutAction::Escalate)
        );
        assert_eq!(
            command_center_keyboard_shortcut_action("Escape", &allowed),
            Some(CommandCenterKeyboardShortcutAction::ClearSelection)
        );

        let read_only = CommandCenterKeyboardShortcutContext {
            can_assign_owner: false,
            can_escalate: false,
            ..allowed.clone()
        };
        assert_eq!(
            command_center_keyboard_shortcut_action("a", &read_only),
            None
        );
        assert_eq!(
            command_center_keyboard_shortcut_action("e", &read_only),
            None
        );

        let no_selection = CommandCenterKeyboardShortcutContext {
            selected: false,
            ..allowed.clone()
        };
        assert_eq!(
            command_center_keyboard_shortcut_action("o", &no_selection),
            None
        );
        assert_eq!(
            command_center_keyboard_shortcut_action("Escape", &no_selection),
            None
        );

        for gated in [
            CommandCenterKeyboardShortcutContext {
                editing: true,
                ..allowed.clone()
            },
            CommandCenterKeyboardShortcutContext {
                form_active: true,
                ..allowed.clone()
            },
            CommandCenterKeyboardShortcutContext {
                export_active: true,
                ..allowed.clone()
            },
            CommandCenterKeyboardShortcutContext {
                bulk_review_active: true,
                ..allowed.clone()
            },
            CommandCenterKeyboardShortcutContext {
                modal_open: true,
                ..allowed.clone()
            },
            CommandCenterKeyboardShortcutContext {
                refresh_pending: true,
                ..allowed.clone()
            },
        ] {
            assert_eq!(command_center_keyboard_shortcut_action("r", &gated), None);
            assert_eq!(command_center_keyboard_shortcut_action("a", &gated), None);
        }

        assert_eq!(
            command_center_keyboard_shortcut_label(CommandCenterKeyboardShortcutAction::Refresh),
            "Refresh (R)"
        );
    }

    #[test]
    fn command_center_auto_refresh_resumes_when_policy_is_clear() {
        assert_eq!(command_center_auto_refresh_interval_ms(), 60_000);
        assert_eq!(
            command_center_auto_refresh_decision(true, false, false, false, false),
            CommandCenterAutoRefreshDecision {
                should_refresh: true,
                pause_reason: None,
            }
        );
        assert_eq!(
            command_center_auto_refresh_status_state(true, None, None),
            "on"
        );
        assert_eq!(
            command_center_auto_refresh_status_text(true, None, None),
            "Auto-refresh on"
        );
    }

    #[test]
    fn command_center_auto_refresh_status_marks_stale_data_degraded() {
        let freshness = CommandCenterFreshnessSummary {
            overall_state: "partial".to_string(),
            generated_at: "2026-06-11T14:15:00Z".to_string(),
            stale_sources: vec!["tracking".to_string()],
            ..command_center_default_freshness()
        };

        assert_eq!(
            command_center_auto_refresh_status_state(true, None, Some(&freshness)),
            "degraded"
        );
        assert_eq!(
            command_center_auto_refresh_status_text(true, None, Some(&freshness)),
            "Auto-refresh on; source freshness degraded."
        );
    }

    #[test]
    fn command_center_auto_refresh_prevents_duplicate_requests() {
        assert_eq!(
            command_center_auto_refresh_decision(true, true, false, false, false),
            CommandCenterAutoRefreshDecision {
                should_refresh: false,
                pause_reason: Some("Refresh already in progress."),
            }
        );
        assert_eq!(
            command_center_auto_refresh_status_state(
                true,
                Some("Refresh already in progress."),
                None
            ),
            "paused"
        );
        assert_eq!(
            command_center_auto_refresh_decision(false, false, false, false, false),
            CommandCenterAutoRefreshDecision {
                should_refresh: false,
                pause_reason: Some("Auto-refresh is off."),
            }
        );
    }

    #[test]
    fn command_center_bulk_review_modal_builds_confirmed_idempotent_payload() {
        let filter_signature = command_center_filter_signature(
            DEFAULT_SORT,
            "all",
            None,
            &OperationsOwnershipFilters::default(),
        );
        let visible_ids = ["loads:42".to_string()]
            .into_iter()
            .collect::<BTreeSet<_>>();
        let mut selection = CommandCenterBulkSelection::default();
        command_center_select_visible(&mut selection, &visible_ids, &filter_signature);

        let mut modal = command_center_bulk_review_modal("assign_owner", &selection, &visible_ids);
        assert_eq!(modal.action, "assign_owner");
        assert_eq!(modal.record_ids, vec!["loads:42".to_string()]);
        assert!(modal
            .idempotency_key
            .starts_with("command-center-bulk-review:"));
        assert!(command_center_bulk_review_submit_disabled(&modal));

        modal.reason = "Shift coverage".to_string();
        assert!(command_center_bulk_review_submit_disabled(&modal));
        modal.confirm = true;
        assert!(!command_center_bulk_review_submit_disabled(&modal));

        let request = command_center_bulk_review_request(&modal);
        assert_eq!(request.action, "assign_owner");
        assert_eq!(request.record_ids, vec!["loads:42".to_string()]);
        assert!(request.confirm);
        assert_eq!(request.reason.as_deref(), Some("Shift coverage"));
        assert_eq!(request.idempotency_key, modal.idempotency_key);
        assert_eq!(OPERATIONS_BULK_REVIEW_ROUTE, "/api/operations/bulk-review");
    }

    #[test]
    fn command_center_bulk_review_modal_counts_blocked_permission_denied_and_stale_records() {
        let mut selection = CommandCenterBulkSelection::default();
        selection.scope = "explicit".to_string();
        selection.filter_signature = "filter-a".to_string();
        selection.selected_ids = ["loads:42".to_string(), "loads:stale".to_string()]
            .into_iter()
            .collect();
        selection.skipped_count = 1;
        let visible_ids = ["loads:42".to_string()]
            .into_iter()
            .collect::<BTreeSet<_>>();

        let mut modal =
            command_center_bulk_review_modal("resolve_exceptions", &selection, &visible_ids);
        modal.reason = "Close verified blockers".to_string();
        modal.confirm = true;
        modal.response = Some(CommandCenterBulkReviewResponse {
            route: "POST /api/operations/bulk-review".to_string(),
            action: "resolve_exceptions".to_string(),
            confirmed: true,
            reason: Some("Close verified blockers".to_string()),
            idempotency_key: modal.idempotency_key.clone(),
            audit_envelope_id: "audit-1".to_string(),
            affected_count: 1,
            skipped_count: 0,
            blocked_count: 1,
            per_record_results: vec![
                CommandCenterBulkReviewRecordResult {
                    record_id: "loads:42".to_string(),
                    record_type: "loads".to_string(),
                    state: "affected".to_string(),
                    reason: "Eligible for requested bulk action".to_string(),
                    next_action: "Confirm before mutation".to_string(),
                },
                CommandCenterBulkReviewRecordResult {
                    record_id: "loads:blocked".to_string(),
                    record_type: "loads".to_string(),
                    state: "blocked".to_string(),
                    reason: "Permission denied".to_string(),
                    next_action: "Ask an Operations admin to review this action".to_string(),
                },
            ],
        });

        assert_eq!(modal.stale_ids, vec!["loads:stale".to_string()]);
        assert_eq!(
            command_center_bulk_review_result_count(modal.response.as_ref(), "affected"),
            1
        );
        assert_eq!(
            command_center_bulk_review_result_count(modal.response.as_ref(), "blocked"),
            1
        );
        assert_eq!(
            command_center_bulk_review_permission_denied_count(modal.response.as_ref()),
            1
        );
        assert_eq!(
            command_center_bulk_review_scope_label(&modal.scope),
            "Selected rows"
        );
        assert_eq!(
            command_center_bulk_review_error_message("operations_bulk_review_not_permitted"),
            "Bulk review is not permitted."
        );
    }

    #[test]
    fn command_center_bulk_execution_uses_only_review_affected_records() {
        let mut selection = CommandCenterBulkSelection::default();
        selection.scope = "explicit".to_string();
        selection.filter_signature = "filter-a".to_string();
        selection.selected_ids = [
            "loads:42".to_string(),
            "loads:blocked".to_string(),
            "loads:skipped".to_string(),
        ]
        .into_iter()
        .collect();
        let visible_ids = selection.selected_ids.clone();
        let mut modal = command_center_bulk_review_modal("retry_handoff", &selection, &visible_ids);
        modal.reason = "Retry confirmed handoffs".to_string();
        modal.response = Some(CommandCenterBulkReviewResponse {
            route: "POST /api/operations/bulk-review".to_string(),
            action: "retry_handoff".to_string(),
            confirmed: true,
            reason: Some("Retry confirmed handoffs".to_string()),
            idempotency_key: modal.idempotency_key.clone(),
            audit_envelope_id: "audit-2".to_string(),
            affected_count: 1,
            skipped_count: 1,
            blocked_count: 1,
            per_record_results: vec![
                CommandCenterBulkReviewRecordResult {
                    record_id: "loads:42".to_string(),
                    record_type: "loads".to_string(),
                    state: "affected".to_string(),
                    reason: "Eligible for requested bulk action".to_string(),
                    next_action: "Confirm before mutation".to_string(),
                },
                CommandCenterBulkReviewRecordResult {
                    record_id: "loads:blocked".to_string(),
                    record_type: "loads".to_string(),
                    state: "blocked".to_string(),
                    reason: "Permission denied".to_string(),
                    next_action: "Ask an Operations admin to review this action".to_string(),
                },
                CommandCenterBulkReviewRecordResult {
                    record_id: "loads:skipped".to_string(),
                    record_type: "loads".to_string(),
                    state: "skipped".to_string(),
                    reason: "Record is not eligible".to_string(),
                    next_action: "Review individually".to_string(),
                },
            ],
        });

        assert_eq!(
            command_center_bulk_review_executable_record_ids(&modal),
            vec!["loads:42".to_string()]
        );
    }

    #[test]
    fn command_center_bulk_execution_summary_counts_partial_success() {
        let summary = command_center_bulk_execution_summary(vec![
            command_center_bulk_execution_result(
                "loads:1",
                "resolve_exceptions",
                "succeeded",
                "Resolution route applied.",
                false,
            ),
            command_center_bulk_execution_result(
                "loads:2",
                "resolve_exceptions",
                "failed",
                "Route unavailable.",
                true,
            ),
            command_center_bulk_execution_result(
                "loads:3",
                "resolve_exceptions",
                "stale",
                "Record disappeared.",
                true,
            ),
            command_center_bulk_execution_result(
                "loads:4",
                "resolve_exceptions",
                "blocked",
                "Permission denied.",
                false,
            ),
            command_center_bulk_execution_result(
                "loads:5",
                "resolve_exceptions",
                "skipped",
                "Duplicate open task.",
                false,
            ),
        ]);

        assert_eq!(summary.succeeded_count, 1);
        assert_eq!(summary.failed_count, 1);
        assert_eq!(summary.stale_count, 1);
        assert_eq!(summary.blocked_count, 1);
        assert_eq!(summary.skipped_count, 1);
        assert_eq!(summary.results.len(), 5);
    }

    #[test]
    fn command_center_bulk_execution_classifies_retry_and_permission_denial() {
        assert_eq!(
            command_center_bulk_execution_error_state(
                "operations_command_center_retry_handoff_not_permitted"
            ),
            ("blocked", false)
        );
        assert_eq!(
            command_center_bulk_execution_error_state("operations_command_center_resolution_stale"),
            ("stale", true)
        );
        assert_eq!(
            command_center_bulk_execution_error_state(
                "operations_command_center_linked_task_duplicate_open"
            ),
            ("skipped", false)
        );
        assert_eq!(
            command_center_bulk_execution_error_state(
                "operations_command_center_retry_handoff_request_failed"
            ),
            ("failed", true)
        );
    }

    #[test]
    fn command_center_bulk_execution_result_label_marks_retryable_results() {
        let retryable = command_center_bulk_execution_result(
            "loads:42",
            "request_update",
            "failed",
            "Route unavailable.",
            true,
        );
        let blocked = command_center_bulk_execution_result(
            "loads:43",
            "request_update",
            "blocked",
            "Permission denied.",
            false,
        );

        assert_eq!(
            command_center_bulk_execution_result_label(&retryable),
            "Failed / retryable"
        );
        assert_eq!(
            command_center_bulk_execution_result_label(&blocked),
            "Blocked"
        );
    }

    #[test]
    fn command_center_freshness_header_marks_fresh_state_current() {
        let freshness = CommandCenterFreshnessSummary {
            generated_at: "2026-06-11T14:15:00Z".to_string(),
            ..command_center_default_freshness()
        };

        assert_eq!(command_center_freshness_status(&freshness), "fresh");
        assert_eq!(command_center_freshness_label("fresh"), "Current");
        assert_eq!(
            command_center_freshness_last_refreshed(&freshness),
            "2026-06-11 14:15"
        );
        assert_eq!(
            command_center_freshness_short_copy(&freshness),
            "All sources current."
        );
    }

    #[test]
    fn command_center_freshness_header_marks_stale_sources() {
        let freshness = CommandCenterFreshnessSummary {
            overall_state: "partial".to_string(),
            generated_at: "2026-06-11T14:15:00Z".to_string(),
            stale_sources: vec!["tracking".to_string()],
            ..command_center_default_freshness()
        };

        assert_eq!(command_center_freshness_status(&freshness), "stale");
        assert_eq!(command_center_freshness_label("stale"), "Stale");
        assert_eq!(
            command_center_freshness_source_summary(&freshness.stale_sources),
            "Tracking"
        );
        assert_eq!(
            command_center_freshness_short_copy(&freshness),
            "1 source stale; rows remain usable."
        );
    }

    #[test]
    fn command_center_freshness_header_marks_degraded_sources() {
        let freshness = CommandCenterFreshnessSummary {
            overall_state: "partial".to_string(),
            generated_at: "2026-06-11T14:15:00Z".to_string(),
            degraded_sources: vec!["load_boards".to_string(), "documents".to_string()],
            ..command_center_default_freshness()
        };

        assert_eq!(command_center_freshness_status(&freshness), "degraded");
        assert_eq!(command_center_freshness_label("degraded"), "Degraded");
        assert_eq!(
            command_center_freshness_source_summary(&freshness.degraded_sources),
            "Load Boards, Documents"
        );
        assert_eq!(
            command_center_freshness_short_copy(&freshness),
            "2 sources delayed; use current rows carefully."
        );
    }

    #[test]
    fn command_center_freshness_header_marks_failed_sources() {
        let freshness = CommandCenterFreshnessSummary {
            overall_state: "failed".to_string(),
            generated_at: "2026-06-11T14:15:00Z".to_string(),
            failed_sources: vec!["edi_tenders".to_string()],
            degraded_sources: vec!["documents".to_string()],
            ..command_center_default_freshness()
        };

        assert_eq!(command_center_freshness_status(&freshness), "failed");
        assert_eq!(command_center_freshness_label("failed"), "Failed");
        assert_eq!(
            command_center_freshness_source_summary(&freshness.failed_sources),
            "EDI / Tenders"
        );
        assert_eq!(
            command_center_freshness_short_copy(&freshness),
            "2 sources need attention."
        );
    }

    #[test]
    fn command_center_freshness_header_marks_partial_refresh_without_browser_guessing() {
        let freshness = CommandCenterFreshnessSummary {
            overall_state: "partial".to_string(),
            generated_at: "2026-06-11T14:15:00Z".to_string(),
            sources: vec![
                CommandCenterSourceFreshness {
                    source: "tracking".to_string(),
                    state: "fresh".to_string(),
                    last_seen_at: Some("2026-06-11T14:10:00Z".to_string()),
                    age_minutes: Some(5),
                    threshold_minutes: 120,
                    usable_stale_data: false,
                    recovered: true,
                    message: "tracking data is current.".to_string(),
                },
                CommandCenterSourceFreshness {
                    source: "documents".to_string(),
                    state: "partial".to_string(),
                    last_seen_at: None,
                    age_minutes: None,
                    threshold_minutes: 120,
                    usable_stale_data: true,
                    recovered: false,
                    message: "documents is partially refreshed.".to_string(),
                },
            ],
            ..command_center_default_freshness()
        };

        assert_eq!(command_center_freshness_status(&freshness), "partial");
        assert_eq!(command_center_freshness_label("partial"), "Partial");
        assert_eq!(
            command_center_freshness_short_copy(&freshness),
            "Partially refreshed."
        );
        assert_eq!(freshness.sources[0].age_minutes, Some(5));
    }

    #[test]
    fn command_center_tabs_build_real_filter_routes() {
        let tabs = operations_queue_tabs();
        assert_eq!(tabs.len(), 14);
        for token in [
            "all",
            "my_work",
            "unassigned_work",
            "manager",
            "exceptions",
            "blocked",
            "blocker_aging",
            "late_risk",
            "stale",
            "failed_handoffs",
            "missing_documents",
            "billing_holds",
            "data_quality",
            "supervisor_review",
        ] {
            assert!(
                tabs.iter().any(|tab| tab.token == token),
                "missing Operations queue tab {token}"
            );
        }
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "blocked",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&unresolved_blockers=true"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "blocker_aging",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=blocker_age_desc&unresolved_blockers=true&blocker_age=aging"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "late_risk",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&due_window=late_risk"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "my_work",
                Some("tasks"),
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&owner=me&module=tasks"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "unassigned_work",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=owner_asc&owner=unassigned&assignment_state=manual_assignment_required&assignment_source=fallback_queue"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "failed_handoffs",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&module=load_boards&severity=failed_handoff"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "billing_holds",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&responsible_role=billing&blocked_state=ownership_blocked"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "manager",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=manager_priority&manager_lane=true&assignment_state=manual_assignment_required&assignment_source=fallback_queue&unresolved_blockers=true&due_window=late_risk&customer_priority=critical&revenue_impact=high"
        );
    }

    #[test]
    fn command_center_blocker_aging_lane_uses_policy_thresholds_escalation_and_stale_state() {
        let now = command_center_parse_rfc3339("2026-06-11T18:00:00Z").unwrap();
        let mut tracking = command_center_test_item();
        tracking.module = "tracking".to_string();
        tracking.label = "Tracking".to_string();
        tracking.blocking_state = "blocked".to_string();
        tracking.blocked_state = "open_blocker".to_string();
        tracking.blocker_started_at = Some("2026-06-11T16:45:00Z".to_string());
        tracking.escalation_owner = Some("Ops Manager".to_string());
        tracking.next_action = "Escalate stale tracking update".to_string();

        let signal = command_center_blocker_aging_signal(&tracking, now, Some("fresh"));
        assert_eq!(signal.age_minutes, Some(75));
        assert_eq!(signal.threshold_minutes, 60);
        assert!(signal.aged);
        assert_eq!(signal.escalation_owner, "Ops Manager");
        assert_eq!(signal.next_safe_action, "Escalate stale tracking update");
        assert!(!signal.stale_data);
        assert_eq!(signal.label, "75 min blocked / 60 min policy / Ops Manager");

        let mut documents = command_center_test_item();
        documents.module = "documents".to_string();
        documents.label = "Documents".to_string();
        documents.blocking_state = "blocked".to_string();
        documents.blocked_state = "open_blocker".to_string();
        documents.blocker_age_minutes = Some(90);
        documents.blocker_policy_threshold_minutes = Some(240);
        documents.escalation_owner = None;
        documents.next_action = String::new();
        let pending = command_center_blocker_aging_signal(&documents, now, Some("stale"));
        assert_eq!(pending.age_minutes, Some(90));
        assert_eq!(pending.threshold_minutes, 240);
        assert!(!pending.aged);
        assert_eq!(pending.escalation_owner, "Not assigned");
        assert_eq!(pending.next_safe_action, "Review blocker owner");
        assert!(pending.stale_data);
    }

    #[test]
    fn command_center_unassigned_lane_supports_assignment_and_audit_routes() {
        let mut item = command_center_test_item();
        item.assigned_owner = "Unassigned".to_string();
        item.assignment_state = "manual_assignment_required".to_string();
        item.assignment_source = "fallback_queue".to_string();

        let assignee = vec!["operations.command_center.assign_owner".to_string()];
        assert!(command_center_unassigned_lane_assignment_available(
            "unassigned_work",
            &item,
            &assignee
        ));
        assert!(!command_center_unassigned_lane_assignment_available(
            "all", &item, &assignee
        ));
        assert!(!command_center_unassigned_lane_assignment_available(
            "unassigned_work",
            &item,
            &["search.read".to_string()]
        ));

        let payload = command_center_assign_owner_payload(&item, " Dispatch Lead ", " Cover now ");
        assert_eq!(payload.owner, "Dispatch Lead");
        assert_eq!(payload.reason, "Cover now");
        assert_eq!(payload.expected_owner.as_deref(), Some("Unassigned"));
        assert_eq!(
            command_center_assign_owner_route(&item.id),
            "/api/operations/command-center/loads:42/assign-owner"
        );
        assert_eq!(
            command_center_selected_audit_route(&item.id),
            "/api/operations/command-center/loads:42/audit?limit=5"
        );
    }

    #[test]
    fn command_center_manager_lane_requires_permission_and_redacts_workload_detail() {
        let read_only = vec!["search.read".to_string()];
        let manager = vec!["operations.manager".to_string()];
        assert!(!operations_permissions_allow_manager_lane(&read_only));
        assert!(operations_permissions_allow_manager_lane(&manager));
        assert_eq!(
            operations_queue_tabs_for_permissions(&read_only)
                .iter()
                .map(|tab| tab.token)
                .collect::<Vec<_>>(),
            operations_queue_tabs()
                .into_iter()
                .filter(|tab| tab.token != "manager")
                .map(|tab| tab.token)
                .collect::<Vec<_>>()
        );
        assert!(operations_queue_tabs_for_permissions(&manager)
            .iter()
            .any(|tab| tab.token == "manager"));

        let mut unassigned = command_center_test_item();
        unassigned.id = "loads:unassigned".to_string();
        unassigned.assigned_owner = "Unassigned".to_string();
        unassigned.assignment_state = "manual_assignment_required".to_string();
        unassigned.assignment_source = "fallback_queue".to_string();
        unassigned.blocking_state = "clear".to_string();
        unassigned.blocked_state = "clear".to_string();
        unassigned.revenue_impact = "5000.00".to_string();
        unassigned.customer_priority = "critical".to_string();

        let mut blocked = command_center_test_item();
        blocked.id = "tasks:blocker".to_string();
        blocked.assigned_owner = "Dispatcher One".to_string();
        blocked.assignment_state = "assigned".to_string();
        blocked.assignment_source = "record_owner".to_string();
        blocked.blocking_state = "blocked".to_string();
        blocked.blocked_state = "ownership_blocked".to_string();

        let mut exception = command_center_test_item();
        exception.id = "edi:exception".to_string();
        exception.assigned_owner = "Dispatcher One".to_string();
        exception.assignment_state = "assigned".to_string();
        exception.assignment_source = "record_owner".to_string();
        exception.module = "edi_tenders".to_string();
        exception.severity = "exception".to_string();
        exception.customer = Some("Sensitive Customer".to_string());
        exception.carrier = Some("Sensitive Carrier".to_string());

        let workload = command_center_manager_workload_summary(&[
            unassigned.clone(),
            blocked.clone(),
            exception.clone(),
        ]);
        assert_eq!(
            workload
                .iter()
                .map(|item| (
                    item.owner.as_str(),
                    item.total,
                    item.unassigned,
                    item.blocked,
                    item.exceptions
                ))
                .collect::<Vec<_>>(),
            vec![("Dispatcher One", 2, 0, 2, 1), ("Unassigned", 1, 1, 0, 0)]
        );
        assert!(workload.iter().all(|item| item.restricted_detail_redacted));
        assert!(workload
            .iter()
            .all(|item| !item.label.contains("Sensitive Customer")));
        assert!(workload
            .iter()
            .all(|item| !item.label.contains("Sensitive Carrier")));
    }

    #[test]
    fn command_center_ownership_filters_build_valid_route_params() {
        let filters = OperationsOwnershipFilters {
            responsible_role: "dispatcher".to_string(),
            assignment_state: "manual_assignment_required".to_string(),
            assignment_source: "fallback_queue".to_string(),
            blocked_state: "ownership_blocked".to_string(),
            ..OperationsOwnershipFilters::default()
        };

        assert_eq!(
            command_center_route("owner_asc", "all", Some("tasks"), &filters, Some(75)),
            "/api/operations/command-center?limit=75&sort=owner_asc&module=tasks&responsible_role=dispatcher&assignment_state=manual_assignment_required&assignment_source=fallback_queue&blocked_state=ownership_blocked&cursor=75"
        );
    }

    #[test]
    fn command_center_ownership_filter_tokens_reject_unknown_values() {
        assert_eq!(ownership_filter_token("dispatcher"), "dispatcher");
        assert_eq!(
            ownership_filter_token(" manual_assignment_required "),
            "manual_assignment_required"
        );
        assert_eq!(ownership_filter_token("bad value"), "");
    }

    #[test]
    fn command_center_batch4_queue_filters_are_route_backed_and_saved() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md");
        let filters = OperationsOwnershipFilters {
            search_text: "Blue Ridge".to_string(),
            owner: "me".to_string(),
            responsible_role: "dispatcher".to_string(),
            severity: "critical".to_string(),
            due_window: "overdue".to_string(),
            blocker_state: "blocked".to_string(),
            assignment_state: "manual_assignment_required".to_string(),
            assignment_source: "fallback_queue".to_string(),
            customer_priority: "priority".to_string(),
            blocked_state: "ownership_blocked".to_string(),
        };

        assert_eq!(command_center_query_text(" Blue Ridge #42 "), "Blue%20Ridge%2042");
        assert_eq!(command_center_module_filter_token("load_boards"), "load_boards");
        assert_eq!(command_center_module_filter_token("bad module"), "");
        assert_eq!(
            command_center_route("due_asc", "all", Some("loads"), &filters, Some(75)),
            "/api/operations/command-center?limit=75&sort=due_asc&module=loads&q=Blue%20Ridge&owner=me&severity=critical&due_window=overdue&blocker_state=blocked&customer_priority=priority&responsible_role=dispatcher&assignment_state=manual_assignment_required&assignment_source=fallback_queue&blocked_state=ownership_blocked&cursor=75"
        );

        let save_request = command_center_saved_view_request(
            "dispatch-filtered".to_string(),
            "Filtered Dispatch".to_string(),
            "due_asc",
            "all",
            Some("loads"),
            &filters,
            None,
        );
        for key in [
            "q",
            "owner",
            "module",
            "severity",
            "due_window",
            "blocker_state",
            "assignment_state",
            "customer_priority",
            "blocked_state",
        ] {
            assert!(
                save_request.filters.get(key).is_some(),
                "saved view missing filter key {key}"
            );
        }
        let restored = command_center_saved_view_selection(&OperationsSavedView {
            view_id: save_request.view_id,
            role: "dispatcher".to_string(),
            label: save_request.label,
            scope: save_request.scope,
            module: save_request.module,
            filters: save_request.filters,
            sort: save_request.sort,
            columns: save_request.columns,
            density: save_request.density,
            inspector_state: serde_json::json!({}),
        });
        assert_eq!(restored.ownership_filters.search_text, "Blue Ridge");
        assert_eq!(restored.ownership_filters.owner, "me");
        assert_eq!(restored.ownership_filters.severity, "critical");
        assert_eq!(restored.ownership_filters.due_window, "overdue");
        assert_eq!(restored.ownership_filters.customer_priority, "priority");

        for required in [
            "aria-label=\"Search operations work\"",
            "aria-label=\"Owner\"",
            "aria-label=\"Source module\"",
            "aria-label=\"Severity\"",
            "aria-label=\"Due window\"",
            "aria-label=\"Blocker state\"",
            "aria-label=\"Assignment state\"",
            "aria-label=\"Customer priority\"",
            "aria-label=\"Clear Command Center filters\"",
            "next_cursor",
        ] {
            assert!(source.contains(required), "missing Batch 4 source marker {required}");
        }
        for required_column in [
            "<th>\"Priority\"</th>",
            "<th>\"Module\"</th>",
            "<th>\"Work\"</th>",
            "<th>\"Customer / Carrier\"</th>",
            "<th>\"Owner\"</th>",
            "<th>\"Due\"</th>",
            "<th>\"Next Action\"</th>",
        ] {
            assert!(source.contains(required_column), "missing Batch 4 table column {required_column}");
        }
        for required_css in [
            ".operations-command-grid-header .grid-tools",
            "flex-wrap: wrap",
            ".operations-table-scroll .command-center-table",
            "table-layout: fixed",
            "text-overflow: ellipsis",
            "white-space: nowrap",
        ] {
            assert!(styles.contains(required_css), "missing Batch 4 style marker {required_css}");
        }
        for required_doc in [
            "Command Center Batch 4 queue table and filters contract",
            "q",
            "owner",
            "module",
            "severity",
            "due_window",
            "blocker_state",
            "assignment_state",
            "customer_priority",
            "cursor",
        ] {
            assert!(docs.contains(required_doc), "apiroutes.md missing Batch 4 route doc {required_doc}");
        }
    }

    #[test]
    fn command_center_preferences_route_is_operations_scoped() {
        assert_eq!(OPERATIONS_PREFERENCES_ROUTE, "/api/operations/preferences");
    }

    #[test]
    fn command_center_operator_labels_are_plain_english() {
        assert_eq!(operator_label("due_soon"), "Due Soon");
        assert_eq!(operator_label("at_risk"), "At Risk");
    }

    #[test]
    fn command_center_ownership_detail_label_is_compact_operator_text() {
        assert_eq!(
            ownership_detail_label(
                "dispatcher",
                "manual_assignment_required",
                "fallback_queue",
                "ownership_blocked",
            ),
            "Dispatcher / Needs Owner / Fallback Queue / Ownership Blocked"
        );
    }

    #[test]
    fn command_center_compacts_iso_due_time_for_dense_tables() {
        assert_eq!(
            compact_datetime("2026-06-01T20:45:03.123Z"),
            "2026-06-01 20:45"
        );
        assert_eq!(compact_datetime("-"), "-");
    }

    #[test]
    fn command_center_blocker_labels_are_operator_ready() {
        assert_eq!(blocker_label(0), "No blockers");
        assert_eq!(blocker_label(1), "1 blocker");
        assert_eq!(blocker_label(4), "4 blockers");
    }

    #[test]
    fn command_center_module_summary_cards_are_dense_equal_and_operator_ready() {
        assert_eq!(module_severity_label(0), "Clear");
        assert_eq!(module_severity_label(1), "Blocked");
        assert_eq!(module_severity_label(8), "Blocked");

        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "operations-module-severity",
            "module_severity_label(blockers)",
        ] {
            assert!(
                source.contains(required),
                "missing Operations summary card source guardrail {required}"
            );
        }

        for required in [
            "grid-template-columns: repeat(auto-fit, minmax(132px, 1fr))",
            "grid-auto-rows: minmax(86px, 1fr)",
            "align-items: stretch",
            "height: 100%",
            "grid-template-rows: auto 1fr auto",
            ".operations-module-severity",
            "justify-self: end",
            "border-left: 2px solid var(--ops-border-active)",
            ".operations-module-card.has-blockers .operations-module-severity",
            "border-left-color: var(--ops-border-warning)",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations summary card CSS guardrail {required}"
            );
        }

        assert!(route_docs.contains("Operations command center summary cards"));
        assert!(route_docs.contains("equal-height responsive grid"));
    }

    #[test]
    fn operations_visual_smoke_contract_has_cross_route_checks() {
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "assertOperationsVisualContract",
            "assertResponsiveDensityContract",
            "assertDarkThemeAccessibilityContrast",
            "operationsResponsiveViewports",
            "expectNoOverlappingText",
            "expectNoHiddenControls",
            "expectNoRawBrowserLinks",
            "expectNoCartoonTabs",
            "expectVisibleProductionBorders",
            "expectStableFocusStates",
            "expectContrastSample",
            "contrastRatio",
            "relativeLuminance",
            "expectUsableHorizontalScroll",
            "expectToolbarWrapsSafely",
            "expectInspectorResponsiveBehavior",
            "expectNoLayoutShift",
            "operations-visual-wide",
            "operations-visual-laptop",
            "operations-visual-desktop",
            "operations-visual-narrow",
            "page.setViewportSize({ width: 1680, height: 1000 })",
            "page.setViewportSize({ width: 1440, height: 960 })",
            "page.setViewportSize({ width: 1280, height: 900 })",
            "page.setViewportSize({ width: 900, height: 900 })",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations visual smoke coverage {required}"
            );
        }

        assert!(route_docs.contains("Operations visual contract smoke test"));
        assert!(route_docs.contains("overlapping text"));
        assert!(route_docs.contains("representative desktop and narrow viewport screenshots"));
        assert!(route_docs.contains("Operations responsive density rules"));
        assert!(
            route_docs.contains("representative wide, laptop, and narrow viewport smoke coverage")
        );
    }

    #[test]
    fn operations_visual_regression_baselines_have_repeatable_workflow() {
        use std::fs;
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("frontend crate has a repo root");
        let baseline_doc =
            fs::read_to_string(root.join("docs/operations-visual-regression-baselines.md"))
                .expect("missing visual regression baseline workflow doc");
        let visual_spec = fs::read_to_string(root.join("e2e/operations_visual_regression.spec.ts"))
            .expect("missing visual regression Playwright spec");
        let route_docs = fs::read_to_string(root.join("apiroutes.md")).expect("missing route docs");
        let package_json =
            fs::read_to_string(root.join("package.json")).expect("missing package.json");
        let evidence_index =
            fs::read_to_string(root.join("docs/operations-production-evidence-index.md"))
                .expect("missing production evidence index");

        for required in [
            "Operations Visual Regression Baselines",
            "approved viewport sizes",
            "baseline screenshots",
            "repeatable test workflow",
            "panels overlap",
            "borders disappear",
            "tabs become cartoon-like",
            "raw links appear",
            "tables collide",
            "visual density drifts",
            "production evidence index",
        ] {
            assert!(
                baseline_doc.contains(required),
                "missing visual regression baseline doc term {required}"
            );
        }

        for route in [
            "/operations",
            "/loads",
            "/tracking",
            "/edi",
            "/customers",
            "/shippers",
            "/assets",
            "/carriers",
            "/locations",
        ] {
            assert!(
                visual_spec.contains(route),
                "missing visual regression route {route}"
            );
        }

        for required in [
            "toHaveScreenshot",
            "visualRegressionViewports",
            "operations visual regression baselines",
            "expectNoVisualRegressionDrift",
            "panels overlap",
            "raw links appear",
            "tables collide",
            "visual density drifts",
        ] {
            assert!(
                visual_spec.contains(required),
                "missing visual regression spec coverage {required}"
            );
        }

        assert!(package_json.contains("\"test:e2e:visual-regression\""));
        assert!(package_json.contains("\"test:e2e:visual-regression:update\""));
        assert!(route_docs.contains("Operations visual regression baselines"));
        assert!(route_docs.contains("No backend route was added"));
        assert!(route_docs.contains("existing API routes are preserved unchanged"));
        assert!(evidence_index.contains("operations-visual-regression-baselines.md"));
        assert!(evidence_index.contains("test:e2e:visual-regression"));
    }

    #[test]
    fn operations_visual_contract_guardrails_are_documented_and_styled() {
        let source = include_str!("operations.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "dark, dense, professional operations visual language",
            "approved dark palette",
            "blue-silver accents",
            "typography scale",
            "density rules",
            "spacing rules",
            "desktop density tier",
            "laptop density tier",
            "narrow desktop density tier",
            "mobile-adjacent density tier",
            "table density",
            "toolbar wrapping",
            "inspector behavior",
            "side-rail interaction",
            "panel grids",
            "minimum usable widths",
            "Dark Theme Accessibility Contrast Rules",
            "text contrast",
            "muted text contrast",
            "border contrast",
            "focus ring contrast",
            "disabled state contrast",
            "selected state contrast",
            "warning state contrast",
            "error state contrast",
            "keyboard focus",
            "tables remain horizontally scrollable",
            "compact horizontal KPI strip",
            "compact segmented tabs",
            "stable right inspector",
            "raw links for commands",
            "overlapping table text",
            "weak invisible borders",
            "decorative blobs",
            "nested cards",
            "toy-like pills",
            "placeholder data",
            "verbose explanatory UI copy",
            "Playwright visual smoke suite",
            "production evidence index",
            "future agents and developers",
            "no cartoon-like tabs",
            "no oversized cards",
            "no placeholder rows",
            "no verbose instructional copy",
            "no raw route/debug panels",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations visual contract text {required}"
            );
        }

        for required_class in [
            "operations-visual-contract",
            "operations-work-area",
            "operations-table-scroll",
            "operations-kpi-strip",
            "operations-module-kpi",
            "operations-queue-tabs",
            "operations-inspector",
            "operations-inspector-empty",
            "operations-inspector-active",
            "operations-layout-stable",
            "operations-state-empty",
            "operations-state-error",
            "operations-state-loading",
            "operations-module-card",
            "command-center-table",
            "command-center-row",
            "command-center-row-selected",
            "command-center-cell",
        ] {
            assert!(
                source.contains(required_class) || styles.contains(required_class),
                "missing Operations visual state class {required_class}"
            );
        }

        for required_css in [
            "--ops-border-quiet",
            "--ops-border-strong",
            "--ops-border-active",
            "--ops-border-warning",
            "--ops-panel-bg",
            "--ops-panel-radius",
            "--ops-panel-padding",
            "--ops-panel-header-min-height",
            "--ops-panel-title-size",
            "--ops-panel-gap",
            "--ops-control-radius",
            "--ops-tab-min-height",
            "--ops-tab-inline-padding",
            "--ops-tab-active-inset",
            "--ops-table-row-height",
            "--ops-table-header-bg",
            "--ops-table-hover-bg",
            "--ops-table-selected-bg",
            "--ops-table-focus-ring",
            "--ops-control-bg",
            "--ops-control-hover-bg",
            "--ops-control-active-bg",
            "--ops-control-disabled-bg",
            "--ops-control-disabled-fg",
            "--ops-control-loading-bg",
            "--ops-control-success-bg",
            "--ops-control-error-bg",
            "--ops-control-warning-bg",
            "--ops-control-focus-ring",
            "--ops-text-primary",
            "--ops-text-secondary",
            "--ops-text-muted",
            "--ops-text-disabled",
            "--ops-state-selected-bg",
            "--ops-state-warning-bg",
            "--ops-state-error-bg",
            "--ops-state-success-bg",
            "--ops-disabled-border",
            "--ops-focus-ring-contrast",
            ".operations-table-scroll",
            "overflow-x: auto",
            "min-width: 1180px",
            "text-overflow: ellipsis",
            "position: sticky",
            "top: 0",
            "z-index: 2",
            ".command-center-table col",
            ".command-center-row:hover td",
            ".command-center-row:focus-visible td",
            ".command-center-row.command-center-row-selected td",
            "background: var(--ops-table-selected-bg)",
            ".command-center-cell > :is(a, span)",
            "max-width: 100%",
            ".operations-kpi-strip",
            ".operations-module-kpi",
            "repeat(auto-fit, minmax(148px, 1fr))",
            ".command-center-table tr[aria-selected=\"true\"] td",
            ".operations-queue-tabs button",
            "border-radius: 0",
            ".operations-inspector",
            "min-height: 0",
            "overflow-y: auto",
            ".feature-page :is(.work-area, .data-panel, .inspector-panel, .dashboard-panel, .tasks-table-panel, .loads-work-area, .tracking-work-area, .tracking-inspector, .edi-work-area, .document-template-inspector-panel)",
            "border: 1px solid var(--ops-border-strong)",
            "border-radius: var(--ops-panel-radius)",
            "box-shadow: inset 0 1px 0 rgba(207, 226, 240, 0.04)",
            ".feature-page :is(.grid-header, .loads-grid-header, .tracking-panel-header, .dashboard-panel-header, .loadboards-panel-header)",
            "min-height: var(--ops-panel-header-min-height)",
            ".feature-page :is(.grid-header h2, .loads-grid-header h2, .tracking-panel-header h2, .dashboard-panel-header h2, .loadboards-panel-header h2, .operations-inspector h2)",
            "font-size: var(--ops-panel-title-size)",
            ".feature-page :is(.data-panel, .dashboard-panel-body, .operations-inspector-empty, .operations-inspector-active, .document-template-inspector-panel, .inspector-panel)",
            "padding: var(--ops-panel-padding)",
            ".feature-page :is(.queue-tabs, .operations-queue-tabs, .loadboards-tabs, .tasks-saved-views, .loads-saved-filter-list, .tracking-saved-views)",
            "border-radius: 0",
            ".feature-page :is(.queue-tabs button, .queue-tabs a, .loadboards-tabs button, .tasks-saved-views button, .loads-saved-filter-list button, .tracking-saved-views button)",
            "min-height: var(--ops-tab-min-height)",
            "border-radius: var(--ops-control-radius)",
            ".feature-page :is(.queue-tabs button.active, .queue-tabs a.active, .loadboards-tabs button.active, .tasks-saved-views button.active, .loads-saved-filter-list button.active, .tracking-saved-views button.active)",
            "box-shadow: var(--ops-tab-active-inset)",
            ".feature-page :is(.queue-tabs button:focus-visible, .queue-tabs a:focus-visible, .loadboards-tabs button:focus-visible, .tasks-saved-views button:focus-visible, .loads-saved-filter-list button:focus-visible, .tracking-saved-views button:focus-visible)",
            "outline: 2px solid var(--ops-border-active)",
            ".feature-page :is(button, .primary-action, .table-link, .link-button, .loads-action-button, .inspector-action)",
            "background: var(--ops-control-bg)",
            ".feature-page :is(button:hover, .primary-action:hover, .table-link:hover, .link-button:hover, .loads-action-button:hover, .inspector-action:hover)",
            "background: var(--ops-control-hover-bg)",
            ".feature-page :is(button:active, .primary-action:active, .link-button:active, .loads-action-button:active, .inspector-action:active)",
            "background: var(--ops-control-active-bg)",
            ".feature-page :is(button:disabled, button.permission-disabled, .disabled-action)",
            "background: var(--ops-control-disabled-bg)",
            ".feature-page :is(button:focus-visible, a:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible, [tabindex]:focus-visible)",
            "outline: 2px solid var(--ops-control-focus-ring)",
            ".feature-page :is(.operations-state-loading, .tasks-loading-state, .loads-loading-state, .tracking-loading-state)",
            "background: var(--ops-control-loading-bg)",
            ".feature-page :is(.tasks-mutation-success, .operations-state-success)",
            "background: var(--ops-control-success-bg)",
            ".feature-page :is(.operations-state-error, .tasks-error-state, .loads-error, .tracking-error-state)",
            "background: var(--ops-control-error-bg)",
            ".feature-page :is(.dashboard-summary-metric-warning, .loadboards-health-warning, .tracking-freshness-banner-warning)",
            "background: var(--ops-control-warning-bg)",
            ".feature-page :is(.queue-tabs button.active, .queue-tabs a.active, .operations-module-card.active, tr[aria-selected=\"true\"] td)",
            "border-color: var(--ops-border-active)",
            ".feature-page :is(.operations-state-error, .tasks-error-state, .tracking-row-alert, .dashboard-alert-critical)",
            "border-color: var(--ops-border-warning)",
            "@media (max-width: 760px)",
        ] {
            assert!(
                styles.contains(required_css),
                "missing Operations visual CSS guardrail {required_css}"
            );
        }

        for forbidden in [
            "demo operations row",
            "placeholder operations row",
            "marketing copy",
            "raw route/debug panel",
        ] {
            assert!(
                !production_source.to_ascii_lowercase().contains(forbidden),
                "Operations source contains forbidden visual contract term {forbidden}"
            );
        }

        assert!(route_docs.contains("Operations visual contract guardrails"));
        assert!(route_docs.contains("Operations dark-theme accessibility contrast"));
        assert!(route_docs.contains("docs/operations-visual-contract.md"));
        assert!(route_docs.contains("No new backend route"));
        assert!(route_docs.contains("compact horizontal KPI strip"));
        assert!(route_docs.contains("production border token"));
        assert!(route_docs.contains("shared panel structure token"));
        assert!(route_docs.contains("restrained operational tab treatment"));
        assert!(route_docs.contains("Operations table readability and layout discipline"));
        assert!(route_docs.contains("Operations shared visual control states"));
        assert!(route_docs.contains("dashboard, command center, loads, tasks, load boards, tracking, EDI, documents, document templates, and network tabs"));
    }

    #[test]
    fn phase4_operations_uses_command_center_cockpit_hierarchy() {
        let source = include_str!("operations.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../styles.css");

        for required in [
            "operations-command-center-cockpit",
            "enterprise-route-shell",
            "enterprise-command-header",
            "operations-cockpit-secondary-row",
            "operations-secondary-surface",
            "operations-cockpit-main",
            "enterprise-status-strip",
            "enterprise-saved-view-tabs",
            "enterprise-filter-bar",
            "enterprise-work-table-region",
            "enterprise-work-table",
            "enterprise-right-inspector",
        ] {
            assert!(
                production_source.contains(required) || styles.contains(required),
                "Phase 4 Operations cockpit missing {required}"
            );
        }

        for lane in [
            "My Work",
            "Unassigned",
            "Blocked",
            "Late Risk",
            "Manager Review",
        ] {
            assert!(
                production_source.contains(lane),
                "Phase 4 Operations lane missing {lane}"
            );
        }

        let table_source = production_source
            .split("fn command_center_table")
            .nth(1)
            .and_then(|section| section.split("fn operations_inspector").next())
            .expect("command center table source");
        for column in [
            "<th>\"Priority\"</th>",
            "<th>\"Work\"</th>",
            "<th>\"Customer / Carrier\"</th>",
            "<th>\"Owner\"</th>",
            "<th>\"Due\"</th>",
            "<th>\"Next Action\"</th>",
        ] {
            assert!(
                table_source.contains(column),
                "Phase 4 Operations table missing default column {column}"
            );
        }

        let page_source = production_source
            .split("pub fn OperationsPage")
            .nth(1)
            .and_then(|section| section.split("fn operations_queue_tabs").next())
            .expect("OperationsPage source");
        for forbidden in [
            "Feature Library",
            "raw route/debug panel",
            "deployment",
            "git push",
            "Docker",
        ] {
            assert!(
                !page_source.contains(forbidden),
                "Phase 4 Operations cockpit leaked {forbidden}"
            );
        }
    }

    #[test]
    fn command_center_batch3_operations_entry_is_route_backed_cockpit() {
        let source = include_str!("operations.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let page_source = production_source
            .split("pub fn OperationsPage")
            .nth(1)
            .and_then(|section| section.split("fn operations_queue_tabs").next())
            .expect("OperationsPage source");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "COMMAND_CENTER_BASE_ROUTE",
            "/api/operations/command-center?limit=75",
            "COMMAND_CENTER_DEFAULT_QUEUE",
            "create_rw_signal(COMMAND_CENTER_DEFAULT_QUEUE.to_string())",
            "operations-command-center-cockpit",
            "enterprise-command-header",
            "operations-cockpit-secondary-row",
            "operations-kpi-strip",
            "operations-cockpit-main",
            "enterprise-work-table",
            "enterprise-right-inspector",
            "Command Center saved view",
            "Operations exports",
            "Auto-refresh",
            "Refresh",
            "operations_command_center_error_message(response.status())",
        ] {
            assert!(
                production_source.contains(required),
                "Batch 3 Operations cockpit entry missing {required}"
            );
        }

        let queue_source = production_source
            .split("fn operations_queue_tabs")
            .nth(1)
            .and_then(|section| section.split("fn operations_queue_tabs_for_permissions").next())
            .expect("operations_queue_tabs source");
        let ordered_lanes = [
            ("My Work", queue_source.find("My Work").unwrap()),
            ("Unassigned", queue_source.find("Unassigned").unwrap()),
            ("Blocked", queue_source.find("Blocked").unwrap()),
            ("Late Risk", queue_source.find("Late Risk").unwrap()),
            (
                "Manager Review",
                queue_source.find("Manager Review").unwrap(),
            ),
        ];
        for window in ordered_lanes.windows(2) {
            assert!(
                window[0].1 < window[1].1,
                "Batch 3 lane {} must appear before {}",
                window[0].0,
                window[1].0
            );
        }

        for required_state in [
            "operations_standard_state(\"loading\")",
            "operations_standard_state(\"empty\")",
            "Authentication required",
            "Permission denied",
            "Rate limited",
            "Command center unavailable",
            "\"degraded\" => \"Degraded\"",
        ] {
            assert!(
                production_source.contains(required_state),
                "Batch 3 state coverage missing {required_state}"
            );
        }

        for forbidden in [
            "Feature Library",
            "disabled readiness card",
            "raw route/debug panel",
            "provider payload",
            "stack trace",
            "git push",
            "Docker",
            "IBM",
        ] {
            assert!(
                !page_source.contains(forbidden),
                "Batch 3 Operations entry leaked {forbidden}"
            );
        }

        for required_doc in [
            "Command Center Batch 3 cockpit entry contract",
            "/operations",
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
            "GET /api/operations/saved-views",
            "GET /api/operations/preferences",
        ] {
            assert!(
                docs.contains(required_doc),
                "apiroutes.md missing Batch 3 route doc {required_doc}"
            );
        }
    }

    #[test]
    fn phase4_operations_cockpit_css_preserves_table_inspector_layout() {
        let styles = include_str!("../../styles.css");

        for required in [
            ".operations-command-center-cockpit",
            ".operations-cockpit-secondary-row",
            ".operations-secondary-surface",
            ".operations-cockpit-main",
            ".operations-cockpit-main .operations-work-area",
            ".operations-cockpit-main .operations-inspector",
            "grid-template-columns: minmax(0, 1fr) minmax(320px, 380px)",
            ".operations-cockpit-main .operations-table-scroll",
            "overflow-x: auto",
            ".operations-cockpit-main .command-center-table",
            "min-width: 1040px",
            ".operations-secondary-surface summary",
            "@media (max-width: 1100px)",
            "@media (max-width: 760px)",
        ] {
            assert!(
                styles.contains(required),
                "Phase 4 Operations cockpit CSS missing {required}"
            );
        }
    }

    #[test]
    fn operations_icon_and_abbreviation_contract_is_documented_styled_and_smoked() {
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "Icon And Abbreviation Rules",
            "Icon-only controls are allowed only when the control has an accessible name",
            "Module abbreviation badges",
            "Abbreviations use the approved module code list",
            "Icon-plus-text buttons are reserved for primary or high-risk actions",
            "Random initials must not replace clear labels",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations icon and abbreviation contract text {required}"
            );
        }

        for required_css in [
            "--ops-icon-size",
            "--ops-module-code-width",
            "--ops-module-code-height",
            "--ops-module-code-radius",
            ".module-code",
            "inline-size: var(--ops-module-code-width)",
            "block-size: var(--ops-module-code-height)",
            ".feature-page :is(.icon-button, .icon-only-button)",
            "width: var(--ops-icon-size)",
            "height: var(--ops-icon-size)",
            ".feature-page :is(.icon-button, .icon-only-button)[aria-label=\"\"]",
        ] {
            assert!(
                styles.contains(required_css),
                "missing Operations icon and abbreviation CSS contract {required_css}"
            );
        }

        for required_smoke in [
            "expectIconAndAbbreviationContract",
            "approvedModuleCodes",
            "icon-only control is missing an accessible label",
            "module abbreviation badge uses an unapproved code",
            "random initials",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing Operations icon and abbreviation smoke coverage {required_smoke}"
            );
        }

        assert!(route_docs.contains("Operations icon and abbreviation usage"));
        assert!(route_docs.contains("No backend route was added"));
        assert!(route_docs.contains("approved module code list"));
    }

    #[test]
    fn operations_operator_action_timing_feedback_contract_is_enforced() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "OperatorActionFeedback",
            "operator_action_feedback_is_plain_english",
            "operator_action_busy_label(refresh_pending.get())",
            "refresh_pending",
            "preferences_pending",
            "disabled=move || refresh_pending.get()",
            "disabled=move || preferences_pending.get()",
            "operator-action-feedback",
            "operator-action-button",
        ] {
            assert!(
                source.contains(required),
                "missing Operations operator action timing source contract {required}"
            );
        }

        for required_state in [
            "\"clicked\"",
            "\"pending\"",
            "\"saved\"",
            "\"failed\"",
            "\"retry\"",
            "\"blocked\"",
        ] {
            assert!(
                source.contains(required_state),
                "missing Operations operator action timing state {required_state}"
            );
        }

        for required in [
            "--ops-action-clicked-bg",
            "--ops-action-pending-bg",
            "--ops-action-saved-bg",
            "--ops-action-failed-bg",
            "--ops-action-retry-bg",
            "--ops-action-blocked-bg",
            ".operator-action-feedback[data-state=\"clicked\"]",
            ".operator-action-feedback[data-state=\"pending\"]",
            ".operator-action-feedback[data-state=\"saved\"]",
            ".operator-action-feedback[data-state=\"failed\"]",
            ".operator-action-feedback[data-state=\"retry\"]",
            ".operator-action-feedback[data-state=\"blocked\"]",
            ".operator-action-button[data-action-state=\"pending\"]",
            ".operator-action-button[data-action-state=\"blocked\"]",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations operator action timing CSS contract {required}"
            );
        }

        for required in [
            "assertOperatorActionTimingFeedback",
            "expectDuplicateClickPrevention",
            "expectOperatorFeedbackLanguage",
            "expectPendingSavedFailedRetryBlockedStates",
            "operator action feedback",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations operator action timing smoke coverage {required}"
            );
        }

        for required in [
            "Operator Action Timing Feedback Rules",
            "clicked",
            "pending",
            "saved",
            "failed",
            "retry available",
            "blocked",
            "double-submit",
            "plain-English",
            "no raw route names",
            "no internal enum codes",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations operator action timing visual contract {required}"
            );
        }

        assert!(route_docs.contains("Operations operator action timing feedback"));
        assert!(route_docs.contains("No new backend route is added"));
        assert!(route_docs.contains("GET /api/operations/command-center"));
        assert!(route_docs.contains("PUT /api/operations/preferences"));
    }

    #[test]
    fn operations_standard_state_contract_is_documented_and_smoked() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "OperationsStandardState",
            "operations_standard_state_view",
            "operations_standard_state_kind",
            "operations_standard_state_copy_is_safe",
            "operations-state-standard",
            "operations-state-degraded",
            "operations-state-denied",
            "operations-state-no-results",
        ] {
            assert!(
                source.contains(required),
                "missing Operations standard state source contract {required}"
            );
        }

        for required_state in [
            "\"loading\"",
            "\"empty\"",
            "\"error\"",
            "\"degraded\"",
            "\"denied\"",
            "\"no-results\"",
        ] {
            assert!(
                source.contains(required_state),
                "missing Operations standard state token {required_state}"
            );
        }

        for required in [
            "--ops-state-degraded-bg",
            "--ops-state-denied-bg",
            "--ops-state-no-results-bg",
            ".operations-state-standard",
            ".operations-state-standard[data-state=\"loading\"]",
            ".operations-state-standard[data-state=\"empty\"]",
            ".operations-state-standard[data-state=\"error\"]",
            ".operations-state-standard[data-state=\"degraded\"]",
            ".operations-state-standard[data-state=\"denied\"]",
            ".operations-state-standard[data-state=\"no-results\"]",
            ".operations-state-degraded",
            ".operations-state-denied",
            ".operations-state-no-results",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations standard state CSS contract {required}"
            );
        }

        for required in [
            "assertStandardOperationsStates",
            "expectStandardStateTokens",
            "expectStandardStateLayout",
            "expectStandardStateLanguage",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations standard state smoke coverage {required}"
            );
        }

        for required in [
            "Standard State Rules",
            "No records",
            "Loading",
            "Request failed",
            "Degraded",
            "Permission denied",
            "No matching results",
            "partially available data",
            "operator-safe next steps",
            "must not expose restricted routes",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations standard state visual contract {required}"
            );
        }

        assert!(route_docs
            .contains("Operations standard empty loading error degraded unauthorized states"));
        assert!(route_docs.contains("No new backend route is added"));
        assert!(route_docs.contains("GET /api/operations/command-center"));
    }

    #[test]
    fn operations_print_export_visual_sanity_contract_is_documented_and_smoked() {
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "--ops-export-paper-bg",
            "--ops-export-paper-fg",
            "--ops-export-paper-border",
            ".operations-export-surface",
            ".operations-print-surface",
            ".document-preview-panel",
            ".document-preview-frame",
            "@media print",
            "print-color-adjust: exact",
            "box-shadow: none",
            ".app-shell",
            ".side-rail",
            ".top-bar",
            ".feature-header",
            ".operator-action-feedback-stack",
            ".operations-export-controls",
            ".operations-export-content",
            ".operations-export-redacted",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations print/export CSS contract {required}"
            );
        }

        for required in [
            "assertPrintExportVisualSanity",
            "expectPrintExportTokens",
            "expectPrintMediaContract",
            "expectExportControlsSeparatedFromContent",
            "expectPreviewAndDownloadSurfacesReadable",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations print/export smoke coverage {required}"
            );
        }

        for required in [
            "Print And Export Visual Sanity Rules",
            "downloaded reports",
            "document previews",
            "printable views",
            "dark UI chrome",
            "readable contrast",
            "company identity",
            "restricted fields",
            "export UI controls separate",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations print/export visual contract {required}"
            );
        }

        assert!(route_docs.contains("Operations print and export visual sanity"));
        assert!(route_docs.contains("No new backend route is added"));
        assert!(route_docs.contains("GET /api/search/export"));
        assert!(route_docs.contains("GET /api/loadboard/loads/export"));
        assert!(route_docs.contains("POST /api/operations/exports"));
        assert!(route_docs.contains("POST /api/documents/export"));
        assert!(route_docs.contains("POST /api/documents/:id/download"));
        assert!(route_docs.contains("POST /api/document-templates/:template_id/export"));
    }

    #[test]
    fn operations_panel_export_controls_are_wired_permission_aware_and_smoked() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_EXPORTS_ROUTE",
            "OperationsExportRequest",
            "OperationsExportResponse",
            "OperationsExportState",
            "operations_export_payload",
            "operations_export_idempotency_key",
            "operations_export_idempotency_key_with_timestamp",
            "post_operations_export",
            ".header(\"idempotency-key\", &idempotency_key)",
            "operations_export_permission_denied_message",
            "operations_export_button_label",
            "operations-export-controls",
            "data-export-dataset",
            "Download ready",
            "Export not available",
        ] {
            assert!(
                source.contains(required),
                "missing Operations panel export UI contract {required}"
            );
        }

        for required in [
            ".operations-export-controls",
            ".operations-export-button",
            ".operations-export-status",
            "data-export-state",
            "--ops-action-pending-bg",
            "--ops-action-saved-bg",
            "--ops-action-failed-bg",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations panel export style contract {required}"
            );
        }

        for required in [
            "POST /api/operations/exports",
            "GET /api/operations/exports/:export_id/download",
            "Operations panel export controls",
            "command_center",
            "exceptions",
            "data_quality",
            "operations.export",
            "permission-aware",
            "disabled",
            "pending",
            "success",
            "failure",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations panel export route doc {required}"
            );
        }

        for required in [
            "assertOperationsExportControls",
            "Export command center",
            "Export exceptions",
            "Export data quality",
            "/api/operations/exports",
            "download_url",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations panel export smoke coverage {required}"
            );
        }

        let payload = operations_export_payload("command_center", "csv", 75);
        assert_eq!(payload.dataset, "command_center");
        assert_eq!(payload.format, "csv");
        assert_eq!(payload.limit, Some(75));
        assert_eq!(payload.reason, "Operations panel export");
        assert_eq!(
            operations_export_idempotency_key_with_timestamp(&payload, 12345),
            "operations-export:command_center:csv:75:12345"
        );

        assert_eq!(
            operations_export_permission_denied_message(false),
            Some("Export not available")
        );
        assert_eq!(operations_export_permission_denied_message(true), None);

        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Idle),
            "Export command center"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Pending),
            "Exporting"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Ready),
            "Download ready"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Failed),
            "Retry export"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Denied),
            "Export not available"
        );
    }

    #[test]
    fn operations_required_subroute_workflows_are_surfaced_and_smoked() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "operations_workflow_initial_states",
            "operations_workflow_control_view",
            "get_operations_workflow_summary",
            "operations_workflow_control_allowed",
            "operations_workflow_control_hidden",
            "operations_workflow_unavailable_reason",
            "operations_permissions_allow_read",
            "operations-workflow-surface",
            "operations-workflow-control",
            "data-workflow-route",
            "data-mutation-route",
            "Review exceptions",
            "Saved views",
            "SLA rules",
            "Reason codes",
            "Handoffs",
            "Supervisor reviews",
            "Data quality",
            "Legal hold policy",
            "Activity",
            "Visibility contract",
            "Observability",
            "Audit",
            "Bulk review",
            OPERATIONS_EXCEPTIONS_ROUTE,
            OPERATIONS_SAVED_VIEWS_ROUTE,
            OPERATIONS_SLA_RULES_ROUTE,
            OPERATIONS_REASON_CODES_ROUTE,
            OPERATIONS_HANDOFFS_ROUTE,
            OPERATIONS_SUPERVISOR_REVIEWS_ROUTE,
            OPERATIONS_DATA_QUALITY_ROUTE,
            OPERATIONS_RETENTION_POLICY_ROUTE,
            OPERATIONS_ACTIVITY_ROUTE,
            OPERATIONS_VISIBILITY_CONTRACT_ROUTE,
            OPERATIONS_OBSERVABILITY_ROUTE,
            OPERATIONS_AUDIT_ROUTE,
            OPERATIONS_LEGAL_HOLDS_ROUTE,
            OPERATIONS_BULK_REVIEW_ROUTE,
        ] {
            assert!(
                source.contains(required),
                "missing Operations subroute workflow source contract {required}"
            );
        }

        for required in [
            ".operations-workflow-surface",
            ".operations-workflow-control",
            ".operations-workflow-button",
            ".operations-workflow-status",
            "data-workflow-state",
            "--ops-border-strong",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations subroute workflow style contract {required}"
            );
        }

        for required in [
            "assertOperationsWorkflowControls",
            "Review exceptions",
            "Saved views",
            "SLA rules",
            "Reason codes",
            "Handoffs",
            "Supervisor reviews",
            "Data quality",
            "Legal hold policy",
            "Activity",
            "Visibility contract",
            "Observability",
            "Audit",
            "Bulk review",
            "/api/operations/exceptions",
            "/api/operations/saved-views",
            "/api/operations/sla-rules",
            "/api/operations/reason-codes",
            "/api/operations/handoffs",
            "/api/operations/supervisor-reviews",
            "/api/operations/data-quality",
            "/api/operations/retention-policy",
            "/api/operations/activity",
            "/api/operations/visibility-contract",
            "/api/operations/observability",
            "/api/operations/audit",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations subroute workflow smoke contract {required}"
            );
        }

        for required in [
            "Operations panel workflow controls",
            "GET /api/operations/exceptions",
            "GET /api/operations/saved-views",
            "GET /api/operations/sla-rules",
            "GET /api/operations/reason-codes",
            "GET /api/operations/handoffs",
            "GET /api/operations/supervisor-reviews",
            "GET /api/operations/data-quality",
            "GET /api/operations/retention-policy",
            "POST /api/operations/legal-holds",
            "GET /api/operations/activity",
            "GET /api/operations/visibility-contract",
            "GET /api/operations/observability",
            "POST /api/operations/bulk-review",
            "GET /api/operations/audit",
            "permission-aware",
            "admin/governance-only",
            "plain-English",
            "Operations role visibility expectations",
            "hidden",
            "Workflow not available",
            "Select records before bulk review",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations subroute workflow route doc {required}"
            );
        }

        let controls = operations_workflow_initial_states();
        assert_eq!(controls.len(), 18);
        assert!(controls.iter().any(|control| control.id == "exceptions"));
        assert!(controls
            .iter()
            .any(|control| control.id == "bulk_review" && control.mutation_only));
        assert!(operations_workflow_control_allowed(
            controls
                .iter()
                .find(|control| control.id == "audit")
                .unwrap(),
            &["search.admin".to_string()]
        ));
        assert!(!operations_workflow_control_allowed(
            controls
                .iter()
                .find(|control| control.id == "audit")
                .unwrap(),
            &["search.read".to_string()]
        ));
        assert_eq!(
            operations_workflow_summary_label(
                "Exceptions",
                &serde_json::json!({"exceptions": [{ "id": "one" }]})
            ),
            "Exceptions: 1 item"
        );
    }

    #[test]
    fn operations_role_visibility_contract_matches_backend_permissions() {
        let controls = operations_workflow_initial_states();
        let control = |id: &str| controls.iter().find(|control| control.id == id).unwrap();
        let read_only = vec!["search.read".to_string()];
        let no_access = Vec::<String>::new();
        let admin = vec!["operations.admin".to_string()];
        let exporter = vec!["operations.export".to_string()];
        let legal_hold = vec![
            "search.read".to_string(),
            "operations.legal_hold".to_string(),
        ];
        let audit = vec!["search.read".to_string(), "operations.audit".to_string()];
        let bulk = vec![
            "search.read".to_string(),
            "operations.bulk_review".to_string(),
        ];

        assert!(operations_permissions_allow_export(&admin));
        assert!(operations_permissions_allow_export(&exporter));
        assert!(!operations_permissions_allow_export(&read_only));

        assert!(operations_workflow_control_allowed(
            control("exceptions"),
            &read_only
        ));
        assert!(!operations_workflow_control_allowed(
            control("exceptions"),
            &no_access
        ));
        assert!(operations_workflow_control_hidden(
            control("legal_holds"),
            &read_only
        ));
        assert!(!operations_workflow_control_hidden(
            control("legal_holds"),
            &legal_hold
        ));
        assert!(operations_workflow_control_hidden(
            control("audit"),
            &read_only
        ));
        assert!(!operations_workflow_control_hidden(
            control("audit"),
            &audit
        ));
        assert!(operations_workflow_control_hidden(
            control("bulk_review"),
            &read_only
        ));
        assert!(!operations_workflow_control_hidden(
            control("bulk_review"),
            &bulk
        ));
        assert_eq!(
            operations_workflow_unavailable_reason(control("exceptions"), false),
            "Workflow not available"
        );
        assert_eq!(
            operations_workflow_unavailable_reason(control("bulk_review"), true),
            "Select records before bulk review"
        );
    }

    #[test]
    fn operations_empty_production_account_contract_uses_true_empty_state() {
        let route_docs = include_str!("../../../apiroutes.md");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let payload = CommandCenterResponse {
            modules: operations_empty_module_summary_cards(),
            queue: Vec::new(),
            freshness: command_center_default_freshness(),
            feature_degradation: CommandCenterFeatureDegradationPolicy::default(),
            next_cursor: None,
        };

        assert!(operations_empty_production_account_is_safe(&payload));
        let empty_state = operations_empty_production_account_state();
        assert_eq!(empty_state.label, "No records");
        assert_eq!(empty_state.detail, "No work is waiting in this view.");
        assert_eq!(empty_state.next_step, "Refresh or switch queues.");
        assert!(operations_standard_state_copy_is_safe(empty_state));

        for module in payload.modules {
            assert_eq!(module.count, 0);
            assert_eq!(module.blockers, 0);
            assert_eq!(module_severity_label(module.blockers), "Clear");
            assert_eq!(blocker_label(module.blockers), "No blockers");
        }

        for forbidden in [
            "demo row",
            "sample row",
            "placeholder row",
            "fake customer",
            "fake load",
            "fake carrier",
            "/api/",
            "not_found",
            "missing_company_scope",
        ] {
            assert!(
                !empty_state
                    .detail
                    .to_ascii_lowercase()
                    .contains(&forbidden.to_ascii_lowercase()),
                "empty production copy leaked forbidden term {forbidden}"
            );
        }

        for required in [
            "Operations empty production account contract",
            "GET /api/operations/command-center?limit=75",
            "zero modules",
            "zero queue rows",
            "No records",
            "No work is waiting in this view.",
            "no demo data",
            "no placeholder records",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations empty-account route doc {required}"
            );
        }

        for required_smoke in [
            "assertOperationsEmptyProductionAccount",
            "empty production account",
            "zero modules",
            "zero queue rows",
            "No records",
            "No work is waiting in this view.",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing Operations empty-account smoke coverage {required_smoke}"
            );
        }
    }

    #[test]
    fn operations_large_data_scroll_interaction_contract_is_stable() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let payload = operations_large_data_contract_payload(120);

        assert_eq!(payload.queue.len(), 120);
        assert_eq!(payload.modules.len(), 7);
        assert_eq!(payload.next_cursor, Some(120));
        assert!(operations_large_data_contract_is_stable(
            &payload, "ops-075"
        ));
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "blocked",
                Some("loads"),
                &OperationsOwnershipFilters {
                    responsible_role: "dispatcher".to_string(),
                    assignment_state: "manual_assignment_required".to_string(),
                    assignment_source: "fallback_queue".to_string(),
                    blocked_state: "ownership_blocked".to_string(),
                    ..OperationsOwnershipFilters::default()
                },
                Some(120),
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&unresolved_blockers=true&module=loads&responsible_role=dispatcher&assignment_state=manual_assignment_required&assignment_source=fallback_queue&blocked_state=ownership_blocked&cursor=120"
        );

        for required in [
            "operations-table-scroll",
            "command-center-table",
            "command-center-row-selected",
            "command-center-cell",
            "compact_datetime",
            "operations_queue_tabs",
            "selected_item",
            "next_cursor",
        ] {
            assert!(
                source.contains(required),
                "missing high-volume Operations source contract {required}"
            );
        }

        for required_css in [
            ".operations-table-scroll",
            "overflow-x: auto",
            "overflow-y: auto",
            ".command-center-table",
            "min-width: 1180px",
            "table-layout: fixed",
            "position: sticky",
            "text-overflow: ellipsis",
            ".operations-inspector",
            "overflow-y: auto",
            "@media (max-width: 900px)",
            "grid-template-columns: 1fr",
        ] {
            assert!(
                styles.contains(required_css),
                "missing high-volume Operations CSS contract {required_css}"
            );
        }

        for required_smoke in [
            "assertOperationsLargeDataScrollContract",
            "large-data Operations scroll",
            "120",
            "ops-075",
            "route-owned horizontal scroll container",
            "selected row state",
            "next page",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing high-volume Operations smoke contract {required_smoke}"
            );
        }

        for required_doc in [
            "Operations large-data scroll and interaction contract",
            "GET /api/operations/command-center?limit=75",
            "120 row",
            "route-owned horizontal scroll container",
            "sticky headers",
            "cell ellipsis",
            "selected-row state",
            "inspector selection",
            "queue tabs",
            "sort",
            "refresh",
            "next-page",
            "desktop",
            "narrow viewport",
        ] {
            assert!(
                route_docs.contains(required_doc),
                "missing high-volume Operations route doc {required_doc}"
            );
        }
    }

    #[test]
    fn operations_production_copy_cleanup_contract_is_documented_and_smoked() {
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "Production Copy Cleanup Rules",
            "raw route names",
            "raw error codes",
            "internal enum names",
            "placeholder labels",
            "verbose helper copy",
            "engineering-only language",
            "plain-English labels",
            "technical details",
            "Operations, Search, Dashboard, Loads, New Load, Tasks, Load Boards, Tracking, EDI, Documents, Document Templates, Customers, Shippers, Assets, Carriers, and Locations",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations production copy contract text {required}"
            );
        }

        for required_css in [
            ".operations-technical-details",
            "font-size: 0.72rem",
            "color: var(--ops-text-muted)",
            "border: 1px solid var(--ops-border-quiet)",
            ".operations-technical-details summary",
            ".operations-technical-details code",
        ] {
            assert!(
                styles.contains(required_css),
                "missing Operations production copy CSS contract {required_css}"
            );
        }

        for required_smoke in [
            "expectProductionCopyContract",
            "technicalDetailsSelectors",
            "copyForbiddenPatterns",
            "raw route names",
            "raw error codes",
            "internal enum names",
            "placeholder labels",
            "verbose helper copy",
            "engineering-only language",
            "Operations production copy cleanup",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing Operations production copy smoke coverage {required_smoke}"
            );
        }

        assert!(route_docs.contains("Operations production copy cleanup"));
        assert!(route_docs.contains("No backend route was added"));
        assert!(route_docs.contains("existing API routes are preserved unchanged"));
        assert!(route_docs.contains("/operations"));
        assert!(route_docs.contains("/loads/new"));
        assert!(route_docs.contains("/document-templates"));
    }

    #[test]
    fn operations_permission_regression_matrix_aligns_ui_surfaces() {
        let source = include_str!("operations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let matrix = include_str!("../../../docs/operations-permission-regression-matrix.md");

        for required in [
            "Operations Permission Regression Matrix",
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
        ] {
            assert!(
                matrix
                    .to_ascii_lowercase()
                    .contains(&required.to_ascii_lowercase()),
                "missing Operations permission regression matrix UI term {required}"
            );
        }

        for required_role in [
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
                matrix.contains(required_role),
                "missing Operations permission regression role {required_role}"
            );
        }

        for ui_contract in [
            "CommandCenterItem",
            "revenue_impact",
            "selected_item",
            "operations-inspector",
            "operations-table-scroll",
            "command-center-table",
            "Command center unavailable",
            "No selection",
        ] {
            assert!(
                source.contains(ui_contract),
                "missing Operations UI permission contract point {ui_contract}"
            );
        }

        assert!(route_docs.contains("Operations permission regression matrix"));
        assert!(route_docs.contains("docs/operations-permission-regression-matrix.md"));
        assert!(route_docs.contains("GET /api/operations/visibility-contract"));
    }

    #[derive(Clone, Copy, Debug)]
    struct TriSurfaceControlInventoryRow {
        surface: &'static str,
        browser_route: &'static str,
        control_family: &'static str,
        control_key: &'static str,
        mapping_kind: &'static str,
        target: &'static str,
        permission_state: &'static str,
        evidence: &'static str,
    }

    fn tri_surface_control_inventory_rows() -> Vec<TriSurfaceControlInventoryRow> {
        vec![
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "button",
                control_key: "primary-search-refresh",
                mapping_kind: "api-route",
                target: "GET /api/operations/command-center",
                permission_state: "enabled with search.read; otherwise auth-disabled",
                evidence: "command-center-refresh-controls",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "link",
                control_key: "selected-related-records",
                mapping_kind: "safe-browser-navigation",
                target: "/loads/:id, /tasks/:id, /documents/:id, /customers/:id",
                permission_state: "records redacted or disabled when permission-hidden",
                evidence: "GET /api/operations/command-center/:item_id/related-records",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "tab",
                control_key: "queue-tabs",
                mapping_kind: "local-only",
                target: "operations_queue_tabs",
                permission_state: "tab choices filter visible queue data only",
                evidence: "queue-tabs",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "filter",
                control_key: "queue-filter-strip",
                mapping_kind: "api-route",
                target: "GET /api/operations/command-center?limit=75&sort=priority_desc",
                permission_state: "permission-scoped server query",
                evidence: "command_center_url_with_filters",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "export-control",
                control_key: "operations-export-controls",
                mapping_kind: "api-route",
                target: "POST /api/operations/exports",
                permission_state: "disabled without operations.export or scoped export permission",
                evidence: "operations_export_control_view",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "saved-view-control",
                control_key: "command-center-saved-view-toolbar",
                mapping_kind: "api-route",
                target: "GET /api/operations/saved-views; PUT /api/operations/saved-views; DELETE /api/operations/saved-views/:view_id",
                permission_state: "readable for search.read; mutation buttons disabled without write permission",
                evidence: "command-center-saved-view-toolbar",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "alert-control",
                control_key: "observability-and-activity-alerts",
                mapping_kind: "api-route",
                target: "GET /api/operations/observability; GET /api/operations/activity",
                permission_state: "visible only to authorized Operations readers",
                evidence: "GET /api/operations/observability",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "inspector-action",
                control_key: "selected-permitted-actions",
                mapping_kind: "api-route",
                target: "GET /api/operations/command-center/:item_id/permitted-actions",
                permission_state: "actions rendered only when returned as permitted",
                evidence: "selected_item",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "bulk-action",
                control_key: "bulk-review",
                mapping_kind: "api-route",
                target: "POST /api/operations/bulk-review",
                permission_state: "hidden or disabled without bulk-review permission",
                evidence: "bulk_review",
            },
            TriSurfaceControlInventoryRow {
                surface: "command-center",
                browser_route: "/operations",
                control_family: "refresh-action",
                control_key: "command-center-refresh",
                mapping_kind: "api-route",
                target: "GET /api/operations/command-center",
                permission_state: "safe reload action for authorized readers",
                evidence: "Refreshing",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "button",
                control_key: "run-search",
                mapping_kind: "safe-browser-navigation",
                target: "/search?q={query}&scope={scope}",
                permission_state: "scope buttons disabled when permission is missing",
                evidence: "primary-action",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "link",
                control_key: "selected-result-open",
                mapping_kind: "api-route",
                target: "POST /api/search/open",
                permission_state: "open action uses permission-scoped backend resolution",
                evidence: "OpenSelected",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "tab",
                control_key: "scope-tabs",
                mapping_kind: "safe-browser-navigation",
                target: "/search?scope=all|loads|events|network|customers|carriers|locations",
                permission_state: "individual scope tabs disabled by can_use_scope",
                evidence: "Search scopes",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "filter",
                control_key: "query-status-date-sort-filters",
                mapping_kind: "api-route",
                target: "GET /api/search",
                permission_state: "server applies tenant and permission filters",
                evidence: "current_params",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "export-control",
                control_key: "export-review-and-download",
                mapping_kind: "api-route",
                target: "GET /api/search/export; POST /api/search/export/review",
                permission_state: "disabled without search export permission",
                evidence: "ExportReviewAction",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "saved-view-control",
                control_key: "saved-views-panel",
                mapping_kind: "api-route",
                target: "GET /api/search/views; POST /api/search/views; PUT /api/search/views/:id; POST /api/search/views/:id/apply; POST /api/search/views/:id/reset; DELETE /api/search/views/:id",
                permission_state: "panel disabled without saved-view permission",
                evidence: "saved-views-toggle",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "alert-control",
                control_key: "search-alerts-panel",
                mapping_kind: "api-route",
                target: "GET /api/search/alerts; POST /api/search/alerts; PUT /api/search/alerts/:id; DELETE /api/search/alerts/:id; POST /api/search/alerts/:id/test",
                permission_state: "panel disabled without alert permission",
                evidence: "search-alerts-toggle",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "inspector-action",
                control_key: "toggle-inspector-open-result",
                mapping_kind: "local-only",
                target: "inspector_open and selected_result",
                permission_state: "selection details are redacted by result payload",
                evidence: "ToggleInspector",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "bulk-action",
                control_key: "multi-select-export-review",
                mapping_kind: "api-route",
                target: "POST /api/search/export/review",
                permission_state: "review denies export when selected records are restricted",
                evidence: "selected_ids",
            },
            TriSurfaceControlInventoryRow {
                surface: "search",
                browser_route: "/search",
                control_family: "refresh-action",
                control_key: "query-refresh",
                mapping_kind: "api-route",
                target: "GET /api/search",
                permission_state: "safe refresh action for authorized scopes",
                evidence: "QueryRefresh",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "button",
                control_key: "command-strip-buttons",
                mapping_kind: "local-only",
                target: "dashboard_command_strip_commands",
                permission_state: "buttons compute disabled state before mutation",
                evidence: "dashboard_command_strip_commands",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "link",
                control_key: "cross-module-drill-in",
                mapping_kind: "safe-browser-navigation",
                target: "/loads/:id, /tasks/:id, /documents/:id, /customers/:id, /carriers/:id",
                permission_state: "redacted and broken links marked disabled",
                evidence: "dashboard_inspector_drill_in_links",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "tab",
                control_key: "dashboard-sections",
                mapping_kind: "safe-browser-navigation",
                target: "/dashboard?section={summary|loads|exceptions|tasks|health|activity}",
                permission_state: "sections filtered by server response and permission",
                evidence: "dashboard_section_filter_url",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "filter",
                control_key: "section-filter-toolbar",
                mapping_kind: "api-route",
                target: "GET /api/dashboard; GET /api/dashboard/loads; GET /api/dashboard/exceptions; GET /api/dashboard/tasks",
                permission_state: "server applies dashboard route permissions",
                evidence: "dashboard_filter_keys",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "export-control",
                control_key: "dashboard-export-review",
                mapping_kind: "api-route",
                target: "GET /api/dashboard/export; POST /api/dashboard/export/review",
                permission_state: "disabled without exportable records or permission",
                evidence: "dashboard_export_query_keys",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "saved-view-control",
                control_key: "dashboard-layouts",
                mapping_kind: "api-route",
                target: "GET /api/dashboard/layouts; POST /api/dashboard/layouts; PUT /api/dashboard/layouts/:layout_id; DELETE /api/dashboard/layouts/:layout_id",
                permission_state: "layout mutations use dashboard permission registry",
                evidence: "DASHBOARD_LAYOUTS_ROUTE",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "alert-control",
                control_key: "dashboard-alert-rules",
                mapping_kind: "api-route",
                target: "GET /api/dashboard/alert-rules; POST /api/dashboard/alert-rules; POST /api/dashboard/alert-rules/evaluate",
                permission_state: "alert actions are validated and permission checked",
                evidence: "dashboard_alert_rule_payload",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "inspector-action",
                control_key: "dashboard-inspector-actions",
                mapping_kind: "api-route",
                target: "POST /api/dashboard/actions/create-task; POST /api/dashboard/actions/assign; POST /api/dashboard/actions/status; POST /api/dashboard/actions/pin; POST /api/dashboard/actions/correction; POST /api/dashboard/actions/root-cause; POST /api/dashboard/actions/escalate; POST /api/dashboard/actions/shift-handoff; POST /api/dashboard/actions/push-loadboard; POST /api/dashboard/manager-notes",
                permission_state: "actions rendered disabled or hidden unless permitted",
                evidence: "dashboard_inspector_action_controls",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "bulk-action",
                control_key: "dashboard-bulk-preview-confirm",
                mapping_kind: "api-route",
                target: "POST /api/dashboard/bulk/review; POST /api/dashboard/bulk",
                permission_state: "preview is required before confirmed bulk mutation",
                evidence: "dashboard_bulk_review",
            },
            TriSurfaceControlInventoryRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                control_family: "refresh-action",
                control_key: "dashboard-refresh",
                mapping_kind: "api-route",
                target: "POST /api/dashboard/refresh",
                permission_state: "safe refresh uses route permission registry",
                evidence: "DASHBOARD_REFRESH_ROUTE",
            },
        ]
    }

    fn tri_surface_required_control_families() -> [&'static str; 10] {
        [
            "button",
            "link",
            "tab",
            "filter",
            "export-control",
            "saved-view-control",
            "alert-control",
            "inspector-action",
            "bulk-action",
            "refresh-action",
        ]
    }

    fn tri_surface_row_has_valid_mapping(row: &TriSurfaceControlInventoryRow) -> bool {
        matches!(
            row.mapping_kind,
            "api-route" | "safe-browser-navigation" | "local-only" | "permission-disabled"
        ) && !row.target.trim().is_empty()
            && !row.permission_state.trim().is_empty()
            && !row.evidence.trim().is_empty()
            && row.browser_route.starts_with('/')
    }

    #[test]
    fn operations_tri_surface_button_route_inventory_covers_visible_control_families() {
        let operations_source = include_str!("operations.rs");
        let search_source = include_str!("search.rs");
        let dashboard_source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let inventory_docs =
            include_str!("../../../docs/operations-tri-surface-button-route-inventory.md");
        let rows = tri_surface_control_inventory_rows();

        for surface in ["command-center", "search", "dashboard"] {
            for family in tri_surface_required_control_families() {
                assert!(
                    rows.iter()
                        .any(|row| row.surface == surface && row.control_family == family),
                    "missing {surface} {family} inventory row"
                );
            }
        }

        for row in &rows {
            assert!(
                tri_surface_row_has_valid_mapping(row),
                "invalid inventory mapping for {} {}",
                row.surface,
                row.control_key
            );
            assert!(
                inventory_docs.contains(row.control_key),
                "inventory docs missing control key {}",
                row.control_key
            );
            assert!(
                inventory_docs.contains(row.target),
                "inventory docs missing target {}",
                row.target
            );
        }

        for required_source_marker in [
            "operations_export_control_view",
            "operations_workflow_control_view",
            "command-center-saved-view-toolbar",
            "SearchShortcutAction",
            "saved-views-toggle",
            "search-alerts-toggle",
            "dashboard_command_strip_commands",
            "dashboard_inspector_action_controls",
            "dashboard_bulk_review",
        ] {
            assert!(
                operations_source.contains(required_source_marker)
                    || search_source.contains(required_source_marker)
                    || dashboard_source.contains(required_source_marker),
                "missing tri-surface source marker {required_source_marker}"
            );
        }

        for required_route in [
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
            "POST /api/operations/bulk-review",
            "GET /api/operations/saved-views",
            "GET /api/search",
            "POST /api/search/open",
            "GET /api/search/export",
            "POST /api/search/export/review",
            "GET /api/search/views",
            "GET /api/search/alerts",
            "GET /api/dashboard",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/export",
            "POST /api/dashboard/export/review",
            "POST /api/dashboard/bulk/review",
            "POST /api/dashboard/actions/correction",
        ] {
            assert!(
                route_docs.contains(required_route),
                "route docs missing tri-surface route {required_route}"
            );
            assert!(
                inventory_docs.contains(required_route),
                "inventory docs missing tri-surface route {required_route}"
            );
        }

        assert!(route_docs.contains("operations_tri_surface_button_route_inventory"));
        assert!(route_docs.contains("docs/operations-tri-surface-button-route-inventory.md"));
        assert!(inventory_docs.contains("No backend route was added"));
        assert!(inventory_docs
            .contains("No build, push, deploy, or IBM action is part of this inventory"));
    }

    #[derive(Clone, Copy, Debug)]
    struct TriSurfaceNavigationCleanupRow {
        surface: &'static str,
        control_key: &'static str,
        visible_control: &'static str,
        navigation_kind: &'static str,
        safe_target: &'static str,
        operator_copy: &'static str,
        disabled_state: &'static str,
        source_marker: &'static str,
    }

    fn tri_surface_navigation_cleanup_rows() -> Vec<TriSurfaceNavigationCleanupRow> {
        vec![
            TriSurfaceNavigationCleanupRow {
                surface: "command-center",
                control_key: "command-center-related-record-link",
                visible_control: "related record link",
                navigation_kind: "browser-route",
                safe_target: "/loads/:id",
                operator_copy: "Open source",
                disabled_state: "Restricted records render without href",
                source_marker: "command_center_is_browser_route",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "command-center",
                control_key: "command-center-audit-export-download",
                visible_control: "audit export action",
                navigation_kind: "safe-download",
                safe_target: "GET /api/operations/command-center/:item_id/audit/export",
                operator_copy: "Download audit",
                disabled_state: "Export action hidden unless export_permitted",
                source_marker: "export_permitted",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "command-center",
                control_key: "command-center-workflow-api-action",
                visible_control: "workflow route action",
                navigation_kind: "api-action-button",
                safe_target: "POST /api/operations/bulk-review",
                operator_copy: "Review selected work",
                disabled_state: "Disabled until records and permission are present",
                source_marker: "operations_workflow_control_view",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "search",
                control_key: "search-result-open-action",
                visible_control: "selected result open action",
                navigation_kind: "api-action-button",
                safe_target: "POST /api/search/open",
                operator_copy: "Open selected",
                disabled_state: "Disabled when selected result is restricted",
                source_marker: "OpenSelected",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "search",
                control_key: "search-scope-navigation",
                visible_control: "scope tab",
                navigation_kind: "browser-route",
                safe_target: "/search?scope=loads",
                operator_copy: "Loads",
                disabled_state: "Disabled by can_use_scope when permission is missing",
                source_marker: "Search scopes",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "search",
                control_key: "search-export-download",
                visible_control: "export download action",
                navigation_kind: "safe-download",
                safe_target: "GET /api/search/export",
                operator_copy: "Export",
                disabled_state: "Disabled without export permission or review confirmation",
                source_marker: "ExportReviewAction",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "dashboard",
                control_key: "dashboard-drill-in-link",
                visible_control: "drill-in link",
                navigation_kind: "browser-route",
                safe_target: "/loads/:id",
                operator_copy: "Open",
                disabled_state: "Redacted or broken links render disabled",
                source_marker: "dashboard_safe_href",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "dashboard",
                control_key: "dashboard-inspector-api-action",
                visible_control: "inspector action",
                navigation_kind: "api-action-button",
                safe_target: "POST /api/dashboard/actions/create-task",
                operator_copy: "Create task",
                disabled_state: "Rendered only when dashboard_inspector_action_controls permits it",
                source_marker: "dashboard_inspector_action_controls",
            },
            TriSurfaceNavigationCleanupRow {
                surface: "dashboard",
                control_key: "dashboard-export-download",
                visible_control: "export download action",
                navigation_kind: "safe-download",
                safe_target: "GET /api/dashboard/export",
                operator_copy: "Export",
                disabled_state: "Disabled without exportable records or permission",
                source_marker: "dashboard_export_url_for_query",
            },
        ]
    }

    fn tri_surface_navigation_row_is_safe(row: &TriSurfaceNavigationCleanupRow) -> bool {
        let valid_kind = matches!(
            row.navigation_kind,
            "browser-route" | "safe-download" | "api-action-button" | "local-state"
        );
        let target_is_valid = match row.navigation_kind {
            "browser-route" => {
                row.safe_target.starts_with('/') && !row.safe_target.starts_with("/api/")
            }
            "safe-download" => row.safe_target.starts_with("GET /api/"),
            "api-action-button" => {
                row.safe_target.starts_with("POST /api/")
                    || row.safe_target.starts_with("PUT /api/")
                    || row.safe_target.starts_with("PATCH /api/")
                    || row.safe_target.starts_with("DELETE /api/")
            }
            "local-state" => !row.safe_target.starts_with("/api/"),
            _ => false,
        };

        valid_kind
            && target_is_valid
            && !row.operator_copy.contains("/api/")
            && !row.operator_copy.contains("POST ")
            && !row.operator_copy.contains("GET ")
            && !row.disabled_state.trim().is_empty()
            && !row.source_marker.trim().is_empty()
    }

    #[test]
    fn operations_tri_surface_navigation_cleanup_blocks_raw_api_links_and_debug_copy() {
        let operations_source = include_str!("operations.rs");
        let search_source = include_str!("search.rs");
        let dashboard_source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let cleanup_docs =
            include_str!("../../../docs/operations-tri-surface-navigation-raw-link-cleanup.md");
        let rows = tri_surface_navigation_cleanup_rows();

        for surface in ["command-center", "search", "dashboard"] {
            assert!(
                rows.iter().any(|row| row.surface == surface),
                "missing navigation cleanup row for {surface}"
            );
        }

        for kind in ["browser-route", "safe-download", "api-action-button"] {
            assert!(
                rows.iter().any(|row| row.navigation_kind == kind),
                "missing navigation cleanup kind {kind}"
            );
        }

        for row in &rows {
            assert!(
                tri_surface_navigation_row_is_safe(row),
                "unsafe navigation cleanup mapping for {} {}",
                row.surface,
                row.control_key
            );
            assert!(
                cleanup_docs.contains(row.control_key),
                "cleanup docs missing control key {}",
                row.control_key
            );
            assert!(
                cleanup_docs.contains(row.safe_target),
                "cleanup docs missing safe target {}",
                row.safe_target
            );
            assert!(
                cleanup_docs.contains(row.operator_copy),
                "cleanup docs missing operator copy {}",
                row.operator_copy
            );
            assert!(
                operations_source.contains(row.source_marker)
                    || search_source.contains(row.source_marker)
                    || dashboard_source.contains(row.source_marker),
                "missing source marker {}",
                row.source_marker
            );
        }

        for forbidden_copy in [
            "raw /api links in anchors",
            "mutation URLs in cards",
            "internal enum values",
            "SQL labels",
            "provider payload labels",
            "debug copy",
        ] {
            assert!(
                cleanup_docs.contains(forbidden_copy),
                "cleanup docs missing forbidden copy rule {forbidden_copy}"
            );
        }

        assert!(operations_source.contains("!command_center_is_browser_route"));
        assert!(dashboard_source.contains("!href.starts_with(\"/api/\")"));
        assert!(route_docs.contains("operations_tri_surface_navigation_raw_link_cleanup"));
        assert!(route_docs.contains("docs/operations-tri-surface-navigation-raw-link-cleanup.md"));
        assert!(cleanup_docs.contains("No backend route was added"));
        assert!(
            cleanup_docs.contains("No build, push, deploy, or IBM action is part of this cleanup")
        );
    }

    #[test]
    fn operations_async_continuations_are_safe_after_route_disposal() {
        let source = include_str!("operations.rs");
        let operations_page = source
            .split("pub fn OperationsPage()")
            .nth(1)
            .and_then(|section| section.split("fn operations_queue_tabs").next())
            .expect("OperationsPage source");
        let command_center_refresh = operations_page
            .split("spawn_local(async move {")
            .nth(1)
            .and_then(|section| section.split("let auto_refresh_interval_for_effect").next())
            .expect("command center refresh async block");
        let preferences_load = operations_page
            .split("Request::get(OPERATIONS_PREFERENCES_ROUTE)")
            .nth(1)
            .and_then(|section| {
                section
                    .split("Request::get(OPERATIONS_SAVED_VIEWS_ROUTE)")
                    .next()
            })
            .expect("preferences load async block");
        let saved_views_load = operations_page
            .split("Request::get(OPERATIONS_SAVED_VIEWS_ROUTE)")
            .nth(1)
            .and_then(|section| section.split("if !saved_views_loaded.get()").next())
            .expect("saved views load async block");
        let session_load = operations_page
            .split("Request::get(OPERATIONS_SESSION_ROUTE)")
            .nth(1)
            .and_then(|section| section.split("let selected = selected_item.get()").next())
            .expect("session load async block");
        let selected_hydration = operations_page
            .split("fetch_command_center_selected_hydration(&item_id).await")
            .nth(1)
            .and_then(|section| section.split("view!").next())
            .expect("selected hydration async block");

        assert!(
            operations_page.contains("on_cleanup(move ||"),
            "OperationsPage must cancel interval state on route disposal"
        );
        assert!(
            command_center_refresh.contains("try_get_untracked")
                && command_center_refresh.contains("try_set")
                && command_center_refresh.contains("try_update"),
            "command center refresh async continuation must use fallible signal access"
        );
        assert!(
            preferences_load.contains("try_set"),
            "preferences load continuation must not hard-set disposed page signals"
        );
        assert!(
            saved_views_load.contains("try_set"),
            "saved views load continuation must not hard-set disposed page signals"
        );
        assert!(
            session_load.contains("try_set"),
            "session load continuation must not hard-set disposed page signals"
        );
        assert!(
            selected_hydration.contains("try_update"),
            "selected hydration continuation must not hard-update disposed page signals"
        );
    }

    #[derive(Clone, Copy, Debug)]
    struct TriSurfaceApiFailureMatrixRow {
        surface: &'static str,
        workflow: &'static str,
        route_family: &'static str,
        success_evidence: &'static str,
        loading_evidence: &'static str,
        empty_evidence: &'static str,
        degraded_evidence: &'static str,
        unauthorized_evidence: &'static str,
        forbidden_evidence: &'static str,
        rate_limited_evidence: &'static str,
        validation_failure_evidence: &'static str,
        server_failure_evidence: &'static str,
        unavailable_evidence: &'static str,
        retry_evidence: &'static str,
        permission_denial_evidence: &'static str,
        no_blank_screen_evidence: &'static str,
    }

    fn tri_surface_api_failure_matrix_rows() -> Vec<TriSurfaceApiFailureMatrixRow> {
        vec![
            TriSurfaceApiFailureMatrixRow {
                surface: "command-center",
                workflow: "tab load and refresh",
                route_family: "GET /api/operations/command-center",
                success_evidence: "CommandCenterResponse",
                loading_evidence: "Loading",
                empty_evidence: "No selection",
                degraded_evidence: "command_center_freshness_label(\"degraded\")",
                unauthorized_evidence: "operations-state-denied",
                forbidden_evidence: "operations-state-denied",
                rate_limited_evidence: "Retry after refresh or route recovery.",
                validation_failure_evidence: "Command center unavailable",
                server_failure_evidence: "Command center unavailable",
                unavailable_evidence: "Freshness unavailable.",
                retry_evidence: "refresh_pending",
                permission_denial_evidence: "Permission hidden",
                no_blank_screen_evidence: "operations-state-standard",
            },
            TriSurfaceApiFailureMatrixRow {
                surface: "command-center",
                workflow: "export, inspector, saved-view, alert, and bulk workflows",
                route_family: "POST /api/operations/exports; GET /api/operations/saved-views; GET /api/operations/observability; GET /api/operations/activity; GET /api/operations/command-center/:item_id/permitted-actions; POST /api/operations/bulk-review",
                success_evidence: "operations_export_control_view",
                loading_evidence: "Checking source freshness.",
                empty_evidence: "empty production copy",
                degraded_evidence: "operations-state-degraded",
                unauthorized_evidence: "operations_bulk_review_not_permitted",
                forbidden_evidence: "operations_workflow_control_hidden",
                rate_limited_evidence: "operations_command_center_request_update_rate_limited",
                validation_failure_evidence: "operations_bulk_review_validation_failed",
                server_failure_evidence: "Route unavailable.",
                unavailable_evidence: "operations_workflow_unavailable_reason",
                retry_evidence: "retry_available",
                permission_denial_evidence: "not_permitted",
                no_blank_screen_evidence: "operations-inspector",
            },
            TriSurfaceApiFailureMatrixRow {
                surface: "search",
                workflow: "tab load, refresh, inspector, saved-view, alert, health, recent, and export workflows",
                route_family: "GET /api/search; POST /api/search/open; GET /api/search/export; POST /api/search/export/review; GET /api/search/views; POST /api/search/views; PUT /api/search/views/:id; POST /api/search/views/:id/apply; POST /api/search/views/:id/reset; DELETE /api/search/views/:id; GET /api/search/alerts; POST /api/search/alerts; PUT /api/search/alerts/:id; DELETE /api/search/alerts/:id; POST /api/search/alerts/:id/test; GET /api/search/health; GET /api/search/recent",
                success_evidence: "SearchResultsResponse",
                loading_evidence: "Searching",
                empty_evidence: "search_empty_state",
                degraded_evidence: "search_health_state_label(\"delayed\")",
                unauthorized_evidence: "authentication_required",
                forbidden_evidence: "forbidden",
                rate_limited_evidence: "export_error_message(429",
                validation_failure_evidence: "invalid_query",
                server_failure_evidence: "Search unavailable",
                unavailable_evidence: "panel_error_message",
                retry_evidence: "SearchShortcutAction::Retry",
                permission_denial_evidence: "can_use_scope",
                no_blank_screen_evidence: "search-stack",
            },
            TriSurfaceApiFailureMatrixRow {
                surface: "dashboard",
                workflow: "tab load, refresh, export, inspector, saved-view, alert, and action workflows",
                route_family: "GET /api/dashboard; GET /api/dashboard/loads; GET /api/dashboard/exceptions; GET /api/dashboard/tasks; POST /api/dashboard/refresh; GET /api/dashboard/export; POST /api/dashboard/export/review; GET /api/dashboard/layouts; POST /api/dashboard/layouts; GET /api/dashboard/alert-rules; POST /api/dashboard/alert-rules; POST /api/dashboard/alert-rules/evaluate; GET /api/dashboard/records/:record_kind/:record_id; POST /api/dashboard/actions/create-task; POST /api/dashboard/bulk/review; POST /api/dashboard/bulk",
                success_evidence: "DashboardDataState",
                loading_evidence: "dashboard_loading",
                empty_evidence: "DashboardDataState::empty",
                degraded_evidence: "dashboard-route-family-degraded",
                unauthorized_evidence: "response.status() == 401",
                forbidden_evidence: "response.status() == 403",
                rate_limited_evidence: "Action unavailable",
                validation_failure_evidence: "Record unavailable",
                server_failure_evidence: "dashboard_unavailable_errors",
                unavailable_evidence: "DashboardRouteFailureState::Unavailable",
                retry_evidence: "dashboard_route_failure_retry_href",
                permission_denial_evidence: "Permission hidden",
                no_blank_screen_evidence: "dashboard-route-failure-map",
            },
        ]
    }

    fn tri_surface_required_failure_states() -> [&'static str; 10] {
        [
            "success",
            "loading",
            "empty",
            "degraded",
            "unauthorized",
            "forbidden",
            "rate-limited",
            "validation failure",
            "server failure",
            "unavailable",
        ]
    }

    fn tri_surface_failure_matrix_row_is_complete(row: &TriSurfaceApiFailureMatrixRow) -> bool {
        [
            row.success_evidence,
            row.loading_evidence,
            row.empty_evidence,
            row.degraded_evidence,
            row.unauthorized_evidence,
            row.forbidden_evidence,
            row.rate_limited_evidence,
            row.validation_failure_evidence,
            row.server_failure_evidence,
            row.unavailable_evidence,
            row.retry_evidence,
            row.permission_denial_evidence,
            row.no_blank_screen_evidence,
        ]
        .iter()
        .all(|value| !value.trim().is_empty())
            && row.route_family.contains("/api/")
    }

    #[test]
    fn operations_tri_surface_api_failure_matrix_covers_routes_states_and_safe_copy() {
        let operations_source = include_str!("operations.rs");
        let search_source = include_str!("search.rs");
        let dashboard_source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let matrix_docs =
            include_str!("../../../docs/operations-tri-surface-api-failure-matrix.md");
        let rows = tri_surface_api_failure_matrix_rows();

        for surface in ["command-center", "search", "dashboard"] {
            assert!(
                rows.iter().any(|row| row.surface == surface),
                "missing API failure matrix surface {surface}"
            );
        }

        for state in tri_surface_required_failure_states() {
            assert!(
                matrix_docs.contains(state),
                "matrix docs missing required failure state {state}"
            );
        }

        for row in &rows {
            assert!(
                tri_surface_failure_matrix_row_is_complete(row),
                "incomplete API failure matrix row for {} {}",
                row.surface,
                row.workflow
            );
            assert!(
                matrix_docs.contains(row.workflow),
                "matrix docs missing workflow {}",
                row.workflow
            );
            assert!(
                matrix_docs.contains(row.route_family),
                "matrix docs missing route family {}",
                row.route_family
            );
            assert!(
                operations_source.contains(row.success_evidence)
                    || search_source.contains(row.success_evidence)
                    || dashboard_source.contains(row.success_evidence),
                "missing success evidence {}",
                row.success_evidence
            );
            assert!(
                operations_source.contains(row.retry_evidence)
                    || search_source.contains(row.retry_evidence)
                    || dashboard_source.contains(row.retry_evidence),
                "missing retry evidence {}",
                row.retry_evidence
            );
            assert!(
                operations_source.contains(row.no_blank_screen_evidence)
                    || search_source.contains(row.no_blank_screen_evidence)
                    || dashboard_source.contains(row.no_blank_screen_evidence),
                "missing no-blank-screen evidence {}",
                row.no_blank_screen_evidence
            );
        }

        for forbidden in [
            "stack traces",
            "database errors",
            "provider payloads",
            "credentials",
            "tokens",
            "cookies",
            "authorization headers",
            "raw correlation internals",
        ] {
            assert!(
                matrix_docs.contains(forbidden),
                "matrix docs missing leak prevention term {forbidden}"
            );
        }

        for required_route in [
            "GET /api/operations/command-center",
            "POST /api/operations/exports",
            "GET /api/search",
            "POST /api/search/open",
            "GET /api/dashboard",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/export",
            "POST /api/dashboard/bulk/review",
        ] {
            assert!(route_docs.contains(required_route));
            assert!(matrix_docs.contains(required_route));
        }

        assert!(route_docs.contains("operations_tri_surface_api_failure_matrix"));
        assert!(route_docs.contains("docs/operations-tri-surface-api-failure-matrix.md"));
        assert!(matrix_docs.contains("No backend route was added"));
        assert!(
            matrix_docs.contains("No build, push, deploy, or IBM action is part of this matrix")
        );
    }

    #[derive(Clone, Copy, Debug)]
    struct TriSurfaceRouteDocumentationDriftRow {
        surface: &'static str,
        browser_route: &'static str,
        route_family: &'static str,
        route_class: &'static str,
        backend_marker: &'static str,
        frontend_marker: &'static str,
        smoke_marker: &'static str,
        required_contracts: &'static [&'static str],
    }

    fn tri_surface_route_documentation_drift_rows() -> Vec<TriSurfaceRouteDocumentationDriftRow> {
        vec![
            TriSurfaceRouteDocumentationDriftRow {
                surface: "command-center",
                browser_route: "/operations",
                route_family: "GET /api/operations/command-center",
                route_class: "tab-load-refresh",
                backend_marker: "GET /api/operations/command-center",
                frontend_marker: "GET /api/operations/command-center",
                smoke_marker: "GET /api/operations/command-center",
                required_contracts: &["permission", "redaction", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "command-center",
                browser_route: "/operations",
                route_family: "POST /api/operations/exports",
                route_class: "export",
                backend_marker: "POST /api/operations/exports",
                frontend_marker: "POST /api/operations/exports",
                smoke_marker: "POST /api/operations/exports",
                required_contracts: &["permission", "idempotency", "redaction", "audit"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "command-center",
                browser_route: "/operations",
                route_family: "GET /api/operations/command-center/:item_id/permitted-actions",
                route_class: "inspector-hydration",
                backend_marker: "GET /api/operations/command-center/:item_id/permitted-actions",
                frontend_marker: "permitted-actions",
                smoke_marker: "GET /api/operations/command-center/:item_id/permitted-actions",
                required_contracts: &["permission", "redaction", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "search",
                browser_route: "/search",
                route_family: "GET /api/search",
                route_class: "tab-load-refresh",
                backend_marker: "GET /api/search",
                frontend_marker: "Request::get(&url)",
                smoke_marker: "GET /api/search",
                required_contracts: &["permission", "redaction", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "search",
                browser_route: "/search",
                route_family: "POST /api/search/open",
                route_class: "inspector-action",
                backend_marker: "POST /api/search/open",
                frontend_marker: "POST /api/search/open",
                smoke_marker: "POST /api/search/open",
                required_contracts: &["permission", "redaction", "audit"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "search",
                browser_route: "/search",
                route_family: "GET /api/search/export",
                route_class: "export",
                backend_marker: "GET /api/search/export",
                frontend_marker: "GET /api/search/export",
                smoke_marker: "GET /api/search/export",
                required_contracts: &["permission", "redaction", "audit"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "search",
                browser_route: "/search",
                route_family: "GET /api/search/views",
                route_class: "saved-views",
                backend_marker: "GET  /api/search/views",
                frontend_marker: "GET /api/search/views",
                smoke_marker: "GET /api/search/views",
                required_contracts: &["permission", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "search",
                browser_route: "/search",
                route_family: "GET /api/search/alerts",
                route_class: "alerts",
                backend_marker: "GET  /api/search/alerts",
                frontend_marker: "GET /api/search/alerts",
                smoke_marker: "GET /api/search/alerts",
                required_contracts: &["permission", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                route_family: "GET /api/dashboard",
                route_class: "tab-load-refresh",
                backend_marker: "GET /api/dashboard",
                frontend_marker: "DASHBOARD_DATA_ROUTE",
                smoke_marker: "GET /api/dashboard",
                required_contracts: &["permission", "redaction", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                route_family: "POST /api/dashboard/refresh",
                route_class: "refresh",
                backend_marker: "POST /api/dashboard/refresh",
                frontend_marker: "POST /api/dashboard/refresh",
                smoke_marker: "POST /api/dashboard/refresh",
                required_contracts: &["permission", "csrf", "idempotency", "audit"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                route_family: "GET /api/dashboard/layouts",
                route_class: "layouts",
                backend_marker: "GET /api/dashboard/layouts",
                frontend_marker: "GET /api/dashboard/layouts",
                smoke_marker: "GET /api/dashboard/layouts",
                required_contracts: &["permission", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                route_family: "GET /api/dashboard/alert-rules",
                route_class: "alerts",
                backend_marker: "GET /api/dashboard/alert-rules",
                frontend_marker: "GET /api/dashboard/alert-rules",
                smoke_marker: "GET /api/dashboard/alert-rules",
                required_contracts: &["permission", "redaction", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                route_family: "GET /api/dashboard/records/:record_kind/:record_id",
                route_class: "inspector-hydration",
                backend_marker: "GET /api/dashboard/records/:record_kind/:record_id",
                frontend_marker: "dashboard_record_route",
                smoke_marker: "GET /api/dashboard/records/:record_kind/:record_id",
                required_contracts: &["permission", "redaction", "stable errors"],
            },
            TriSurfaceRouteDocumentationDriftRow {
                surface: "dashboard",
                browser_route: "/dashboard",
                route_family: "POST /api/dashboard/bulk/review",
                route_class: "bulk-action",
                backend_marker: "POST /api/dashboard/bulk/review",
                frontend_marker: "POST /api/dashboard/bulk/review",
                smoke_marker: "POST /api/dashboard/bulk/review",
                required_contracts: &["permission", "csrf", "idempotency", "audit"],
            },
        ]
    }

    fn tri_surface_drift_required_route_classes() -> [&'static str; 8] {
        [
            "tab-load-refresh",
            "export",
            "saved-views",
            "alerts",
            "preferences",
            "layouts",
            "bulk-action",
            "inspector-hydration",
        ]
    }

    #[test]
    fn operations_tri_surface_route_documentation_drift_gate_covers_sources_smoke_and_docs() {
        let operations_source = include_str!("operations.rs");
        let search_source = include_str!("search.rs");
        let dashboard_source = include_str!("dashboard.rs");
        let backend_operations = include_str!("../../../backend/src/api/operations.rs");
        let backend_search = include_str!("../../../backend/src/api/search.rs");
        let backend_dashboard = include_str!("../../../backend/src/api/dashboard.rs");
        let operations_smoke = include_str!("../../../e2e/operations_post_deploy_smoke.spec.ts");
        let search_smoke = include_str!("../../../e2e/search_post_deploy_smoke.spec.ts");
        let dashboard_smoke = include_str!("../../../e2e/dashboard_post_deploy_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let drift_docs =
            include_str!("../../../docs/operations-tri-surface-route-documentation-drift-gate.md");
        let rows = tri_surface_route_documentation_drift_rows();

        for surface in ["command-center", "search", "dashboard"] {
            assert!(
                rows.iter().any(|row| row.surface == surface),
                "missing route drift surface {surface}"
            );
        }

        for class in tri_surface_drift_required_route_classes() {
            assert!(
                drift_docs.contains(class),
                "drift gate docs missing route class {class}"
            );
        }

        for row in &rows {
            assert!(drift_docs.contains(row.browser_route));
            assert!(
                route_docs.contains(row.route_family),
                "apiroutes missing drift-gated route {}",
                row.route_family
            );
            assert!(
                drift_docs.contains(row.route_family),
                "drift docs missing route {}",
                row.route_family
            );
            assert!(
                backend_operations.contains(row.backend_marker)
                    || backend_search.contains(row.backend_marker)
                    || backend_dashboard.contains(row.backend_marker),
                "backend marker missing {}",
                row.backend_marker
            );
            assert!(
                operations_source.contains(row.frontend_marker)
                    || search_source.contains(row.frontend_marker)
                    || dashboard_source.contains(row.frontend_marker),
                "frontend marker missing {}",
                row.frontend_marker
            );
            assert!(
                operations_smoke.contains(row.smoke_marker)
                    || search_smoke.contains(row.smoke_marker)
                    || dashboard_smoke.contains(row.smoke_marker),
                "smoke marker missing {}",
                row.smoke_marker
            );
            for contract in row.required_contracts {
                assert!(
                    drift_docs.contains(contract),
                    "drift docs missing contract {contract} for {}",
                    row.route_family
                );
            }
        }

        for blocker in [
            "undocumented implemented route",
            "stale documented route",
            "frontend call missing smoke coverage",
            "method mismatch",
            "permission mismatch",
            "idempotency mismatch",
            "CSRF mismatch",
            "redaction mismatch",
            "audit mismatch",
        ] {
            assert!(
                drift_docs.contains(blocker),
                "drift docs missing release blocker {blocker}"
            );
        }

        assert!(route_docs.contains("operations_tri_surface_route_documentation_drift_gate"));
        assert!(
            route_docs.contains("docs/operations-tri-surface-route-documentation-drift-gate.md")
        );
        assert!(drift_docs.contains("No backend route was added"));
        assert!(drift_docs.contains("No build, push, deploy, or IBM action is part of this gate"));
    }
}
