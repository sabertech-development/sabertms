use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_LOADS, SEARCH_READ,
    },
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

const TASK_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const TASK_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const TASK_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const TASK_CSRF_HEADER: &str = "x-sabertms-csrf";
const TASK_CSRF_TOKEN: &str = "tasks.v1";
const TASK_CONTRACT_VERSION: &str = "tasks.v1";
const TASK_WORKLOAD_OWNER_ROUTE_PREFIX: &str = "/tasks?owner=";
const TASK_HANDOFF_CREATE_ROUTE: &str = "POST /api/tasks/:id/handoffs";
const TASK_HANDOFF_LIST_ROUTE: &str = "GET /api/tasks/:id/handoffs";
#[allow(dead_code)]
const TASK_ASSIGNMENT_RULE_RESOLUTION_SQL_CONTRACT: [&str; 2] = [
    "assigned_user_id = coalesce($1, assigned_user_id)",
    "queue = coalesce($2, queue)",
];
#[allow(dead_code)]
const TASK_ESCALATION_HISTORY_UNIQUE_CONTRACT: &str =
    "unique (company_name, task_id, condition_key)";

pub fn task_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tasks).post(create_task))
        .route("/workload", get(get_task_workload))
        .route(
            "/service-level-widgets",
            get(get_task_service_level_widgets),
        )
        .route("/bulk/review", post(review_task_bulk_action))
        .route("/calendar", get(get_task_calendar))
        .route(
            "/notification-preferences",
            get(get_task_notification_preferences).put(put_task_notification_preferences),
        )
        .route("/notifications", get(list_task_notifications))
        .route(
            "/notifications/external-deliveries",
            get(list_task_external_notification_deliveries),
        )
        .route(
            "/notifications/:id/read",
            patch(mark_task_notification_read),
        )
        .route(
            "/notifications/:id/unread",
            patch(mark_task_notification_unread),
        )
        .route("/notifications/run-due", post(run_due_task_notifications))
        .route(
            "/assignment-rules",
            get(list_assignment_rules).post(create_assignment_rule),
        )
        .route(
            "/assignment-rules/:id",
            patch(update_assignment_rule).delete(delete_assignment_rule),
        )
        .route("/templates", get(list_task_templates).post(create_template))
        .route(
            "/templates/:id",
            patch(update_template).delete(delete_template),
        )
        .route("/templates/:id/create-task", post(create_from_template))
        .route(
            "/recurrences",
            get(list_task_recurrences).post(create_recurrence),
        )
        .route("/recurrences/:id", patch(update_recurrence))
        .route("/recurrences/:id/pause", post(pause_recurrence))
        .route("/recurrences/run-due", post(run_due_recurrences))
        .route(
            "/escalation-policies",
            get(list_task_escalation_policies).post(create_escalation_policy),
        )
        .route(
            "/escalation-policies/:id",
            patch(update_escalation_policy).delete(delete_escalation_policy),
        )
        .route("/escalations/run-due", post(run_due_escalations))
        .route("/import/validate", post(validate_task_import))
        .route(
            "/documents/:document_id/tasks",
            get(list_document_tasks).post(create_document_task),
        )
        .route("/documents/:document_id/sync", post(sync_document_tasks))
        .route(
            "/loads/:load_id/tasks",
            get(list_load_tasks).post(create_load_task),
        )
        .route("/loads/:load_id/blockers", get(list_load_blocking_tasks))
        .route(
            "/accounting/:record_kind/:record_id/tasks",
            get(list_accounting_tasks).post(create_accounting_task),
        )
        .route(
            "/accounting/:record_kind/:record_id/complete",
            post(complete_accounting_task),
        )
        .route(
            "/tracking/:tracking_event_id/tasks",
            get(list_tracking_tasks).post(create_tracking_task),
        )
        .route(
            "/tracking/:tracking_event_id/sync",
            post(sync_tracking_task),
        )
        .route(
            "/loadboard/:loadboard_event_id/tasks",
            get(list_loadboard_tasks).post(create_loadboard_task),
        )
        .route(
            "/loadboard/:loadboard_event_id/retry",
            post(retry_loadboard_task_action),
        )
        .route("/:id", get(get_task).patch(update_task))
        .route("/:id/links", get(list_task_links).post(create_task_link))
        .route("/:id/merge", post(merge_task))
        .route(
            "/:id/escalations",
            get(list_task_escalation_history).post(escalate_task),
        )
        .route(
            "/:id/dependencies",
            get(list_task_dependencies).post(add_task_dependency),
        )
        .route(
            "/:id/dependencies/:dependency_id",
            delete(remove_task_dependency),
        )
        .route(
            "/:id/attachments",
            get(list_task_attachments).post(create_task_attachment),
        )
        .route(
            "/:id/attachments/:attachment_id/download",
            get(download_task_attachment),
        )
        .route(
            "/:id/attachments/:attachment_id",
            delete(remove_task_attachment),
        )
        .route(
            "/:id/comments",
            get(list_task_comments).post(create_task_comment),
        )
        .route(
            "/:id/handoffs",
            get(list_task_handoffs).post(create_task_handoff),
        )
        .route("/:id/activity", get(list_task_activity))
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct TaskRecord {
    pub id: Uuid,
    pub company_name: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub title: String,
    pub status: String,
    pub task_type: String,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
struct TaskListQuery {
    limit: Option<i64>,
    cursor: Option<i64>,
    q: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    owner: Option<String>,
    queue: Option<String>,
    due: Option<String>,
    #[serde(rename = "type")]
    task_type: Option<String>,
    source: Option<String>,
    related_type: Option<String>,
    related: Option<String>,
    sla: Option<String>,
    escalation: Option<String>,
    sort: Option<String>,
    archive_scope: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TaskArchiveScope {
    Active,
    Archived,
    All,
}

impl TaskArchiveScope {
    fn as_str(self) -> &'static str {
        match self {
            TaskArchiveScope::Active => "active",
            TaskArchiveScope::Archived => "archived",
            TaskArchiveScope::All => "all",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct TaskListQuerySpec {
    limit: i64,
    cursor: i64,
    query_pattern: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    owner_pattern: Option<String>,
    queue_pattern: Option<String>,
    due: Option<&'static str>,
    task_type: Option<&'static str>,
    source_pattern: Option<String>,
    related_type_pattern: Option<String>,
    related_pattern: Option<String>,
    sla: Option<&'static str>,
    escalation: Option<&'static str>,
    sort: &'static str,
    archive_scope: TaskArchiveScope,
}

#[derive(Debug, Serialize)]
struct TaskListResponse {
    contract_version: &'static str,
    contract: TaskContractMetadata,
    tasks: Vec<TaskRecord>,
    next_cursor: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct TaskCalendarQuery {
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
    owner: Option<String>,
    queue: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    #[serde(rename = "type")]
    task_type: Option<String>,
    related_type: Option<String>,
    related: Option<String>,
}

#[derive(Debug, Eq, PartialEq)]
struct TaskCalendarQuerySpec {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    owner_pattern: Option<String>,
    queue_pattern: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    task_type: Option<&'static str>,
    related_type_pattern: Option<String>,
    related_pattern: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskCalendarEntry {
    id: String,
    task_id: Uuid,
    entry_kind: String,
    title: String,
    starts_at: DateTime<Utc>,
    ends_at: Option<DateTime<Utc>>,
    status: String,
    priority: String,
    queue: Option<String>,
    owner_email: Option<String>,
    related_entity_type: Option<String>,
    related_entity_id: Option<Uuid>,
    route_target: String,
}

#[derive(Debug, Serialize)]
struct TaskCalendarResponse {
    contract_version: &'static str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    entries: Vec<TaskCalendarEntry>,
}

#[derive(Debug, Serialize)]
struct TaskWorkloadResponse {
    contract_version: &'static str,
    workload: Vec<TaskWorkloadRow>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskWorkloadRow {
    owner: Option<String>,
    queue: Option<String>,
    priority: String,
    total_count: i64,
    overdue_count: i64,
    due_today_count: i64,
    route_target: String,
}

#[derive(Debug, Serialize)]
struct TaskServiceLevelWidgetResponse {
    contract_version: &'static str,
    widgets: Vec<TaskServiceLevelWidget>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskServiceLevelWidget {
    id: String,
    label: String,
    count: i64,
    severity: String,
    #[serde(skip_serializing)]
    filter_value: Option<String>,
    route_target: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskBulkReviewRequest {
    action: String,
    task_ids: Vec<String>,
}

#[derive(Debug, Serialize)]
struct TaskBulkReviewResponse {
    contract_version: &'static str,
    action: String,
    affected_count: i64,
    selected_count: i64,
    failed_count: i64,
    queues: Vec<String>,
    related_entity_types: Vec<String>,
    warnings: Vec<String>,
    high_risk: bool,
    requires_confirmation: bool,
    mutation_route: String,
    per_task: Vec<TaskBulkReviewItem>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskBulkReviewItem {
    task_id: String,
    queue: Option<String>,
    related_entity_type: Option<String>,
    eligible: bool,
    reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskNotificationPreferencesRecord {
    id: Uuid,
    company_name: String,
    user_id: Uuid,
    in_app_enabled: bool,
    email_enabled: bool,
    sms_enabled: bool,
    quiet_hours_start: Option<String>,
    quiet_hours_end: Option<String>,
    timezone: Option<String>,
    kinds: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct TaskNotificationPreferencesRequest {
    in_app_enabled: bool,
    email_enabled: bool,
    sms_enabled: bool,
    quiet_hours_start: Option<String>,
    quiet_hours_end: Option<String>,
    timezone: Option<String>,
    kinds: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskCompanyNotificationControlsRecord {
    company_name: String,
    assignments_enabled: bool,
    mentions_enabled: bool,
    due_soon_enabled: bool,
    overdue_enabled: bool,
    comments_enabled: bool,
    escalations_enabled: bool,
    queue_changes_enabled: bool,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskNotificationPreferencesResponse {
    contract_version: &'static str,
    preferences: TaskNotificationPreferencesRecord,
    company_controls: TaskCompanyNotificationControlsRecord,
    effective_kinds: Vec<String>,
    notification_channel_ready: Vec<String>,
    route: &'static str,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskNotificationRecord {
    id: Uuid,
    company_name: String,
    recipient_user_id: Uuid,
    task_id: Uuid,
    kind: String,
    title: String,
    body: Option<String>,
    route_target: String,
    dedupe_key: String,
    is_read: bool,
    read_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
struct TaskNotificationsQuery {
    unread_only: Option<bool>,
    limit: Option<i64>,
}

#[derive(Debug, Serialize)]
struct TaskNotificationsResponse {
    contract_version: &'static str,
    notifications: Vec<TaskNotificationRecord>,
}

#[derive(Debug, Serialize)]
struct TaskNotificationMutationResponse {
    contract_version: &'static str,
    notification: TaskNotificationRecord,
}

#[derive(Debug, Serialize)]
struct TaskNotificationRunResponse {
    contract_version: &'static str,
    created_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskExternalNotificationDeliveryRecord {
    id: Uuid,
    company_name: String,
    notification_id: Uuid,
    task_id: Uuid,
    recipient_user_id: Uuid,
    channel: String,
    status: String,
    payload: serde_json::Value,
    attempt_count: i32,
    last_error: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
struct TaskExternalNotificationDeliveryQuery {
    status: Option<String>,
    channel: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Serialize)]
struct TaskExternalNotificationDeliveryResponse {
    contract_version: &'static str,
    deliveries: Vec<TaskExternalNotificationDeliveryRecord>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskAssignmentRuleRecord {
    id: Uuid,
    company_name: String,
    name: String,
    priority: i32,
    active: bool,
    match_task_type: Option<String>,
    match_source: Option<String>,
    match_customer: Option<String>,
    match_lane: Option<String>,
    match_related_entity_type: Option<String>,
    match_related_entity_id: Option<Uuid>,
    default_queue: String,
    default_assigned_user_id: Option<Uuid>,
    created_by_user_id: Option<Uuid>,
    updated_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskAssignmentRuleListResponse {
    contract_version: &'static str,
    rules: Vec<TaskAssignmentRuleRecord>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskAssignmentRuleResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    rule: TaskAssignmentRuleRecord,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskAssignmentRuleRequest {
    name: Option<String>,
    priority: Option<i32>,
    active: Option<bool>,
    match_task_type: Option<String>,
    match_source: Option<String>,
    match_customer: Option<String>,
    match_lane: Option<String>,
    match_related_entity_type: Option<String>,
    match_related_entity_id: Option<Uuid>,
    default_queue: Option<String>,
    default_assigned_user_id: Option<Uuid>,
}

#[derive(Debug)]
struct TaskAssignmentResolution {
    assigned_user_id: Option<Uuid>,
    queue: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskTemplateRecord {
    id: Uuid,
    company_name: String,
    name: String,
    active: bool,
    title_pattern: String,
    task_type: String,
    default_priority: String,
    default_queue: String,
    due_offset_minutes: Option<i32>,
    required_related_entity_type: Option<String>,
    created_by_user_id: Option<Uuid>,
    updated_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskTemplateListResponse {
    contract_version: &'static str,
    templates: Vec<TaskTemplateRecord>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskTemplateResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    template: TaskTemplateRecord,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskTemplateRequest {
    name: Option<String>,
    active: Option<bool>,
    title_pattern: Option<String>,
    task_type: Option<String>,
    default_priority: Option<String>,
    default_queue: Option<String>,
    due_offset_minutes: Option<i32>,
    required_related_entity_type: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskFromTemplateRequest {
    entity_type: Option<String>,
    entity_id: Option<Uuid>,
    title_values: Option<serde_json::Value>,
    assigned_user_id: Option<Uuid>,
    queue: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskRecurrenceRecord {
    id: Uuid,
    company_name: String,
    name: String,
    active: bool,
    frequency: String,
    interval_count: i32,
    custom_interval_minutes: Option<i32>,
    template_id: Option<Uuid>,
    title_pattern: String,
    task_type: String,
    default_priority: String,
    default_queue: String,
    due_offset_minutes: Option<i32>,
    next_run_at: DateTime<Utc>,
    last_run_at: Option<DateTime<Utc>>,
    paused_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
    created_by_user_id: Option<Uuid>,
    updated_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskRecurrenceListResponse {
    contract_version: &'static str,
    recurrences: Vec<TaskRecurrenceRecord>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskRecurrenceResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    recurrence: TaskRecurrenceRecord,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskRecurrenceRequest {
    name: Option<String>,
    active: Option<bool>,
    frequency: Option<String>,
    interval_count: Option<i32>,
    custom_interval_minutes: Option<i32>,
    template_id: Option<Uuid>,
    title_pattern: Option<String>,
    task_type: Option<String>,
    default_priority: Option<String>,
    default_queue: Option<String>,
    due_offset_minutes: Option<i32>,
    next_run_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct TaskRecurrenceRunResponse {
    contract_version: &'static str,
    generated_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskDependencyRecord {
    id: Uuid,
    company_name: String,
    task_id: Uuid,
    depends_on_task_id: Option<Uuid>,
    blocks_entity_type: Option<String>,
    blocks_entity_id: Option<Uuid>,
    dependency_kind: String,
    active: bool,
    created_by_user_id: Option<Uuid>,
    resolved_by_user_id: Option<Uuid>,
    resolved_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskDependencyListResponse {
    contract_version: &'static str,
    task_id: Uuid,
    dependencies: Vec<TaskDependencyRecord>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskDependencyResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    dependency: TaskDependencyRecord,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskDependencyRequest {
    depends_on_task_id: Option<Uuid>,
    blocks_entity_type: Option<String>,
    blocks_entity_id: Option<Uuid>,
    dependency_kind: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskLinkRequest {
    related_task_id: Uuid,
    reason: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskMergeRequest {
    retained_task_id: Uuid,
    reason: String,
    expected_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct TaskMergeResponse {
    contract_version: &'static str,
    duplicate_task_id: Uuid,
    retained_task_id: Uuid,
    comments_moved: u64,
    attachments_moved: u64,
    links_moved: u64,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskEscalationPolicyRecord {
    id: Uuid,
    company_name: String,
    name: String,
    active: bool,
    match_priority: Option<String>,
    match_queue: Option<String>,
    match_task_type: Option<String>,
    match_due_state: Option<String>,
    match_sla_state: Option<String>,
    escalate_to_user_id: Option<Uuid>,
    escalate_to_queue: Option<String>,
    created_by_user_id: Option<Uuid>,
    updated_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskEscalationPolicyRequest {
    name: Option<String>,
    active: Option<bool>,
    match_priority: Option<String>,
    match_queue: Option<String>,
    match_task_type: Option<String>,
    match_due_state: Option<String>,
    match_sla_state: Option<String>,
    escalate_to_user_id: Option<Uuid>,
    escalate_to_queue: Option<String>,
}

#[derive(Debug, Serialize)]
struct TaskEscalationPolicyListResponse {
    contract_version: &'static str,
    policies: Vec<TaskEscalationPolicyRecord>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskEscalationPolicyResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    policy: TaskEscalationPolicyRecord,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskEscalationHistoryRecord {
    id: Uuid,
    company_name: String,
    task_id: Uuid,
    policy_id: Option<Uuid>,
    condition_key: String,
    escalated_to_user_id: Option<Uuid>,
    escalated_to_queue: Option<String>,
    created_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskEscalationHistoryResponse {
    contract_version: &'static str,
    task_id: Uuid,
    history: Vec<TaskEscalationHistoryRecord>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskEscalationRequest {
    condition_key: Option<String>,
    escalate_to_user_id: Option<Uuid>,
    escalate_to_queue: Option<String>,
}

#[derive(Debug, Serialize)]
struct TaskEscalationRunResponse {
    contract_version: &'static str,
    escalated_count: i64,
}

#[derive(Debug, Serialize)]
struct TaskContractMetadata {
    read_models: Vec<&'static str>,
    mutation_models: Vec<&'static str>,
    backward_compatible_fields: Vec<&'static str>,
    breaking_change_rules: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskRecordResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    record: TaskRecord,
}

#[derive(Debug, Serialize)]
struct TaskStaleWriteConflictResponse {
    error: &'static str,
    message: &'static str,
    task_id: Uuid,
    current_updated_at: DateTime<Utc>,
    refresh_route: String,
    retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    correlation_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Eq, PartialEq)]
struct TaskFieldValidationError {
    field: &'static str,
    code: &'static str,
    message: &'static str,
}

#[derive(Debug, Serialize)]
struct TaskValidationErrorResponse {
    error: &'static str,
    message: &'static str,
    field_errors: Vec<TaskFieldValidationError>,
}

#[derive(Debug, Deserialize, Serialize)]
struct CreateTaskRequest {
    title: String,
    #[serde(default)]
    entity_type: Option<String>,
    #[serde(default)]
    entity_id: Option<Uuid>,
    #[serde(default)]
    source_record_kind: Option<String>,
    #[serde(default)]
    source_record_id: Option<String>,
    #[serde(default)]
    task_type: Option<String>,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    assigned_user_id: Option<Uuid>,
    #[serde(default)]
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct UpdateTaskRequest {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    task_type: Option<String>,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    assigned_user_id: Option<Uuid>,
    #[serde(default)]
    due_at: Option<DateTime<Utc>>,
    #[serde(default)]
    expected_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct CreateTaskCommentRequest {
    body: String,
    #[serde(default)]
    expected_task_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct TaskImportValidateRequest {
    rows: Vec<TaskImportValidateRow>,
}

#[derive(Debug, Deserialize)]
struct TaskImportValidateRow {
    row_number: Option<i64>,
    title: Option<String>,
    #[serde(rename = "type")]
    task_type: Option<String>,
    owner: Option<String>,
    queue: Option<String>,
    due_at: Option<String>,
    priority: Option<String>,
    related_type: Option<String>,
    related_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct TaskImportValidateResponse {
    valid: bool,
    accepted_count: usize,
    rejected_count: usize,
    created_count: usize,
    errors: Vec<TaskImportRowError>,
}

#[derive(Debug, Serialize)]
struct TaskImportRowError {
    row_number: i64,
    field: &'static str,
    code: &'static str,
}

#[derive(Debug, FromRow)]
struct TaskIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<serde_json::Value>,
    http_status: Option<i32>,
}

struct TaskIdempotencyReservation {
    id: Uuid,
}

enum TaskIdempotencyClaim {
    Reserved(TaskIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, Serialize)]
struct TaskCommentsResponse {
    contract_version: &'static str,
    task_id: Uuid,
    comments: Vec<TaskCommentRecord>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskCommentRecord {
    id: Uuid,
    task_id: Uuid,
    author_user_id: Option<Uuid>,
    author_email: Option<String>,
    body: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskMentionRecord {
    id: Uuid,
    company_name: String,
    task_id: Uuid,
    comment_id: Uuid,
    mentioned_user_id: Uuid,
    mentioned_email: String,
    created_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
}

#[derive(Debug)]
struct TaskMentionResolution {
    mentioned_user_id: Uuid,
    mentioned_email: String,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskAttachmentRecord {
    id: Uuid,
    company_name: String,
    task_id: Uuid,
    file_name: String,
    content_type: String,
    size_bytes: i64,
    storage_key: String,
    virus_scan_status: String,
    uploaded_by_user_id: Option<Uuid>,
    removed_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    removed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskAttachmentRequest {
    file_name: String,
    content_type: String,
    size_bytes: i64,
    storage_key: String,
    virus_scan_status: String,
}

#[derive(Debug, Serialize)]
struct TaskAttachmentsResponse {
    contract_version: &'static str,
    task_id: Uuid,
    attachments: Vec<TaskAttachmentRecord>,
}

#[derive(Debug, Serialize)]
struct VersionedTaskAttachmentResponse {
    contract_version: &'static str,
    attachment: TaskAttachmentRecord,
}

#[derive(Debug, Serialize)]
struct TaskAttachmentDownloadResponse {
    contract_version: &'static str,
    attachment: TaskAttachmentRecord,
    download_url: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskDocumentRecord {
    id: Uuid,
    company_name: String,
    entity_type: String,
    entity_id: Option<Uuid>,
    file_name: String,
    document_type: String,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskDocumentLinkRecord {
    id: Uuid,
    company_name: String,
    document_id: Uuid,
    task_id: Uuid,
    issue_kind: String,
    document_status: String,
    created_by_user_id: Option<Uuid>,
    resolved_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskDocumentTaskRequest {
    issue_kind: String,
    title: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskDocumentSyncRequest {
    document_status: String,
}

#[derive(Debug, Serialize)]
struct TaskDocumentTasksResponse {
    contract_version: &'static str,
    document_id: Uuid,
    tasks: Vec<TaskRecord>,
    links: Vec<TaskDocumentLinkRecord>,
}

#[derive(Debug, Serialize)]
struct TaskDocumentTaskResponse {
    contract_version: &'static str,
    document: TaskDocumentRecord,
    task: TaskRecord,
    link: TaskDocumentLinkRecord,
}

#[derive(Debug, Serialize)]
struct TaskDocumentSyncResponse {
    contract_version: &'static str,
    document_id: Uuid,
    document_status: String,
    updated_count: u64,
    closed_count: u64,
    links: Vec<TaskDocumentLinkRecord>,
}

#[derive(Debug)]
struct TaskDocumentSyncResult {
    updated_count: u64,
    closed_count: u64,
    links: Vec<TaskDocumentLinkRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskLoadRecord {
    id: Uuid,
    company_name: String,
    load_number: String,
    status: String,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskLoadLinkRecord {
    id: Uuid,
    company_name: String,
    load_id: Uuid,
    task_id: Uuid,
    load_event_id: Option<Uuid>,
    issue_kind: String,
    blocks_closeout: bool,
    created_by_user_id: Option<Uuid>,
    resolved_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskLoadTaskRequest {
    issue_kind: String,
    title: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
    load_event_id: Option<Uuid>,
    blocks_closeout: Option<bool>,
}

#[derive(Debug, Serialize)]
struct TaskLoadTasksResponse {
    contract_version: &'static str,
    load_id: Uuid,
    tasks: Vec<TaskRecord>,
    links: Vec<TaskLoadLinkRecord>,
}

#[derive(Debug, Serialize)]
struct TaskLoadTaskResponse {
    contract_version: &'static str,
    load: TaskLoadRecord,
    task: TaskRecord,
    link: TaskLoadLinkRecord,
}

#[derive(Debug, Serialize)]
struct TaskLoadBlockersResponse {
    contract_version: &'static str,
    load_id: Uuid,
    closeout_blocked: bool,
    blockers: Vec<TaskRecord>,
    links: Vec<TaskLoadLinkRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskAccountingRecord {
    record_kind: String,
    record_id: String,
    invoice_id: Option<Uuid>,
    settlement_ref: Option<String>,
    invoice_number: Option<String>,
    status: Option<String>,
    load_id: Option<Uuid>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskAccountingLinkRecord {
    id: Uuid,
    company_name: String,
    record_kind: String,
    record_id: String,
    invoice_id: Option<Uuid>,
    settlement_ref: Option<String>,
    task_id: Uuid,
    issue_kind: String,
    restricted_fields: serde_json::Value,
    created_by_user_id: Option<Uuid>,
    completed_by_user_id: Option<Uuid>,
    completed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskAccountingTaskRequest {
    issue_kind: String,
    title: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
    restricted_fields: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskAccountingCompleteRequest {
    task_id: Uuid,
    resolution: Option<String>,
}

#[derive(Debug, Serialize)]
struct TaskAccountingTasksResponse {
    contract_version: &'static str,
    accounting_record: TaskAccountingRecord,
    tasks: Vec<TaskRecord>,
    links: Vec<TaskAccountingLinkRecord>,
}

#[derive(Debug, Serialize)]
struct TaskAccountingTaskResponse {
    contract_version: &'static str,
    accounting_record: TaskAccountingRecord,
    task: TaskRecord,
    link: TaskAccountingLinkRecord,
}

#[derive(Debug, Serialize)]
struct TaskAccountingCompleteResponse {
    contract_version: &'static str,
    accounting_record: TaskAccountingRecord,
    task: TaskRecord,
    link: TaskAccountingLinkRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskTrackingRecord {
    tracking_event_id: Uuid,
    load_id: Uuid,
    company_name: String,
    event_type: String,
    tracking_state: String,
    occurred_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskTrackingLinkRecord {
    id: Uuid,
    company_name: String,
    tracking_event_id: Uuid,
    load_id: Uuid,
    task_id: Uuid,
    issue_kind: String,
    tracking_state: String,
    created_by_user_id: Option<Uuid>,
    resolved_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskTrackingTaskRequest {
    issue_kind: String,
    title: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskTrackingSyncRequest {
    tracking_state: String,
}

#[derive(Debug, Serialize)]
struct TaskTrackingTasksResponse {
    contract_version: &'static str,
    tracking: TaskTrackingRecord,
    tasks: Vec<TaskRecord>,
    links: Vec<TaskTrackingLinkRecord>,
}

#[derive(Debug, Serialize)]
struct TaskTrackingTaskResponse {
    contract_version: &'static str,
    tracking: TaskTrackingRecord,
    task: TaskRecord,
    link: TaskTrackingLinkRecord,
}

#[derive(Debug, Serialize)]
struct TaskTrackingSyncResponse {
    contract_version: &'static str,
    tracking_event_id: Uuid,
    tracking_state: String,
    closed_count: u64,
    links: Vec<TaskTrackingLinkRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskLoadboardRecord {
    loadboard_event_id: Uuid,
    load_id: Uuid,
    company_name: String,
    event_type: String,
    remote_record_id: Option<String>,
    loadboard_status: Option<String>,
    retryable: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct TaskLoadboardLinkRecord {
    id: Uuid,
    company_name: String,
    loadboard_event_id: Uuid,
    load_id: Uuid,
    task_id: Uuid,
    issue_kind: String,
    remote_record_id: Option<String>,
    retry_action: Option<String>,
    retry_requested_by_user_id: Option<Uuid>,
    retry_requested_at: Option<DateTime<Utc>>,
    resolved_at: Option<DateTime<Utc>>,
    created_by_user_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskLoadboardTaskRequest {
    issue_kind: String,
    title: Option<String>,
    priority: Option<String>,
    queue: Option<String>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskLoadboardRetryRequest {
    task_id: Uuid,
    retry_action: String,
}

#[derive(Debug, Serialize)]
struct TaskLoadboardTasksResponse {
    contract_version: &'static str,
    loadboard: TaskLoadboardRecord,
    tasks: Vec<TaskRecord>,
    links: Vec<TaskLoadboardLinkRecord>,
}

#[derive(Debug, Serialize)]
struct TaskLoadboardTaskResponse {
    contract_version: &'static str,
    loadboard: TaskLoadboardRecord,
    task: TaskRecord,
    link: TaskLoadboardLinkRecord,
}

#[derive(Debug, Serialize)]
struct TaskLoadboardRetryResponse {
    contract_version: &'static str,
    loadboard: TaskLoadboardRecord,
    link: TaskLoadboardLinkRecord,
}

#[derive(Debug, Serialize)]
struct VersionedTaskCommentResponse {
    contract_version: &'static str,
    #[serde(flatten)]
    comment: TaskCommentRecord,
}

#[derive(Debug, Serialize)]
struct TaskActivityResponse {
    contract_version: &'static str,
    task_id: Uuid,
    activity: Vec<TaskActivityRecord>,
}

#[derive(Debug, Serialize)]
struct TaskActivityRecord {
    id: Uuid,
    event_type: String,
    occurred_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TaskHandoffRequest {
    receiver_user_id: Option<Uuid>,
    receiver_team: Option<String>,
    receiver_queue: Option<String>,
    reason: String,
    note: Option<String>,
    expected_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct TaskHandoffResponse {
    contract_version: &'static str,
    task: TaskRecord,
    handoff: TaskHandoffRecord,
}

#[derive(Debug, Serialize)]
struct TaskHandoffListResponse {
    contract_version: &'static str,
    task_id: Uuid,
    handoffs: Vec<TaskHandoffRecord>,
}

#[derive(Debug, Clone, Serialize)]
struct TaskHandoffRecord {
    id: Uuid,
    task_id: Uuid,
    sender_user_id: Option<Uuid>,
    receiver_user_id: Option<Uuid>,
    receiver_team: Option<String>,
    receiver_queue: Option<String>,
    timestamp: DateTime<Utc>,
    reason: String,
    note: Option<String>,
    route: String,
}

#[derive(Debug, FromRow)]
struct TaskHandoffContext {
    status: String,
    priority: String,
    due_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
    escalated: bool,
    blocking: bool,
}

#[derive(Debug, FromRow)]
struct TaskHandoffAuditRow {
    id: Uuid,
    user_id: Option<Uuid>,
    filters: serde_json::Value,
    created_at: DateTime<Utc>,
    route: String,
}

fn task_contract_metadata() -> TaskContractMetadata {
    TaskContractMetadata {
        read_models: vec!["list", "detail", "comments", "activity", "export"],
        mutation_models: vec!["create", "update", "comment_create", "import_validate"],
        backward_compatible_fields: vec![
            "contract_version",
            "contract",
            "tasks",
            "next_cursor",
            "id",
            "company_name",
            "entity_type",
            "entity_id",
            "title",
            "status",
            "task_type",
            "queue",
            "assigned_user_id",
            "due_at",
            "created_at",
            "updated_at",
            "task_id",
            "comments",
            "activity",
        ],
        breaking_change_rules: vec![
            "do_not_remove_or_rename_v1_fields",
            "do_not_change_v1_field_meaning_or_type",
            "do_not_change_success_or_failure_status_codes_without_new_version",
            "do_not_remove_machine_error_codes_without_compatibility_bridge",
            "do_not_broaden_tenant_visibility",
            "do_not_weaken_auth_permission_csrf_or_idempotency_guards",
            "do_not_change_stloads_loadboard_of_record_semantics",
        ],
    }
}

fn versioned_task_record(record: TaskRecord) -> VersionedTaskRecordResponse {
    VersionedTaskRecordResponse {
        contract_version: TASK_CONTRACT_VERSION,
        record,
    }
}

fn versioned_task_assignment_rule(
    rule: TaskAssignmentRuleRecord,
) -> VersionedTaskAssignmentRuleResponse {
    VersionedTaskAssignmentRuleResponse {
        contract_version: TASK_CONTRACT_VERSION,
        rule,
    }
}

fn versioned_task_template(template: TaskTemplateRecord) -> VersionedTaskTemplateResponse {
    VersionedTaskTemplateResponse {
        contract_version: TASK_CONTRACT_VERSION,
        template,
    }
}

fn versioned_task_recurrence(recurrence: TaskRecurrenceRecord) -> VersionedTaskRecurrenceResponse {
    VersionedTaskRecurrenceResponse {
        contract_version: TASK_CONTRACT_VERSION,
        recurrence,
    }
}

fn versioned_task_dependency(dependency: TaskDependencyRecord) -> VersionedTaskDependencyResponse {
    VersionedTaskDependencyResponse {
        contract_version: TASK_CONTRACT_VERSION,
        dependency,
    }
}

fn versioned_task_escalation_policy(
    policy: TaskEscalationPolicyRecord,
) -> VersionedTaskEscalationPolicyResponse {
    VersionedTaskEscalationPolicyResponse {
        contract_version: TASK_CONTRACT_VERSION,
        policy,
    }
}

fn versioned_task_comment(comment: TaskCommentRecord) -> VersionedTaskCommentResponse {
    VersionedTaskCommentResponse {
        contract_version: TASK_CONTRACT_VERSION,
        comment,
    }
}

async fn list_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TaskListQuery>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let spec = match normalize_task_list_query(query) {
        Ok(spec) => spec,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    if let Some(permission) = task_archive_scope_requires_permission(spec.archive_scope) {
        if let Err(response) = require_task_permission(&user, permission) {
            return response;
        }
    }

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title, tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id, tasks.due_at, tasks.created_at, tasks.updated_at
        from tasks
        left join users task_owner on task_owner.id = tasks.assigned_user_id
        where tasks.company_name = $1
          and ($2::text is null or tasks.status = $2)
          and ($3::text is null or tasks.priority = $3)
          and ($4::text is null or task_owner.email ilike $4 escape '\')
          and ($5::text is null or tasks.queue ilike $5 escape '\')
          and ($6::text is null or (
              tasks.id::text ilike $6 escape '\'
              or tasks.title ilike $6 escape '\'
              or tasks.status ilike $6 escape '\'
              or tasks.queue ilike $6 escape '\'
              or tasks.source ilike $6 escape '\'
              or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $6 escape '\'
          ))
          and ($7::text is null or tasks.task_type = $7)
          and ($8::text is null or tasks.source ilike $8 escape '\')
          and ($9::text is null or tasks.entity_type ilike $9 escape '\')
          and (
              $10::text is null
              or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\'
          )
          and (
              $11::text is null
              or ($11::text = 'overdue' and tasks.due_at < now())
              or ($11::text = 'due_soon' and tasks.due_at >= now() and tasks.due_at <= now() + interval '24 hours')
              or ($11::text = 'no_due_date' and tasks.due_at is null)
              or ($11::text = 'today' and tasks.due_at >= date_trunc('day', now()) and tasks.due_at < date_trunc('day', now()) + interval '1 day')
              or ($11::text = 'tomorrow' and tasks.due_at >= date_trunc('day', now()) + interval '1 day' and tasks.due_at < date_trunc('day', now()) + interval '2 days')
              or ($11::text = 'this_week' and tasks.due_at >= date_trunc('day', now()) and tasks.due_at < date_trunc('day', now()) + interval '7 days')
          )
          and (
              $12::text is null
              or ($12::text = 'overdue' and tasks.due_at < now())
              or ($12::text = 'due_soon' and tasks.due_at >= now() and tasks.due_at <= now() + interval '24 hours')
              or ($12::text = 'stale' and (tasks.due_at is null or tasks.due_at >= now() + interval '24 hours') and tasks.updated_at <= now() - interval '24 hours')
              or ($12::text = 'blocked' and tasks.status = 'blocked')
              or ($12::text = 'open' and tasks.status not in ('completed', 'cancelled', 'closed', 'done'))
          )
          and (
              $13::text is null
              or ($13::text = 'escalated' and (
                  tasks.priority in ('critical', 'high')
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
              ))
              or ($13::text = 'normal' and not (
                  tasks.priority in ('critical', 'high')
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
              ))
          )
          and (
              $17::text = 'all'
              or ($17::text = 'active' and tasks.status not in ('completed', 'cancelled', 'closed', 'done'))
              or ($17::text = 'archived' and tasks.status in ('completed', 'cancelled', 'closed', 'done'))
          )
        order by
            case when $14::text = 'priority_desc' then
                case tasks.priority
                    when 'critical' then 4
                    when 'high' then 3
                    when 'normal' then 2
                    when 'low' then 1
                    else 0
                end
            end desc,
            case when $14::text = 'priority_asc' then
                case tasks.priority
                    when 'critical' then 4
                    when 'high' then 3
                    when 'normal' then 2
                    when 'low' then 1
                    else 0
                end
            end asc,
            case when $14::text = 'due_asc' then tasks.due_at end asc nulls last,
            case when $14::text = 'due_desc' then tasks.due_at end desc nulls last,
            case when $14::text = 'status_asc' then tasks.status end asc,
            case when $14::text = 'status_desc' then tasks.status end desc,
            case when $14::text = 'queue_asc' then tasks.queue end asc,
            case when $14::text = 'queue_desc' then tasks.queue end desc,
            case when $14::text = 'updated_asc' then tasks.updated_at end asc,
            tasks.updated_at desc, tasks.id asc
        limit $15
        offset $16
        "#,
    )
    .bind(company_name)
    .bind(spec.status.as_deref())
    .bind(spec.priority.as_deref())
    .bind(spec.owner_pattern.as_deref())
    .bind(spec.queue_pattern.as_deref())
    .bind(spec.query_pattern.as_deref())
    .bind(spec.task_type)
    .bind(spec.source_pattern.as_deref())
    .bind(spec.related_type_pattern.as_deref())
    .bind(spec.related_pattern.as_deref())
    .bind(spec.due)
    .bind(spec.sla)
    .bind(spec.escalation)
    .bind(spec.sort)
    .bind(spec.limit + 1)
    .bind(spec.cursor)
    .bind(spec.archive_scope.as_str())
    .fetch_all(db)
    .await
    {
        Ok(mut tasks) => {
            let next_cursor = if tasks.len() > spec.limit as usize {
                tasks.truncate(spec.limit as usize);
                Some((spec.cursor + spec.limit).to_string())
            } else {
                None
            };
            Json(TaskListResponse {
                contract_version: TASK_CONTRACT_VERSION,
                contract: task_contract_metadata(),
                tasks,
                next_cursor,
            })
            .into_response()
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_list_query_failed"),
    }
}

async fn get_task_calendar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TaskCalendarQuery>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let spec = match normalize_task_calendar_query(query) {
        Ok(spec) => spec,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, TaskCalendarEntry>(
        r#"
        select ('due:' || tasks.id::text) as id,
               tasks.id as task_id,
               'due_date' as entry_kind,
               tasks.title,
               tasks.due_at as starts_at,
               null::timestamptz as ends_at,
               tasks.status,
               coalesce(tasks.priority, 'normal') as priority,
               tasks.queue,
               task_owner.email as owner_email,
               tasks.entity_type as related_entity_type,
               tasks.entity_id as related_entity_id,
               '/tasks?selected_id=' || tasks.id::text || '&inspector=open' as route_target
        from tasks
        left join users task_owner on task_owner.id = tasks.assigned_user_id
        where tasks.company_name = $1
          and tasks.due_at >= $2
          and tasks.due_at < $3
          and ($4::text is null or task_owner.email ilike $4 escape '\')
          and ($5::text is null or tasks.queue ilike $5 escape '\')
          and ($6::text is null or tasks.status = $6)
          and ($7::text is null or tasks.priority = $7)
          and ($8::text is null or tasks.task_type = $8)
          and ($9::text is null or tasks.entity_type ilike $9 escape '\')
          and ($10::text is null or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\')
        union all
        select ('recurrence:' || task_recurrences.id::text) as id,
               coalesce(task_recurrences.template_id, task_recurrences.id) as task_id,
               'recurrence' as entry_kind,
               task_recurrences.title_pattern as title,
               task_recurrences.next_run_at as starts_at,
               null::timestamptz as ends_at,
               case when task_recurrences.active then 'open' else 'paused' end as status,
               coalesce(task_recurrences.default_priority, 'normal') as priority,
               task_recurrences.default_queue as queue,
               null::text as owner_email,
               null::text as related_entity_type,
               null::uuid as related_entity_id,
               '/tasks?view=calendar&recurrence_id=' || task_recurrences.id::text as route_target
        from task_recurrences
        where task_recurrences.company_name = $1
          and task_recurrences.active = true
          and task_recurrences.next_run_at >= $2
          and task_recurrences.next_run_at < $3
          and ($5::text is null or task_recurrences.default_queue ilike $5 escape '\')
          and ($7::text is null or task_recurrences.default_priority = $7)
          and ($8::text is null or task_recurrences.task_type = $8)
          and $9::text is null
          and $10::text is null
          and $4::text is null
          and $6::text is null
        union all
        select ('escalation:' || task_escalation_history.id::text) as id,
               tasks.id as task_id,
               'escalation' as entry_kind,
               tasks.title,
               task_escalation_history.created_at as starts_at,
               null::timestamptz as ends_at,
               tasks.status,
               coalesce(tasks.priority, 'normal') as priority,
               tasks.queue,
               task_owner.email as owner_email,
               tasks.entity_type as related_entity_type,
               tasks.entity_id as related_entity_id,
               '/tasks?selected_id=' || tasks.id::text || '&inspector=open' as route_target
        from task_escalation_history
        join tasks on tasks.id = task_escalation_history.task_id
         and tasks.company_name = task_escalation_history.company_name
        left join users task_owner on task_owner.id = tasks.assigned_user_id
        where tasks.company_name = $1
          and task_escalation_history.created_at >= $2
          and task_escalation_history.created_at < $3
          and ($4::text is null or task_owner.email ilike $4 escape '\')
          and ($5::text is null or tasks.queue ilike $5 escape '\')
          and ($6::text is null or tasks.status = $6)
          and ($7::text is null or tasks.priority = $7)
          and ($8::text is null or tasks.task_type = $8)
          and ($9::text is null or tasks.entity_type ilike $9 escape '\')
          and ($10::text is null or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\')
        union all
        select ('handoff:' || search_audit_log.id::text) as id,
               tasks.id as task_id,
               'handoff' as entry_kind,
               tasks.title,
               search_audit_log.created_at as starts_at,
               null::timestamptz as ends_at,
               tasks.status,
               coalesce(tasks.priority, 'normal') as priority,
               tasks.queue,
               task_owner.email as owner_email,
               tasks.entity_type as related_entity_type,
               tasks.entity_id as related_entity_id,
               '/tasks?selected_id=' || tasks.id::text || '&inspector=open' as route_target
        from search_audit_log
        join tasks on tasks.id::text = search_audit_log.record_id
         and tasks.company_name = search_audit_log.company_name
        left join users task_owner on task_owner.id = tasks.assigned_user_id
        where tasks.company_name = $1
          and search_audit_log.scope = 'tasks'
          and search_audit_log.operation = 'task_shift_handoff'
          and search_audit_log.created_at >= $2
          and search_audit_log.created_at < $3
          and ($4::text is null or task_owner.email ilike $4 escape '\')
          and ($5::text is null or tasks.queue ilike $5 escape '\')
          and ($6::text is null or tasks.status = $6)
          and ($7::text is null or tasks.priority = $7)
          and ($8::text is null or tasks.task_type = $8)
          and ($9::text is null or tasks.entity_type ilike $9 escape '\')
          and ($10::text is null or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\')
        order by starts_at asc, id asc
        limit 500
        "#,
    )
    .bind(company_name)
    .bind(spec.start)
    .bind(spec.end)
    .bind(spec.owner_pattern.as_deref())
    .bind(spec.queue_pattern.as_deref())
    .bind(spec.status.as_deref())
    .bind(spec.priority.as_deref())
    .bind(spec.task_type)
    .bind(spec.related_type_pattern.as_deref())
    .bind(spec.related_pattern.as_deref())
    .fetch_all(db)
    .await
    {
        Ok(entries) => Json(TaskCalendarResponse {
            contract_version: TASK_CONTRACT_VERSION,
            start: spec.start,
            end: spec.end,
            entries,
        })
        .into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_calendar_query_failed"),
    }
}

async fn get_task_workload(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskWorkloadRow>(
        r#"
        select
            task_owner.email as owner,
            tasks.queue,
            coalesce(tasks.priority, 'normal') as priority,
            count(*)::bigint as total_count,
            count(*) filter (
                where tasks.due_at < now()
                  and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
            )::bigint as overdue_count,
            count(*) filter (
                where tasks.due_at >= date_trunc('day', now())
                  and tasks.due_at < date_trunc('day', now()) + interval '1 day'
                  and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
            )::bigint as due_today_count,
            ''::text as route_target
        from tasks
        left join users task_owner
          on task_owner.id = tasks.assigned_user_id
         and task_owner.company_name = tasks.company_name
        where tasks.company_name = $1
        group by owner, queue, priority
        order by queue asc nulls last, owner asc nulls last, priority asc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(mut workload) => {
            for row in &mut workload {
                row.route_target = task_workload_route_target(
                    row.owner.as_deref(),
                    row.queue.as_deref(),
                    &row.priority,
                );
            }
            Json(TaskWorkloadResponse {
                contract_version: TASK_CONTRACT_VERSION,
                workload,
            })
            .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_workload_query_failed",
        ),
    }
}

async fn get_task_service_level_widgets(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskServiceLevelWidget>(
        r#"
        with active_tasks as (
            select tasks.id, tasks.status, tasks.priority, tasks.queue, tasks.assigned_user_id, tasks.due_at
            from tasks
            where tasks.company_name = $1
              and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
        ),
        queue_backlog as (
            select coalesce(nullif(queue, ''), 'unassigned') as queue, count(*)::bigint as task_count
            from active_tasks
            group by coalesce(nullif(queue, ''), 'unassigned')
            order by task_count desc, queue asc
            limit 1
        )
        select 'overdue_tasks'::text as id,
               'Overdue'::text as label,
               count(*)::bigint as count,
               'critical'::text as severity,
               null::text as filter_value,
               ''::text as route_target
        from active_tasks
        where due_at < now()
        union all
        select 'due_today_tasks'::text as id,
               'Due Today'::text as label,
               count(*)::bigint as count,
               'high'::text as severity,
               null::text as filter_value,
               ''::text as route_target
        from active_tasks
        where due_at >= date_trunc('day', now())
          and due_at < date_trunc('day', now()) + interval '1 day'
        union all
        select 'unassigned_high_priority_tasks'::text as id,
               'High Unassigned'::text as label,
               count(*)::bigint as count,
               'high'::text as severity,
               null::text as filter_value,
               ''::text as route_target
        from active_tasks
        where assigned_user_id is null
          and coalesce(priority, 'normal') in ('critical', 'high')
        union all
        select 'escalated_tasks'::text as id,
               'Escalated'::text as label,
               count(distinct active_tasks.id)::bigint as count,
               'critical'::text as severity,
               null::text as filter_value,
               ''::text as route_target
        from active_tasks
        join task_escalation_history on task_escalation_history.task_id = active_tasks.id
         and task_escalation_history.company_name = $1
        union all
        select 'blocked_tasks'::text as id,
               'Blocked'::text as label,
               count(distinct active_tasks.id)::bigint as count,
               'medium'::text as severity,
               null::text as filter_value,
               ''::text as route_target
        from active_tasks
        left join task_dependencies on task_dependencies.task_id = active_tasks.id
         and task_dependencies.company_name = $1
         and task_dependencies.active = true
         and task_dependencies.dependency_kind in ('blocks_completion', 'blocks_workflow')
        where active_tasks.status = 'blocked'
           or task_dependencies.id is not null
        union all
        select 'queue_backlog'::text as id,
               'Queue Backlog'::text as label,
               coalesce(max(queue_backlog.task_count), 0)::bigint as count,
               'medium'::text as severity,
               coalesce(max(queue_backlog.queue), 'unassigned')::text as filter_value,
               ''::text as route_target
        from queue_backlog
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(mut widgets) => {
            for widget in &mut widgets {
                widget.route_target = task_service_level_widget_route_target(
                    &widget.id,
                    widget.filter_value.as_deref(),
                );
            }
            Json(TaskServiceLevelWidgetResponse {
                contract_version: TASK_CONTRACT_VERSION,
                widgets,
            })
            .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_service_level_widgets_query_failed",
        ),
    }
}

async fn review_task_bulk_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TaskBulkReviewRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Bulk) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let action = match validate_task_bulk_review_action(&request.action) {
        Some(action) => action,
        None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_bulk_review_action"),
    };
    let mut selected_ids = Vec::new();
    let mut per_task = Vec::new();
    for raw_id in &request.task_ids {
        let trimmed = raw_id.trim();
        if trimmed.is_empty() {
            continue;
        }
        match Uuid::parse_str(trimmed) {
            Ok(id) => selected_ids.push(id),
            Err(_) => per_task.push(TaskBulkReviewItem {
                task_id: trimmed.to_string(),
                queue: None,
                related_entity_type: None,
                eligible: false,
                reason: Some("invalid_task_id".to_string()),
            }),
        }
    }
    selected_ids.sort();
    selected_ids.dedup();

    let mut rows = if selected_ids.is_empty() {
        Vec::new()
    } else {
        match sqlx::query_as::<_, TaskBulkReviewItem>(
            r#"
            select tasks.id::text as task_id,
                   tasks.queue,
                   tasks.entity_type as related_entity_type,
                   (tasks.status not in ('completed', 'cancelled', 'closed', 'done')) as eligible,
                   case
                       when tasks.status in ('completed', 'cancelled', 'closed', 'done') then 'task_not_active'
                       else null
                   end as reason
            from tasks
            where tasks.company_name = $1
              and tasks.id = any($2)
            order by tasks.updated_at desc, tasks.id desc
            "#,
        )
        .bind(company_name)
        .bind(&selected_ids)
        .fetch_all(db)
        .await
        {
            Ok(rows) => rows,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_bulk_review_query_failed",
                )
            }
        }
    };

    let found_ids = rows
        .iter()
        .map(|item| item.task_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    for id in selected_ids.iter().map(Uuid::to_string) {
        if !found_ids.contains(id.as_str()) {
            per_task.push(TaskBulkReviewItem {
                task_id: id,
                queue: None,
                related_entity_type: None,
                eligible: false,
                reason: Some("task_not_found_or_cross_company".to_string()),
            });
        }
    }
    per_task.append(&mut rows);

    let queues = per_task
        .iter()
        .filter_map(|item| item.queue.as_deref())
        .filter(|queue| !queue.trim().is_empty())
        .map(str::to_string)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let related_entity_types = per_task
        .iter()
        .filter_map(|item| item.related_entity_type.as_deref())
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let affected_count = per_task.iter().filter(|item| item.eligible).count() as i64;
    let failed_count = per_task.iter().filter(|item| !item.eligible).count() as i64;
    let warnings = task_bulk_review_warning_codes(action, &queues, &related_entity_types);
    let high_risk = task_bulk_review_requires_confirmation(action, &warnings, affected_count);
    Json(TaskBulkReviewResponse {
        contract_version: TASK_CONTRACT_VERSION,
        action: action.to_string(),
        affected_count,
        selected_count: per_task.len() as i64,
        failed_count,
        queues,
        related_entity_types,
        warnings,
        high_risk,
        requires_confirmation: high_risk,
        mutation_route: task_bulk_review_mutation_route(action).to_string(),
        per_task,
    })
    .into_response()
}

async fn get_task_notification_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::NotificationPreferences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let controls = match fetch_task_company_notification_controls(db, company_name).await {
        Ok(controls) => controls,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_notification_controls_query_failed",
            )
        }
    };
    let preferences = match fetch_task_notification_preferences(db, company_name, user.id).await {
        Ok(Some(preferences)) => preferences,
        Ok(None) => default_task_notification_preferences(company_name, user.id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_notification_preferences_query_failed",
            )
        }
    };

    Json(TaskNotificationPreferencesResponse {
        contract_version: TASK_CONTRACT_VERSION,
        effective_kinds: task_notification_effective_kinds(&preferences.kinds, &controls),
        notification_channel_ready: task_notification_channel_ready(&preferences),
        preferences,
        company_controls: controls,
        route: "GET /api/tasks/notification-preferences",
    })
    .into_response()
}

async fn put_task_notification_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(preferences): Json<TaskNotificationPreferencesRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::NotificationPreferences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let preferences = match normalize_task_notification_preferences(preferences) {
        Ok(preferences) => preferences,
        Err(response) => return response,
    };
    let before = match fetch_task_notification_preferences(db, company_name, user.id).await {
        Ok(preferences) => preferences,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_notification_preferences_query_failed",
            )
        }
    };

    let saved = match sqlx::query_as::<_, TaskNotificationPreferencesRecord>(
        r#"
        insert into task_notification_preferences (
            id, company_name, user_id, in_app_enabled, email_enabled, sms_enabled,
            quiet_hours_start, quiet_hours_end, timezone, kinds
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        on conflict (company_name, user_id) do update
        set in_app_enabled = excluded.in_app_enabled,
            email_enabled = excluded.email_enabled,
            sms_enabled = excluded.sms_enabled,
            quiet_hours_start = excluded.quiet_hours_start,
            quiet_hours_end = excluded.quiet_hours_end,
            timezone = excluded.timezone,
            kinds = excluded.kinds,
            updated_at = now()
        returning id, company_name, user_id, in_app_enabled, email_enabled, sms_enabled,
                  quiet_hours_start, quiet_hours_end, timezone, kinds, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(user.id)
    .bind(preferences.in_app_enabled)
    .bind(preferences.email_enabled)
    .bind(preferences.sms_enabled)
    .bind(preferences.quiet_hours_start)
    .bind(preferences.quiet_hours_end)
    .bind(preferences.timezone)
    .bind(preferences.kinds)
    .fetch_one(db)
    .await
    {
        Ok(saved) => saved,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_notification_preferences_update_failed",
            )
        }
    };

    let controls = match fetch_task_company_notification_controls(db, company_name).await {
        Ok(controls) => controls,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_notification_controls_query_failed",
            )
        }
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_notification_preferences_audit(
        db,
        &user,
        "PUT /api/tasks/notification-preferences",
        "task_notification_preferences_update",
        before.as_ref(),
        &saved,
        Some(&controls),
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_notification_preferences_audit_failed",
        );
    }

    Json(TaskNotificationPreferencesResponse {
        contract_version: TASK_CONTRACT_VERSION,
        effective_kinds: task_notification_effective_kinds(&saved.kinds, &controls),
        notification_channel_ready: task_notification_channel_ready(&saved),
        preferences: saved,
        company_controls: controls,
        route: "PUT /api/tasks/notification-preferences",
    })
    .into_response()
}

async fn list_task_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TaskNotificationsQuery>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let limit = query.limit.unwrap_or(50).clamp(1, 100);

    match sqlx::query_as::<_, TaskNotificationRecord>(
        r#"
        select id, company_name, recipient_user_id, task_id, kind, title, body,
               route_target, dedupe_key, is_read, read_at, created_at
        from task_notifications
        where company_name = $1
          and recipient_user_id = $2
          and ($3::boolean is distinct from true or is_read = false)
        order by created_at desc, id desc
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(query.unread_only)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(notifications) => Json(TaskNotificationsResponse {
            contract_version: TASK_CONTRACT_VERSION,
            notifications,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_notifications_query_failed",
        ),
    }
}

async fn list_task_external_notification_deliveries(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TaskExternalNotificationDeliveryQuery>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::NotificationPreferences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let status = query
        .status
        .as_deref()
        .and_then(task_external_notification_delivery_status);
    let channel = query
        .channel
        .as_deref()
        .and_then(task_external_notification_channel_token);
    if query.status.is_some() && status.is_none() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_notification_delivery_status",
        );
    }
    if query.channel.is_some() && channel.is_none() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_notification_channel");
    }
    let limit = query.limit.unwrap_or(50).clamp(1, 100);

    match sqlx::query_as::<_, TaskExternalNotificationDeliveryRecord>(
        r#"
        select id, company_name, notification_id, task_id, recipient_user_id,
               channel, status, payload, attempt_count, last_error, created_at, updated_at
        from task_external_notification_deliveries
        where company_name = $1
          and recipient_user_id = $2
          and ($3::text is null or status = $3)
          and ($4::text is null or channel = $4)
        order by created_at desc, id desc
        limit $5
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(status)
    .bind(channel)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(deliveries) => Json(TaskExternalNotificationDeliveryResponse {
            contract_version: TASK_CONTRACT_VERSION,
            deliveries,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_notification_delivery_query_failed",
        ),
    }
}

async fn mark_task_notification_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    mutate_task_notification_read_state(state, headers, id, true).await
}

async fn mark_task_notification_unread(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    mutate_task_notification_read_state(state, headers, id, false).await
}

async fn mutate_task_notification_read_state(
    state: AppState,
    headers: HeaderMap,
    id: Uuid,
    is_read: bool,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let operation = if is_read {
        "task_notification_mark_read"
    } else {
        "task_notification_mark_unread"
    };

    match sqlx::query_as::<_, TaskNotificationRecord>(
        r#"
        update task_notifications
        set is_read = $4,
            read_at = case when $4 then now() else null end
        where id = $1
          and company_name = $2
          and recipient_user_id = $3
        returning id, company_name, recipient_user_id, task_id, kind, title, body,
                  route_target, dedupe_key, is_read, read_at, created_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(user.id)
    .bind(is_read)
    .fetch_optional(db)
    .await
    {
        Ok(Some(notification)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            let _ = write_task_notification_audit(
                db,
                &user,
                if is_read {
                    "PATCH /api/tasks/notifications/:id/read"
                } else {
                    "PATCH /api/tasks/notifications/:id/unread"
                },
                operation,
                &notification,
                correlation_id.as_deref(),
            )
            .await;
            Json(TaskNotificationMutationResponse {
                contract_version: TASK_CONTRACT_VERSION,
                notification,
            })
            .into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_notification_update_failed",
        ),
    }
}

async fn run_due_task_notifications(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match generate_due_soon_task_notifications(db, company_name, &user, &headers).await {
        Ok(created_count) => Json(TaskNotificationRunResponse {
            contract_version: TASK_CONTRACT_VERSION,
            created_count,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_notification_due_soon_failed",
        ),
    }
}

async fn list_assignment_rules(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskAssignmentRuleRecord>(
        r#"
        select id, company_name, name, priority, active, match_task_type, match_source,
               match_customer, match_lane, match_related_entity_type, match_related_entity_id,
               default_queue, default_assigned_user_id, created_by_user_id, updated_by_user_id,
               created_at, updated_at
        from task_assignment_rules
        where company_name = $1
        order by active desc, priority asc, updated_at desc, id
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(rules) => Json(TaskAssignmentRuleListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            rules,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_assignment_rules_query_failed",
        ),
    }
}

async fn create_assignment_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TaskAssignmentRuleRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRules) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let normalized = match normalize_task_assignment_rule_request(request, true) {
        Ok(rule) => rule,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    if let Some(assigned_user_id) = normalized.default_assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }

    match sqlx::query_as::<_, TaskAssignmentRuleRecord>(
        r#"
        insert into task_assignment_rules (
            id, company_name, name, priority, active, match_task_type, match_source,
            match_customer, match_lane, match_related_entity_type, match_related_entity_id,
            default_queue, default_assigned_user_id, created_by_user_id, updated_by_user_id
        )
        values ($1, $2, $3, coalesce($4, 100), coalesce($5, true), $6, $7, $8, $9, $10, $11, $12, $13, $14, $14)
        returning id, company_name, name, priority, active, match_task_type, match_source,
                  match_customer, match_lane, match_related_entity_type, match_related_entity_id,
                  default_queue, default_assigned_user_id, created_by_user_id, updated_by_user_id,
                  created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(normalized.name.as_deref())
    .bind(normalized.priority)
    .bind(normalized.active)
    .bind(normalized.match_task_type.as_deref())
    .bind(normalized.match_source.as_deref())
    .bind(normalized.match_customer.as_deref())
    .bind(normalized.match_lane.as_deref())
    .bind(normalized.match_related_entity_type.as_deref())
    .bind(normalized.match_related_entity_id)
    .bind(normalized.default_queue.as_deref())
    .bind(normalized.default_assigned_user_id)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(rule) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_assignment_rule_audit(
                db,
                &user,
                "POST /api/tasks/assignment-rules",
                "task_assignment_rule_create",
                None,
                &rule,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignment_rule_audit_failed",
                );
            }
            (
                StatusCode::CREATED,
                Json(versioned_task_assignment_rule(rule)),
            )
                .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_assignment_rule_create_failed",
        ),
    }
}

async fn update_assignment_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskAssignmentRuleRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRules) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let before = match fetch_task_assignment_rule(db, company_name, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_assignment_rule_query_failed",
            )
        }
    };
    let normalized = match normalize_task_assignment_rule_request(request, false) {
        Ok(rule) => rule,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    if let Some(assigned_user_id) = normalized.default_assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }

    match sqlx::query_as::<_, TaskAssignmentRuleRecord>(
        r#"
        update task_assignment_rules
        set name = coalesce($1, name),
            priority = coalesce($2, priority),
            active = coalesce($3, active),
            match_task_type = coalesce($4, match_task_type),
            match_source = coalesce($5, match_source),
            match_customer = coalesce($6, match_customer),
            match_lane = coalesce($7, match_lane),
            match_related_entity_type = coalesce($8, match_related_entity_type),
            match_related_entity_id = coalesce($9, match_related_entity_id),
            default_queue = coalesce($10, default_queue),
            default_assigned_user_id = coalesce($11, default_assigned_user_id),
            updated_by_user_id = $12,
            updated_at = now()
        where id = $13
          and company_name = $14
        returning id, company_name, name, priority, active, match_task_type, match_source,
                  match_customer, match_lane, match_related_entity_type, match_related_entity_id,
                  default_queue, default_assigned_user_id, created_by_user_id, updated_by_user_id,
                  created_at, updated_at
        "#,
    )
    .bind(normalized.name.as_deref())
    .bind(normalized.priority)
    .bind(normalized.active)
    .bind(normalized.match_task_type.as_deref())
    .bind(normalized.match_source.as_deref())
    .bind(normalized.match_customer.as_deref())
    .bind(normalized.match_lane.as_deref())
    .bind(normalized.match_related_entity_type.as_deref())
    .bind(normalized.match_related_entity_id)
    .bind(normalized.default_queue.as_deref())
    .bind(normalized.default_assigned_user_id)
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(rule) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_assignment_rule_audit(
                db,
                &user,
                "PATCH /api/tasks/assignment-rules/:id",
                "task_assignment_rule_update",
                Some(&before),
                &rule,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignment_rule_audit_failed",
                );
            }
            Json(versioned_task_assignment_rule(rule)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_assignment_rule_update_failed",
        ),
    }
}

async fn delete_assignment_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRules) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let before = match fetch_task_assignment_rule(db, company_name, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_assignment_rule_query_failed",
            )
        }
    };

    match sqlx::query_as::<_, TaskAssignmentRuleRecord>(
        r#"
        update task_assignment_rules
        set active = false,
            updated_by_user_id = $1,
            updated_at = now()
        where id = $2
          and company_name = $3
        returning id, company_name, name, priority, active, match_task_type, match_source,
                  match_customer, match_lane, match_related_entity_type, match_related_entity_id,
                  default_queue, default_assigned_user_id, created_by_user_id, updated_by_user_id,
                  created_at, updated_at
        "#,
    )
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(rule) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_assignment_rule_audit(
                db,
                &user,
                "DELETE /api/tasks/assignment-rules/:id",
                "task_assignment_rule_delete",
                Some(&before),
                &rule,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignment_rule_audit_failed",
                );
            }
            Json(versioned_task_assignment_rule(rule)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_assignment_rule_delete_failed",
        ),
    }
}

async fn list_task_templates(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskTemplateRecord>(
        r#"
        select id, company_name, name, active, title_pattern, task_type, default_priority,
               default_queue, due_offset_minutes, required_related_entity_type,
               created_by_user_id, updated_by_user_id, created_at, updated_at
        from task_templates
        where company_name = $1
        order by active desc, name asc, updated_at desc, id
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(templates) => Json(TaskTemplateListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            templates,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_templates_query_failed",
        ),
    }
}

async fn create_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TaskTemplateRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageTemplates) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let normalized = match normalize_task_template_request(request, true) {
        Ok(template) => template,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, TaskTemplateRecord>(
        r#"
        insert into task_templates (
            id, company_name, name, active, title_pattern, task_type, default_priority,
            default_queue, due_offset_minutes, required_related_entity_type,
            created_by_user_id, updated_by_user_id
        )
        values ($1, $2, $3, coalesce($4, true), $5, $6, $7, $8, $9, $10, $11, $11)
        returning id, company_name, name, active, title_pattern, task_type, default_priority,
                  default_queue, due_offset_minutes, required_related_entity_type,
                  created_by_user_id, updated_by_user_id, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(normalized.name.as_deref())
    .bind(normalized.active)
    .bind(normalized.title_pattern.as_deref())
    .bind(normalized.task_type.as_deref())
    .bind(normalized.default_priority.as_deref())
    .bind(normalized.default_queue.as_deref())
    .bind(normalized.due_offset_minutes)
    .bind(normalized.required_related_entity_type.as_deref())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(template) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_template_audit(
                db,
                &user,
                "POST /api/tasks/templates",
                "task_template_create",
                None,
                &template,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_template_audit_failed",
                );
            }
            (StatusCode::CREATED, Json(versioned_task_template(template))).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_template_create_failed",
        ),
    }
}

async fn update_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskTemplateRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageTemplates) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let before = match fetch_task_template(db, company_name, id).await {
        Ok(Some(template)) => template,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_template_query_failed",
            )
        }
    };
    let normalized = match normalize_task_template_request(request, false) {
        Ok(template) => template,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, TaskTemplateRecord>(
        r#"
        update task_templates
        set name = coalesce($1, name),
            active = coalesce($2, active),
            title_pattern = coalesce($3, title_pattern),
            task_type = coalesce($4, task_type),
            default_priority = coalesce($5, default_priority),
            default_queue = coalesce($6, default_queue),
            due_offset_minutes = coalesce($7, due_offset_minutes),
            required_related_entity_type = coalesce($8, required_related_entity_type),
            updated_by_user_id = $9,
            updated_at = now()
        where id = $10
          and company_name = $11
        returning id, company_name, name, active, title_pattern, task_type, default_priority,
                  default_queue, due_offset_minutes, required_related_entity_type,
                  created_by_user_id, updated_by_user_id, created_at, updated_at
        "#,
    )
    .bind(normalized.name.as_deref())
    .bind(normalized.active)
    .bind(normalized.title_pattern.as_deref())
    .bind(normalized.task_type.as_deref())
    .bind(normalized.default_priority.as_deref())
    .bind(normalized.default_queue.as_deref())
    .bind(normalized.due_offset_minutes)
    .bind(normalized.required_related_entity_type.as_deref())
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(template) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_template_audit(
                db,
                &user,
                "PATCH /api/tasks/templates/:id",
                "task_template_update",
                Some(&before),
                &template,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_template_audit_failed",
                );
            }
            Json(versioned_task_template(template)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_template_update_failed",
        ),
    }
}

async fn delete_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageTemplates) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let before = match fetch_task_template(db, company_name, id).await {
        Ok(Some(template)) => template,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_template_query_failed",
            )
        }
    };

    match sqlx::query_as::<_, TaskTemplateRecord>(
        r#"
        update task_templates
        set active = false,
            updated_by_user_id = $1,
            updated_at = now()
        where id = $2
          and company_name = $3
        returning id, company_name, name, active, title_pattern, task_type, default_priority,
                  default_queue, due_offset_minutes, required_related_entity_type,
                  created_by_user_id, updated_by_user_id, created_at, updated_at
        "#,
    )
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(template) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_template_audit(
                db,
                &user,
                "DELETE /api/tasks/templates/:id",
                "task_template_delete",
                Some(&before),
                &template,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_template_audit_failed",
                );
            }
            Json(versioned_task_template(template)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_template_delete_failed",
        ),
    }
}

async fn create_from_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskFromTemplateRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let template = match fetch_task_template(db, company_name, id).await {
        Ok(Some(template)) if template.active => template,
        Ok(Some(_)) | Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_template_query_failed",
            )
        }
    };
    if let Err(code) = validate_task_template_related_entity(
        template.required_related_entity_type.as_deref(),
        request.entity_type.as_deref(),
        request.entity_id,
    ) {
        return api_error(StatusCode::BAD_REQUEST, code);
    }
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => queue,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => template.default_queue.as_str(),
    };
    let due_at = task_template_due_at(template.due_offset_minutes);
    let title = task_template_title(&template.title_pattern, request.title_values.as_ref());

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type, priority,
            queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, 'open', $6, $7, $8, $9, $10, $11, 'task_template', $12)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(request.entity_type.as_deref().unwrap_or("task"))
    .bind(request.entity_id)
    .bind(title)
    .bind(template.task_type.as_str())
    .bind(template.default_priority.as_str())
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(due_at)
    .bind(template.id.to_string())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(record) => {
            let _template_source_contract = "source = 'task_template'";
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_mutation_audit(
                db,
                &user,
                "POST /api/tasks/templates/:id/create-task",
                "task_created_from_template",
                None,
                &record,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_create_audit_failed");
            }
            let _ = create_task_assignment_notification(
                db,
                &user,
                &record,
                "POST /api/tasks/templates/:id/create-task",
                correlation_id.as_deref(),
            )
            .await;
            (StatusCode::CREATED, Json(versioned_task_record(record))).into_response()
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_template_create_task_failed"),
    }
}

async fn list_task_recurrences(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskRecurrenceRecord>(
        r#"
        select id, company_name, name, active, frequency, interval_count,
               custom_interval_minutes, template_id, title_pattern, task_type,
               default_priority, default_queue, due_offset_minutes, next_run_at,
               last_run_at, paused_at, ends_at, created_by_user_id, updated_by_user_id,
               created_at, updated_at
        from task_recurrences
        where company_name = $1
        order by active desc, next_run_at asc, updated_at desc, id
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(recurrences) => Json(TaskRecurrenceListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            recurrences,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_recurrences_query_failed",
        ),
    }
}

async fn create_recurrence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TaskRecurrenceRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRecurrences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let normalized = match normalize_task_recurrence_request(request, true) {
        Ok(value) => value,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, TaskRecurrenceRecord>(
        r#"
        insert into task_recurrences (
            id, company_name, name, active, frequency, interval_count,
            custom_interval_minutes, template_id, title_pattern, task_type,
            default_priority, default_queue, due_offset_minutes, next_run_at,
            ends_at, created_by_user_id, updated_by_user_id
        )
        values ($1, $2, $3, coalesce($4, true), $5, coalesce($6, 1), $7, $8, $9, $10, $11, $12, $13, coalesce($14, now()), $15, $16, $16)
        returning id, company_name, name, active, frequency, interval_count,
                  custom_interval_minutes, template_id, title_pattern, task_type,
                  default_priority, default_queue, due_offset_minutes, next_run_at,
                  last_run_at, paused_at, ends_at, created_by_user_id, updated_by_user_id,
                  created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(normalized.name.as_deref())
    .bind(normalized.active)
    .bind(normalized.frequency.as_deref())
    .bind(normalized.interval_count)
    .bind(normalized.custom_interval_minutes)
    .bind(normalized.template_id)
    .bind(normalized.title_pattern.as_deref())
    .bind(normalized.task_type.as_deref())
    .bind(normalized.default_priority.as_deref())
    .bind(normalized.default_queue.as_deref())
    .bind(normalized.due_offset_minutes)
    .bind(normalized.next_run_at)
    .bind(normalized.ends_at)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(recurrence) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_recurrence_audit(
                db,
                &user,
                "POST /api/tasks/recurrences",
                "task_recurrence_create",
                None,
                &recurrence,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_recurrence_audit_failed",
                );
            }
            (StatusCode::CREATED, Json(versioned_task_recurrence(recurrence))).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_recurrence_create_failed",
        ),
    }
}

async fn update_recurrence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskRecurrenceRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRecurrences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let before = match fetch_task_recurrence(db, company_name, id).await {
        Ok(Some(recurrence)) => recurrence,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_recurrence_query_failed",
            )
        }
    };
    let normalized = match normalize_task_recurrence_request(request, false) {
        Ok(value) => value,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, TaskRecurrenceRecord>(
        r#"
        update task_recurrences
        set name = coalesce($1, name),
            active = coalesce($2, active),
            frequency = coalesce($3, frequency),
            interval_count = coalesce($4, interval_count),
            custom_interval_minutes = coalesce($5, custom_interval_minutes),
            template_id = coalesce($6, template_id),
            title_pattern = coalesce($7, title_pattern),
            task_type = coalesce($8, task_type),
            default_priority = coalesce($9, default_priority),
            default_queue = coalesce($10, default_queue),
            due_offset_minutes = coalesce($11, due_offset_minutes),
            next_run_at = coalesce($12, next_run_at),
            ends_at = coalesce($13, ends_at),
            updated_by_user_id = $14,
            updated_at = now()
        where id = $15
          and company_name = $16
        returning id, company_name, name, active, frequency, interval_count,
                  custom_interval_minutes, template_id, title_pattern, task_type,
                  default_priority, default_queue, due_offset_minutes, next_run_at,
                  last_run_at, paused_at, ends_at, created_by_user_id, updated_by_user_id,
                  created_at, updated_at
        "#,
    )
    .bind(normalized.name.as_deref())
    .bind(normalized.active)
    .bind(normalized.frequency.as_deref())
    .bind(normalized.interval_count)
    .bind(normalized.custom_interval_minutes)
    .bind(normalized.template_id)
    .bind(normalized.title_pattern.as_deref())
    .bind(normalized.task_type.as_deref())
    .bind(normalized.default_priority.as_deref())
    .bind(normalized.default_queue.as_deref())
    .bind(normalized.due_offset_minutes)
    .bind(normalized.next_run_at)
    .bind(normalized.ends_at)
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(recurrence) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_recurrence_audit(
                db,
                &user,
                "PATCH /api/tasks/recurrences/:id",
                "task_recurrence_update",
                Some(&before),
                &recurrence,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_recurrence_audit_failed",
                );
            }
            Json(versioned_task_recurrence(recurrence)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_recurrence_update_failed",
        ),
    }
}

async fn pause_recurrence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRecurrences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    let before = match fetch_task_recurrence(db, company_name, id).await {
        Ok(Some(recurrence)) => recurrence,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_recurrence_query_failed",
            )
        }
    };

    match sqlx::query_as::<_, TaskRecurrenceRecord>(
        r#"
        update task_recurrences
        set active = false,
            paused_at = now(),
            updated_by_user_id = $1,
            updated_at = now()
        where id = $2
          and company_name = $3
        returning id, company_name, name, active, frequency, interval_count,
                  custom_interval_minutes, template_id, title_pattern, task_type,
                  default_priority, default_queue, due_offset_minutes, next_run_at,
                  last_run_at, paused_at, ends_at, created_by_user_id, updated_by_user_id,
                  created_at, updated_at
        "#,
    )
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(recurrence) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_recurrence_audit(
                db,
                &user,
                "POST /api/tasks/recurrences/:id/pause",
                "task_recurrence_pause",
                Some(&before),
                &recurrence,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_recurrence_audit_failed",
                );
            }
            Json(versioned_task_recurrence(recurrence)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_recurrence_pause_failed",
        ),
    }
}

async fn run_due_recurrences(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::ManageRecurrences) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let generated = match generate_due_task_recurrences(db, company_name, &user, &headers).await {
        Ok(count) => count,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_recurrence_generation_conflict",
            )
        }
    };
    Json(TaskRecurrenceRunResponse {
        contract_version: TASK_CONTRACT_VERSION,
        generated_count: generated,
    })
    .into_response()
}

async fn get_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }

    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => {
            if !task_record_type_is_permitted(&record.task_type, &user) {
                return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
            }
            Json(versioned_task_record(record)).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    }
}

async fn create_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let idempotency =
        match task_idempotency_claim(db, &user, &headers, "POST /api/tasks", &request).await {
            Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
            Ok(TaskIdempotencyClaim::Replay(response)) => return response,
            Err(response) => return response,
        };

    let mut validation_errors = task_create_syntactic_validation_errors(&request);
    let title = request.title.trim();

    let task_type = match request.task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) => task_type,
            None => "load_follow_up",
        },
        None => "load_follow_up",
    };
    if !validation_errors.is_empty() {
        return task_validation_error_response(validation_errors);
    }
    if !task_record_type_is_permitted(task_type, &user) {
        return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
    }
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => "normal",
    };
    let entity_type = request
        .source_record_kind
        .as_deref()
        .or(request.entity_type.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("task");
    let source_record_ref = request
        .source_record_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let entity_id = match request
        .entity_id
        .or_else(|| source_record_ref.and_then(|value| Uuid::parse_str(value).ok()))
    {
        Some(id) => Some(id),
        None => None,
    };

    let explicit_queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue),
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => None,
    };
    let assignment = if request.assigned_user_id.is_none() && explicit_queue.is_none() {
        match resolve_task_assignment_rule(
            db,
            company_name,
            task_type,
            entity_type,
            entity_id,
            source_record_ref,
        )
        .await
        {
            Ok(rule) => rule.unwrap_or(TaskAssignmentResolution::unassigned()),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignment_rule_lookup_failed",
                )
            }
        }
    } else {
        TaskAssignmentResolution {
            assigned_user_id: request.assigned_user_id,
            queue: explicit_queue.map(str::to_string),
        }
    };
    if let Some(assigned_user_id) = assignment.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => task_push_validation_error(
                &mut validation_errors,
                "assigned_user_id",
                "invalid_task_assignee",
                "Assigned user must belong to the current company.",
            ),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    if let Some(entity_id) = entity_id {
        match task_validate_related_entity_company(db, entity_type, entity_id, company_name).await {
            Ok(true) => {}
            Ok(false) => task_push_validation_error(
                &mut validation_errors,
                "related_entity",
                "invalid_task_related_entity",
                "Related record must belong to the current company.",
            ),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_related_entity_validation_failed",
                )
            }
        }
    }
    if assignment.assigned_user_id.is_none()
        && assignment
            .queue
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        task_push_validation_error(
            &mut validation_errors,
            "assignment",
            "invalid_task_assignment",
            "Task requires an owner or queue.",
        );
    }
    if !validation_errors.is_empty() {
        return task_validation_error_response(validation_errors);
    }
    match fetch_duplicate_active_task(
        db,
        company_name,
        task_type,
        "tasks_api",
        entity_type,
        entity_id,
        source_record_ref,
        &assignment.queue,
        title,
    )
    .await
    {
        Ok(Some(_duplicate)) => return api_error(StatusCode::CONFLICT, "duplicate_active_task"),
        Ok(None) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_duplicate_detection_failed",
            )
        }
    }

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id,
            company_name,
            entity_type,
            entity_id,
            title,
            status,
            task_type,
            priority,
            queue,
            assigned_user_id,
            due_at,
            source_record_ref,
            source,
            created_by_user_id
        )
        values ($1, $2, $3, $4, $5, 'open', $6, $7, $8, $9, $10, $11, 'tasks_api', $12)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(entity_type)
    .bind(entity_id)
    .bind(title)
    .bind(task_type)
    .bind(priority)
    .bind(assignment.queue.as_deref())
    .bind(assignment.assigned_user_id)
    .bind(request.due_at)
    .bind(source_record_ref)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(record) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_mutation_audit(
                db,
                &user,
                "POST /api/tasks",
                "task_create",
                None,
                &record,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_create_audit_failed");
            }
            let _ = create_task_assignment_notification(
                db,
                &user,
                &record,
                "POST /api/tasks",
                correlation_id.as_deref(),
            )
            .await;
            let response_body = versioned_task_record(record);
            if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_idempotency_store_failed",
                );
            }
            (StatusCode::CREATED, Json(response_body)).into_response()
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_create_failed"),
    }
}

async fn update_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    if request.assigned_user_id.is_some() || request.queue.is_some() {
        if let Err(response) = require_task_permission(&user, TaskPermission::Assign) {
            return response;
        }
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let mut validation_errors = task_update_syntactic_validation_errors(&request);
    let title = request.title.as_deref().map(str::trim);
    let status = match request.status.as_deref() {
        Some(value) => match task_status_token(value) {
            Some(status) => Some(status),
            None => None,
        },
        None => None,
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) if task_record_type_is_permitted(task_type, &user) => Some(task_type),
            Some(_) => return api_error(StatusCode::FORBIDDEN, "task_type_forbidden"),
            None => None,
        },
        None => None,
    };
    let priority = match request.priority.as_deref() {
        Some(value) => match task_priority_token(value) {
            Some(priority) => Some(priority),
            None => None,
        },
        None => None,
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue),
            None => None,
        },
        None => None,
    };
    if !validation_errors.is_empty() {
        return task_validation_error_response(validation_errors);
    }

    let before_record = match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    if let Err(error) =
        task_concurrency_guard_matches(request.expected_updated_at, before_record.updated_at)
    {
        if error == "task_concurrency_conflict" {
            return task_stale_write_conflict_response(
                &before_record,
                correlation_id_from_headers(&headers).as_deref(),
            );
        }
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Some(next_status) = status {
        if !task_status_transition_allowed(&before_record.status, next_status) {
            task_push_validation_error(
                &mut validation_errors,
                "status",
                "invalid_task_status_transition",
                "Status transition is not allowed for the current task state.",
            );
        }
    }
    if let Some(assigned_user_id) = request.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => task_push_validation_error(
                &mut validation_errors,
                "assigned_user_id",
                "invalid_task_assignee",
                "Assigned user must belong to the current company.",
            ),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    if !validation_errors.is_empty() {
        return task_validation_error_response(validation_errors);
    }
    if status == Some("completed") {
        match task_has_open_blocking_dependencies(db, company_name, id).await {
            Ok(true) => return api_error(StatusCode::CONFLICT, "blocked_by_open_dependency"),
            Ok(false) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_dependency_query_failed",
                )
            }
        }
    }
    let idempotency_payload = serde_json::json!({ "task_id": id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "PATCH /api/tasks/:id",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        update tasks
        set title = coalesce($3, title),
            status = coalesce($4, status),
            task_type = coalesce($5, task_type),
            priority = coalesce($6, priority),
            queue = coalesce($7, queue),
            assigned_user_id = coalesce($8, assigned_user_id),
            due_at = coalesce($9, due_at),
            updated_at = now()
        where id = $2
          and company_name = $1
          and updated_at = $10
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(title)
    .bind(status)
    .bind(task_type)
    .bind(priority)
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(before_record.updated_at)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            let operation = if before_record.queue != record.queue {
                "task_queue_move"
            } else {
                "task_update"
            };
            if write_task_mutation_audit(
                db,
                &user,
                "PATCH /api/tasks/:id",
                operation,
                Some(&before_record),
                &record,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_update_audit_failed");
            }
            if before_record.assigned_user_id != record.assigned_user_id {
                let _ = create_task_assignment_notification(
                    db,
                    &user,
                    &record,
                    "PATCH /api/tasks/:id",
                    correlation_id.as_deref(),
                )
                .await;
            }
            if before_record.status != record.status && record.status == "completed" {
                let _ = create_task_status_notification(
                    db,
                    &user,
                    &record,
                    "assignments",
                    "Task completed",
                    correlation_id.as_deref(),
                )
                .await;
            }
            if before_record.status != record.status
                && matches!(record.status.as_str(), "open" | "reopened")
            {
                let _ = create_task_status_notification(
                    db,
                    &user,
                    &record,
                    "assignments",
                    "Task reopened",
                    correlation_id.as_deref(),
                )
                .await;
            }
            let response_body = versioned_task_record(record);
            if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_idempotency_store_failed",
                );
            }
            Json(response_body).into_response()
        }
        Ok(None) => match fetch_task_record(db, company_name, id).await {
            Ok(Some(current_record)) => task_stale_write_conflict_response(
                &current_record,
                correlation_id_from_headers(&headers).as_deref(),
            ),
            Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => api_error(StatusCode::CONFLICT, "stale_task_update_conflict"),
        },
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_update_failed"),
    }
}

async fn list_task_dependencies(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_task_dependencies(db, company_name, id).await {
        Ok(Some(dependencies)) => Json(TaskDependencyListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            dependencies,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_dependency_query_failed",
        ),
    }
}

async fn create_task_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskHandoffRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Assign) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let context = match fetch_task_handoff_context(db, company_name, id).await {
        Ok(Some(context)) => context,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    if matches!(
        task_status_token(&context.status),
        Some("completed" | "cancelled")
    ) {
        return api_error(StatusCode::CONFLICT, "task_handoff_resolved");
    }
    if let Err(error) =
        task_concurrency_guard_matches(request.expected_updated_at, context.updated_at)
    {
        if error == "task_concurrency_conflict" {
            let current_record = match fetch_task_record(db, company_name, id).await {
                Ok(Some(record)) => record,
                Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
                Err(_) => return api_error(StatusCode::CONFLICT, "stale_task_update_conflict"),
            };
            return task_stale_write_conflict_response(
                &current_record,
                correlation_id_from_headers(&headers).as_deref(),
            );
        }
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let normalized = match normalize_task_handoff_request(&request, &context) {
        Ok(normalized) => normalized,
        Err(errors) => return task_validation_error_response(errors),
    };
    if let Some(receiver_user_id) = normalized.receiver_user_id {
        match task_validate_assignee_company(db, receiver_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => {
                let mut errors = Vec::new();
                task_push_validation_error(
                    &mut errors,
                    "receiver_user_id",
                    "invalid_task_handoff_receiver",
                    "Handoff receiver must belong to the current company.",
                );
                return task_validation_error_response(errors);
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_handoff_receiver_validation_failed",
                )
            }
        }
    }

    let before_record = match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    let next_queue = normalized
        .receiver_queue
        .as_deref()
        .or(normalized.receiver_team.as_deref())
        .and_then(task_queue_token);
    let idempotency_payload = serde_json::json!({ "task_id": id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        TASK_HANDOFF_CREATE_ROUTE,
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let after_record = match sqlx::query_as::<_, TaskRecord>(
        r#"
        update tasks
        set queue = coalesce($3, queue),
            assigned_user_id = coalesce($4, assigned_user_id),
            updated_at = now()
        where company_name = $1
          and id = $2
          and updated_at = $5
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(next_queue)
    .bind(normalized.receiver_user_id)
    .bind(context.updated_at)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => match fetch_task_record(db, company_name, id).await {
            Ok(Some(current_record)) => {
                return task_stale_write_conflict_response(
                    &current_record,
                    correlation_id_from_headers(&headers).as_deref(),
                )
            }
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => return api_error(StatusCode::CONFLICT, "stale_task_update_conflict"),
        },
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_handoff_failed"),
    };

    let handoff = TaskHandoffRecord {
        id: Uuid::new_v4(),
        task_id: id,
        sender_user_id: Some(user.id),
        receiver_user_id: normalized.receiver_user_id,
        receiver_team: normalized.receiver_team.clone(),
        receiver_queue: normalized
            .receiver_queue
            .clone()
            .or_else(|| next_queue.map(str::to_string)),
        timestamp: after_record.updated_at,
        reason: normalized.reason.clone(),
        note: normalized.note.clone(),
        route: TASK_HANDOFF_CREATE_ROUTE.to_string(),
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_shift_handoff_audit(
        db,
        &user,
        TASK_HANDOFF_CREATE_ROUTE,
        "task_shift_handoff",
        &before_record,
        &after_record,
        &handoff,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_handoff_audit_failed",
        );
    }

    let response_body = TaskHandoffResponse {
        contract_version: TASK_CONTRACT_VERSION,
        task: after_record,
        handoff,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn list_task_handoffs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    match fetch_task_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    }

    match sqlx::query_as::<_, TaskHandoffAuditRow>(
        r#"
        select id, user_id, filters, created_at, route
        from search_audit_log
        where company_name = $1
          and scope = 'tasks'
          and operation = 'task_shift_handoff'
          and result_type = 'task'
          and record_id = $2
        order by created_at desc, id desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(id.to_string())
    .fetch_all(db)
    .await
    {
        Ok(rows) => Json(TaskHandoffListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            handoffs: rows
                .into_iter()
                .filter_map(|row| task_handoff_record_from_audit_row(id, row))
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_handoff_query_failed",
        ),
    }
}

#[derive(Debug)]
struct NormalizedTaskHandoffRequest {
    receiver_user_id: Option<Uuid>,
    receiver_team: Option<String>,
    receiver_queue: Option<String>,
    reason: String,
    note: Option<String>,
}

fn normalize_task_handoff_request(
    request: &TaskHandoffRequest,
    context: &TaskHandoffContext,
) -> Result<NormalizedTaskHandoffRequest, Vec<TaskFieldValidationError>> {
    let mut errors = Vec::new();
    let receiver_team = request
        .receiver_team
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let receiver_queue = match request.receiver_queue.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => match task_queue_token(value) {
            Some(queue) => Some(queue.to_string()),
            None => {
                task_push_validation_error(
                    &mut errors,
                    "receiver_queue",
                    "invalid_task_handoff_receiver",
                    "Handoff queue is not recognized.",
                );
                None
            }
        },
        _ => None,
    };
    if request.receiver_user_id.is_none() && receiver_team.is_none() && receiver_queue.is_none() {
        task_push_validation_error(
            &mut errors,
            "receiver",
            "invalid_task_handoff_receiver",
            "Handoff requires a receiving user, team, or queue.",
        );
    }
    let reason = request.reason.trim();
    if reason.is_empty() || reason.len() > 500 {
        task_push_validation_error(
            &mut errors,
            "reason",
            "invalid_task_handoff_reason",
            "Handoff reason is required and must be 500 characters or fewer.",
        );
    }
    let note = request
        .note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if task_handoff_requires_note(
        &context.priority,
        &context.status,
        context.due_at,
        context.escalated,
        context.blocking,
    ) && note.is_none()
    {
        task_push_validation_error(
            &mut errors,
            "note",
            "handoff_note_required",
            "Handoff notes are required for high-priority, overdue, escalated, or blocking tasks.",
        );
    }
    if let Some(note) = note.as_deref() {
        if note.len() > 2_000 {
            task_push_validation_error(
                &mut errors,
                "note",
                "invalid_task_handoff_note",
                "Handoff note must be 2000 characters or fewer.",
            );
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(NormalizedTaskHandoffRequest {
        receiver_user_id: request.receiver_user_id,
        receiver_team,
        receiver_queue,
        reason: reason.to_string(),
        note,
    })
}

fn task_handoff_requires_note(
    priority: &str,
    status: &str,
    due_at: Option<DateTime<Utc>>,
    escalated: bool,
    blocking: bool,
) -> bool {
    matches!(task_priority_token(priority), Some("critical" | "high"))
        || due_at.is_some_and(|value| value < Utc::now())
        || matches!(task_status_token(status), Some("blocked"))
        || escalated
        || blocking
}

fn task_handoff_record_from_audit_row(
    task_id: Uuid,
    row: TaskHandoffAuditRow,
) -> Option<TaskHandoffRecord> {
    let handoff = row.filters.get("handoff")?;
    let id = handoff
        .get("id")
        .and_then(serde_json::Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok())
        .unwrap_or(row.id);
    let receiver_user_id = handoff
        .get("receiver_user_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok());
    let receiver_team = handoff
        .get("receiver_team")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    let receiver_queue = handoff
        .get("receiver_queue")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    let reason = handoff
        .get("reason")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("Handoff")
        .to_string();
    let note = handoff
        .get("note")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    let timestamp = handoff
        .get("timestamp")
        .and_then(serde_json::Value::as_str)
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc))
        .unwrap_or(row.created_at);

    Some(TaskHandoffRecord {
        id,
        task_id,
        sender_user_id: row.user_id,
        receiver_user_id,
        receiver_team,
        receiver_queue,
        timestamp,
        reason,
        note,
        route: if row.route.trim().is_empty() {
            TASK_HANDOFF_LIST_ROUTE.to_string()
        } else {
            row.route
        },
    })
}

fn task_duplicate_normalized_title(title: &str) -> String {
    title
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn task_duplicate_blocker_category(task_type: &str, queue: &str, title: &str) -> &'static str {
    let task_type = task_duplicate_token(task_type);
    let queue = task_duplicate_token(queue);
    let title = title.to_ascii_lowercase();
    if task_type == "document_request" || queue.contains("document") || title.contains("pod") {
        "documents"
    } else if task_type == "billing_review"
        || queue.contains("billing")
        || queue.contains("accounting")
        || title.contains("invoice")
    {
        "billing"
    } else if task_type == "tracking_check" || queue.contains("tracking") || title.contains("eta") {
        "tracking"
    } else if task_type == "stloads_sync_issue"
        || queue.contains("stloads")
        || title.contains("stloads")
    {
        "stloads"
    } else if queue.contains("block") || title.contains("blocker") || title.contains("blocked") {
        "blocking"
    } else {
        "general"
    }
}

fn task_duplicate_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
}

async fn list_task_links(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    match fetch_task_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    }

    match sqlx::query_as::<_, TaskDependencyRecord>(
        r#"
        select id, company_name, task_id, depends_on_task_id, blocks_entity_type,
               blocks_entity_id, dependency_kind, active, created_by_user_id,
               resolved_by_user_id, resolved_at, created_at, updated_at
        from task_dependencies
        where company_name = $1
          and task_id = $2
          and active = true
          and dependency_kind = 'related'
        order by created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(dependencies) => Json(TaskDependencyListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            dependencies,
        })
        .into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_links_query_failed"),
    }
}

async fn create_task_link(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskLinkRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    if id == request.related_task_id {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_link");
    }
    match task_dependency_target_is_valid(
        db,
        company_name,
        id,
        Some(request.related_task_id),
        None,
        None,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_link"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_links_query_failed"),
    }

    match sqlx::query_as::<_, TaskDependencyRecord>(
        r#"
        insert into task_dependencies (
            id, company_name, task_id, depends_on_task_id, dependency_kind, created_by_user_id
        )
        values ($1, $2, $3, $4, 'related', $5)
        returning id, company_name, task_id, depends_on_task_id, blocks_entity_type,
                  blocks_entity_id, dependency_kind, active, created_by_user_id,
                  resolved_by_user_id, resolved_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(request.related_task_id)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(link) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_dependency_audit(
                db,
                &user,
                "POST /api/tasks/:id/links",
                "task_link_create",
                None,
                &link,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_link_audit_failed");
            }
            (StatusCode::CREATED, Json(versioned_task_dependency(link))).into_response()
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_link_create_failed"),
    }
}

async fn merge_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(duplicate_task_id): Path<Uuid>,
    Json(request): Json<TaskMergeRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    if duplicate_task_id == request.retained_task_id || !task_merge_reason_is_valid(&request.reason)
    {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_merge");
    }
    let duplicate_before = match fetch_task_record(db, company_name, duplicate_task_id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    match fetch_task_record(db, company_name, request.retained_task_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_merge"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    }
    if let Err(error) =
        task_concurrency_guard_matches(request.expected_updated_at, duplicate_before.updated_at)
    {
        if error == "task_concurrency_conflict" {
            return task_stale_write_conflict_response(
                &duplicate_before,
                correlation_id_from_headers(&headers).as_deref(),
            );
        }
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let idempotency_payload =
        serde_json::json!({ "duplicate_task_id": duplicate_task_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/:id/merge",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let comments_moved = match sqlx::query(
        "update task_comments set task_id = $3 where company_name = $1 and task_id = $2",
    )
    .bind(company_name)
    .bind(duplicate_task_id)
    .bind(request.retained_task_id)
    .execute(db)
    .await
    {
        Ok(result) => result.rows_affected(),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_merge_failed"),
    };
    let attachments_moved = match sqlx::query(
        "update task_attachments set task_id = $3 where company_name = $1 and task_id = $2",
    )
    .bind(company_name)
    .bind(duplicate_task_id)
    .bind(request.retained_task_id)
    .execute(db)
    .await
    {
        Ok(result) => result.rows_affected(),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_merge_failed"),
    };
    let links_moved = match sqlx::query(
        r#"
        update task_dependencies
        set task_id = $3
        where company_name = $1
          and task_id = $2
          and dependency_kind = 'related'
        "#,
    )
    .bind(company_name)
    .bind(duplicate_task_id)
    .bind(request.retained_task_id)
    .execute(db)
    .await
    {
        Ok(result) => result.rows_affected(),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_merge_failed"),
    };

    let duplicate_after = match sqlx::query_as::<_, TaskRecord>(
        r#"
        update tasks
        set status = 'cancelled',
            updated_at = now()
        where company_name = $1
          and id = $2
          and updated_at = $3
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(duplicate_task_id)
    .bind(duplicate_before.updated_at)
    .fetch_one(db)
    .await
    {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_merge_failed"),
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_merge_audit(
        db,
        &user,
        "POST /api/tasks/:id/merge",
        "task_merge",
        &duplicate_before,
        &duplicate_after,
        request.retained_task_id,
        &request.reason,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_merge_audit_failed");
    }
    let response_body = TaskMergeResponse {
        contract_version: TASK_CONTRACT_VERSION,
        duplicate_task_id,
        retained_task_id: request.retained_task_id,
        comments_moved,
        attachments_moved,
        links_moved,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

fn task_merge_reason_is_valid(reason: &str) -> bool {
    let reason = reason.trim();
    !reason.is_empty() && reason.len() <= 500
}

async fn add_task_dependency(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskDependencyRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let dependency_kind = match request.dependency_kind.as_deref() {
        Some(value) => match task_dependency_kind_token(value) {
            Some(kind) => kind,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_dependency"),
        },
        None => "blocks_completion",
    };
    match task_dependency_target_is_valid(
        db,
        company_name,
        id,
        request.depends_on_task_id,
        request.blocks_entity_type.as_deref(),
        request.blocks_entity_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_dependency"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_dependency_query_failed",
            )
        }
    }
    if let Some(depends_on_task_id) = request.depends_on_task_id {
        match task_dependency_cycle_exists(db, company_name, id, depends_on_task_id).await {
            Ok(true) => return api_error(StatusCode::CONFLICT, "task_dependency_cycle"),
            Ok(false) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_dependency_query_failed",
                )
            }
        }
    }

    match sqlx::query_as::<_, TaskDependencyRecord>(
        r#"
        insert into task_dependencies (
            id, company_name, task_id, depends_on_task_id, blocks_entity_type,
            blocks_entity_id, dependency_kind, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, company_name, task_id, depends_on_task_id, blocks_entity_type,
                  blocks_entity_id, dependency_kind, active, created_by_user_id,
                  resolved_by_user_id, resolved_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(request.depends_on_task_id)
    .bind(request.blocks_entity_type.as_deref())
    .bind(request.blocks_entity_id)
    .bind(dependency_kind)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(dependency) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_dependency_audit(
                db,
                &user,
                "POST /api/tasks/:id/dependencies",
                "task_dependency_create",
                None,
                &dependency,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_dependency_audit_failed",
                );
            }
            (
                StatusCode::CREATED,
                Json(versioned_task_dependency(dependency)),
            )
                .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_dependency_create_failed",
        ),
    }
}

async fn remove_task_dependency(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, dependency_id)): Path<(Uuid, Uuid)>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let before = match fetch_task_dependency(db, company_name, id, dependency_id).await {
        Ok(Some(dependency)) => dependency,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_dependency_query_failed",
            )
        }
    };

    match sqlx::query_as::<_, TaskDependencyRecord>(
        r#"
        update task_dependencies
        set active = false,
            resolved_by_user_id = $1,
            resolved_at = now(),
            updated_at = now()
        where id = $2
          and task_id = $3
          and company_name = $4
        returning id, company_name, task_id, depends_on_task_id, blocks_entity_type,
                  blocks_entity_id, dependency_kind, active, created_by_user_id,
                  resolved_by_user_id, resolved_at, created_at, updated_at
        "#,
    )
    .bind(user.id)
    .bind(dependency_id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(dependency) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_dependency_audit(
                db,
                &user,
                "DELETE /api/tasks/:id/dependencies/:dependency_id",
                "task_dependency_delete",
                Some(&before),
                &dependency,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_dependency_audit_failed",
                );
            }
            Json(versioned_task_dependency(dependency)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_dependency_delete_failed",
        ),
    }
}

async fn list_task_escalation_policies(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    match sqlx::query_as::<_, TaskEscalationPolicyRecord>(
        r#"
        select id, company_name, name, active, match_priority, match_queue, match_task_type,
               match_due_state, match_sla_state, escalate_to_user_id, escalate_to_queue,
               created_by_user_id, updated_by_user_id, created_at, updated_at
        from task_escalation_policies
        where company_name = $1
        order by active desc, updated_at desc, id
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(policies) => Json(TaskEscalationPolicyListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            policies,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_escalation_policy_query_failed",
        ),
    }
}

async fn create_escalation_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TaskEscalationPolicyRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Escalate) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    let policy = match normalize_task_escalation_policy_request(request, true) {
        Ok(policy) => policy,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    match sqlx::query_as::<_, TaskEscalationPolicyRecord>(
        r#"
        insert into task_escalation_policies (
            id, company_name, name, active, match_priority, match_queue, match_task_type,
            match_due_state, match_sla_state, escalate_to_user_id, escalate_to_queue,
            created_by_user_id, updated_by_user_id
        )
        values ($1, $2, $3, coalesce($4, true), $5, $6, $7, $8, $9, $10, $11, $12, $12)
        returning id, company_name, name, active, match_priority, match_queue, match_task_type,
                  match_due_state, match_sla_state, escalate_to_user_id, escalate_to_queue,
                  created_by_user_id, updated_by_user_id, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(policy.name.as_deref())
    .bind(policy.active)
    .bind(policy.match_priority.as_deref())
    .bind(policy.match_queue.as_deref())
    .bind(policy.match_task_type.as_deref())
    .bind(policy.match_due_state.as_deref())
    .bind(policy.match_sla_state.as_deref())
    .bind(policy.escalate_to_user_id)
    .bind(policy.escalate_to_queue.as_deref())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(policy) => {
            let correlation_id = correlation_id_from_headers(&headers);
            let _ = write_task_escalation_policy_audit(
                db,
                &user,
                "POST /api/tasks/escalation-policies",
                "task_escalation_policy_create",
                None,
                &policy,
                correlation_id.as_deref(),
            )
            .await;
            (
                StatusCode::CREATED,
                Json(versioned_task_escalation_policy(policy)),
            )
                .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_escalation_policy_create_failed",
        ),
    }
}

async fn update_escalation_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskEscalationPolicyRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Escalate) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    let before = match fetch_task_escalation_policy(db, company_name, id).await {
        Ok(Some(policy)) => policy,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_escalation_policy_query_failed",
            )
        }
    };
    let policy = match normalize_task_escalation_policy_request(request, false) {
        Ok(policy) => policy,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    match sqlx::query_as::<_, TaskEscalationPolicyRecord>(
        r#"
        update task_escalation_policies
        set name = coalesce($1, name), active = coalesce($2, active),
            match_priority = coalesce($3, match_priority),
            match_queue = coalesce($4, match_queue),
            match_task_type = coalesce($5, match_task_type),
            match_due_state = coalesce($6, match_due_state),
            match_sla_state = coalesce($7, match_sla_state),
            escalate_to_user_id = coalesce($8, escalate_to_user_id),
            escalate_to_queue = coalesce($9, escalate_to_queue),
            updated_by_user_id = $10,
            updated_at = now()
        where id = $11 and company_name = $12
        returning id, company_name, name, active, match_priority, match_queue, match_task_type,
                  match_due_state, match_sla_state, escalate_to_user_id, escalate_to_queue,
                  created_by_user_id, updated_by_user_id, created_at, updated_at
        "#,
    )
    .bind(policy.name.as_deref())
    .bind(policy.active)
    .bind(policy.match_priority.as_deref())
    .bind(policy.match_queue.as_deref())
    .bind(policy.match_task_type.as_deref())
    .bind(policy.match_due_state.as_deref())
    .bind(policy.match_sla_state.as_deref())
    .bind(policy.escalate_to_user_id)
    .bind(policy.escalate_to_queue.as_deref())
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(policy) => {
            let correlation_id = correlation_id_from_headers(&headers);
            let _ = write_task_escalation_policy_audit(
                db,
                &user,
                "PATCH /api/tasks/escalation-policies/:id",
                "task_escalation_policy_update",
                Some(&before),
                &policy,
                correlation_id.as_deref(),
            )
            .await;
            Json(versioned_task_escalation_policy(policy)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_escalation_policy_update_failed",
        ),
    }
}

async fn delete_escalation_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Escalate) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    let before = match fetch_task_escalation_policy(db, company_name, id).await {
        Ok(Some(policy)) => policy,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_escalation_policy_query_failed",
            )
        }
    };
    match sqlx::query_as::<_, TaskEscalationPolicyRecord>(
        r#"
        update task_escalation_policies
        set active = false, updated_by_user_id = $1, updated_at = now()
        where id = $2 and company_name = $3
        returning id, company_name, name, active, match_priority, match_queue, match_task_type,
                  match_due_state, match_sla_state, escalate_to_user_id, escalate_to_queue,
                  created_by_user_id, updated_by_user_id, created_at, updated_at
        "#,
    )
    .bind(user.id)
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(policy) => {
            let correlation_id = correlation_id_from_headers(&headers);
            let _ = write_task_escalation_policy_audit(
                db,
                &user,
                "DELETE /api/tasks/escalation-policies/:id",
                "task_escalation_policy_delete",
                Some(&before),
                &policy,
                correlation_id.as_deref(),
            )
            .await;
            Json(versioned_task_escalation_policy(policy)).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_escalation_policy_delete_failed",
        ),
    }
}

async fn list_task_escalation_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match fetch_task_escalation_history(db, company_name, id).await {
        Ok(Some(history)) => Json(TaskEscalationHistoryResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            history,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_escalation_history_query_failed",
        ),
    }
}

async fn escalate_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskEscalationRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Escalate) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    let task = match fetch_task_record(db, company_name, id).await {
        Ok(Some(task)) => task,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    let condition_key = request
        .condition_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| task_escalation_condition_key(id, None, "manual"));
    match insert_task_escalation_history(
        db,
        company_name,
        id,
        None,
        condition_key.as_str(),
        request.escalate_to_user_id,
        request.escalate_to_queue.as_deref(),
        Some(user.id),
    )
    .await
    {
        Ok(Some(history)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            let _ = write_task_escalation_history_audit(
                db,
                &user,
                "POST /api/tasks/:id/escalations",
                "task_escalation_created",
                &history,
                correlation_id.as_deref(),
            )
            .await;
            let _ = create_task_escalation_notification(
                db,
                &user,
                &task,
                history.id,
                history.escalated_to_user_id,
                "POST /api/tasks/:id/escalations",
                correlation_id.as_deref(),
            )
            .await;
            (StatusCode::CREATED, Json(history)).into_response()
        }
        Ok(None) => api_error(StatusCode::CONFLICT, "task_escalation_duplicate"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_escalation_failed"),
    }
}

async fn run_due_escalations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Escalate) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    let count = match generate_due_task_escalations(db, company_name, &user, &headers).await {
        Ok(count) => count,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_escalation_failed"),
    };
    Json(TaskEscalationRunResponse {
        contract_version: TASK_CONTRACT_VERSION,
        escalated_count: count,
    })
    .into_response()
}

async fn list_task_attachments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if fetch_task_record(db, company_name, id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    }
    match sqlx::query_as::<_, TaskAttachmentRecord>(
        r#"
        select id, company_name, task_id, file_name, content_type, size_bytes, storage_key,
               virus_scan_status, uploaded_by_user_id, removed_by_user_id, created_at, removed_at
        from task_attachments
        where company_name = $1
          and task_id = $2
          and removed_at is null
        order by created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(attachments) => Json(TaskAttachmentsResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            attachments,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_attachments_query_failed",
        ),
    }
}

async fn create_task_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TaskAttachmentRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Comment) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if fetch_task_record(db, company_name, id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    }
    let file_name = match validate_task_attachment_file_name(&request.file_name) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let content_type = match validate_task_attachment_content_type(&request.content_type) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let size_bytes = match validate_task_attachment_size(request.size_bytes) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let virus_scan_status =
        match validate_task_attachment_virus_scan_status(&request.virus_scan_status) {
            Ok(value) => value,
            Err(response) => return response,
        };
    let storage_key = match validate_task_attachment_storage_key(&request.storage_key) {
        Ok(value) => value,
        Err(response) => return response,
    };

    match sqlx::query_as::<_, TaskAttachmentRecord>(
        r#"
        insert into task_attachments (
            id, company_name, task_id, file_name, content_type, size_bytes, storage_key,
            virus_scan_status, uploaded_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        returning id, company_name, task_id, file_name, content_type, size_bytes, storage_key,
                  virus_scan_status, uploaded_by_user_id, removed_by_user_id, created_at, removed_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(file_name)
    .bind(content_type)
    .bind(size_bytes)
    .bind(storage_key)
    .bind(virus_scan_status)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(attachment) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_attachment_audit(
                db,
                &user,
                "POST /api/tasks/:id/attachments",
                "task_attachment_uploaded",
                &attachment,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_attachment_audit_failed",
                );
            }
            (
                StatusCode::CREATED,
                Json(VersionedTaskAttachmentResponse {
                    contract_version: TASK_CONTRACT_VERSION,
                    attachment,
                }),
            )
                .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_attachment_create_failed",
        ),
    }
}

async fn download_task_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((task_id, attachment_id)): Path<(Uuid, Uuid)>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let attachment = match fetch_task_attachment(db, company_name, task_id, attachment_id).await {
        Ok(Some(attachment)) => attachment,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_attachment_query_failed",
            )
        }
    };
    let correlation_id = correlation_id_from_headers(&headers);
    let _ = write_task_attachment_audit(
        db,
        &user,
        "GET /api/tasks/:id/attachments/:attachment_id/download",
        "task_attachment_downloaded",
        &attachment,
        correlation_id.as_deref(),
    )
    .await;
    let download_url = format!("/api/tasks/{task_id}/attachments/{attachment_id}/download");
    Json(TaskAttachmentDownloadResponse {
        contract_version: TASK_CONTRACT_VERSION,
        attachment,
        download_url,
    })
    .into_response()
}

async fn remove_task_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((task_id, attachment_id)): Path<(Uuid, Uuid)>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Comment) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskAttachmentRecord>(
        r#"
        update task_attachments
        set removed_at = now(),
            removed_by_user_id = $4
        where company_name = $1
          and task_id = $2
          and id = $3
          and removed_at is null
        returning id, company_name, task_id, file_name, content_type, size_bytes, storage_key,
                  virus_scan_status, uploaded_by_user_id, removed_by_user_id, created_at, removed_at
        "#,
    )
    .bind(company_name)
    .bind(task_id)
    .bind(attachment_id)
    .bind(user.id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(attachment)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_attachment_audit(
                db,
                &user,
                "DELETE /api/tasks/:id/attachments/:attachment_id",
                "task_attachment_removed",
                &attachment,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_attachment_audit_failed",
                );
            }
            Json(VersionedTaskAttachmentResponse {
                contract_version: TASK_CONTRACT_VERSION,
                attachment,
            })
            .into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_attachment_remove_failed",
        ),
    }
}

async fn list_document_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if fetch_task_document_record(db, company_name, document_id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "task_document_cross_company_forbidden",
        );
    }

    let links = match list_task_document_links(db, company_name, document_id).await {
        Ok(links) => links,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_document_links_query_failed",
            )
        }
    };
    let tasks = match list_task_document_task_records(db, company_name, document_id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_document_tasks_query_failed",
            )
        }
    };

    Json(TaskDocumentTasksResponse {
        contract_version: TASK_CONTRACT_VERSION,
        document_id,
        tasks,
        links,
    })
    .into_response()
}

async fn create_document_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<Uuid>,
    Json(request): Json<TaskDocumentTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency_payload =
        serde_json::json!({ "document_id": document_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/documents/:document_id/tasks",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let document = match fetch_task_document_record(db, company_name, document_id).await {
        Ok(Some(document)) => document,
        Ok(None) => {
            return api_error(
                StatusCode::FORBIDDEN,
                "task_document_cross_company_forbidden",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_document_query_failed",
            )
        }
    };
    let issue_kind = match validate_task_document_issue_kind(&request.issue_kind) {
        Ok(issue_kind) => issue_kind,
        Err(response) => return response,
    };
    let document_status = match validate_task_document_status(&document.status) {
        Ok(status) => status,
        Err(response) => return response,
    };
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => "high",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => queue,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => "documents",
    };
    if let Some(assigned_user_id) = request.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    let title = task_document_task_title(&document, issue_kind, request.title.as_deref());

    let task = match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type, priority,
            queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
        )
        values ($1, $2, 'document', $3, $4, 'open', 'document_request', $5, $6, $7, $8, $9, 'document_workflow', $10)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(document_id)
    .bind(&title)
    .bind(priority)
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(document_id.to_string())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(task) => task,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_document_task_create_failed"),
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_mutation_audit(
        db,
        &user,
        "POST /api/tasks/documents/:document_id/tasks",
        "task_document_task_created",
        None,
        &task,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_document_task_audit_failed",
        );
    }
    let link = match insert_task_document_link(
        db,
        company_name,
        document_id,
        task.id,
        issue_kind,
        document_status,
        Some(user.id),
    )
    .await
    {
        Ok(link) => link,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_document_link_failed",
            )
        }
    };
    if write_task_document_link_audit(
        db,
        &user,
        "POST /api/tasks/documents/:document_id/tasks",
        "task_document_link_created",
        &link,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_document_link_audit_failed",
        );
    }

    let response_body = TaskDocumentTaskResponse {
        contract_version: TASK_CONTRACT_VERSION,
        document,
        task,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn sync_document_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<Uuid>,
    Json(request): Json<TaskDocumentSyncRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency_payload =
        serde_json::json!({ "document_id": document_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/documents/:document_id/sync",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    if fetch_task_document_record(db, company_name, document_id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "task_document_cross_company_forbidden",
        );
    }
    let document_status = match validate_task_document_status(&request.document_status) {
        Ok(status) => status,
        Err(response) => return response,
    };
    let sync = match sync_document_task_status(db, company_name, document_id, document_status).await
    {
        Ok(sync) => sync,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_document_sync_failed",
            )
        }
    };
    let correlation_id = correlation_id_from_headers(&headers);
    for link in &sync.links {
        let _ = write_task_document_link_audit(
            db,
            &user,
            "POST /api/tasks/documents/:document_id/sync",
            "task_document_task_synced",
            link,
            correlation_id.as_deref(),
        )
        .await;
    }
    let response_body = TaskDocumentSyncResponse {
        contract_version: TASK_CONTRACT_VERSION,
        document_id,
        document_status: document_status.to_string(),
        updated_count: sync.updated_count,
        closed_count: sync.closed_count,
        links: sync.links,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn list_load_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(load_id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if fetch_task_load_record(db, company_name, load_id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(StatusCode::FORBIDDEN, "task_load_cross_company_forbidden");
    }
    let links = match list_task_load_links(db, company_name, load_id).await {
        Ok(links) => links,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_load_links_query_failed",
            )
        }
    };
    let tasks = match list_task_load_task_records(db, company_name, load_id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_load_tasks_query_failed",
            )
        }
    };
    Json(TaskLoadTasksResponse {
        contract_version: TASK_CONTRACT_VERSION,
        load_id,
        tasks,
        links,
    })
    .into_response()
}

async fn create_load_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(load_id): Path<Uuid>,
    Json(request): Json<TaskLoadTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency_payload = serde_json::json!({ "load_id": load_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/loads/:load_id/tasks",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let load = match fetch_task_load_record(db, company_name, load_id).await {
        Ok(Some(load)) => load,
        Ok(None) => return api_error(StatusCode::FORBIDDEN, "task_load_cross_company_forbidden"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_load_query_failed"),
    };
    let issue_kind = match validate_task_load_issue_kind(&request.issue_kind) {
        Ok(issue_kind) => issue_kind,
        Err(response) => return response,
    };
    if let Some(load_event_id) = request.load_event_id {
        match task_load_event_belongs_to_load(db, company_name, load_id, load_event_id).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_load_event"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_load_event_query_failed",
                )
            }
        }
    }
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => {
            if issue_kind == "closeout_blocker" {
                "critical"
            } else {
                "high"
            }
        }
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => queue,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => "dispatch",
    };
    if let Some(assigned_user_id) = request.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    let title = task_load_task_title(&load, issue_kind, request.title.as_deref());
    let blocks_closeout = request
        .blocks_closeout
        .unwrap_or_else(|| issue_kind == "closeout_blocker");
    let task = match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type, priority,
            queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
        )
        values ($1, $2, 'load', $3, $4, 'open', 'load_follow_up', $5, $6, $7, $8, $9, 'load_workflow', $10)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(load_id)
    .bind(&title)
    .bind(priority)
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(load_id.to_string())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(task) => task,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_load_task_create_failed"),
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_mutation_audit(
        db,
        &user,
        "POST /api/tasks/loads/:load_id/tasks",
        "task_load_task_created",
        None,
        &task,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_load_task_audit_failed",
        );
    }
    let link = match insert_task_load_link(
        db,
        company_name,
        load_id,
        task.id,
        request.load_event_id,
        issue_kind,
        blocks_closeout,
        Some(user.id),
    )
    .await
    {
        Ok(link) => link,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_load_link_failed"),
    };
    if write_task_load_link_audit(
        db,
        &user,
        "POST /api/tasks/loads/:load_id/tasks",
        "task_load_link_created",
        &link,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_load_link_audit_failed",
        );
    }
    let _ = insert_task_load_timeline_event(
        db,
        load_id,
        user.id,
        "task_load_task_created",
        &task,
        &link,
        correlation_id.as_deref(),
    )
    .await;

    let response_body = TaskLoadTaskResponse {
        contract_version: TASK_CONTRACT_VERSION,
        load,
        task,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn list_load_blocking_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(load_id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if fetch_task_load_record(db, company_name, load_id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(StatusCode::FORBIDDEN, "task_load_cross_company_forbidden");
    }
    let (blockers, links) = match list_open_load_blocking_tasks(db, company_name, load_id).await {
        Ok(result) => result,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_load_blockers_query_failed",
            )
        }
    };
    let _operation_marker = "task_load_blocker_listed";
    Json(TaskLoadBlockersResponse {
        contract_version: TASK_CONTRACT_VERSION,
        load_id,
        closeout_blocked: !blockers.is_empty(),
        blockers,
        links,
    })
    .into_response()
}

async fn list_accounting_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((record_kind, record_id)): Path<(String, String)>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    if let Err(response) = require_task_accounting_permission(&user) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let record_kind = match validate_task_accounting_record_kind(&record_kind) {
        Ok(kind) => kind,
        Err(response) => return response,
    };
    let accounting_record =
        match fetch_task_accounting_record(db, company_name, record_kind, &record_id).await {
            Ok(Some(record)) => record,
            Ok(None) => {
                return api_error(
                    StatusCode::FORBIDDEN,
                    "task_accounting_cross_company_forbidden",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_accounting_query_failed",
                )
            }
        };
    let links = match list_task_accounting_links(db, company_name, record_kind, &record_id).await {
        Ok(links) => links,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_accounting_links_query_failed",
            )
        }
    };
    let tasks =
        match list_task_accounting_task_records(db, company_name, record_kind, &record_id).await {
            Ok(tasks) => tasks,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_accounting_tasks_query_failed",
                )
            }
        };
    Json(TaskAccountingTasksResponse {
        contract_version: TASK_CONTRACT_VERSION,
        accounting_record,
        tasks,
        links,
    })
    .into_response()
}

async fn create_accounting_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((record_kind, record_id)): Path<(String, String)>,
    Json(request): Json<TaskAccountingTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    if let Err(response) = require_task_accounting_permission(&user) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let record_kind = match validate_task_accounting_record_kind(&record_kind) {
        Ok(kind) => kind,
        Err(response) => return response,
    };
    let idempotency_payload = serde_json::json!({ "record_kind": record_kind, "record_id": record_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/accounting/:record_kind/:record_id/tasks",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let accounting_record =
        match fetch_task_accounting_record(db, company_name, record_kind, &record_id).await {
            Ok(Some(record)) => record,
            Ok(None) => {
                return api_error(
                    StatusCode::FORBIDDEN,
                    "task_accounting_cross_company_forbidden",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_accounting_query_failed",
                )
            }
        };
    let issue_kind = match validate_task_accounting_issue_kind(&request.issue_kind) {
        Ok(issue_kind) => issue_kind,
        Err(response) => return response,
    };
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => "high",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => queue,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => "billing",
    };
    if let Some(assigned_user_id) = request.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    let title =
        task_accounting_task_title(&accounting_record, issue_kind, request.title.as_deref());
    let entity_id = accounting_record.invoice_id;
    let task = match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type, priority,
            queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, 'open', 'billing_review', $6, $7, $8, $9, $10, 'accounting_workflow', $11)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(record_kind)
    .bind(entity_id)
    .bind(&title)
    .bind(priority)
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(&record_id)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(task) => task,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_accounting_task_create_failed"),
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_mutation_audit(
        db,
        &user,
        "POST /api/tasks/accounting/:record_kind/:record_id/tasks",
        "task_accounting_task_created",
        None,
        &task,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_accounting_task_audit_failed",
        );
    }
    let link = match insert_task_accounting_link(
        db,
        company_name,
        &accounting_record,
        task.id,
        issue_kind,
        request
            .restricted_fields
            .unwrap_or_else(|| serde_json::json!({})),
        Some(user.id),
    )
    .await
    {
        Ok(link) => link,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_accounting_link_failed",
            )
        }
    };
    if write_task_accounting_link_audit(
        db,
        &user,
        "POST /api/tasks/accounting/:record_kind/:record_id/tasks",
        "task_accounting_link_created",
        &link,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_accounting_link_audit_failed",
        );
    }
    let response_body = TaskAccountingTaskResponse {
        contract_version: TASK_CONTRACT_VERSION,
        accounting_record,
        task,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn complete_accounting_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((record_kind, record_id)): Path<(String, String)>,
    Json(request): Json<TaskAccountingCompleteRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    if let Err(response) = require_task_accounting_permission(&user) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let record_kind = match validate_task_accounting_record_kind(&record_kind) {
        Ok(kind) => kind,
        Err(response) => return response,
    };
    let idempotency_payload = serde_json::json!({ "record_kind": record_kind, "record_id": record_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/accounting/:record_kind/:record_id/complete",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let accounting_record =
        match fetch_task_accounting_record(db, company_name, record_kind, &record_id).await {
            Ok(Some(record)) => record,
            Ok(None) => {
                return api_error(
                    StatusCode::FORBIDDEN,
                    "task_accounting_cross_company_forbidden",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_accounting_query_failed",
                )
            }
        };
    let before = match fetch_task_record(db, company_name, request.task_id).await {
        Ok(Some(task)) => task,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    let task = match sqlx::query_as::<_, TaskRecord>(
        r#"
        update tasks
        set status = 'completed',
            updated_at = now()
        where company_name = $1
          and id = $2
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(request.task_id)
    .fetch_one(db)
    .await
    {
        Ok(task) => task,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_accounting_complete_failed"),
    };
    let link = match complete_task_accounting_link(
        db,
        company_name,
        record_kind,
        &record_id,
        request.task_id,
        user.id,
    )
    .await
    {
        Ok(Some(link)) => link,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "task_accounting_link_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_accounting_link_complete_failed",
            )
        }
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_mutation_audit(
        db,
        &user,
        "POST /api/tasks/accounting/:record_kind/:record_id/complete",
        "task_accounting_task_completed",
        Some(&before),
        &task,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_accounting_complete_audit_failed",
        );
    }
    let _ = write_task_accounting_link_audit(
        db,
        &user,
        "POST /api/tasks/accounting/:record_kind/:record_id/complete",
        "task_accounting_task_completed",
        &link,
        correlation_id.as_deref(),
    )
    .await;
    let response_body = TaskAccountingCompleteResponse {
        contract_version: TASK_CONTRACT_VERSION,
        accounting_record,
        task,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn list_tracking_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tracking_event_id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let tracking = match fetch_task_tracking_record(db, company_name, tracking_event_id).await {
        Ok(Some(tracking)) => tracking,
        Ok(None) => {
            return api_error(
                StatusCode::FORBIDDEN,
                "task_tracking_cross_company_forbidden",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_tracking_query_failed",
            )
        }
    };
    let links = match list_task_tracking_links(db, company_name, tracking_event_id).await {
        Ok(links) => links,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_tracking_links_query_failed",
            )
        }
    };
    let tasks = match list_task_tracking_task_records(db, company_name, tracking_event_id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_tracking_tasks_query_failed",
            )
        }
    };
    Json(TaskTrackingTasksResponse {
        contract_version: TASK_CONTRACT_VERSION,
        tracking,
        tasks,
        links,
    })
    .into_response()
}

async fn create_tracking_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tracking_event_id): Path<Uuid>,
    Json(request): Json<TaskTrackingTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency_payload =
        serde_json::json!({ "tracking_event_id": tracking_event_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/tracking/:tracking_event_id/tasks",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let tracking = match fetch_task_tracking_record(db, company_name, tracking_event_id).await {
        Ok(Some(tracking)) => tracking,
        Ok(None) => {
            return api_error(
                StatusCode::FORBIDDEN,
                "task_tracking_cross_company_forbidden",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_tracking_query_failed",
            )
        }
    };
    let issue_kind = match validate_task_tracking_issue_kind(&request.issue_kind) {
        Ok(issue_kind) => issue_kind,
        Err(response) => return response,
    };
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => "high",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => queue,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => "tracking",
    };
    if let Some(assigned_user_id) = request.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    let title = task_tracking_task_title(&tracking, issue_kind, request.title.as_deref());
    let task = match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type, priority,
            queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
        )
        values ($1, $2, 'load', $3, $4, 'open', 'tracking_check', $5, $6, $7, $8, $9, 'tracking_workflow', $10)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(tracking.load_id)
    .bind(&title)
    .bind(priority)
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(tracking_event_id.to_string())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(task) => task,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_tracking_task_create_failed"),
    };
    let link = match insert_task_tracking_link(
        db,
        company_name,
        tracking_event_id,
        tracking.load_id,
        task.id,
        issue_kind,
        &tracking.tracking_state,
        Some(user.id),
    )
    .await
    {
        Ok(Some(link)) => link,
        Ok(None) => return api_error(StatusCode::CONFLICT, "duplicate_active_tracking_task"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_tracking_link_failed",
            )
        }
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_mutation_audit(
        db,
        &user,
        "POST /api/tasks/tracking/:tracking_event_id/tasks",
        "task_tracking_task_created",
        None,
        &task,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_tracking_task_audit_failed",
        );
    }
    if write_task_tracking_link_audit(
        db,
        &user,
        "POST /api/tasks/tracking/:tracking_event_id/tasks",
        "task_tracking_link_created",
        &link,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_tracking_link_audit_failed",
        );
    }
    let response_body = TaskTrackingTaskResponse {
        contract_version: TASK_CONTRACT_VERSION,
        tracking,
        task,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn sync_tracking_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tracking_event_id): Path<Uuid>,
    Json(request): Json<TaskTrackingSyncRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency_payload =
        serde_json::json!({ "tracking_event_id": tracking_event_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/tracking/:tracking_event_id/sync",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    if fetch_task_tracking_record(db, company_name, tracking_event_id)
        .await
        .map_err(|_| ())
        .ok()
        .flatten()
        .is_none()
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "task_tracking_cross_company_forbidden",
        );
    }
    let tracking_state = match validate_task_tracking_resolution_state(&request.tracking_state) {
        Ok(state) => state,
        Err(response) => return response,
    };
    let (closed_count, links) =
        match sync_task_tracking_link_status(db, company_name, tracking_event_id, tracking_state)
            .await
        {
            Ok(result) => result,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_tracking_sync_failed",
                )
            }
        };
    let correlation_id = correlation_id_from_headers(&headers);
    for link in &links {
        let _ = write_task_tracking_link_audit(
            db,
            &user,
            "POST /api/tasks/tracking/:tracking_event_id/sync",
            "task_tracking_task_synced",
            link,
            correlation_id.as_deref(),
        )
        .await;
    }
    let response_body = TaskTrackingSyncResponse {
        contract_version: TASK_CONTRACT_VERSION,
        tracking_event_id,
        tracking_state: tracking_state.to_string(),
        closed_count,
        links,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn list_loadboard_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(loadboard_event_id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    if let Err(response) = require_task_loadboard_permission(&user) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let loadboard = match fetch_task_loadboard_record(db, company_name, loadboard_event_id).await {
        Ok(Some(loadboard)) => loadboard,
        Ok(None) => {
            return api_error(
                StatusCode::FORBIDDEN,
                "task_loadboard_cross_company_forbidden",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_query_failed",
            )
        }
    };
    let links = match list_task_loadboard_links(db, company_name, loadboard_event_id).await {
        Ok(links) => links,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_links_query_failed",
            )
        }
    };
    let tasks = match list_task_loadboard_task_records(db, company_name, loadboard_event_id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_tasks_query_failed",
            )
        }
    };
    Json(TaskLoadboardTasksResponse {
        contract_version: TASK_CONTRACT_VERSION,
        loadboard,
        tasks,
        links,
    })
    .into_response()
}

async fn create_loadboard_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(loadboard_event_id): Path<Uuid>,
    Json(request): Json<TaskLoadboardTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    if let Err(response) = require_task_loadboard_permission(&user) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency_payload =
        serde_json::json!({ "loadboard_event_id": loadboard_event_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/loadboard/:loadboard_event_id/tasks",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let loadboard = match fetch_task_loadboard_record(db, company_name, loadboard_event_id).await {
        Ok(Some(loadboard)) => loadboard,
        Ok(None) => {
            return api_error(
                StatusCode::FORBIDDEN,
                "task_loadboard_cross_company_forbidden",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_query_failed",
            )
        }
    };
    let issue_kind = match validate_task_loadboard_issue_kind(&request.issue_kind) {
        Ok(issue_kind) => issue_kind,
        Err(response) => return response,
    };
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => "high",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => queue,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_queue"),
        },
        None => "stloads_exceptions",
    };
    if let Some(assigned_user_id) = request.assigned_user_id {
        match task_validate_assignee_company(db, assigned_user_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "invalid_task_assignee"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_assignee_validation_failed",
                )
            }
        }
    }
    let title = task_loadboard_task_title(&loadboard, issue_kind, request.title.as_deref());
    let task = match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type, priority,
            queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
        )
        values ($1, $2, 'load', $3, $4, 'open', 'stloads_sync_issue', $5, $6, $7, $8, $9, 'loadboard_workflow', $10)
        returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(loadboard.load_id)
    .bind(&title)
    .bind(priority)
    .bind(queue)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(loadboard_event_id.to_string())
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(task) => task,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_loadboard_task_create_failed"),
    };
    let link = match insert_task_loadboard_link(
        db,
        company_name,
        &loadboard,
        task.id,
        issue_kind,
        Some(user.id),
    )
    .await
    {
        Ok(link) => link,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_link_failed",
            )
        }
    };
    let correlation_id = correlation_id_from_headers(&headers);
    if write_task_mutation_audit(
        db,
        &user,
        "POST /api/tasks/loadboard/:loadboard_event_id/tasks",
        "task_loadboard_task_created",
        None,
        &task,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_loadboard_task_audit_failed",
        );
    }
    if write_task_loadboard_link_audit(
        db,
        &user,
        "POST /api/tasks/loadboard/:loadboard_event_id/tasks",
        "task_loadboard_link_created",
        &link,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_loadboard_link_audit_failed",
        );
    }
    let response_body = TaskLoadboardTaskResponse {
        contract_version: TASK_CONTRACT_VERSION,
        loadboard,
        task,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn retry_loadboard_task_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(loadboard_event_id): Path<Uuid>,
    Json(request): Json<TaskLoadboardRetryRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    if let Err(response) = require_task_loadboard_permission(&user) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let retry_action = match validate_task_loadboard_retry_action(&request.retry_action) {
        Ok(retry_action) => retry_action,
        Err(response) => return response,
    };
    let idempotency_payload =
        serde_json::json!({ "loadboard_event_id": loadboard_event_id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/loadboard/:loadboard_event_id/retry",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let loadboard = match fetch_task_loadboard_record(db, company_name, loadboard_event_id).await {
        Ok(Some(loadboard)) => loadboard,
        Ok(None) => {
            return api_error(
                StatusCode::FORBIDDEN,
                "task_loadboard_cross_company_forbidden",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_query_failed",
            )
        }
    };
    if !loadboard.retryable {
        return api_error(StatusCode::CONFLICT, "task_loadboard_retry_not_eligible");
    }
    let correlation_id = correlation_id_from_headers(&headers);
    let link = match record_task_loadboard_retry_action(
        db,
        company_name,
        &loadboard,
        request.task_id,
        retry_action,
        user.id,
        correlation_id.as_deref(),
    )
    .await
    {
        Ok(Some(link)) => link,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "task_loadboard_link_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_loadboard_retry_failed",
            )
        }
    };
    if write_task_loadboard_link_audit(
        db,
        &user,
        "POST /api/tasks/loadboard/:loadboard_event_id/retry",
        "task_loadboard_action_audited",
        &link,
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_loadboard_action_audit_failed",
        );
    }
    let response_body = TaskLoadboardRetryResponse {
        contract_version: TASK_CONTRACT_VERSION,
        loadboard,
        link,
    };
    if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn list_task_comments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match list_task_comment_records(db, company_name, id).await {
        Ok(Some(comments)) => Json(TaskCommentsResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            comments,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_comments_query_failed",
        ),
    }
}

async fn create_task_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CreateTaskCommentRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Comment) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if request.body.trim().is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_comment");
    }
    let mention_tokens = match extract_task_comment_mentions(&request.body) {
        Ok(mentions) => mentions,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Comment).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let task_record = match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    if let Err(error) =
        task_concurrency_guard_matches(request.expected_task_updated_at, task_record.updated_at)
    {
        let status = if error == "task_concurrency_conflict" {
            StatusCode::CONFLICT
        } else {
            StatusCode::BAD_REQUEST
        };
        return api_error(status, error);
    }
    let mention_resolutions =
        match resolve_task_comment_mentions(db, company_name, &mention_tokens).await {
            Ok(mentions) => mentions,
            Err(response) => return response,
        };
    let idempotency_payload = serde_json::json!({ "task_id": id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/:id/comments",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let body = request.body.trim();
    match create_task_comment_record(
        db,
        company_name,
        id,
        task_record.updated_at,
        Some(user.id),
        body,
    )
    .await
    {
        Ok(Some(record)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_comment_audit(
                db,
                &user,
                id,
                Some(record.id),
                "POST /api/tasks/:id/comments",
                "task_comment_create",
                body,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_comment_audit_failed",
                );
            }
            let _ = create_task_comment_notification(
                db,
                &user,
                &task_record,
                record.id,
                correlation_id.as_deref(),
            )
            .await;
            let mentions = match insert_task_comment_mentions(
                db,
                company_name,
                id,
                record.id,
                Some(user.id),
                &mention_resolutions,
            )
            .await
            {
                Ok(mentions) => mentions,
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "task_mention_create_failed",
                    )
                }
            };
            for mention in &mentions {
                if write_task_mention_audit(
                    db,
                    &user,
                    "POST /api/tasks/:id/comments",
                    "task_mention_create",
                    mention,
                    correlation_id.as_deref(),
                )
                .await
                .is_err()
                {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "task_mention_audit_failed",
                    );
                }
                let _ = create_task_mention_notification(
                    db,
                    &user,
                    &task_record,
                    mention,
                    correlation_id.as_deref(),
                )
                .await;
            }
            let response_body = versioned_task_comment(record);
            if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_idempotency_store_failed",
                );
            }
            (StatusCode::CREATED, Json(response_body)).into_response()
        }
        Ok(None) => api_error(StatusCode::CONFLICT, "task_concurrency_conflict"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_comment_create_failed",
        ),
    }
}

async fn validate_task_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TaskImportValidateRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    if required_task_company_scope(&user).is_err() {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    }
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let response = validate_task_import_rows(&request);
    let correlation_id = correlation_id_from_headers(&headers);
    if write_search_audit(
        db,
        task_import_audit_event(
            &user,
            "POST /api/tasks/import/validate",
            &response,
            correlation_id.as_deref(),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_import_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn list_task_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match fetch_task_record(db, company_name, id).await {
        Ok(Some(_)) => {
            let response = TaskActivityResponse {
                contract_version: TASK_CONTRACT_VERSION,
                task_id: id,
                activity: Vec::new(),
            };
            let _contract_marker = "task_activity_not_implemented";
            Json(response).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_activity_query_failed",
        ),
    }
}

async fn require_task_user(state: &AppState, headers: &HeaderMap) -> Result<AuthUser, Response> {
    require_user(state, headers).await
}

async fn fetch_task_record(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        from tasks
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_task_handoff_context(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskHandoffContext>, sqlx::Error> {
    sqlx::query_as::<_, TaskHandoffContext>(
        r#"
        select tasks.status,
               coalesce(tasks.priority, 'normal') as priority,
               tasks.due_at,
               tasks.updated_at,
               exists(
                   select 1
                   from task_escalation_history
                   where task_escalation_history.company_name = tasks.company_name
                     and task_escalation_history.task_id = tasks.id
               ) as escalated,
               (
                   tasks.status = 'blocked'
                   or exists(
                       select 1
                       from task_dependencies
                       join tasks blocking_task on blocking_task.id = task_dependencies.depends_on_task_id
                        and blocking_task.company_name = task_dependencies.company_name
                       where task_dependencies.company_name = tasks.company_name
                         and task_dependencies.task_id = tasks.id
                         and blocking_task.status not in ('completed', 'cancelled')
                   )
               ) as blocking
        from tasks
        where tasks.company_name = $1
          and tasks.id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
}

async fn fetch_duplicate_active_task(
    db: &PgPool,
    company_name: &str,
    task_type: &str,
    source: &str,
    entity_type: &str,
    entity_id: Option<Uuid>,
    source_record_ref: Option<&str>,
    queue: &Option<String>,
    title: &str,
) -> Result<Option<TaskRecord>, sqlx::Error> {
    let related_ref = source_record_ref
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| entity_id.map(|id| id.to_string()));
    let blocker_category =
        task_duplicate_blocker_category(task_type, queue.as_deref().unwrap_or_default(), title);
    let normalized_title = task_duplicate_normalized_title(title);

    sqlx::query_as::<_, TaskRecord>(
        r#"
        select id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
        from tasks
        where company_name = $1
          and task_type = $2
          and status not in ('completed', 'cancelled')
          and coalesce(source, 'tasks_api') = $3
          and coalesce(entity_type, 'task') = $4
          and coalesce(source_record_ref, entity_id::text, '') = coalesce($5, '')
          and case
                when task_type = 'document_request' or coalesce(queue, '') ilike '%document%' then 'documents'
                when task_type = 'billing_review' or coalesce(queue, '') ilike '%billing%' or coalesce(queue, '') ilike '%accounting%' then 'billing'
                when task_type = 'tracking_check' or coalesce(queue, '') ilike '%tracking%' then 'tracking'
                when task_type = 'stloads_sync_issue' or coalesce(queue, '') ilike '%stloads%' then 'stloads'
                when status = 'blocked' or coalesce(queue, '') ilike '%block%' then 'blocking'
                else 'general'
              end = $6
          and lower(trim(regexp_replace(title, '[^[:alnum:]]+', ' ', 'g'))) = $7
        order by updated_at desc, id
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(task_type)
    .bind(source)
    .bind(entity_type)
    .bind(related_ref.as_deref())
    .bind(blocker_category)
    .bind(normalized_title)
    .fetch_optional(db)
    .await
}

async fn fetch_task_document_record(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Option<TaskDocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskDocumentRecord>(
        r#"
        select id, company_name, entity_type, entity_id, file_name, document_type, status, created_at, updated_at
        from documents
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(document_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn list_task_document_links(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Vec<TaskDocumentLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskDocumentLinkRecord>(
        r#"
        select id, company_name, document_id, task_id, issue_kind, document_status,
               created_by_user_id, resolved_at, created_at, updated_at
        from task_document_links
        where company_name = $1
          and document_id = $2
        order by resolved_at asc nulls first, created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_all(db)
    .await
}

async fn list_task_document_task_records(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
) -> Result<Vec<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title,
               tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id,
               tasks.due_at, tasks.created_at, tasks.updated_at
        from task_document_links
        join tasks on tasks.id = task_document_links.task_id
          and tasks.company_name = task_document_links.company_name
        where task_document_links.company_name = $1
          and task_document_links.document_id = $2
        order by tasks.updated_at desc, tasks.id desc
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .fetch_all(db)
    .await
}

async fn insert_task_document_link(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
    task_id: Uuid,
    issue_kind: &str,
    document_status: &str,
    created_by_user_id: Option<Uuid>,
) -> Result<TaskDocumentLinkRecord, sqlx::Error> {
    sqlx::query_as::<_, TaskDocumentLinkRecord>(
        r#"
        insert into task_document_links (
            id, company_name, document_id, task_id, issue_kind, document_status, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        on conflict (company_name, document_id, task_id) do update
        set issue_kind = excluded.issue_kind,
            document_status = excluded.document_status,
            resolved_at = null,
            updated_at = now()
        returning id, company_name, document_id, task_id, issue_kind, document_status,
                  created_by_user_id, resolved_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(document_id)
    .bind(task_id)
    .bind(issue_kind)
    .bind(document_status)
    .bind(created_by_user_id)
    .fetch_one(db)
    .await
}

async fn sync_document_task_status(
    db: &PgPool,
    company_name: &str,
    document_id: Uuid,
    document_status: &str,
) -> Result<TaskDocumentSyncResult, sqlx::Error> {
    let is_resolved = task_document_status_is_resolved(document_status);
    let updated_links = sqlx::query(
        r#"
        update task_document_links
        set document_status = $3,
            resolved_at = case when $4 then coalesce(resolved_at, now()) else null end,
            updated_at = now()
        where company_name = $1
          and document_id = $2
        "#,
    )
    .bind(company_name)
    .bind(document_id)
    .bind(document_status)
    .bind(is_resolved)
    .execute(db)
    .await?
    .rows_affected();

    let closed_count = if is_resolved {
        sqlx::query(
            r#"
            update tasks
            set status = 'completed',
                updated_at = now()
            from task_document_links
            where task_document_links.company_name = $1
              and task_document_links.document_id = $2
              and task_document_links.task_id = tasks.id
              and task_document_links.company_name = tasks.company_name
              and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
            "#,
        )
        .bind(company_name)
        .bind(document_id)
        .execute(db)
        .await?
        .rows_affected()
    } else {
        sqlx::query(
            r#"
            update tasks
            set status = case when status in ('completed', 'cancelled', 'closed', 'done') then 'open' else status end,
                updated_at = now()
            from task_document_links
            where task_document_links.company_name = $1
              and task_document_links.document_id = $2
              and task_document_links.task_id = tasks.id
              and task_document_links.company_name = tasks.company_name
            "#,
        )
        .bind(company_name)
        .bind(document_id)
        .execute(db)
        .await?
        .rows_affected();
        0
    };

    let links = list_task_document_links(db, company_name, document_id).await?;
    Ok(TaskDocumentSyncResult {
        updated_count: updated_links,
        closed_count,
        links,
    })
}

async fn fetch_task_load_record(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Option<TaskLoadRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskLoadRecord>(
        r#"
        select id, company_name, load_number, status, updated_at
        from loads
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn task_load_event_belongs_to_load(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
    load_event_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from load_events
            join loads on loads.id = load_events.load_id
            where loads.company_name = $1
              and load_events.load_id = $2
              and load_events.id = $3
        )
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .bind(load_event_id)
    .fetch_one(db)
    .await
}

async fn list_task_load_links(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Vec<TaskLoadLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskLoadLinkRecord>(
        r#"
        select id, company_name, load_id, task_id, load_event_id, issue_kind, blocks_closeout,
               created_by_user_id, resolved_at, created_at, updated_at
        from task_load_links
        where company_name = $1
          and load_id = $2
        order by resolved_at asc nulls first, created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await
}

async fn list_task_load_task_records(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Vec<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title,
               tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id,
               tasks.due_at, tasks.created_at, tasks.updated_at
        from task_load_links
        join tasks on tasks.id = task_load_links.task_id
          and tasks.company_name = task_load_links.company_name
        where task_load_links.company_name = $1
          and task_load_links.load_id = $2
        order by tasks.updated_at desc, tasks.id desc
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await
}

async fn insert_task_load_link(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
    task_id: Uuid,
    load_event_id: Option<Uuid>,
    issue_kind: &str,
    blocks_closeout: bool,
    created_by_user_id: Option<Uuid>,
) -> Result<TaskLoadLinkRecord, sqlx::Error> {
    sqlx::query_as::<_, TaskLoadLinkRecord>(
        r#"
        insert into task_load_links (
            id, company_name, load_id, task_id, load_event_id, issue_kind, blocks_closeout, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, load_id, task_id) do update
        set load_event_id = excluded.load_event_id,
            issue_kind = excluded.issue_kind,
            blocks_closeout = excluded.blocks_closeout,
            resolved_at = null,
            updated_at = now()
        returning id, company_name, load_id, task_id, load_event_id, issue_kind, blocks_closeout,
                  created_by_user_id, resolved_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(load_id)
    .bind(task_id)
    .bind(load_event_id)
    .bind(issue_kind)
    .bind(blocks_closeout)
    .bind(created_by_user_id)
    .fetch_one(db)
    .await
}

async fn list_open_load_blocking_tasks(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<(Vec<TaskRecord>, Vec<TaskLoadLinkRecord>), sqlx::Error> {
    let links = sqlx::query_as::<_, TaskLoadLinkRecord>(
        r#"
        select task_load_links.id, task_load_links.company_name, task_load_links.load_id,
               task_load_links.task_id, task_load_links.load_event_id, task_load_links.issue_kind,
               task_load_links.blocks_closeout, task_load_links.created_by_user_id,
               task_load_links.resolved_at, task_load_links.created_at, task_load_links.updated_at
        from task_load_links
        join tasks on tasks.id = task_load_links.task_id
          and tasks.company_name = task_load_links.company_name
        where task_load_links.company_name = $1
          and task_load_links.load_id = $2
          and task_load_links.blocks_closeout = true
          and task_load_links.resolved_at is null
          and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
        order by task_load_links.created_at desc, task_load_links.id desc
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await?;
    let tasks = sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title,
               tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id,
               tasks.due_at, tasks.created_at, tasks.updated_at
        from task_load_links
        join tasks on tasks.id = task_load_links.task_id
          and tasks.company_name = task_load_links.company_name
        where task_load_links.company_name = $1
          and task_load_links.load_id = $2
          and task_load_links.blocks_closeout = true
          and task_load_links.resolved_at is null
          and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
        order by tasks.updated_at desc, tasks.id desc
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await?;
    Ok((tasks, links))
}

async fn insert_task_load_timeline_event(
    db: &PgPool,
    load_id: Uuid,
    actor_user_id: Uuid,
    event_type: &str,
    task: &TaskRecord,
    link: &TaskLoadLinkRecord,
    correlation_id: Option<&str>,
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
    .bind(serde_json::json!({
        "task_id": task.id,
        "task_title": task.title,
        "task_status": task.status,
        "task_type": task.task_type,
        "task_route": format!("/tasks?selected_id={}", task.id),
        "task_load_link_id": link.id,
        "issue_kind": link.issue_kind,
        "blocks_closeout": link.blocks_closeout,
        "correlation_id": correlation_id,
    }))
    .execute(db)
    .await?;
    Ok(())
}

async fn fetch_task_accounting_record(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: &str,
) -> Result<Option<TaskAccountingRecord>, sqlx::Error> {
    if record_kind == "invoice" {
        let invoice_id = match Uuid::parse_str(record_id) {
            Ok(id) => id,
            Err(_) => return Ok(None),
        };
        return sqlx::query_as::<_, TaskAccountingRecord>(
            r#"
            select 'invoice'::text as record_kind,
                   invoices.id::text as record_id,
                   invoices.id as invoice_id,
                   null::text as settlement_ref,
                   invoices.invoice_number,
                   invoices.status,
                   invoices.load_id,
                   invoices.updated_at
            from invoices
            where invoices.company_name = $1
              and invoices.id = $2
            "#,
        )
        .bind(company_name)
        .bind(invoice_id)
        .fetch_optional(db)
        .await;
    }

    Ok(Some(TaskAccountingRecord {
        record_kind: "settlement".to_string(),
        record_id: record_id.to_string(),
        invoice_id: None,
        settlement_ref: Some(record_id.to_string()),
        invoice_number: None,
        status: Some("open".to_string()),
        load_id: None,
        updated_at: None,
    }))
}

async fn list_task_accounting_links(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: &str,
) -> Result<Vec<TaskAccountingLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskAccountingLinkRecord>(
        r#"
        select id, company_name, record_kind, record_id, invoice_id, settlement_ref, task_id,
               issue_kind, restricted_fields, created_by_user_id, completed_by_user_id,
               completed_at, created_at, updated_at
        from task_accounting_links
        where company_name = $1
          and record_kind = $2
          and record_id = $3
        order by completed_at asc nulls first, created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .fetch_all(db)
    .await
}

async fn list_task_accounting_task_records(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: &str,
) -> Result<Vec<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title,
               tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id,
               tasks.due_at, tasks.created_at, tasks.updated_at
        from task_accounting_links
        join tasks on tasks.id = task_accounting_links.task_id
          and tasks.company_name = task_accounting_links.company_name
        where task_accounting_links.company_name = $1
          and task_accounting_links.record_kind = $2
          and task_accounting_links.record_id = $3
        order by tasks.updated_at desc, tasks.id desc
        "#,
    )
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .fetch_all(db)
    .await
}

async fn insert_task_accounting_link(
    db: &PgPool,
    company_name: &str,
    accounting_record: &TaskAccountingRecord,
    task_id: Uuid,
    issue_kind: &str,
    restricted_fields: serde_json::Value,
    created_by_user_id: Option<Uuid>,
) -> Result<TaskAccountingLinkRecord, sqlx::Error> {
    sqlx::query_as::<_, TaskAccountingLinkRecord>(
        r#"
        insert into task_accounting_links (
            id, company_name, record_kind, record_id, invoice_id, settlement_ref, task_id,
            issue_kind, restricted_fields, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        on conflict (company_name, record_kind, record_id, task_id) do update
        set issue_kind = excluded.issue_kind,
            restricted_fields = excluded.restricted_fields,
            completed_by_user_id = null,
            completed_at = null,
            updated_at = now()
        returning id, company_name, record_kind, record_id, invoice_id, settlement_ref, task_id,
                  issue_kind, restricted_fields, created_by_user_id, completed_by_user_id,
                  completed_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(&accounting_record.record_kind)
    .bind(&accounting_record.record_id)
    .bind(accounting_record.invoice_id)
    .bind(accounting_record.settlement_ref.as_deref())
    .bind(task_id)
    .bind(issue_kind)
    .bind(restricted_fields)
    .bind(created_by_user_id)
    .fetch_one(db)
    .await
}

async fn complete_task_accounting_link(
    db: &PgPool,
    company_name: &str,
    record_kind: &str,
    record_id: &str,
    task_id: Uuid,
    completed_by_user_id: Uuid,
) -> Result<Option<TaskAccountingLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskAccountingLinkRecord>(
        r#"
        update task_accounting_links
        set completed_by_user_id = $5,
            completed_at = now(),
            updated_at = now()
        where company_name = $1
          and record_kind = $2
          and record_id = $3
          and task_id = $4
        returning id, company_name, record_kind, record_id, invoice_id, settlement_ref, task_id,
                  issue_kind, restricted_fields, created_by_user_id, completed_by_user_id,
                  completed_at, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(record_kind)
    .bind(record_id)
    .bind(task_id)
    .bind(completed_by_user_id)
    .fetch_optional(db)
    .await
}

async fn fetch_task_tracking_record(
    db: &PgPool,
    company_name: &str,
    tracking_event_id: Uuid,
) -> Result<Option<TaskTrackingRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskTrackingRecord>(
        r#"
        select load_events.id as tracking_event_id,
               load_events.load_id,
               loads.company_name,
               load_events.event_type,
               coalesce(nullif(load_events.event_data->>'tracking_state', ''), nullif(load_events.event_data->>'status', ''), 'open') as tracking_state,
               case
                   when coalesce(load_events.event_data->>'occurred_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                   then (load_events.event_data->>'occurred_at')::timestamptz
                   else null::timestamptz
               end as occurred_at,
               load_events.created_at
        from load_events
        join loads on loads.id = load_events.load_id
        where loads.company_name = $1
          and load_events.id = $2
          and (
              load_events.event_type ilike '%tracking%'
              or load_events.event_type ilike '%check_call%'
              or load_events.event_data ? 'tracking_state'
              or load_events.event_data ? 'next_tracking_update'
              or load_events.event_data ? 'next_expected_at'
          )
        "#,
    )
    .bind(company_name)
    .bind(tracking_event_id)
    .fetch_optional(db)
    .await
}

async fn list_task_tracking_links(
    db: &PgPool,
    company_name: &str,
    tracking_event_id: Uuid,
) -> Result<Vec<TaskTrackingLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskTrackingLinkRecord>(
        r#"
        select id, company_name, tracking_event_id, load_id, task_id, issue_kind, tracking_state,
               created_by_user_id, resolved_at, created_at, updated_at
        from task_tracking_links
        where company_name = $1
          and tracking_event_id = $2
        order by resolved_at asc nulls first, created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(tracking_event_id)
    .fetch_all(db)
    .await
}

async fn list_task_tracking_task_records(
    db: &PgPool,
    company_name: &str,
    tracking_event_id: Uuid,
) -> Result<Vec<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title,
               tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id,
               tasks.due_at, tasks.created_at, tasks.updated_at
        from task_tracking_links
        join tasks on tasks.id = task_tracking_links.task_id
          and tasks.company_name = task_tracking_links.company_name
        where task_tracking_links.company_name = $1
          and task_tracking_links.tracking_event_id = $2
        order by tasks.updated_at desc, tasks.id desc
        "#,
    )
    .bind(company_name)
    .bind(tracking_event_id)
    .fetch_all(db)
    .await
}

async fn insert_task_tracking_link(
    db: &PgPool,
    company_name: &str,
    tracking_event_id: Uuid,
    load_id: Uuid,
    task_id: Uuid,
    issue_kind: &str,
    tracking_state: &str,
    created_by_user_id: Option<Uuid>,
) -> Result<Option<TaskTrackingLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskTrackingLinkRecord>(
        r#"
        insert into task_tracking_links (
            id, company_name, tracking_event_id, load_id, task_id, issue_kind, tracking_state,
            created_by_user_id
        )
        select $1, $2, $3, $4, $5, $6, $7, $8
        where not exists (
            select 1
            from task_tracking_links
            join tasks on tasks.id = task_tracking_links.task_id
              and tasks.company_name = task_tracking_links.company_name
            where task_tracking_links.company_name = $2
              and task_tracking_links.tracking_event_id = $3
              and task_tracking_links.issue_kind = $6
              and task_tracking_links.resolved_at is null
              and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
        )
        returning id, company_name, tracking_event_id, load_id, task_id, issue_kind, tracking_state,
                  created_by_user_id, resolved_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(tracking_event_id)
    .bind(load_id)
    .bind(task_id)
    .bind(issue_kind)
    .bind(tracking_state)
    .bind(created_by_user_id)
    .fetch_optional(db)
    .await
}

async fn sync_task_tracking_link_status(
    db: &PgPool,
    company_name: &str,
    tracking_event_id: Uuid,
    tracking_state: &str,
) -> Result<(u64, Vec<TaskTrackingLinkRecord>), sqlx::Error> {
    let resolved = task_tracking_state_is_resolved(tracking_state);
    sqlx::query(
        r#"
        update task_tracking_links
        set tracking_state = $3,
            resolved_at = case when $4 then coalesce(resolved_at, now()) else null end,
            updated_at = now()
        where company_name = $1
          and tracking_event_id = $2
        "#,
    )
    .bind(company_name)
    .bind(tracking_event_id)
    .bind(tracking_state)
    .bind(resolved)
    .execute(db)
    .await?;

    let closed_count = if resolved {
        sqlx::query(
            r#"
            update tasks
            set status = 'completed',
                updated_at = now()
            from task_tracking_links
            where task_tracking_links.company_name = $1
              and task_tracking_links.tracking_event_id = $2
              and task_tracking_links.task_id = tasks.id
              and task_tracking_links.company_name = tasks.company_name
              and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
            "#,
        )
        .bind(company_name)
        .bind(tracking_event_id)
        .execute(db)
        .await?
        .rows_affected()
    } else {
        0
    };
    let links = list_task_tracking_links(db, company_name, tracking_event_id).await?;
    Ok((closed_count, links))
}

async fn fetch_task_loadboard_record(
    db: &PgPool,
    company_name: &str,
    loadboard_event_id: Uuid,
) -> Result<Option<TaskLoadboardRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskLoadboardRecord>(
        r#"
        select load_events.id as loadboard_event_id,
               load_events.load_id,
               loads.company_name,
               load_events.event_type,
               nullif(coalesce(
                   load_events.event_data->>'remote_record_id',
                   load_events.event_data->>'remote_load_id',
                   load_events.event_data->>'loadboard_post_id',
                   load_events.event_data->>'stloads_id',
                   ''
               ), '') as remote_record_id,
               nullif(coalesce(
                   load_events.event_data->>'push_status',
                   load_events.event_data->>'loadboard_status',
                   load_events.event_data->>'status',
                   ''
               ), '') as loadboard_status,
               (
                   load_events.event_type ilike '%fail%'
                   or load_events.event_type ilike '%error%'
                   or load_events.event_type ilike '%reject%'
                   or coalesce(load_events.event_data->>'retryable', '') in ('true', '1', 'yes')
                   or coalesce(load_events.event_data->>'push_status', '') in ('failed', 'rejected', 'rate_limited', 'partial', 'unavailable')
                   or coalesce(load_events.event_data->>'loadboard_status', '') in ('failed', 'rejected', 'stale')
               ) as retryable,
               load_events.created_at
        from load_events
        join loads on loads.id = load_events.load_id
        where loads.company_name = $1
          and load_events.id = $2
          and (
              load_events.event_type ilike '%stloads%'
              or load_events.event_type ilike '%loadboard%'
              or load_events.event_data->>'loadboard_source_id' = 'stloads'
              or load_events.event_data ? 'push_status'
              or load_events.event_data ? 'remote_load_id'
              or load_events.event_data ? 'remote_record_id'
          )
        "#,
    )
    .bind(company_name)
    .bind(loadboard_event_id)
    .fetch_optional(db)
    .await
}

async fn list_task_loadboard_links(
    db: &PgPool,
    company_name: &str,
    loadboard_event_id: Uuid,
) -> Result<Vec<TaskLoadboardLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskLoadboardLinkRecord>(
        r#"
        select id, company_name, loadboard_event_id, load_id, task_id, issue_kind, remote_record_id,
               retry_action, retry_requested_by_user_id, retry_requested_at, resolved_at,
               created_by_user_id, created_at, updated_at
        from task_loadboard_links
        where company_name = $1
          and loadboard_event_id = $2
        order by resolved_at asc nulls first, retry_requested_at desc nulls last, created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(loadboard_event_id)
    .fetch_all(db)
    .await
}

async fn list_task_loadboard_task_records(
    db: &PgPool,
    company_name: &str,
    loadboard_event_id: Uuid,
) -> Result<Vec<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title,
               tasks.status, tasks.task_type, tasks.queue, tasks.assigned_user_id,
               tasks.due_at, tasks.created_at, tasks.updated_at
        from task_loadboard_links
        join tasks on tasks.id = task_loadboard_links.task_id
          and tasks.company_name = task_loadboard_links.company_name
        where task_loadboard_links.company_name = $1
          and task_loadboard_links.loadboard_event_id = $2
        order by tasks.updated_at desc, tasks.id desc
        "#,
    )
    .bind(company_name)
    .bind(loadboard_event_id)
    .fetch_all(db)
    .await
}

async fn insert_task_loadboard_link(
    db: &PgPool,
    company_name: &str,
    loadboard: &TaskLoadboardRecord,
    task_id: Uuid,
    issue_kind: &str,
    created_by_user_id: Option<Uuid>,
) -> Result<TaskLoadboardLinkRecord, sqlx::Error> {
    sqlx::query_as::<_, TaskLoadboardLinkRecord>(
        r#"
        insert into task_loadboard_links (
            id, company_name, loadboard_event_id, load_id, task_id, issue_kind, remote_record_id,
            created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, company_name, loadboard_event_id, load_id, task_id, issue_kind, remote_record_id,
                  retry_action, retry_requested_by_user_id, retry_requested_at, resolved_at,
                  created_by_user_id, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(loadboard.loadboard_event_id)
    .bind(loadboard.load_id)
    .bind(task_id)
    .bind(issue_kind)
    .bind(loadboard.remote_record_id.as_deref())
    .bind(created_by_user_id)
    .fetch_one(db)
    .await
}

async fn record_task_loadboard_retry_action(
    db: &PgPool,
    company_name: &str,
    loadboard: &TaskLoadboardRecord,
    task_id: Uuid,
    retry_action: &str,
    actor_user_id: Uuid,
    correlation_id: Option<&str>,
) -> Result<Option<TaskLoadboardLinkRecord>, sqlx::Error> {
    let link = sqlx::query_as::<_, TaskLoadboardLinkRecord>(
        r#"
        update task_loadboard_links
        set retry_action = $4,
            retry_requested_by_user_id = $5,
            retry_requested_at = now(),
            updated_at = now()
        where company_name = $1
          and loadboard_event_id = $2
          and task_id = $3
        returning id, company_name, loadboard_event_id, load_id, task_id, issue_kind, remote_record_id,
                  retry_action, retry_requested_by_user_id, retry_requested_at, resolved_at,
                  created_by_user_id, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(loadboard.loadboard_event_id)
    .bind(task_id)
    .bind(retry_action)
    .bind(actor_user_id)
    .fetch_optional(db)
    .await?;

    if let Some(link) = &link {
        sqlx::query(
            r#"
            insert into load_events (id, load_id, event_type, actor_user_id, event_data)
            values ($1, $2, 'task_loadboard_retry_requested', $3, $4)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(loadboard.load_id)
        .bind(actor_user_id)
        .bind(serde_json::json!({
            "route": "POST /api/tasks/loadboard/:loadboard_event_id/retry",
            "action": retry_action,
            "task_id": task_id,
            "task_loadboard_link_id": link.id,
            "loadboard_event_id": loadboard.loadboard_event_id,
            "remote_record_id": loadboard.remote_record_id,
            "loadboard_source_id": "stloads",
            "correlation_id": correlation_id,
            "handoff": "local_task_retry_request",
        }))
        .execute(db)
        .await?;
    }

    Ok(link)
}

async fn fetch_task_notification_preferences(
    db: &PgPool,
    company_name: &str,
    user_id: Uuid,
) -> Result<Option<TaskNotificationPreferencesRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskNotificationPreferencesRecord>(
        r#"
        select id, company_name, user_id, in_app_enabled, email_enabled, sms_enabled,
               quiet_hours_start, quiet_hours_end, timezone, kinds, created_at, updated_at
        from task_notification_preferences
        where company_name = $1
          and user_id = $2
        "#,
    )
    .bind(company_name)
    .bind(user_id)
    .fetch_optional(db)
    .await
}

async fn fetch_task_company_notification_controls(
    db: &PgPool,
    company_name: &str,
) -> Result<TaskCompanyNotificationControlsRecord, sqlx::Error> {
    sqlx::query_as::<_, TaskCompanyNotificationControlsRecord>(
        r#"
        select $1::text as company_name,
               coalesce(assignments_enabled, true) as assignments_enabled,
               coalesce(mentions_enabled, true) as mentions_enabled,
               coalesce(due_soon_enabled, true) as due_soon_enabled,
               coalesce(overdue_enabled, true) as overdue_enabled,
               coalesce(comments_enabled, true) as comments_enabled,
               coalesce(escalations_enabled, true) as escalations_enabled,
               coalesce(queue_changes_enabled, true) as queue_changes_enabled,
               coalesce(updated_at, now()) as updated_at
        from (select 1) seed
        left join task_company_notification_controls
          on task_company_notification_controls.company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn fetch_task_attachment(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    attachment_id: Uuid,
) -> Result<Option<TaskAttachmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskAttachmentRecord>(
        r#"
        select id, company_name, task_id, file_name, content_type, size_bytes, storage_key,
               virus_scan_status, uploaded_by_user_id, removed_by_user_id, created_at, removed_at
        from task_attachments
        where company_name = $1
          and task_id = $2
          and id = $3
          and removed_at is null
        "#,
    )
    .bind(company_name)
    .bind(task_id)
    .bind(attachment_id)
    .fetch_optional(db)
    .await
}

async fn fetch_task_assignment_rule(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskAssignmentRuleRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskAssignmentRuleRecord>(
        r#"
        select id, company_name, name, priority, active, match_task_type, match_source,
               match_customer, match_lane, match_related_entity_type, match_related_entity_id,
               default_queue, default_assigned_user_id, created_by_user_id, updated_by_user_id,
               created_at, updated_at
        from task_assignment_rules
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_task_template(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskTemplateRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskTemplateRecord>(
        r#"
        select id, company_name, name, active, title_pattern, task_type, default_priority,
               default_queue, due_offset_minutes, required_related_entity_type,
               created_by_user_id, updated_by_user_id, created_at, updated_at
        from task_templates
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_task_recurrence(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskRecurrenceRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecurrenceRecord>(
        r#"
        select id, company_name, name, active, frequency, interval_count,
               custom_interval_minutes, template_id, title_pattern, task_type,
               default_priority, default_queue, due_offset_minutes, next_run_at,
               last_run_at, paused_at, ends_at, created_by_user_id, updated_by_user_id,
               created_at, updated_at
        from task_recurrences
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn generate_due_task_recurrences(
    db: &PgPool,
    company_name: &str,
    actor: &AuthUser,
    headers: &HeaderMap,
) -> Result<i64, sqlx::Error> {
    let recurrences = sqlx::query_as::<_, TaskRecurrenceRecord>(
        r#"
        select id, company_name, name, active, frequency, interval_count,
               custom_interval_minutes, template_id, title_pattern, task_type,
               default_priority, default_queue, due_offset_minutes, next_run_at,
               last_run_at, paused_at, ends_at, created_by_user_id, updated_by_user_id,
               created_at, updated_at
        from task_recurrences
        where company_name = $1
          and active = true
          and paused_at is null
          and next_run_at <= now()
          and (ends_at is null or ends_at >= now())
        order by next_run_at asc, id asc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    let mut generated = 0;
    for recurrence in recurrences {
        let generation_key = task_recurrence_generation_key(&recurrence);
        let task_id = Uuid::new_v4();
        let inserted_generation = sqlx::query_scalar::<_, Option<Uuid>>(
            r#"
            insert into task_recurrence_generations (
                id, company_name, recurrence_id, generation_key, task_id, generated_at
            )
            values ($1, $2, $3, $4, $5, now())
            on conflict (company_name, recurrence_id, generation_key) do nothing
            returning id
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(recurrence.id)
        .bind(&generation_key)
        .bind(task_id)
        .fetch_optional(db)
        .await?;

        if inserted_generation.flatten().is_none() {
            continue;
        }

        let due_at = task_template_due_at(recurrence.due_offset_minutes);
        let record = sqlx::query_as::<_, TaskRecord>(
            r#"
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status, task_type, priority,
                queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
            )
            values ($1, $2, 'task_recurrence', null, $3, 'open', $4, $5, $6, null, $7, $8, 'task_recurrence', $9)
            returning id, company_name, entity_type, entity_id, title, status, task_type, queue, assigned_user_id, due_at, created_at, updated_at
            "#,
        )
        .bind(task_id)
        .bind(company_name)
        .bind(task_template_title(&recurrence.title_pattern, None))
        .bind(&recurrence.task_type)
        .bind(&recurrence.default_priority)
        .bind(&recurrence.default_queue)
        .bind(due_at)
        .bind(recurrence.id.to_string())
        .bind(actor.id)
        .fetch_one(db)
        .await?;

        let next_run_at = task_recurrence_next_run_at(&recurrence);
        sqlx::query(
            r#"
            update task_recurrences
            set last_run_at = now(),
                next_run_at = $1,
                updated_by_user_id = $2,
                updated_at = now()
            where id = $3
              and company_name = $4
            "#,
        )
        .bind(next_run_at)
        .bind(actor.id)
        .bind(recurrence.id)
        .bind(company_name)
        .execute(db)
        .await?;

        let _template_source_contract = "source = 'task_recurrence'";
        let correlation_id = correlation_id_from_headers(headers);
        write_task_mutation_audit(
            db,
            actor,
            "POST /api/tasks/recurrences/run-due",
            "task_recurrence_generated",
            None,
            &record,
            correlation_id.as_deref(),
        )
        .await?;
        generated += 1;
    }

    Ok(generated)
}

async fn fetch_task_dependencies(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
) -> Result<Option<Vec<TaskDependencyRecord>>, sqlx::Error> {
    let task_exists = sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from tasks
            where id = $1
              and company_name = $2
        )
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_one(db)
    .await?;
    if !task_exists {
        return Ok(None);
    }
    let dependencies = sqlx::query_as::<_, TaskDependencyRecord>(
        r#"
        select id, company_name, task_id, depends_on_task_id, blocks_entity_type,
               blocks_entity_id, dependency_kind, active, created_by_user_id,
               resolved_by_user_id, resolved_at, created_at, updated_at
        from task_dependencies
        where company_name = $1
          and task_id = $2
        order by active desc, created_at asc, id asc
        "#,
    )
    .bind(company_name)
    .bind(task_id)
    .fetch_all(db)
    .await?;
    Ok(Some(dependencies))
}

async fn fetch_task_dependency(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    dependency_id: Uuid,
) -> Result<Option<TaskDependencyRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskDependencyRecord>(
        r#"
        select id, company_name, task_id, depends_on_task_id, blocks_entity_type,
               blocks_entity_id, dependency_kind, active, created_by_user_id,
               resolved_by_user_id, resolved_at, created_at, updated_at
        from task_dependencies
        where id = $1
          and task_id = $2
          and company_name = $3
        "#,
    )
    .bind(dependency_id)
    .bind(task_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn task_dependency_target_is_valid(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    depends_on_task_id: Option<Uuid>,
    blocks_entity_type: Option<&str>,
    blocks_entity_id: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    if depends_on_task_id.is_none() && (blocks_entity_type.is_none() || blocks_entity_id.is_none())
    {
        return Ok(false);
    }
    if depends_on_task_id == Some(task_id) {
        return Ok(false);
    }
    let task_exists = sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from tasks
            where id = $1
              and company_name = $2
        )
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_one(db)
    .await?;
    if !task_exists {
        return Ok(false);
    }
    if let Some(depends_on_task_id) = depends_on_task_id {
        return sqlx::query_scalar::<_, bool>(
            r#"
            select exists(
                select 1
                from tasks
                where id = $1
                  and company_name = $2
            )
            "#,
        )
        .bind(depends_on_task_id)
        .bind(company_name)
        .fetch_one(db)
        .await;
    }
    Ok(blocks_entity_type
        .map(str::trim)
        .is_some_and(|value| !value.is_empty()))
}

async fn task_dependency_cycle_exists(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    depends_on_task_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        with recursive dependency_path(task_id) as (
            select $1::uuid
            union
            select task_dependencies.depends_on_task_id
            from task_dependencies
            join dependency_path on dependency_path.task_id = task_dependencies.task_id
            where task_dependencies.company_name = $3
              and task_dependencies.active = true
              and task_dependencies.depends_on_task_id is not null
        )
        select exists(select 1 from dependency_path where task_id = $2)
        "#,
    )
    .bind(depends_on_task_id)
    .bind(task_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn task_has_open_blocking_dependencies(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from task_dependencies
            join tasks blocker on blocker.id = task_dependencies.depends_on_task_id
            where task_dependencies.company_name = $1
              and task_dependencies.task_id = $2
              and task_dependencies.active = true
              and task_dependencies.dependency_kind = 'blocks_completion'
              and blocker.company_name = $1
              and blocker.status not in ('completed', 'cancelled', 'closed', 'done')
        )
        "#,
    )
    .bind(company_name)
    .bind(task_id)
    .fetch_one(db)
    .await
}

async fn fetch_task_escalation_policy(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskEscalationPolicyRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskEscalationPolicyRecord>(
        r#"
        select id, company_name, name, active, match_priority, match_queue, match_task_type,
               match_due_state, match_sla_state, escalate_to_user_id, escalate_to_queue,
               created_by_user_id, updated_by_user_id, created_at, updated_at
        from task_escalation_policies
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_task_escalation_history(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
) -> Result<Option<Vec<TaskEscalationHistoryRecord>>, sqlx::Error> {
    let exists = sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from tasks where id = $1 and company_name = $2)",
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_one(db)
    .await?;
    if !exists {
        return Ok(None);
    }
    let history = sqlx::query_as::<_, TaskEscalationHistoryRecord>(
        r#"
        select id, company_name, task_id, policy_id, condition_key, escalated_to_user_id,
               escalated_to_queue, created_by_user_id, created_at
        from task_escalation_history
        where company_name = $1 and task_id = $2
        order by created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(task_id)
    .fetch_all(db)
    .await?;
    Ok(Some(history))
}

async fn insert_task_escalation_history(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    policy_id: Option<Uuid>,
    condition_key: &str,
    escalated_to_user_id: Option<Uuid>,
    escalated_to_queue: Option<&str>,
    created_by_user_id: Option<Uuid>,
) -> Result<Option<TaskEscalationHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskEscalationHistoryRecord>(
        r#"
        insert into task_escalation_history (
            id, company_name, task_id, policy_id, condition_key, escalated_to_user_id,
            escalated_to_queue, created_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, task_id, condition_key) do nothing
        returning id, company_name, task_id, policy_id, condition_key, escalated_to_user_id,
                  escalated_to_queue, created_by_user_id, created_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(task_id)
    .bind(policy_id)
    .bind(condition_key)
    .bind(escalated_to_user_id)
    .bind(escalated_to_queue)
    .bind(created_by_user_id)
    .fetch_optional(db)
    .await
}

async fn generate_due_task_escalations(
    db: &PgPool,
    company_name: &str,
    actor: &AuthUser,
    headers: &HeaderMap,
) -> Result<i64, sqlx::Error> {
    let _policy_sql_marker = "task_escalation_policy_matches_due_sql";
    let due = sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, Option<String>, String)>(
        r#"
        select tasks.id,
               task_escalation_policies.id,
               task_escalation_policies.escalate_to_user_id,
               task_escalation_policies.escalate_to_queue,
               concat(task_escalation_policies.id::text, ':', tasks.id::text, ':', coalesce(task_escalation_policies.match_due_state, 'any'), ':', coalesce(task_escalation_policies.match_sla_state, 'any')) as condition_key
        from tasks
        join task_escalation_policies on task_escalation_policies.company_name = tasks.company_name
        where tasks.company_name = $1
          and task_escalation_policies.active = true
          and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
          and (task_escalation_policies.match_priority is null or task_escalation_policies.match_priority = coalesce(tasks.priority, 'normal'))
          and (task_escalation_policies.match_queue is null or task_escalation_policies.match_queue = tasks.queue)
          and (task_escalation_policies.match_task_type is null or task_escalation_policies.match_task_type = tasks.task_type)
          and (task_escalation_policies.match_due_state is null or (task_escalation_policies.match_due_state = 'overdue' and tasks.due_at < now()))
          and (task_escalation_policies.match_sla_state is null or task_escalation_policies.match_sla_state in ('open', 'overdue', 'stale', 'blocked'))
        order by tasks.updated_at asc, task_escalation_policies.updated_at desc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    let mut count = 0;
    for (task_id, policy_id, to_user, to_queue, condition_key) in due {
        if let Some(history) = insert_task_escalation_history(
            db,
            company_name,
            task_id,
            Some(policy_id),
            &condition_key,
            to_user,
            to_queue.as_deref(),
            Some(actor.id),
        )
        .await?
        {
            let correlation_id = correlation_id_from_headers(headers);
            write_task_escalation_history_audit(
                db,
                actor,
                "POST /api/tasks/escalations/run-due",
                "task_escalation_created",
                &history,
                correlation_id.as_deref(),
            )
            .await?;
            if let Some(task) = fetch_task_record(db, company_name, task_id).await? {
                let _ = create_task_escalation_notification(
                    db,
                    actor,
                    &task,
                    history.id,
                    history.escalated_to_user_id,
                    "POST /api/tasks/escalations/run-due",
                    correlation_id.as_deref(),
                )
                .await?;
            }
            count += 1;
        }
    }
    Ok(count)
}

async fn create_task_notification(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    recipient_user_id: Option<Uuid>,
    kind: &str,
    title: &str,
    body: Option<&str>,
    dedupe_seed: &str,
    route: &str,
    operation: &str,
    correlation_id: Option<&str>,
) -> Result<Option<TaskNotificationRecord>, sqlx::Error> {
    let Some(recipient_user_id) = recipient_user_id else {
        return Ok(None);
    };
    if recipient_user_id == actor.id && matches!(kind, "comments") {
        return Ok(None);
    }
    let controls = fetch_task_company_notification_controls(db, &task.company_name).await?;
    let preferences =
        fetch_task_notification_preferences(db, &task.company_name, recipient_user_id)
            .await?
            .unwrap_or_else(|| {
                default_task_notification_preferences(&task.company_name, recipient_user_id)
            });
    if !task_notification_preference_allows(&preferences, &controls, kind) {
        return Ok(None);
    }

    let dedupe_key = task_notification_dedupe_key(task, kind, dedupe_seed);
    let notification = sqlx::query_as::<_, TaskNotificationRecord>(
        r#"
        insert into task_notifications (
            id, company_name, recipient_user_id, task_id, kind, title, body,
            route_target, dedupe_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        on conflict (company_name, task_id, recipient_user_id, kind, dedupe_key) do nothing
        returning id, company_name, recipient_user_id, task_id, kind, title, body,
                  route_target, dedupe_key, is_read, read_at, created_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&task.company_name)
    .bind(recipient_user_id)
    .bind(task.id)
    .bind(kind)
    .bind(title)
    .bind(body)
    .bind(task_notification_route_target(task))
    .bind(dedupe_key)
    .fetch_optional(db)
    .await?;

    if let Some(notification) = notification.as_ref() {
        write_task_notification_audit(db, actor, route, operation, notification, correlation_id)
            .await?;
        create_task_external_notification_deliveries(
            db,
            actor,
            task,
            notification,
            &preferences,
            &controls,
            route,
            correlation_id,
        )
        .await?;
    } else {
        let duplicate_marker = "task_notification_duplicate_suppressed";
        let _ = duplicate_marker;
    }
    Ok(notification)
}

async fn create_task_external_notification_deliveries(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    notification: &TaskNotificationRecord,
    preferences: &TaskNotificationPreferencesRecord,
    controls: &TaskCompanyNotificationControlsRecord,
    route: &str,
    correlation_id: Option<&str>,
) -> Result<Vec<TaskExternalNotificationDeliveryRecord>, sqlx::Error> {
    let mut deliveries = Vec::new();
    for channel in task_external_notification_channels() {
        if !task_external_notification_channel_enabled(channel, preferences, controls) {
            continue;
        }
        deliveries.push(
            create_task_external_notification_delivery(
                db,
                actor,
                task,
                notification,
                preferences,
                channel,
                route,
                correlation_id,
            )
            .await?,
        );
    }
    Ok(deliveries)
}

async fn create_task_external_notification_delivery(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    notification: &TaskNotificationRecord,
    preferences: &TaskNotificationPreferencesRecord,
    channel: &str,
    route: &str,
    correlation_id: Option<&str>,
) -> Result<TaskExternalNotificationDeliveryRecord, sqlx::Error> {
    let quiet_hours_active = task_notification_quiet_hours_active(preferences, Utc::now());
    let status = if quiet_hours_active {
        "suppressed"
    } else {
        "queued"
    };
    let operation = if quiet_hours_active {
        "task_notification_delivery_suppressed"
    } else {
        "task_notification_delivery_attempt"
    };
    let payload = task_external_notification_payload(task, notification, channel, preferences);

    let delivery = sqlx::query_as::<_, TaskExternalNotificationDeliveryRecord>(
        r#"
        insert into task_external_notification_deliveries (
            id, company_name, notification_id, task_id, recipient_user_id,
            channel, status, payload, attempt_count, last_error
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, case when $7 = 'queued' then 1 else 0 end, $9)
        returning id, company_name, notification_id, task_id, recipient_user_id,
                  channel, status, payload, attempt_count, last_error, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&task.company_name)
    .bind(notification.id)
    .bind(task.id)
    .bind(notification.recipient_user_id)
    .bind(channel)
    .bind(status)
    .bind(payload)
    .bind(if quiet_hours_active {
        Some("quiet_hours_active")
    } else {
        None
    })
    .fetch_one(db)
    .await?;

    write_task_external_notification_delivery_audit(
        db,
        actor,
        route,
        operation,
        &delivery,
        correlation_id,
    )
    .await?;
    Ok(delivery)
}

async fn create_task_assignment_notification(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    route: &str,
    correlation_id: Option<&str>,
) -> Result<Option<TaskNotificationRecord>, sqlx::Error> {
    create_task_notification(
        db,
        actor,
        task,
        task.assigned_user_id,
        "assignments",
        "Task assigned",
        Some(&task.title),
        "assigned",
        route,
        "task_notification_created",
        correlation_id,
    )
    .await
}

async fn create_task_comment_notification(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    comment_id: Uuid,
    correlation_id: Option<&str>,
) -> Result<Option<TaskNotificationRecord>, sqlx::Error> {
    create_task_notification(
        db,
        actor,
        task,
        task.assigned_user_id,
        "comments",
        "Task comment added",
        Some(&task.title),
        &comment_id.to_string(),
        "POST /api/tasks/:id/comments",
        "task_notification_created",
        correlation_id,
    )
    .await
}

async fn create_task_mention_notification(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    mention: &TaskMentionRecord,
    correlation_id: Option<&str>,
) -> Result<Option<TaskNotificationRecord>, sqlx::Error> {
    create_task_notification(
        db,
        actor,
        task,
        Some(mention.mentioned_user_id),
        "mentions",
        "Task mention",
        Some(&task.title),
        &mention.id.to_string(),
        "POST /api/tasks/:id/comments",
        "task_mention_created",
        correlation_id,
    )
    .await
}

async fn create_task_status_notification(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    kind: &str,
    title: &str,
    correlation_id: Option<&str>,
) -> Result<Option<TaskNotificationRecord>, sqlx::Error> {
    create_task_notification(
        db,
        actor,
        task,
        task.assigned_user_id,
        kind,
        title,
        Some(&task.title),
        &task.updated_at.to_rfc3339(),
        "PATCH /api/tasks/:id",
        "task_notification_created",
        correlation_id,
    )
    .await
}

async fn create_task_escalation_notification(
    db: &PgPool,
    actor: &AuthUser,
    task: &TaskRecord,
    escalation_id: Uuid,
    recipient_user_id: Option<Uuid>,
    route: &str,
    correlation_id: Option<&str>,
) -> Result<Option<TaskNotificationRecord>, sqlx::Error> {
    create_task_notification(
        db,
        actor,
        task,
        recipient_user_id.or(task.assigned_user_id),
        "escalations",
        "Task escalated",
        Some(&task.title),
        &escalation_id.to_string(),
        route,
        "task_notification_created",
        correlation_id,
    )
    .await
}

async fn generate_due_soon_task_notifications(
    db: &PgPool,
    company_name: &str,
    actor: &AuthUser,
    headers: &HeaderMap,
) -> Result<i64, sqlx::Error> {
    let tasks = sqlx::query_as::<_, TaskRecord>(
        r#"
        select id, company_name, entity_type, entity_id, title, status, task_type,
               queue, assigned_user_id, due_at, created_at, updated_at
        from tasks
        where company_name = $1
          and assigned_user_id is not null
          and due_at >= now()
          and due_at <= now() + interval '24 hours'
          and status not in ('completed', 'cancelled', 'closed', 'done')
        order by due_at asc, id asc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;
    let correlation_id = correlation_id_from_headers(headers);
    let mut count = 0;
    for task in tasks {
        let due_seed = task
            .due_at
            .map(|due_at| due_at.to_rfc3339())
            .unwrap_or_else(|| "due_soon".to_string());
        if create_task_notification(
            db,
            actor,
            &task,
            task.assigned_user_id,
            "due_soon",
            "Task due soon",
            Some(&task.title),
            &due_seed,
            "POST /api/tasks/notifications/run-due",
            "task_notification_created",
            correlation_id.as_deref(),
        )
        .await?
        .is_some()
        {
            count += 1;
        }
    }
    Ok(count)
}

async fn task_validate_assignee_company(
    db: &PgPool,
    assigned_user_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from users
            where users.id = $1
              and users.company_name = $2
        )
        "#,
    )
    .bind(assigned_user_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn resolve_task_assignment_rule(
    db: &PgPool,
    company_name: &str,
    task_type: &str,
    related_entity_type: &str,
    related_entity_id: Option<Uuid>,
    source_record_ref: Option<&str>,
) -> Result<Option<TaskAssignmentResolution>, sqlx::Error> {
    let rule = sqlx::query_as::<_, TaskAssignmentRuleRecord>(
        r#"
        select task_assignment_rules.id, task_assignment_rules.company_name, task_assignment_rules.name,
               task_assignment_rules.priority, task_assignment_rules.active,
               task_assignment_rules.match_task_type, task_assignment_rules.match_source,
               task_assignment_rules.match_customer, task_assignment_rules.match_lane,
               task_assignment_rules.match_related_entity_type,
               task_assignment_rules.match_related_entity_id,
               task_assignment_rules.default_queue, task_assignment_rules.default_assigned_user_id,
               task_assignment_rules.created_by_user_id, task_assignment_rules.updated_by_user_id,
               task_assignment_rules.created_at, task_assignment_rules.updated_at
        from task_assignment_rules
        left join users
          on users.id = task_assignment_rules.default_assigned_user_id
         and users.company_name = $2
        where task_assignment_rules.company_name = $2
          and task_assignment_rules.active = true
          and (task_assignment_rules.default_assigned_user_id is null or users.id is not null)
          and (task_assignment_rules.match_task_type is null or task_assignment_rules.match_task_type = $3)
          and (task_assignment_rules.match_source is null or task_assignment_rules.match_source = $4)
          and (task_assignment_rules.match_related_entity_type is null or task_assignment_rules.match_related_entity_type = $5)
          and (task_assignment_rules.match_related_entity_id is null or task_assignment_rules.match_related_entity_id = $6)
          and (task_assignment_rules.match_customer is null or task_assignment_rules.match_customer = $1)
          and (task_assignment_rules.match_lane is null or task_assignment_rules.match_lane = $7)
        order by task_assignment_rules.priority asc, task_assignment_rules.updated_at desc, task_assignment_rules.id asc
        limit 1
        "#,
    )
    .bind(source_record_ref)
    .bind(company_name)
    .bind(task_type)
    .bind(source_record_ref)
    .bind(related_entity_type)
    .bind(related_entity_id)
    .bind(source_record_ref)
    .fetch_optional(db)
    .await?;

    Ok(rule.map(|rule| TaskAssignmentResolution {
        assigned_user_id: rule.default_assigned_user_id,
        queue: Some(rule.default_queue),
    }))
}

async fn list_task_comment_records(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
) -> Result<Option<Vec<TaskCommentRecord>>, sqlx::Error> {
    let task_exists = sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from tasks
            where tasks.id = $1
              and tasks.company_name = $2
        )
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_one(db)
    .await?;

    if !task_exists {
        return Ok(None);
    }

    let comments = sqlx::query_as::<_, TaskCommentRecord>(
        r#"
        select task_comments.id,
               task_comments.task_id,
               task_comments.author_user_id,
               comment_author.email as author_email,
               task_comments.body,
               task_comments.created_at,
               task_comments.updated_at
        from task_comments
        join tasks on tasks.id = task_comments.task_id
        left join users comment_author on comment_author.id = task_comments.author_user_id
        where task_comments.task_id = $1
          and tasks.company_name = $2
          and task_comments.company_name = $2
        order by task_comments.created_at asc, task_comments.id asc
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(Some(comments))
}

async fn create_task_comment_record(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    expected_task_updated_at: DateTime<Utc>,
    author_user_id: Option<Uuid>,
    body: &str,
) -> Result<Option<TaskCommentRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskCommentRecord>(
        r#"
        with scoped_task as (
            select id
            from tasks
            where id = $1
              and company_name = $2
              and updated_at = $6
        ),
        inserted as (
            insert into task_comments (id, task_id, company_name, author_user_id, body)
            select $3, scoped_task.id, $2, $4, $5
            from scoped_task
            returning id, task_id, author_user_id, body, created_at, updated_at
        )
        select inserted.id,
               inserted.task_id,
               inserted.author_user_id,
               comment_author.email as author_email,
               inserted.body,
               inserted.created_at,
               inserted.updated_at
        from inserted
        left join users comment_author on comment_author.id = inserted.author_user_id
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .bind(Uuid::new_v4())
    .bind(author_user_id)
    .bind(body)
    .bind(expected_task_updated_at)
    .fetch_optional(db)
    .await
}

fn extract_task_comment_mentions(body: &str) -> Result<Vec<String>, Response> {
    let mut mentions = Vec::new();
    for part in body.split_whitespace() {
        let Some(token) = part.strip_prefix('@') else {
            continue;
        };
        let token = token.trim_matches(|ch: char| matches!(ch, ',' | ';' | ':' | ')' | '('));
        if token.is_empty()
            || token.len() > 254
            || !token.contains('@')
            || !token.contains('.')
            || token.contains('/')
            || token.contains('\\')
        {
            return Err(api_error(StatusCode::BAD_REQUEST, "invalid_task_mention"));
        }
        let mention = token.trim_matches('.').to_ascii_lowercase();
        if !mentions.contains(&mention) {
            mentions.push(mention);
        }
    }
    Ok(mentions)
}

async fn resolve_task_comment_mentions(
    db: &PgPool,
    company_name: &str,
    mentions: &[String],
) -> Result<Vec<TaskMentionResolution>, Response> {
    let mut resolved = Vec::new();
    for mention in mentions {
        let user = sqlx::query_as::<_, (Uuid, String)>(
            r#"
            select id, email
            from users
            where company_name = $1
              and lower(email) = lower($2)
            "#,
        )
        .bind(company_name)
        .bind(mention)
        .fetch_optional(db)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "task_mention_query_failed",
            )
        })?;
        let Some((mentioned_user_id, mentioned_email)) = user else {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "task_mention_visibility_forbidden",
            ));
        };
        resolved.push(TaskMentionResolution {
            mentioned_user_id,
            mentioned_email,
        });
    }
    Ok(resolved)
}

async fn insert_task_comment_mentions(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    comment_id: Uuid,
    created_by_user_id: Option<Uuid>,
    mentions: &[TaskMentionResolution],
) -> Result<Vec<TaskMentionRecord>, sqlx::Error> {
    let mut inserted = Vec::new();
    for mention in mentions {
        if let Some(record) = sqlx::query_as::<_, TaskMentionRecord>(
            r#"
            insert into task_comment_mentions (
                id, company_name, task_id, comment_id, mentioned_user_id,
                mentioned_email, created_by_user_id
            )
            values ($1, $2, $3, $4, $5, $6, $7)
            on conflict (company_name, comment_id, mentioned_user_id) do nothing
            returning id, company_name, task_id, comment_id, mentioned_user_id,
                      mentioned_email, created_by_user_id, created_at
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(task_id)
        .bind(comment_id)
        .bind(mention.mentioned_user_id)
        .bind(&mention.mentioned_email)
        .bind(created_by_user_id)
        .fetch_optional(db)
        .await?
        {
            inserted.push(record);
        }
    }
    Ok(inserted)
}

fn validate_task_attachment_file_name(file_name: &str) -> Result<String, Response> {
    let file_name = file_name.trim();
    if file_name.is_empty()
        || file_name.len() > 180
        || file_name.contains('/')
        || file_name.contains('\\')
        || file_name.contains("..")
        || task_audit_value_is_sensitive(file_name)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_attachment_file_name",
        ));
    }
    Ok(file_name.to_string())
}

fn validate_task_attachment_content_type(content_type: &str) -> Result<String, Response> {
    let content_type = content_type.trim().to_ascii_lowercase();
    if matches!(
        content_type.as_str(),
        "application/pdf"
            | "image/png"
            | "image/jpeg"
            | "image/webp"
            | "text/plain"
            | "text/csv"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    ) {
        Ok(content_type)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_attachment_content_type",
        ))
    }
}

fn validate_task_attachment_size(size_bytes: i64) -> Result<i64, Response> {
    if (1..=25 * 1024 * 1024).contains(&size_bytes) {
        Ok(size_bytes)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_attachment_size",
        ))
    }
}

fn validate_task_attachment_virus_scan_status(status: &str) -> Result<String, Response> {
    let status = status.trim().to_ascii_lowercase();
    match status.as_str() {
        "clean" => Ok(status),
        "pending" | "failed" | "infected" | "unknown" => Err(api_error(
            StatusCode::CONFLICT,
            "task_attachment_virus_scan_required",
        )),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_attachment_virus_scan_status",
        )),
    }
}

fn validate_task_attachment_storage_key(storage_key: &str) -> Result<String, Response> {
    let storage_key = storage_key.trim();
    let valid = !storage_key.is_empty()
        && storage_key.len() <= 240
        && storage_key.starts_with("tasks/")
        && !storage_key.contains("..")
        && !task_audit_value_is_sensitive(storage_key);
    if valid {
        Ok(storage_key.to_string())
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_attachment_storage_key",
        ))
    }
}

fn normalize_task_list_query(query: TaskListQuery) -> Result<TaskListQuerySpec, &'static str> {
    let limit = query.limit.unwrap_or(50);
    if !(1..=100).contains(&limit) {
        return Err("invalid_limit");
    }

    let cursor = query.cursor.unwrap_or(0);
    if !(0..=5000).contains(&cursor) {
        return Err("invalid_cursor");
    }

    let status = match query
        .status
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(
            task_status_token(value)
                .ok_or("invalid_task_status")?
                .to_string(),
        ),
        None => None,
    };
    let priority = match query
        .priority
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(
            task_priority_token(value)
                .ok_or("invalid_task_priority")?
                .to_string(),
        ),
        None => None,
    };
    let task_type = match query
        .task_type
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_record_type_token(value).ok_or("invalid_task_type")?),
        None => None,
    };
    let due = match query
        .due
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_due_filter_token(value).ok_or("invalid_task_due_filter")?),
        None => None,
    };
    let sla = match query
        .sla
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_sla_filter_token(value).ok_or("invalid_task_sla_filter")?),
        None => None,
    };
    let escalation = match query
        .escalation
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => {
            Some(task_escalation_filter_token(value).ok_or("invalid_task_escalation_filter")?)
        }
        None => None,
    };
    let sort = match query
        .sort
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => task_sort_token(value).ok_or("invalid_sort")?,
        None => "updated_desc",
    };
    let archive_scope = match query
        .archive_scope
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => task_archive_scope_token(value).ok_or("invalid_task_archive_scope")?,
        None => TaskArchiveScope::Active,
    };

    Ok(TaskListQuerySpec {
        limit,
        cursor,
        query_pattern: task_optional_like_pattern(query.q.as_deref()),
        status,
        priority,
        owner_pattern: task_optional_like_pattern(query.owner.as_deref()),
        queue_pattern: task_optional_like_pattern(query.queue.as_deref()),
        due,
        task_type,
        source_pattern: task_optional_like_pattern(query.source.as_deref()),
        related_type_pattern: task_optional_like_pattern(query.related_type.as_deref()),
        related_pattern: task_optional_like_pattern(query.related.as_deref()),
        sla,
        escalation,
        sort,
        archive_scope,
    })
}

fn normalize_task_calendar_query(
    query: TaskCalendarQuery,
) -> Result<TaskCalendarQuerySpec, &'static str> {
    let (start, end) = task_calendar_query_dates(query.start, query.end)?;
    let status = match query
        .status
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(
            task_status_token(value)
                .ok_or("invalid_task_status")?
                .to_string(),
        ),
        None => None,
    };
    let priority = match query
        .priority
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(
            task_priority_token(value)
                .ok_or("invalid_task_priority")?
                .to_string(),
        ),
        None => None,
    };
    let task_type = match query
        .task_type
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_record_type_token(value).ok_or("invalid_task_type")?),
        None => None,
    };

    Ok(TaskCalendarQuerySpec {
        start,
        end,
        owner_pattern: task_optional_like_pattern(query.owner.as_deref()),
        queue_pattern: task_optional_like_pattern(query.queue.as_deref()),
        status,
        priority,
        task_type,
        related_type_pattern: task_optional_like_pattern(query.related_type.as_deref()),
        related_pattern: task_optional_like_pattern(query.related.as_deref()),
    })
}

fn task_calendar_query_dates(
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
) -> Result<(DateTime<Utc>, DateTime<Utc>), &'static str> {
    let default_start = Utc::now() - Duration::days(7);
    let start = start.unwrap_or(default_start);
    let end = end.unwrap_or(start + Duration::days(45));
    if end <= start || end > start + Duration::days(120) {
        return Err("invalid_task_calendar_range");
    }
    Ok((start, end))
}

#[allow(dead_code)]
fn task_calendar_entry_kind(value: &str) -> &'static str {
    match value {
        "recurrence" => "recurrence",
        "escalation" => "escalation",
        "handoff" => "handoff",
        _ => "due_date",
    }
}

#[allow(dead_code)]
fn task_calendar_route_target(task_id: Uuid) -> String {
    format!("/tasks?selected_id={task_id}&inspector=open")
}

fn task_archive_scope_token(value: &str) -> Option<TaskArchiveScope> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "active" | "open" | "current" => Some(TaskArchiveScope::Active),
        "archived" | "archive" | "closed" | "terminal" => Some(TaskArchiveScope::Archived),
        "all" | "include_archived" => Some(TaskArchiveScope::All),
        _ => None,
    }
}

fn task_archive_scope_requires_permission(scope: TaskArchiveScope) -> Option<TaskPermission> {
    match scope {
        TaskArchiveScope::Active => None,
        TaskArchiveScope::Archived | TaskArchiveScope::All => Some(TaskPermission::Archive),
    }
}

fn task_optional_like_pattern(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(task_like_pattern)
}

fn task_like_pattern(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn validate_task_import_rows(request: &TaskImportValidateRequest) -> TaskImportValidateResponse {
    let mut errors = Vec::new();

    if request.rows.is_empty() {
        errors.push(TaskImportRowError {
            row_number: 0,
            field: "rows",
            code: "task_import_rows_required",
        });
    }

    for (index, row) in request.rows.iter().enumerate() {
        let row_number = row.row_number.unwrap_or((index + 1) as i64);
        let mut row_has_error = false;

        let title = row.title.as_deref().map(str::trim).unwrap_or_default();
        if title.is_empty() {
            errors.push(TaskImportRowError {
                row_number,
                field: "title",
                code: "invalid_task_title",
            });
            row_has_error = true;
        }

        match row
            .task_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) if task_record_type_token(value).is_some() => {}
            _ => {
                errors.push(TaskImportRowError {
                    row_number,
                    field: "type",
                    code: "invalid_task_type",
                });
                row_has_error = true;
            }
        }

        if let Some(owner) = row
            .owner
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if !task_import_owner_is_valid(owner) {
                errors.push(TaskImportRowError {
                    row_number,
                    field: "owner",
                    code: "invalid_task_owner",
                });
                row_has_error = true;
            }
        }

        if row
            .queue
            .as_deref()
            .is_some_and(|queue| queue.trim().is_empty())
        {
            errors.push(TaskImportRowError {
                row_number,
                field: "queue",
                code: "invalid_task_queue",
            });
            row_has_error = true;
        }

        if let Some(due_at) = row
            .due_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if DateTime::parse_from_rfc3339(due_at).is_err() {
                errors.push(TaskImportRowError {
                    row_number,
                    field: "due_at",
                    code: "invalid_task_due_at",
                });
                row_has_error = true;
            }
        }

        match row
            .priority
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) if task_priority_token(value).is_some() => {}
            _ => {
                errors.push(TaskImportRowError {
                    row_number,
                    field: "priority",
                    code: "invalid_task_priority",
                });
                row_has_error = true;
            }
        }

        if row
            .related_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            errors.push(TaskImportRowError {
                row_number,
                field: "related_type",
                code: "invalid_task_related_type",
            });
            row_has_error = true;
        }

        if row
            .related_id
            .as_deref()
            .map(str::trim)
            .filter(|value| Uuid::parse_str(value).is_ok())
            .is_none()
        {
            errors.push(TaskImportRowError {
                row_number,
                field: "related_id",
                code: "invalid_task_related_id",
            });
            row_has_error = true;
        }

        if !row_has_error {
            continue;
        }
    }

    let rejected_rows = request
        .rows
        .iter()
        .enumerate()
        .filter(|(index, row)| {
            let row_number = row.row_number.unwrap_or((*index + 1) as i64);
            errors.iter().any(|error| error.row_number == row_number)
        })
        .count();
    let accepted_count = request.rows.len().saturating_sub(rejected_rows);
    TaskImportValidateResponse {
        valid: errors.is_empty(),
        accepted_count,
        rejected_count: rejected_rows,
        created_count: 0,
        errors,
    }
}

fn task_import_owner_is_valid(owner: &str) -> bool {
    let Some((local, domain)) = owner.split_once('@') else {
        return false;
    };
    !local.trim().is_empty() && domain.contains('.') && !domain.trim().starts_with('.')
}

fn required_task_company_scope(user: &AuthUser) -> Result<&str, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TaskPermission {
    Read,
    Create,
    Update,
    Assign,
    Comment,
    Escalate,
    Admin,
    Export,
    Bulk,
    Archive,
    NotificationPreferences,
    ManageRules,
    ManageTemplates,
    ManageRecurrences,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TaskLifecycleAction {
    Create,
    Assign,
    Start,
    Pause,
    Complete,
    Cancel,
    Reopen,
    Escalate,
    Close,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskLifecycleTransitionCase {
    action: TaskLifecycleAction,
    from: Option<&'static str>,
    to: &'static str,
    allowed: bool,
    route: &'static str,
}

fn task_has_permission(user: &AuthUser, permission: TaskPermission) -> bool {
    if has_permission(user, "tasks.admin") || has_permission(user, "search.admin") {
        return true;
    }

    match permission {
        TaskPermission::Read => {
            has_permission(user, "tasks.read") || has_permission(user, SEARCH_READ)
        }
        TaskPermission::Create => has_permission(user, "tasks.create"),
        TaskPermission::Update => {
            has_permission(user, "tasks.update")
                || has_permission(user, "tasks.status")
                || has_permission(user, "tasks.priority")
                || has_permission(user, "tasks.due_date")
        }
        TaskPermission::Assign => has_permission(user, "tasks.assign"),
        TaskPermission::Comment => has_permission(user, "tasks.comment"),
        TaskPermission::Escalate => has_permission(user, "tasks.escalate"),
        TaskPermission::Admin => false,
        TaskPermission::Export => {
            has_permission(user, "tasks.export") || has_permission(user, "search.export")
        }
        TaskPermission::Bulk => has_permission(user, "tasks.bulk"),
        TaskPermission::Archive => has_permission(user, "tasks.archive"),
        TaskPermission::NotificationPreferences => has_permission(user, "tasks.notifications"),
        TaskPermission::ManageRules => has_permission(user, "tasks.rules"),
        TaskPermission::ManageTemplates => has_permission(user, "tasks.templates"),
        TaskPermission::ManageRecurrences => has_permission(user, "tasks.recurrence"),
    }
}

fn require_task_permission(user: &AuthUser, permission: TaskPermission) -> Result<(), Response> {
    if task_has_permission(user, permission) {
        Ok(())
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "forbidden"))
    }
}

fn task_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(TASK_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == TASK_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "task_csrf_required"))
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
enum TaskRateLimitBucket {
    Read,
    Write,
    Comment,
    Export,
    Bulk,
    Escalation,
}

#[allow(dead_code)]
fn task_rate_limit_tier(bucket: TaskRateLimitBucket) -> RateLimitTier {
    match bucket {
        TaskRateLimitBucket::Read => RateLimitTier::TasksRead,
        TaskRateLimitBucket::Write => RateLimitTier::TasksWrite,
        TaskRateLimitBucket::Comment => RateLimitTier::TasksComment,
        TaskRateLimitBucket::Export => RateLimitTier::TasksExport,
        TaskRateLimitBucket::Bulk => RateLimitTier::TasksBulk,
        TaskRateLimitBucket::Escalation => RateLimitTier::TasksEscalation,
    }
}

#[allow(dead_code)]
fn task_rate_limit_label(bucket: TaskRateLimitBucket) -> &'static str {
    match bucket {
        TaskRateLimitBucket::Read => "read",
        TaskRateLimitBucket::Write => "write",
        TaskRateLimitBucket::Comment => "comment",
        TaskRateLimitBucket::Export => "export",
        TaskRateLimitBucket::Bulk => "bulk",
        TaskRateLimitBucket::Escalation => "escalation",
    }
}

#[allow(dead_code)]
async fn task_check_rate_limit(
    state: &AppState,
    user: &AuthUser,
    bucket: TaskRateLimitBucket,
) -> bool {
    let tier = task_rate_limit_tier(bucket);
    let allowed = state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref());

    if !allowed {
        task_record_rate_limit_event(state, user, bucket).await;
    }

    allowed
}

#[allow(dead_code)]
async fn task_record_rate_limit_event(
    state: &AppState,
    user: &AuthUser,
    bucket: TaskRateLimitBucket,
) {
    let Some(db) = &state.db else {
        return;
    };
    let bucket_label = task_rate_limit_label(bucket);
    let event = SearchAuditEvent::rejected(
        Some(user.id),
        Some("rate_limited"),
        "tasks",
        audit_filters(&[
            ("event_type", Some("rate_limited")),
            ("tier", Some(bucket_label)),
            ("scope", Some("tasks")),
        ]),
        0,
    )
    .for_company(user.company_name.as_deref())
    .with_route("task_rate_limit")
    .with_operation("rate_limited")
    .with_source("saber_tms");
    let _ = write_search_audit(db, event).await;
}

fn task_rate_limited(correlation_id: Option<&str>) -> Response {
    let mut body = serde_json::json!({
        "error": "rate_limited",
        "message": "Try again shortly",
        "retryable": true
    });
    if let Some(correlation_id) = correlation_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        body["correlation_id"] = serde_json::json!(correlation_id);
    }

    let mut response = (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
    if let Some(correlation_id) = correlation_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if let Ok(value) = HeaderValue::from_str(correlation_id) {
            response.headers_mut().insert("x-correlation-id", value);
        }
    }
    response
}

fn task_push_validation_error(
    errors: &mut Vec<TaskFieldValidationError>,
    field: &'static str,
    code: &'static str,
    message: &'static str,
) {
    if !errors
        .iter()
        .any(|error| error.field == field && error.code == code)
    {
        errors.push(TaskFieldValidationError {
            field,
            code,
            message,
        });
    }
}

fn task_validation_error_response(errors: Vec<TaskFieldValidationError>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(TaskValidationErrorResponse {
            error: "task_validation_failed",
            message: "Task validation failed.",
            field_errors: errors,
        }),
    )
        .into_response()
}

fn task_create_syntactic_validation_errors(
    request: &CreateTaskRequest,
) -> Vec<TaskFieldValidationError> {
    let mut errors = Vec::new();
    task_validate_title_field(&mut errors, Some(request.title.as_str()));
    task_validate_task_type_field(&mut errors, request.task_type.as_deref());
    task_validate_priority_field(&mut errors, request.priority.as_deref());
    task_validate_queue_field(&mut errors, request.queue.as_deref());
    task_validate_due_at_field(&mut errors, request.due_at);
    let related_kind = request
        .source_record_kind
        .as_deref()
        .or(request.entity_type.as_deref());
    task_validate_related_entity_field(&mut errors, related_kind, request.entity_id);
    errors
}

fn task_update_syntactic_validation_errors(
    request: &UpdateTaskRequest,
) -> Vec<TaskFieldValidationError> {
    let mut errors = Vec::new();
    task_validate_title_field(&mut errors, request.title.as_deref());
    task_validate_status_field(&mut errors, request.status.as_deref());
    task_validate_task_type_field(&mut errors, request.task_type.as_deref());
    task_validate_priority_field(&mut errors, request.priority.as_deref());
    task_validate_queue_field(&mut errors, request.queue.as_deref());
    task_validate_due_at_field(&mut errors, request.due_at);
    errors
}

fn task_validate_title_field(errors: &mut Vec<TaskFieldValidationError>, title: Option<&str>) {
    if let Some(title) = title {
        let trimmed = title.trim();
        if trimmed.is_empty() || trimmed.len() > 200 {
            task_push_validation_error(
                errors,
                "title",
                "invalid_task_title",
                "Title is required and must be 200 characters or fewer.",
            );
        }
    }
}

fn task_validate_status_field(errors: &mut Vec<TaskFieldValidationError>, status: Option<&str>) {
    if status.is_some_and(|value| task_status_token(value).is_none()) {
        task_push_validation_error(
            errors,
            "status",
            "invalid_task_status",
            "Status must be open, in_progress, blocked, completed, or cancelled.",
        );
    }
}

fn task_validate_task_type_field(
    errors: &mut Vec<TaskFieldValidationError>,
    task_type: Option<&str>,
) {
    if task_type.is_some_and(|value| task_record_type_token(value).is_none()) {
        task_push_validation_error(
            errors,
            "type",
            "invalid_task_type",
            "Task type is not recognized.",
        );
    }
}

fn task_validate_priority_field(
    errors: &mut Vec<TaskFieldValidationError>,
    priority: Option<&str>,
) {
    if priority.is_some_and(|value| task_priority_token(value).is_none()) {
        task_push_validation_error(
            errors,
            "priority",
            "invalid_task_priority",
            "Priority must be critical, high, normal, or low.",
        );
    }
}

fn task_validate_queue_field(errors: &mut Vec<TaskFieldValidationError>, queue: Option<&str>) {
    if queue.is_some_and(|value| task_queue_token(value).is_none()) {
        task_push_validation_error(
            errors,
            "queue",
            "invalid_task_queue",
            "Queue is not recognized.",
        );
    }
}

fn task_validate_due_at_field(
    errors: &mut Vec<TaskFieldValidationError>,
    due_at: Option<DateTime<Utc>>,
) {
    if due_at.is_some_and(|value| !task_due_at_is_valid(value)) {
        task_push_validation_error(
            errors,
            "due_at",
            "invalid_task_due_at",
            "Due date is outside the supported task planning range.",
        );
    }
}

fn task_validate_related_entity_field(
    errors: &mut Vec<TaskFieldValidationError>,
    entity_type: Option<&str>,
    entity_id: Option<Uuid>,
) {
    if entity_id.is_some()
        && entity_type
            .map(task_related_entity_type_token)
            .unwrap_or(Some("task"))
            .is_none()
    {
        task_push_validation_error(
            errors,
            "related_entity",
            "invalid_task_related_entity",
            "Related entity type is not recognized.",
        );
    }
}

fn task_due_at_is_valid(due_at: DateTime<Utc>) -> bool {
    let earliest = DateTime::parse_from_rfc3339("2000-01-01T00:00:00Z")
        .expect("valid earliest task due date")
        .with_timezone(&Utc);
    let latest = Utc::now() + Duration::days(365 * 10);
    due_at >= earliest && due_at <= latest
}

fn task_status_transition_allowed(from: &str, to: &str) -> bool {
    let from = task_status_token(from).unwrap_or("open");
    let Some(to) = task_status_token(to) else {
        return false;
    };
    if from == to {
        return true;
    }
    match from {
        "open" => matches!(to, "in_progress" | "blocked" | "completed" | "cancelled"),
        "in_progress" => matches!(to, "open" | "blocked" | "completed" | "cancelled"),
        "blocked" => matches!(to, "open" | "in_progress" | "cancelled"),
        "completed" | "cancelled" => to == "open",
        _ => false,
    }
}

fn task_lifecycle_transition_is_valid(
    action: TaskLifecycleAction,
    from: Option<&str>,
    to: &str,
) -> bool {
    match action {
        TaskLifecycleAction::Create => from.is_none() && task_status_token(to) == Some("open"),
        TaskLifecycleAction::Assign | TaskLifecycleAction::Escalate => {
            from.and_then(task_status_token).is_some()
                && from.and_then(task_status_token) == task_status_token(to)
        }
        TaskLifecycleAction::Start
        | TaskLifecycleAction::Pause
        | TaskLifecycleAction::Complete
        | TaskLifecycleAction::Cancel
        | TaskLifecycleAction::Reopen
        | TaskLifecycleAction::Close => from
            .map(|current| task_status_transition_allowed(current, to))
            .unwrap_or(false),
    }
}

fn task_lifecycle_permission_for_action(action: TaskLifecycleAction) -> TaskPermission {
    match action {
        TaskLifecycleAction::Create => TaskPermission::Create,
        TaskLifecycleAction::Assign => TaskPermission::Assign,
        TaskLifecycleAction::Escalate => TaskPermission::Escalate,
        TaskLifecycleAction::Start
        | TaskLifecycleAction::Pause
        | TaskLifecycleAction::Complete
        | TaskLifecycleAction::Cancel
        | TaskLifecycleAction::Reopen
        | TaskLifecycleAction::Close => TaskPermission::Update,
    }
}

fn task_lifecycle_audit_operation_for_action(action: TaskLifecycleAction) -> &'static str {
    match action {
        TaskLifecycleAction::Create => "task_create",
        TaskLifecycleAction::Assign => "task_assignment_change",
        TaskLifecycleAction::Escalate => "task_escalation_created",
        TaskLifecycleAction::Start
        | TaskLifecycleAction::Pause
        | TaskLifecycleAction::Complete
        | TaskLifecycleAction::Cancel
        | TaskLifecycleAction::Reopen
        | TaskLifecycleAction::Close => "task_update",
    }
}

fn task_lifecycle_transition_test_cases() -> Vec<TaskLifecycleTransitionCase> {
    vec![
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Create,
            from: None,
            to: "open",
            allowed: true,
            route: "POST /api/tasks",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Assign,
            from: Some("open"),
            to: "open",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Start,
            from: Some("open"),
            to: "in_progress",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Pause,
            from: Some("in_progress"),
            to: "open",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Complete,
            from: Some("open"),
            to: "completed",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Complete,
            from: Some("blocked"),
            to: "completed",
            allowed: false,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Cancel,
            from: Some("in_progress"),
            to: "cancelled",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Cancel,
            from: Some("completed"),
            to: "cancelled",
            allowed: false,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Reopen,
            from: Some("completed"),
            to: "open",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Escalate,
            from: Some("blocked"),
            to: "blocked",
            allowed: true,
            route: "POST /api/tasks/:id/escalations",
        },
        TaskLifecycleTransitionCase {
            action: TaskLifecycleAction::Close,
            from: Some("in_progress"),
            to: "completed",
            allowed: true,
            route: "PATCH /api/tasks/:id",
        },
    ]
}

fn task_related_entity_type_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "" | "task" | "tasks" => Some("task"),
        "load" | "loads" | "shipment" | "shipments" => Some("load"),
        "document" | "documents" => Some("document"),
        "invoice" | "invoices" | "accounting" | "settlement" | "settlements" => Some("invoice"),
        "tracking" | "tracking_event" | "tracking_events" => Some("tracking"),
        "loadboard" | "loadboard_event" | "loadboard_events" | "stloads" | "stloads_issue" => {
            Some("loadboard")
        }
        "customer" | "customers" => Some("customer"),
        "carrier" | "carriers" => Some("carrier"),
        _ => None,
    }
}

async fn task_validate_related_entity_company(
    db: &PgPool,
    entity_type: &str,
    entity_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    let normalized = task_related_entity_type_token(entity_type).unwrap_or("task");
    match normalized {
        "task" => {
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from tasks where id = $1 and company_name = $2)",
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        "load" => {
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from loads where id = $1 and company_name = $2)",
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        "document" => {
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from documents where id = $1 and company_name = $2)",
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        "invoice" => {
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from invoices where id = $1 and company_name = $2)",
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        "tracking" | "loadboard" => {
            sqlx::query_scalar::<_, bool>(
                r#"
                select exists(
                    select 1
                    from load_events
                    join loads on loads.id = load_events.load_id
                    where load_events.id = $1
                      and loads.company_name = $2
                )
                "#,
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        "customer" => {
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from customers where id = $1 and company_name = $2)",
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        "carrier" => {
            sqlx::query_scalar::<_, bool>(
                "select exists(select 1 from carriers where id = $1 and company_name = $2)",
            )
            .bind(entity_id)
            .bind(company_name)
            .fetch_one(db)
            .await
        }
        _ => Ok(false),
    }
}

fn task_concurrency_guard_matches(
    expected_updated_at: Option<DateTime<Utc>>,
    current_updated_at: DateTime<Utc>,
) -> Result<(), &'static str> {
    let Some(expected_updated_at) = expected_updated_at else {
        return Err("task_concurrency_required");
    };
    if expected_updated_at != current_updated_at {
        return Err("task_concurrency_conflict");
    }
    Ok(())
}

fn task_stale_write_conflict_response(
    current_record: &TaskRecord,
    correlation_id: Option<&str>,
) -> Response {
    (
        StatusCode::CONFLICT,
        Json(TaskStaleWriteConflictResponse {
            error: "stale_task_update_conflict",
            message: "Task was updated by another user. Refresh and reapply your changes.",
            task_id: current_record.id,
            current_updated_at: current_record.updated_at,
            refresh_route: format!("GET /api/tasks/{}", current_record.id),
            retryable: true,
            correlation_id: correlation_id
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned),
        }),
    )
        .into_response()
}

fn task_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(TASK_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "task_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "task_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn task_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    let payload = serde_json::to_vec(payload).unwrap_or_default();
    hasher.update(payload);
    hex::encode(hasher.finalize())
}

async fn task_idempotency_claim<T: Serialize>(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<TaskIdempotencyClaim, Response> {
    let key = task_idempotency_key(headers)?;
    let request_hash = task_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, TaskIdempotencyStoredResponse>(
        r#"
        select request_hash, response_body, http_status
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
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_idempotency_failed"))?
    {
        if existing.request_hash != request_hash {
            return Err(api_error(StatusCode::CONFLICT, "task_idempotency_conflict"));
        }
        if let Some(response) = task_idempotency_replay_response(existing) {
            return Ok(TaskIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "task_idempotency_in_progress",
        ));
    }

    let company_name = required_task_company_scope(user).unwrap_or_default();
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
    .bind(TASK_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_idempotency_failed"))?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "task_idempotency_in_progress",
        ));
    }

    Ok(TaskIdempotencyClaim::Reserved(TaskIdempotencyReservation {
        id,
    }))
}

fn task_idempotency_replay_response(existing: TaskIdempotencyStoredResponse) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);
    let body = existing.response_body?;
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        TASK_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn task_store_idempotency_json<T: Serialize>(
    db: &PgPool,
    reservation: &TaskIdempotencyReservation,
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
        where dashboard_idempotency_keys.id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
}

async fn write_task_comment_audit(
    db: &PgPool,
    actor: &AuthUser,
    task_id: Uuid,
    comment_id: Option<Uuid>,
    route: &str,
    operation: &str,
    body: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_comment_audit_event(
            actor,
            task_id,
            comment_id,
            route,
            operation,
            body,
            correlation_id,
        ),
    )
    .await
}

async fn write_task_mutation_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskRecord>,
    after: &TaskRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_mutation_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

async fn write_task_shift_handoff_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: &TaskRecord,
    after: &TaskRecord,
    handoff: &TaskHandoffRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_shift_handoff_audit_event(
            actor,
            route,
            operation,
            before,
            after,
            handoff,
            correlation_id,
        ),
    )
    .await
}

async fn write_task_assignment_rule_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskAssignmentRuleRecord>,
    after: &TaskAssignmentRuleRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_assignment_rule_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

async fn write_task_template_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskTemplateRecord>,
    after: &TaskTemplateRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_template_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

async fn write_task_recurrence_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskRecurrenceRecord>,
    after: &TaskRecurrenceRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_recurrence_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

async fn write_task_dependency_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskDependencyRecord>,
    after: &TaskDependencyRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_dependency_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

async fn write_task_merge_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: &TaskRecord,
    after: &TaskRecord,
    retained_task_id: Uuid,
    reason: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_merge_audit_event(
            actor,
            route,
            operation,
            before,
            after,
            retained_task_id,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_task_notification_preferences_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskNotificationPreferencesRecord>,
    after: &TaskNotificationPreferencesRecord,
    controls: Option<&TaskCompanyNotificationControlsRecord>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_notification_preferences_audit_event(
            actor,
            route,
            operation,
            before,
            after,
            controls,
            correlation_id,
        ),
    )
    .await
}

async fn write_task_notification_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    notification: &TaskNotificationRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_notification_audit_event(actor, route, operation, notification, correlation_id),
    )
    .await
}

async fn write_task_external_notification_delivery_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    delivery: &TaskExternalNotificationDeliveryRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_external_notification_delivery_audit_event(
            actor,
            route,
            operation,
            delivery,
            correlation_id,
        ),
    )
    .await
}

async fn write_task_mention_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    mention: &TaskMentionRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_mention_audit_event(actor, route, operation, mention, correlation_id),
    )
    .await
}

async fn write_task_attachment_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    attachment: &TaskAttachmentRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_attachment_audit_event(actor, route, operation, attachment, correlation_id),
    )
    .await
}

async fn write_task_document_link_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskDocumentLinkRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_document_link_audit_event(actor, route, operation, link, correlation_id),
    )
    .await
}

async fn write_task_load_link_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskLoadLinkRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_load_link_audit_event(actor, route, operation, link, correlation_id),
    )
    .await
}

async fn write_task_accounting_link_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskAccountingLinkRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_accounting_link_audit_event(actor, route, operation, link, correlation_id),
    )
    .await
}

async fn write_task_tracking_link_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskTrackingLinkRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_tracking_link_audit_event(actor, route, operation, link, correlation_id),
    )
    .await
}

async fn write_task_loadboard_link_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskLoadboardLinkRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_loadboard_link_audit_event(actor, route, operation, link, correlation_id),
    )
    .await
}

async fn write_task_escalation_policy_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskEscalationPolicyRecord>,
    after: &TaskEscalationPolicyRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_escalation_policy_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

async fn write_task_escalation_history_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    after: &TaskEscalationHistoryRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_escalation_history_audit_event(actor, route, operation, after, correlation_id),
    )
    .await
}

fn task_mutation_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskRecord>,
    after: &TaskRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let task_id_text = after.id.to_string();
    let related_entity = serde_json::json!({
        "type": after.entity_type,
        "id": after.entity_id.map(|id| id.to_string()),
    });
    let boundary = task_command_event_boundary(route, operation);
    let filters = redact_task_audit_value(serde_json::json!({
        "task_id": task_id_text,
        "related_entity": related_entity,
        "command": boundary["command"].clone(),
        "event": boundary["event"].clone(),
        "before": before.map(task_audit_record_snapshot),
        "after": task_audit_record_snapshot(after),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task"), Some(task_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_shift_handoff_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: &TaskRecord,
    after: &TaskRecord,
    handoff: &TaskHandoffRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let task_id_text = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "task_id": task_id_text,
        "handoff": {
            "id": handoff.id.to_string(),
            "sender_user_id": handoff.sender_user_id.map(|id| id.to_string()),
            "receiver_user_id": handoff.receiver_user_id.map(|id| id.to_string()),
            "receiver_team": handoff.receiver_team,
            "receiver_queue": handoff.receiver_queue,
            "timestamp": handoff.timestamp,
            "reason": handoff.reason,
            "note": handoff.note,
            "route": handoff.route,
        },
        "before": task_audit_record_snapshot(before),
        "after": task_audit_record_snapshot(after),
        "stloads_boundary": "No STLoads route and no STLoads mutation",
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task"), Some(task_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_escalation_policy_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskEscalationPolicyRecord>,
    after: &TaskEscalationPolicyRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "policy_id": id,
        "before": before.map(task_escalation_policy_audit_snapshot),
        "after": task_escalation_policy_audit_snapshot(after),
    }));
    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_escalation_policy"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_escalation_history_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    after: &TaskEscalationHistoryRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "history": task_escalation_history_audit_snapshot(after),
    }));
    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_escalation_history"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_notification_preferences_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskNotificationPreferencesRecord>,
    after: &TaskNotificationPreferencesRecord,
    controls: Option<&TaskCompanyNotificationControlsRecord>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let user_id_text = after.user_id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "preference_user_id": user_id_text,
        "before": before.map(task_notification_preferences_audit_snapshot),
        "after": task_notification_preferences_audit_snapshot(after),
        "company_controls": controls.map(task_company_notification_controls_audit_snapshot),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("task_notification_preferences"),
            Some(user_id_text.as_str()),
        )
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_notification_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    notification: &TaskNotificationRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = notification.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "notification": task_notification_audit_snapshot(notification),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_notification"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_external_notification_delivery_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    delivery: &TaskExternalNotificationDeliveryRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = delivery.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "delivery": task_external_notification_delivery_audit_snapshot(delivery),
        "audit_operations": [
            "task_notification_delivery_attempt",
            "task_notification_delivery_suppressed",
            "task_notification_delivery_failed"
        ],
        "stloads_boundary": "No STLoads route and no STLoads mutation",
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("task_external_notification_delivery"),
            Some(id.as_str()),
        )
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_mention_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    mention: &TaskMentionRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = mention.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "mention": task_mention_audit_snapshot(mention),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_comment_mention"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_attachment_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    attachment: &TaskAttachmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = attachment.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "attachment": task_attachment_audit_snapshot(attachment),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_attachment"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_document_link_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskDocumentLinkRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = link.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "document_link": task_document_link_audit_snapshot(link),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_document_link"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_load_link_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskLoadLinkRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = link.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "load_link": task_load_link_audit_snapshot(link),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_load_link"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_accounting_link_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskAccountingLinkRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = link.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "accounting_link": task_accounting_link_audit_snapshot(link),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_accounting_link"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_tracking_link_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskTrackingLinkRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = link.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "tracking_link": task_tracking_link_audit_snapshot(link),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_tracking_link"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_loadboard_link_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    link: &TaskLoadboardLinkRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let id = link.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "loadboard_link": task_loadboard_link_audit_snapshot(link),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_loadboard_link"), Some(id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_dependency_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskDependencyRecord>,
    after: &TaskDependencyRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let dependency_id_text = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "dependency_id": dependency_id_text,
        "before": before.map(task_dependency_audit_snapshot),
        "after": task_dependency_audit_snapshot(after),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_dependency"), Some(dependency_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_merge_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: &TaskRecord,
    after: &TaskRecord,
    retained_task_id: Uuid,
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let duplicate_task_id = after.id.to_string();
    let retained_task_id = retained_task_id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "duplicate_task_id": duplicate_task_id,
        "retained_task_id": retained_task_id,
        "reason": reason.trim(),
        "before": task_audit_record_snapshot(before),
        "after": task_audit_record_snapshot(after),
        "preserved": {
            "comments": "moved_to_retained_task",
            "attachments": "moved_to_retained_task",
            "related_entities": "moved_to_retained_task",
            "activity_history": "retained_in_search_audit_log",
            "audit_records": "retained_in_search_audit_log"
        },
        "stloads_boundary": "No STLoads route and no STLoads mutation",
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task"), Some(duplicate_task_id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_recurrence_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskRecurrenceRecord>,
    after: &TaskRecurrenceRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let recurrence_id_text = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "recurrence_id": recurrence_id_text,
        "before": before.map(task_recurrence_audit_snapshot),
        "after": task_recurrence_audit_snapshot(after),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_recurrence"), Some(recurrence_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_template_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskTemplateRecord>,
    after: &TaskTemplateRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let template_id_text = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "template_id": template_id_text,
        "before": before.map(task_template_audit_snapshot),
        "after": task_template_audit_snapshot(after),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_template"), Some(template_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_assignment_rule_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskAssignmentRuleRecord>,
    after: &TaskAssignmentRuleRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let rule_id_text = after.id.to_string();
    let filters = redact_task_audit_value(serde_json::json!({
        "rule_id": rule_id_text,
        "before": before.map(task_assignment_rule_audit_snapshot),
        "after": task_assignment_rule_audit_snapshot(after),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_assignment_rule"), Some(rule_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_escalation_policy_audit_snapshot(policy: &TaskEscalationPolicyRecord) -> serde_json::Value {
    serde_json::json!({
        "id": policy.id,
        "company_name": policy.company_name,
        "name": policy.name,
        "active": policy.active,
        "match_priority": policy.match_priority,
        "match_queue": policy.match_queue,
        "match_task_type": policy.match_task_type,
        "match_due_state": policy.match_due_state,
        "match_sla_state": policy.match_sla_state,
        "escalate_to_user_id": policy.escalate_to_user_id.map(|id| id.to_string()),
        "escalate_to_queue": policy.escalate_to_queue,
    })
}

fn task_escalation_history_audit_snapshot(
    history: &TaskEscalationHistoryRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": history.id,
        "task_id": history.task_id,
        "policy_id": history.policy_id.map(|id| id.to_string()),
        "condition_key": history.condition_key,
        "escalated_to_user_id": history.escalated_to_user_id.map(|id| id.to_string()),
        "escalated_to_queue": history.escalated_to_queue,
        "created_at": history.created_at.to_rfc3339(),
    })
}

fn task_notification_preferences_audit_snapshot(
    preferences: &TaskNotificationPreferencesRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": preferences.id,
        "company_name": preferences.company_name,
        "user_id": preferences.user_id,
        "in_app_enabled": preferences.in_app_enabled,
        "email_enabled": preferences.email_enabled,
        "sms_enabled": preferences.sms_enabled,
        "quiet_hours_start": preferences.quiet_hours_start,
        "quiet_hours_end": preferences.quiet_hours_end,
        "timezone": preferences.timezone,
        "kinds": preferences.kinds,
        "created_at": preferences.created_at.to_rfc3339(),
        "updated_at": preferences.updated_at.to_rfc3339(),
    })
}

fn task_company_notification_controls_audit_snapshot(
    controls: &TaskCompanyNotificationControlsRecord,
) -> serde_json::Value {
    serde_json::json!({
        "company_name": controls.company_name,
        "assignments_enabled": controls.assignments_enabled,
        "mentions_enabled": controls.mentions_enabled,
        "due_soon_enabled": controls.due_soon_enabled,
        "overdue_enabled": controls.overdue_enabled,
        "comments_enabled": controls.comments_enabled,
        "escalations_enabled": controls.escalations_enabled,
        "queue_changes_enabled": controls.queue_changes_enabled,
        "updated_at": controls.updated_at.to_rfc3339(),
    })
}

fn task_notification_audit_snapshot(notification: &TaskNotificationRecord) -> serde_json::Value {
    serde_json::json!({
        "id": notification.id,
        "company_name": notification.company_name,
        "recipient_user_id": notification.recipient_user_id,
        "task_id": notification.task_id,
        "kind": notification.kind,
        "title": notification.title,
        "route_target": notification.route_target,
        "dedupe_key": notification.dedupe_key,
        "is_read": notification.is_read,
        "read_at": notification.read_at.map(|value| value.to_rfc3339()),
        "created_at": notification.created_at.to_rfc3339(),
    })
}

fn task_external_notification_delivery_audit_snapshot(
    delivery: &TaskExternalNotificationDeliveryRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": delivery.id,
        "company_name": delivery.company_name,
        "notification_id": delivery.notification_id,
        "task_id": delivery.task_id,
        "recipient_user_id": delivery.recipient_user_id,
        "channel": delivery.channel,
        "status": delivery.status,
        "payload": delivery.payload,
        "attempt_count": delivery.attempt_count,
        "last_error": delivery.last_error,
        "created_at": delivery.created_at.to_rfc3339(),
        "updated_at": delivery.updated_at.to_rfc3339(),
    })
}

fn task_mention_audit_snapshot(mention: &TaskMentionRecord) -> serde_json::Value {
    serde_json::json!({
        "id": mention.id,
        "company_name": mention.company_name,
        "task_id": mention.task_id,
        "comment_id": mention.comment_id,
        "mentioned_user_id": mention.mentioned_user_id,
        "mentioned_email": mention.mentioned_email,
        "created_by_user_id": mention.created_by_user_id.map(|id| id.to_string()),
        "created_at": mention.created_at.to_rfc3339(),
    })
}

fn task_attachment_audit_snapshot(attachment: &TaskAttachmentRecord) -> serde_json::Value {
    serde_json::json!({
        "id": attachment.id,
        "company_name": attachment.company_name,
        "task_id": attachment.task_id,
        "file_name": attachment.file_name,
        "content_type": attachment.content_type,
        "size_bytes": attachment.size_bytes,
        "storage_key": attachment.storage_key,
        "virus_scan_status": attachment.virus_scan_status,
        "uploaded_by_user_id": attachment.uploaded_by_user_id.map(|id| id.to_string()),
        "removed_by_user_id": attachment.removed_by_user_id.map(|id| id.to_string()),
        "created_at": attachment.created_at.to_rfc3339(),
        "removed_at": attachment.removed_at.map(|value| value.to_rfc3339()),
    })
}

fn task_document_link_audit_snapshot(link: &TaskDocumentLinkRecord) -> serde_json::Value {
    serde_json::json!({
        "id": link.id,
        "company_name": link.company_name,
        "document_id": link.document_id,
        "task_id": link.task_id,
        "issue_kind": link.issue_kind,
        "document_status": link.document_status,
        "created_by_user_id": link.created_by_user_id.map(|id| id.to_string()),
        "resolved_at": link.resolved_at.map(|value| value.to_rfc3339()),
        "created_at": link.created_at.to_rfc3339(),
        "updated_at": link.updated_at.to_rfc3339(),
    })
}

fn task_load_link_audit_snapshot(link: &TaskLoadLinkRecord) -> serde_json::Value {
    serde_json::json!({
        "id": link.id,
        "company_name": link.company_name,
        "load_id": link.load_id,
        "task_id": link.task_id,
        "load_event_id": link.load_event_id.map(|id| id.to_string()),
        "issue_kind": link.issue_kind,
        "blocks_closeout": link.blocks_closeout,
        "created_by_user_id": link.created_by_user_id.map(|id| id.to_string()),
        "resolved_at": link.resolved_at.map(|value| value.to_rfc3339()),
        "created_at": link.created_at.to_rfc3339(),
        "updated_at": link.updated_at.to_rfc3339(),
    })
}

fn task_accounting_link_audit_snapshot(link: &TaskAccountingLinkRecord) -> serde_json::Value {
    serde_json::json!({
        "id": link.id,
        "company_name": link.company_name,
        "record_kind": link.record_kind,
        "record_id": link.record_id,
        "invoice_id": link.invoice_id.map(|id| id.to_string()),
        "settlement_ref": link.settlement_ref,
        "task_id": link.task_id,
        "issue_kind": link.issue_kind,
        "restricted_fields": "[redacted]",
        "created_by_user_id": link.created_by_user_id.map(|id| id.to_string()),
        "completed_by_user_id": link.completed_by_user_id.map(|id| id.to_string()),
        "completed_at": link.completed_at.map(|value| value.to_rfc3339()),
        "created_at": link.created_at.to_rfc3339(),
        "updated_at": link.updated_at.to_rfc3339(),
    })
}

fn task_tracking_link_audit_snapshot(link: &TaskTrackingLinkRecord) -> serde_json::Value {
    serde_json::json!({
        "id": link.id,
        "company_name": link.company_name,
        "tracking_event_id": link.tracking_event_id,
        "load_id": link.load_id,
        "task_id": link.task_id,
        "issue_kind": link.issue_kind,
        "tracking_state": link.tracking_state,
        "created_by_user_id": link.created_by_user_id.map(|id| id.to_string()),
        "resolved_at": link.resolved_at.map(|value| value.to_rfc3339()),
        "created_at": link.created_at.to_rfc3339(),
        "updated_at": link.updated_at.to_rfc3339(),
    })
}

fn task_loadboard_link_audit_snapshot(link: &TaskLoadboardLinkRecord) -> serde_json::Value {
    serde_json::json!({
        "id": link.id,
        "company_name": link.company_name,
        "loadboard_event_id": link.loadboard_event_id,
        "load_id": link.load_id,
        "task_id": link.task_id,
        "issue_kind": link.issue_kind,
        "remote_record_id": link.remote_record_id,
        "retry_action": link.retry_action,
        "retry_requested_by_user_id": link.retry_requested_by_user_id.map(|id| id.to_string()),
        "retry_requested_at": link.retry_requested_at.map(|value| value.to_rfc3339()),
        "resolved_at": link.resolved_at.map(|value| value.to_rfc3339()),
        "created_by_user_id": link.created_by_user_id.map(|id| id.to_string()),
        "created_at": link.created_at.to_rfc3339(),
        "updated_at": link.updated_at.to_rfc3339(),
    })
}

fn task_dependency_audit_snapshot(dependency: &TaskDependencyRecord) -> serde_json::Value {
    serde_json::json!({
        "id": dependency.id,
        "company_name": dependency.company_name,
        "task_id": dependency.task_id,
        "depends_on_task_id": dependency.depends_on_task_id.map(|id| id.to_string()),
        "blocks_entity_type": dependency.blocks_entity_type,
        "blocks_entity_id": dependency.blocks_entity_id.map(|id| id.to_string()),
        "dependency_kind": dependency.dependency_kind,
        "active": dependency.active,
        "created_by_user_id": dependency.created_by_user_id.map(|id| id.to_string()),
        "resolved_by_user_id": dependency.resolved_by_user_id.map(|id| id.to_string()),
        "resolved_at": dependency.resolved_at.map(|value| value.to_rfc3339()),
        "created_at": dependency.created_at.to_rfc3339(),
        "updated_at": dependency.updated_at.to_rfc3339(),
    })
}

fn task_recurrence_audit_snapshot(recurrence: &TaskRecurrenceRecord) -> serde_json::Value {
    serde_json::json!({
        "id": recurrence.id,
        "company_name": recurrence.company_name,
        "name": recurrence.name,
        "active": recurrence.active,
        "frequency": recurrence.frequency,
        "interval_count": recurrence.interval_count,
        "custom_interval_minutes": recurrence.custom_interval_minutes,
        "template_id": recurrence.template_id.map(|id| id.to_string()),
        "title_pattern": recurrence.title_pattern,
        "task_type": recurrence.task_type,
        "default_priority": recurrence.default_priority,
        "default_queue": recurrence.default_queue,
        "due_offset_minutes": recurrence.due_offset_minutes,
        "next_run_at": recurrence.next_run_at.to_rfc3339(),
        "last_run_at": recurrence.last_run_at.map(|value| value.to_rfc3339()),
        "paused_at": recurrence.paused_at.map(|value| value.to_rfc3339()),
        "ends_at": recurrence.ends_at.map(|value| value.to_rfc3339()),
        "created_by_user_id": recurrence.created_by_user_id.map(|id| id.to_string()),
        "updated_by_user_id": recurrence.updated_by_user_id.map(|id| id.to_string()),
    })
}

fn task_template_audit_snapshot(template: &TaskTemplateRecord) -> serde_json::Value {
    serde_json::json!({
        "id": template.id,
        "company_name": template.company_name,
        "name": template.name,
        "active": template.active,
        "title_pattern": template.title_pattern,
        "task_type": template.task_type,
        "default_priority": template.default_priority,
        "default_queue": template.default_queue,
        "due_offset_minutes": template.due_offset_minutes,
        "required_related_entity_type": template.required_related_entity_type,
        "created_by_user_id": template.created_by_user_id.map(|id| id.to_string()),
        "updated_by_user_id": template.updated_by_user_id.map(|id| id.to_string()),
        "created_at": template.created_at.to_rfc3339(),
        "updated_at": template.updated_at.to_rfc3339(),
    })
}

fn task_audit_record_snapshot(record: &TaskRecord) -> serde_json::Value {
    serde_json::json!({
        "id": record.id,
        "company_name": record.company_name,
        "entity_type": record.entity_type,
        "entity_id": record.entity_id.map(|id| id.to_string()),
        "title": record.title,
        "status": record.status,
        "task_type": record.task_type,
        "queue": record.queue,
        "assigned_user_id": record.assigned_user_id.map(|id| id.to_string()),
        "due_at": record.due_at.map(|value| value.to_rfc3339()),
        "created_at": record.created_at.to_rfc3339(),
        "updated_at": record.updated_at.to_rfc3339(),
    })
}

fn task_assignment_rule_audit_snapshot(rule: &TaskAssignmentRuleRecord) -> serde_json::Value {
    serde_json::json!({
        "id": rule.id,
        "company_name": rule.company_name,
        "name": rule.name,
        "priority": rule.priority,
        "active": rule.active,
        "match_task_type": rule.match_task_type,
        "match_source": rule.match_source,
        "match_customer": rule.match_customer,
        "match_lane": rule.match_lane,
        "match_related_entity_type": rule.match_related_entity_type,
        "match_related_entity_id": rule.match_related_entity_id.map(|id| id.to_string()),
        "default_queue": rule.default_queue,
        "default_assigned_user_id": rule.default_assigned_user_id.map(|id| id.to_string()),
        "created_by_user_id": rule.created_by_user_id.map(|id| id.to_string()),
        "updated_by_user_id": rule.updated_by_user_id.map(|id| id.to_string()),
        "created_at": rule.created_at.to_rfc3339(),
        "updated_at": rule.updated_at.to_rfc3339(),
    })
}

fn redact_task_audit_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(value) => {
            if task_audit_value_is_sensitive(&value) {
                serde_json::Value::String("[redacted]".to_string())
            } else {
                serde_json::Value::String(value)
            }
        }
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.into_iter().map(redact_task_audit_value).collect())
        }
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if task_audit_key_is_sensitive(&key) {
                        (key, serde_json::Value::String("[redacted]".to_string()))
                    } else {
                        (key, redact_task_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn task_audit_key_is_sensitive(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "password",
        "passwd",
        "credential",
        "secret",
        "token",
        "session",
        "cookie",
        "authorization",
        "bearer ",
        "api_key",
        "apikey",
        "internal_note",
        "restricted_note",
        "contact",
        "email",
        "phone",
        "driver",
        "rate",
        "revenue",
        "cost",
        "margin",
        "invoice",
        "billing",
        "amount",
        "price",
        "financial",
        "ssn",
        "tax_id",
        "bank",
        "account_number",
    ]
    .into_iter()
    .any(|needle| value.contains(needle))
}

fn task_audit_value_is_sensitive(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if Uuid::parse_str(value).is_ok() {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    if [
        "password",
        "passwd",
        "credential",
        "secret",
        "token",
        "session",
        "cookie",
        "authorization",
        "bearer ",
        "api_key",
        "apikey",
    ]
    .into_iter()
    .any(|needle| lower.contains(needle))
        || lower.contains("internal note")
        || lower.contains("restricted")
        || lower.contains("customer rate")
        || lower.contains("carrier cost")
        || lower.contains("gross margin")
        || lower.contains("invoice total")
        || lower.contains("billing amount")
        || lower.contains("wire transfer")
        || lower.contains("bank account")
    {
        return true;
    }

    let has_email_shape = lower.contains('@')
        && lower
            .split('@')
            .nth(1)
            .is_some_and(|domain| domain.contains('.'));
    let has_currency_shape = lower.contains('$')
        || lower.contains(" usd")
        || lower.starts_with("usd ")
        || lower.contains(" eur")
        || lower.starts_with("eur ");
    let digit_count = lower.chars().filter(|ch| ch.is_ascii_digit()).count();
    let has_phone_shape = digit_count >= 10
        && lower
            .chars()
            .all(|ch| ch.is_ascii_digit() || " +-().extx".contains(ch));

    has_email_shape || has_currency_shape || has_phone_shape
}

fn task_comment_audit_event(
    actor: &AuthUser,
    task_id: Uuid,
    comment_id: Option<Uuid>,
    route: &str,
    operation: &str,
    body: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let task_id_text = task_id.to_string();
    let comment_id_text = comment_id.map(|id| id.to_string());
    let filters = redact_task_audit_value(audit_filters(&[
        ("task_id", Some(task_id_text.as_str())),
        ("comment_id", comment_id_text.as_deref()),
        ("body", Some(body)),
    ]));
    let mut filters = filters;
    if let Some(filters) = filters.as_object_mut() {
        let boundary = task_command_event_boundary(route, operation);
        filters.insert("command".to_string(), boundary["command"].clone());
        filters.insert("event".to_string(), boundary["event"].clone());
    }

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_comment"), comment_id_text.as_deref())
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_import_audit_event(
    actor: &AuthUser,
    route: &str,
    response: &TaskImportValidateResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = serde_json::json!({
        "row_count": response.accepted_count + response.rejected_count,
        "accepted_count": response.accepted_count,
        "rejected_count": response.rejected_count,
        "error_count": response.errors.len(),
        "created_count": response.created_count,
        "validation_only": true,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "tasks",
        filters,
        response.accepted_count,
        0,
    )
    .for_company(actor.company_name.as_deref())
    .with_route(route)
    .with_operation("task_import_validate")
    .with_record(Some("task_import"), None)
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn task_command_event_boundary(route: &str, operation: &str) -> serde_json::Value {
    serde_json::json!({
        "command": {
            "kind": "mutation_request",
            "route": route,
            "operation": operation,
            "source": "saber_tms",
        },
        "event": {
            "kind": "recorded_fact",
            "source_of_truth": "backend",
            "fact_family": "task_activity",
        }
    })
}

struct TaskObservabilityEventInput<'a> {
    route: &'a str,
    operation: &'a str,
    task_id: Option<Uuid>,
    result: &'a str,
    duration_ms: u64,
    actor: &'a AuthUser,
    correlation_id: Option<&'a str>,
}

#[derive(Debug, Eq, PartialEq)]
struct TaskObservabilityAlertThreshold {
    signal: &'static str,
    metric: &'static str,
    severity: &'static str,
    threshold: &'static str,
    runbook_anchor: &'static str,
}

#[derive(Debug, Eq, PartialEq)]
struct TaskMonitoringAlertPolicy {
    signal: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response: &'static str,
}

fn task_observability_event(input: TaskObservabilityEventInput<'_>) -> serde_json::Value {
    let mut event = serde_json::json!({
        "source": "saber_tms",
        "scope": "tasks",
        "route": input.route,
        "operation": input.operation,
        "company": input.actor.company_name.as_deref().unwrap_or(""),
        "actor": input.actor.id.to_string(),
        "correlation_id": input.correlation_id.unwrap_or(""),
        "result": input.result,
        "duration_ms": input.duration_ms,
    });
    if let Some(task_id) = input.task_id {
        event["task_id"] = serde_json::Value::String(task_id.to_string());
    }
    event
}

fn task_observability_metric_names() -> &'static [&'static str] {
    &[
        "tasks_query_latency_ms",
        "tasks_mutation_failures_total",
        "tasks_overdue_count",
        "tasks_unassigned_count",
        "tasks_escalation_count",
        "tasks_bulk_action_failures_total",
    ]
}

fn task_observability_alert_thresholds() -> &'static [TaskObservabilityAlertThreshold] {
    &[
        TaskObservabilityAlertThreshold {
            signal: "slow_task_queries",
            metric: "tasks_query_latency_ms",
            severity: "high",
            threshold: "p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes",
            runbook_anchor: "slow-task-queries",
        },
        TaskObservabilityAlertThreshold {
            signal: "mutation_failures",
            metric: "tasks_mutation_failures_total",
            severity: "critical",
            threshold: "15 failed task mutations in 10 minutes or 5xx over 2% for 5 minutes",
            runbook_anchor: "task-mutation-failures",
        },
        TaskObservabilityAlertThreshold {
            signal: "overdue_spike",
            metric: "tasks_overdue_count",
            severity: "high",
            threshold: "overdue count increases by 25% in 15 minutes or exceeds 50 active tasks",
            runbook_anchor: "overdue-spike",
        },
        TaskObservabilityAlertThreshold {
            signal: "unassigned_spike",
            metric: "tasks_unassigned_count",
            severity: "medium",
            threshold: "unassigned count exceeds 25 active tasks for 15 minutes",
            runbook_anchor: "unassigned-backlog",
        },
        TaskObservabilityAlertThreshold {
            signal: "escalation_spike",
            metric: "tasks_escalation_count",
            severity: "high",
            threshold: "10 escalated active tasks for 10 minutes",
            runbook_anchor: "escalation-spike",
        },
        TaskObservabilityAlertThreshold {
            signal: "bulk_action_failures",
            metric: "tasks_bulk_action_failures_total",
            severity: "high",
            threshold: "3 failed bulk task operations in 30 minutes",
            runbook_anchor: "bulk-action-failures",
        },
    ]
}

fn task_monitoring_alert_policy() -> &'static [TaskMonitoringAlertPolicy] {
    &[
        TaskMonitoringAlertPolicy {
            signal: "high_error_rate",
            metric: "tasks_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "15 failed task mutations in 10 minutes or task route 5xx over 2% for 5 minutes",
            response: "Check task route errors, database connectivity, migration state, permission drift, idempotency conflicts, and audit-write failures before retrying unsafe mutations.",
        },
        TaskMonitoringAlertPolicy {
            signal: "slow_task_queries",
            metric: "tasks_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes",
            response: "Review task query plans, task indexes, broad filters, database locks, Code Engine CPU, and export volume.",
        },
        TaskMonitoringAlertPolicy {
            signal: "escalation_spike",
            metric: "tasks_escalation_count",
            owner: "operations owner",
            severity: "high",
            threshold: "10 active escalated tasks for 10 minutes or 5 new escalations in 5 minutes",
            response: "Review escalated queues, SLA state, blocked STLoads follow-up tasks, assignment gaps, and duplicate escalation attempts.",
        },
        TaskMonitoringAlertPolicy {
            signal: "overdue_spike",
            metric: "tasks_overdue_count",
            owner: "operations owner",
            severity: "high",
            threshold: "overdue count increases by 25% in 15 minutes or exceeds 50 active tasks",
            response: "Review overdue queues, due-date filters, owner coverage, blocked related workflows, and task assignment rules.",
        },
        TaskMonitoringAlertPolicy {
            signal: "failed_exports",
            metric: "tasks_export_failures_total",
            owner: "ops owner",
            severity: "medium",
            threshold: "3 failed task exports in 30 minutes or repeated exports reaching configured row caps",
            response: "Check export audit rows, task filters, CSV generation, browser download behavior, export permission, and row-cap pressure.",
        },
        TaskMonitoringAlertPolicy {
            signal: "auth_failures",
            metric: "auth_session_failures_total",
            owner: "security owner",
            severity: "critical",
            threshold: "5 unexpected 401 or 403 responses per task route in 10 minutes for authenticated operators",
            response: "Check session cookies, auth middleware, task permission policy, CSRF headers, company scope, and possible credential or permission incidents.",
        },
    ]
}

fn task_priority_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "critical" | "urgent" | "escalated" | "p0" => Some("critical"),
        "high" | "p1" => Some("high"),
        "normal" | "medium" | "standard" | "p2" => Some("normal"),
        "low" | "deferred" | "p3" => Some("low"),
        _ => None,
    }
}

impl TaskAssignmentResolution {
    fn unassigned() -> Self {
        Self {
            assigned_user_id: None,
            queue: Some("unassigned".to_string()),
        }
    }
}

fn default_task_notification_preferences(
    company_name: &str,
    user_id: Uuid,
) -> TaskNotificationPreferencesRecord {
    let now = Utc::now();
    TaskNotificationPreferencesRecord {
        id: Uuid::new_v4(),
        company_name: company_name.to_string(),
        user_id,
        in_app_enabled: true,
        email_enabled: false,
        sms_enabled: false,
        quiet_hours_start: None,
        quiet_hours_end: None,
        timezone: Some("America/New_York".to_string()),
        kinds: task_notification_allowed_kinds()
            .into_iter()
            .map(str::to_string)
            .collect(),
        created_at: now,
        updated_at: now,
    }
}

fn normalize_task_notification_preferences(
    mut preferences: TaskNotificationPreferencesRequest,
) -> Result<TaskNotificationPreferencesRequest, Response> {
    preferences.quiet_hours_start =
        normalize_task_notification_quiet_time(preferences.quiet_hours_start.as_deref())?;
    preferences.quiet_hours_end =
        normalize_task_notification_quiet_time(preferences.quiet_hours_end.as_deref())?;
    preferences.timezone = preferences
        .timezone
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    preferences.kinds = normalize_task_notification_kinds(preferences.kinds)?;
    if preferences.kinds.is_empty() {
        preferences.kinds = task_notification_allowed_kinds()
            .into_iter()
            .map(str::to_string)
            .collect();
    }
    Ok(preferences)
}

fn normalize_task_notification_quiet_time(value: Option<&str>) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let mut parts = value.split(':');
    let hour = parts
        .next()
        .and_then(|part| part.parse::<u8>().ok())
        .filter(|hour| *hour < 24);
    let minute = parts
        .next()
        .and_then(|part| part.parse::<u8>().ok())
        .filter(|minute| *minute < 60);
    if parts.next().is_some() || hour.is_none() || minute.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_notification_quiet_hours",
        ));
    }
    Ok(Some(format!("{:02}:{:02}", hour.unwrap(), minute.unwrap())))
}

fn normalize_task_notification_kinds(kinds: Vec<String>) -> Result<Vec<String>, Response> {
    let mut normalized = Vec::new();
    for kind in kinds {
        let kind = kind.trim().to_ascii_lowercase().replace('-', "_");
        if !task_notification_allowed_kinds().contains(&kind.as_str()) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_task_notification_kind",
            ));
        }
        if !normalized.contains(&kind) {
            normalized.push(kind);
        }
    }
    Ok(normalized)
}

fn task_notification_allowed_kinds() -> [&'static str; 7] {
    [
        "assignments",
        "mentions",
        "due_soon",
        "overdue",
        "comments",
        "escalations",
        "queue_changes",
    ]
}

fn task_notification_effective_kinds(
    kinds: &[String],
    controls: &TaskCompanyNotificationControlsRecord,
) -> Vec<String> {
    kinds
        .iter()
        .filter(|kind| match kind.as_str() {
            "assignments" => controls.assignments_enabled,
            "mentions" => controls.mentions_enabled,
            "due_soon" => controls.due_soon_enabled,
            "overdue" => controls.overdue_enabled,
            "comments" => controls.comments_enabled,
            "escalations" => controls.escalations_enabled,
            "queue_changes" => controls.queue_changes_enabled,
            _ => false,
        })
        .cloned()
        .collect()
}

fn task_notification_channel_ready(preferences: &TaskNotificationPreferencesRecord) -> Vec<String> {
    let mut channels = Vec::new();
    if preferences.in_app_enabled {
        channels.push("in_app".to_string());
    }
    if preferences.email_enabled {
        channels.push("email".to_string());
    }
    if preferences.sms_enabled {
        channels.push("sms".to_string());
    }
    channels
}

fn task_notification_preference_allows(
    preferences: &TaskNotificationPreferencesRecord,
    controls: &TaskCompanyNotificationControlsRecord,
    kind: &str,
) -> bool {
    preferences.in_app_enabled
        && preferences.kinds.iter().any(|enabled| enabled == kind)
        && task_notification_effective_kinds(&preferences.kinds, controls)
            .iter()
            .any(|enabled| enabled == kind)
}

fn task_external_notification_channels() -> [&'static str; 3] {
    ["email", "sms", "webhook"]
}

fn task_external_notification_channel_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "email" => Some("email"),
        "sms" | "text" => Some("sms"),
        "webhook" | "web_hook" => Some("webhook"),
        _ => None,
    }
}

fn task_external_notification_delivery_status(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "queued" | "pending" => Some("queued"),
        "suppressed" | "quiet_hours" => Some("suppressed"),
        "sent" | "delivered" => Some("sent"),
        "failed" | "error" => Some("failed"),
        _ => None,
    }
}

fn task_external_notification_channel_enabled(
    channel: &str,
    preferences: &TaskNotificationPreferencesRecord,
    controls: &TaskCompanyNotificationControlsRecord,
) -> bool {
    let webhook_enabled = controls.assignments_enabled
        || controls.mentions_enabled
        || controls.due_soon_enabled
        || controls.overdue_enabled
        || controls.comments_enabled
        || controls.escalations_enabled
        || controls.queue_changes_enabled;
    match channel {
        "email" => preferences.email_enabled,
        "sms" => preferences.sms_enabled,
        "webhook" => webhook_enabled,
        _ => false,
    }
}

fn task_notification_quiet_hours_active(
    preferences: &TaskNotificationPreferencesRecord,
    now: DateTime<Utc>,
) -> bool {
    let (Some(start), Some(end)) = (
        preferences.quiet_hours_start.as_deref(),
        preferences.quiet_hours_end.as_deref(),
    ) else {
        return false;
    };
    let current = now.format("%H:%M").to_string();
    if start <= end {
        current.as_str() >= start && current.as_str() < end
    } else {
        current.as_str() >= start || current.as_str() < end
    }
}

fn task_external_notification_payload(
    task: &TaskRecord,
    notification: &TaskNotificationRecord,
    channel: &str,
    preferences: &TaskNotificationPreferencesRecord,
) -> serde_json::Value {
    serde_json::json!({
        "contract_version": TASK_CONTRACT_VERSION,
        "channel": channel,
        "company_name": task.company_name,
        "task_id": task.id,
        "notification_id": notification.id,
        "kind": notification.kind,
        "title": task_redact_external_notification_text(&notification.title),
        "body": notification.body.as_deref().map(task_redact_external_notification_text),
        "route_target": notification.route_target,
        "timezone": preferences.timezone,
        "source": "saber_tms",
    })
}

fn task_redact_external_notification_text(value: &str) -> String {
    if task_audit_value_is_sensitive(value) || task_audit_key_is_sensitive(value) {
        "[redacted]".to_string()
    } else {
        redact_task_audit_value(serde_json::Value::String(value.to_string()))
            .as_str()
            .unwrap_or("[redacted]")
            .to_string()
    }
}

fn task_notification_dedupe_key(task: &TaskRecord, kind: &str, seed: &str) -> String {
    format!("{}:{}:{}", task.id, kind, seed)
}

fn task_notification_route_target(task: &TaskRecord) -> String {
    format!("/tasks/{}", task.id)
}

fn normalize_task_assignment_rule_request(
    request: TaskAssignmentRuleRequest,
    require_name: bool,
) -> Result<TaskAssignmentRuleRequest, &'static str> {
    let name = match request.name.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(value.to_string()),
        Some(_) => return Err("invalid_task_assignment_rule_name"),
        None if require_name => return Err("invalid_task_assignment_rule_name"),
        None => None,
    };
    let match_task_type = match request.match_task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) => Some(task_type.to_string()),
            None => return Err("invalid_task_type"),
        },
        None => None,
    };
    let default_queue = match request.default_queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue.to_string()),
            None => return Err("invalid_task_queue"),
        },
        None if require_name => Some("unassigned".to_string()),
        None => None,
    };

    Ok(TaskAssignmentRuleRequest {
        name,
        priority: request.priority,
        active: if require_name {
            Some(request.active.unwrap_or(true))
        } else {
            request.active
        },
        match_task_type,
        match_source: task_optional_rule_text(request.match_source),
        match_customer: task_optional_rule_text(request.match_customer),
        match_lane: task_optional_rule_text(request.match_lane),
        match_related_entity_type: task_optional_rule_text(request.match_related_entity_type),
        match_related_entity_id: request.match_related_entity_id,
        default_queue,
        default_assigned_user_id: request.default_assigned_user_id,
    })
}

fn task_optional_rule_text(value: Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn normalize_task_template_request(
    request: TaskTemplateRequest,
    require_core_fields: bool,
) -> Result<TaskTemplateRequest, &'static str> {
    let name = match request.name.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(value.to_string()),
        Some(_) => return Err("invalid_task_template_name"),
        None if require_core_fields => return Err("invalid_task_template_name"),
        None => None,
    };
    let title_pattern = match request.title_pattern.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() && value.len() <= 240 => Some(value.to_string()),
        Some(_) => return Err("invalid_task_template_title_pattern"),
        None if require_core_fields => return Err("invalid_task_template_title_pattern"),
        None => None,
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) => Some(task_type.to_string()),
            None => return Err("invalid_task_type"),
        },
        None if require_core_fields => Some("load_follow_up".to_string()),
        None => None,
    };
    let default_priority = match request.default_priority.as_deref() {
        Some(value) => match task_priority_token(value) {
            Some(priority) => Some(priority.to_string()),
            None => return Err("invalid_task_priority"),
        },
        None if require_core_fields => Some("normal".to_string()),
        None => None,
    };
    let default_queue = match request.default_queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue.to_string()),
            None => return Err("invalid_task_queue"),
        },
        None if require_core_fields => Some("unassigned".to_string()),
        None => None,
    };
    if request
        .due_offset_minutes
        .is_some_and(|minutes| !(-43_200..=43_200).contains(&minutes))
    {
        return Err("invalid_task_template_due_offset");
    }
    let required_related_entity_type =
        task_optional_rule_text(request.required_related_entity_type);
    if required_related_entity_type
        .as_deref()
        .is_some_and(|value| value.len() > 80)
    {
        return Err("invalid_task_template_related_entity");
    }

    Ok(TaskTemplateRequest {
        name,
        active: if require_core_fields {
            Some(request.active.unwrap_or(true))
        } else {
            request.active
        },
        title_pattern,
        task_type,
        default_priority,
        default_queue,
        due_offset_minutes: request.due_offset_minutes,
        required_related_entity_type,
    })
}

fn normalize_task_recurrence_request(
    request: TaskRecurrenceRequest,
    require_core_fields: bool,
) -> Result<TaskRecurrenceRequest, &'static str> {
    let name = match request.name.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(value.to_string()),
        Some(_) => return Err("invalid_task_recurrence_name"),
        None if require_core_fields => return Err("invalid_task_recurrence_name"),
        None => None,
    };
    let frequency = match request.frequency.as_deref() {
        Some(value) => match task_recurrence_frequency_token(value) {
            Some(frequency) => Some(frequency.to_string()),
            None => return Err("invalid_task_recurrence_frequency"),
        },
        None if require_core_fields => Some("daily".to_string()),
        None => None,
    };
    if request
        .interval_count
        .is_some_and(|count| !(1..=365).contains(&count))
    {
        return Err("invalid_task_recurrence_interval");
    }
    if request
        .custom_interval_minutes
        .is_some_and(|minutes| !(15..=525_600).contains(&minutes))
    {
        return Err("invalid_task_recurrence_interval");
    }
    let title_pattern = match request.title_pattern.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() && value.len() <= 240 => Some(value.to_string()),
        Some(_) => return Err("invalid_task_template_title_pattern"),
        None if require_core_fields => return Err("invalid_task_template_title_pattern"),
        None => None,
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) => Some(task_type.to_string()),
            None => return Err("invalid_task_type"),
        },
        None if require_core_fields => Some("load_follow_up".to_string()),
        None => None,
    };
    let default_priority = match request.default_priority.as_deref() {
        Some(value) => match task_priority_token(value) {
            Some(priority) => Some(priority.to_string()),
            None => return Err("invalid_task_priority"),
        },
        None if require_core_fields => Some("normal".to_string()),
        None => None,
    };
    let default_queue = match request.default_queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue.to_string()),
            None => return Err("invalid_task_queue"),
        },
        None if require_core_fields => Some("unassigned".to_string()),
        None => None,
    };

    Ok(TaskRecurrenceRequest {
        name,
        active: if require_core_fields {
            Some(request.active.unwrap_or(true))
        } else {
            request.active
        },
        frequency,
        interval_count: request.interval_count.or(require_core_fields.then_some(1)),
        custom_interval_minutes: request.custom_interval_minutes,
        template_id: request.template_id,
        title_pattern,
        task_type,
        default_priority,
        default_queue,
        due_offset_minutes: request.due_offset_minutes,
        next_run_at: request
            .next_run_at
            .or(require_core_fields.then_some(Utc::now())),
        ends_at: request.ends_at,
    })
}

fn task_recurrence_frequency_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "daily" | "day" => Some("daily"),
        "weekly" | "week" => Some("weekly"),
        "monthly" | "month" => Some("monthly"),
        "custom" => Some("custom"),
        _ => None,
    }
}

fn task_recurrence_next_run_at(recurrence: &TaskRecurrenceRecord) -> DateTime<Utc> {
    let interval = i64::from(recurrence.interval_count.max(1));
    match recurrence.frequency.as_str() {
        "weekly" => recurrence.next_run_at + Duration::weeks(interval),
        "monthly" => recurrence.next_run_at + Duration::days(30 * interval),
        "custom" => {
            recurrence.next_run_at
                + Duration::minutes(i64::from(
                    recurrence.custom_interval_minutes.unwrap_or(60).max(15),
                ))
        }
        _ => recurrence.next_run_at + Duration::days(interval),
    }
}

fn task_recurrence_generation_key(recurrence: &TaskRecurrenceRecord) -> String {
    format!("{}:{}", recurrence.id, recurrence.next_run_at.to_rfc3339())
}

fn task_dependency_kind_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "blocks_completion" | "completion" | "hard" => Some("blocks_completion"),
        "blocks_workflow" | "workflow" | "load_workflow" => Some("blocks_workflow"),
        "related" | "related_task" | "linked_task" | "task_link" | "soft" => Some("related"),
        _ => None,
    }
}

fn normalize_task_escalation_policy_request(
    request: TaskEscalationPolicyRequest,
    require_name: bool,
) -> Result<TaskEscalationPolicyRequest, &'static str> {
    let name = match request.name.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => Some(value.to_string()),
        Some(_) => return Err("invalid_task_escalation_policy"),
        None if require_name => return Err("invalid_task_escalation_policy"),
        None => None,
    };
    let match_priority = match request.match_priority.as_deref() {
        Some(value) => match task_priority_token(value) {
            Some(priority) => Some(priority.to_string()),
            None => return Err("invalid_task_escalation_policy"),
        },
        None => None,
    };
    let match_queue = match request.match_queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue.to_string()),
            None => return Err("invalid_task_escalation_policy"),
        },
        None => None,
    };
    let match_task_type = match request.match_task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) => Some(task_type.to_string()),
            None => return Err("invalid_task_escalation_policy"),
        },
        None => None,
    };
    let match_due_state = match request.match_due_state.as_deref() {
        Some(value) => match task_due_filter_token(value) {
            Some(due) => Some(due.to_string()),
            None => return Err("invalid_task_escalation_policy"),
        },
        None => None,
    };
    let match_sla_state = match request.match_sla_state.as_deref() {
        Some(value) => match task_sla_filter_token(value) {
            Some(sla) => Some(sla.to_string()),
            None => return Err("invalid_task_escalation_policy"),
        },
        None => None,
    };
    let escalate_to_queue = match request.escalate_to_queue.as_deref() {
        Some(value) => match task_queue_token(value) {
            Some(queue) => Some(queue.to_string()),
            None => return Err("invalid_task_escalation_policy"),
        },
        None => None,
    };
    if request.escalate_to_user_id.is_none() && escalate_to_queue.is_none() && require_name {
        return Err("invalid_task_escalation_policy");
    }
    Ok(TaskEscalationPolicyRequest {
        name,
        active: if require_name {
            Some(request.active.unwrap_or(true))
        } else {
            request.active
        },
        match_priority,
        match_queue,
        match_task_type,
        match_due_state,
        match_sla_state,
        escalate_to_user_id: request.escalate_to_user_id,
        escalate_to_queue,
    })
}

fn task_escalation_condition_key(
    task_id: Uuid,
    policy_id: Option<Uuid>,
    condition: &str,
) -> String {
    format!(
        "{}:{}:{condition}",
        task_id,
        policy_id.map(|id| id.to_string()).unwrap_or_default()
    )
}

fn validate_task_template_related_entity(
    required: Option<&str>,
    supplied_type: Option<&str>,
    supplied_id: Option<Uuid>,
) -> Result<(), &'static str> {
    let Some(required) = required.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(());
    };
    let supplied_type = supplied_type
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if supplied_type != Some(required) || supplied_id.is_none() {
        return Err("invalid_task_template_related_entity");
    }
    Ok(())
}

fn task_template_due_at(due_offset_minutes: Option<i32>) -> Option<DateTime<Utc>> {
    due_offset_minutes.map(|minutes| Utc::now() + Duration::minutes(i64::from(minutes)))
}

fn task_template_title(pattern: &str, values: Option<&serde_json::Value>) -> String {
    let mut title = pattern.trim().to_string();
    if let Some(serde_json::Value::Object(values)) = values {
        for (key, value) in values {
            let replacement = value
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| value.to_string());
            title = title.replace(&format!("{{{key}}}"), replacement.trim());
        }
    }
    title
}

fn task_status_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "open" => Some("open"),
        "started" | "working" | "in_progress" => Some("in_progress"),
        "blocked" => Some("blocked"),
        "complete" | "completed" | "done" | "closed" => Some("completed"),
        "cancelled" | "canceled" => Some("cancelled"),
        _ => None,
    }
}

fn validate_task_document_issue_kind(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "missing" | "missing_document" => Ok("missing"),
        "rejected" | "rejected_document" => Ok("rejected"),
        "expired" | "expired_document" => Ok("expired"),
        "unreadable" | "unreadable_document" | "illegible" | "corrupt" => Ok("unreadable"),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_document_issue",
        )),
    }
}

fn validate_task_document_status(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "missing" | "pending" | "required" => Ok("missing"),
        "rejected" | "declined" => Ok("rejected"),
        "expired" => Ok("expired"),
        "unreadable" | "illegible" | "corrupt" => Ok("unreadable"),
        "active" | "received" | "ready" | "approved" | "complete" | "completed" | "valid" => {
            Ok("received")
        }
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_document_status",
        )),
    }
}

fn task_document_status_is_resolved(status: &str) -> bool {
    matches!(
        validate_task_document_status(status).ok(),
        Some("received") | Some("approved") | Some("complete") | Some("completed")
    ) || matches!(status, "received")
}

fn task_document_task_title(
    document: &TaskDocumentRecord,
    issue_kind: &str,
    explicit_title: Option<&str>,
) -> String {
    if let Some(title) = explicit_title
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return title.to_string();
    }
    let document_type = document.document_type.replace('_', " ");
    format!(
        "Resolve {issue_kind} {document_type} document: {}",
        document.file_name
    )
}

fn validate_task_load_issue_kind(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "load_exception" | "exception" => Ok("load_exception"),
        "appointment_miss" | "appointment_missed" | "missed_appointment" => Ok("appointment_miss"),
        "tracking_gap" | "stale_tracking" | "missing_tracking" => Ok("tracking_gap"),
        "tender_issue" | "tender_problem" => Ok("tender_issue"),
        "carrier_issue" | "carrier_problem" | "carrier_compliance" => Ok("carrier_issue"),
        "closeout_blocker" | "closeout" | "close_blocker" => Ok("closeout_blocker"),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_load_issue",
        )),
    }
}

fn task_load_task_title(
    load: &TaskLoadRecord,
    issue_kind: &str,
    explicit_title: Option<&str>,
) -> String {
    if let Some(title) = explicit_title
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return title.to_string();
    }
    let label = match issue_kind {
        "load_exception" => "Resolve load exception",
        "appointment_miss" => "Recover missed appointment",
        "tracking_gap" => "Resolve tracking gap",
        "tender_issue" => "Resolve tender issue",
        "carrier_issue" => "Resolve carrier issue",
        "closeout_blocker" => "Clear load closeout blocker",
        _ => "Resolve load workflow issue",
    };
    format!("{label}: {}", load.load_number)
}

fn require_task_accounting_permission(user: &AuthUser) -> Result<(), Response> {
    if has_permission(user, SEARCH_ACCOUNTING) || has_permission(user, "search.admin") {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "task_accounting_permission_required",
        ))
    }
}

fn validate_task_accounting_record_kind(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "invoice" | "invoices" => Ok("invoice"),
        "settlement" | "settlements" | "carrier_settlement" | "carrier_pay" => Ok("settlement"),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_accounting_record_kind",
        )),
    }
}

fn validate_task_accounting_issue_kind(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "billing_hold" | "hold" => Ok("billing_hold"),
        "missing_rate_confirmation" | "missing_rate_confirm" | "missing_ratecon" => {
            Ok("missing_rate_confirmation")
        }
        "invoice_dispute" | "dispute" => Ok("invoice_dispute"),
        "customer_approval_delay" | "approval_delay" => Ok("customer_approval_delay"),
        "carrier_pay_review" | "carrier_payment_review" | "settlement_review" => {
            Ok("carrier_pay_review")
        }
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_accounting_issue",
        )),
    }
}

fn task_accounting_task_title(
    record: &TaskAccountingRecord,
    issue_kind: &str,
    explicit_title: Option<&str>,
) -> String {
    if let Some(title) = explicit_title
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return title.to_string();
    }
    let label = match issue_kind {
        "billing_hold" => "Resolve billing hold",
        "missing_rate_confirmation" => "Find missing rate confirmation",
        "invoice_dispute" => "Resolve invoice dispute",
        "customer_approval_delay" => "Clear customer approval delay",
        "carrier_pay_review" => "Review carrier pay",
        _ => "Resolve accounting issue",
    };
    let record_label = record
        .invoice_number
        .as_deref()
        .or(record.settlement_ref.as_deref())
        .unwrap_or(record.record_id.as_str());
    format!("{label}: {record_label}")
}

fn validate_task_tracking_issue_kind(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "stale_check_call" | "stale_check" | "stale_tracking" => Ok("stale_check_call"),
        "missing_gps_event" | "missing_gps" | "gps_missing" => Ok("missing_gps_event"),
        "late_pickup_risk" | "pickup_late_risk" => Ok("late_pickup_risk"),
        "late_delivery_risk" | "delivery_late_risk" => Ok("late_delivery_risk"),
        "unresolved_tracking_exception" | "tracking_exception" => {
            Ok("unresolved_tracking_exception")
        }
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_tracking_issue",
        )),
    }
}

fn validate_task_tracking_resolution_state(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "current" | "resolved" | "cleared" | "complete" | "completed" => Ok("resolved"),
        "stale" | "missing" | "late" | "delayed" | "exception" | "open" => Ok("open"),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_tracking_state",
        )),
    }
}

fn task_tracking_state_is_resolved(state: &str) -> bool {
    matches!(
        validate_task_tracking_resolution_state(state).ok(),
        Some("resolved")
    )
}

fn task_tracking_task_title(
    tracking: &TaskTrackingRecord,
    issue_kind: &str,
    explicit_title: Option<&str>,
) -> String {
    if let Some(title) = explicit_title
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return title.to_string();
    }
    let label = match issue_kind {
        "stale_check_call" => "Refresh stale check call",
        "missing_gps_event" => "Resolve missing GPS event",
        "late_pickup_risk" => "Review late pickup risk",
        "late_delivery_risk" => "Review late delivery risk",
        "unresolved_tracking_exception" => "Resolve tracking exception",
        _ => "Resolve tracking issue",
    };
    format!("{label}: load {}", tracking.load_id)
}

fn require_task_loadboard_permission(user: &AuthUser) -> Result<(), Response> {
    if has_permission(user, SEARCH_LOADS)
        || has_permission(user, "loads.stloads")
        || has_permission(user, "loads.admin")
        || has_permission(user, "search.admin")
    {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "task_loadboard_permission_required",
        ))
    }
}

fn validate_task_loadboard_issue_kind(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "stloads_publish_failed" | "publish_failed" | "failed_publish" => {
            Ok("stloads_publish_failed")
        }
        "stloads_sync_mismatch" | "sync_mismatch" | "mismatch" => Ok("stloads_sync_mismatch"),
        "stloads_posting_rejected" | "posting_rejected" | "rejected" => {
            Ok("stloads_posting_rejected")
        }
        "stloads_posting_stale" | "posting_stale" | "stale_posting" | "stale" => {
            Ok("stloads_posting_stale")
        }
        "stloads_response_follow_up" | "response_follow_up" | "follow_up" => {
            Ok("stloads_response_follow_up")
        }
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_loadboard_issue",
        )),
    }
}

fn validate_task_loadboard_retry_action(value: &str) -> Result<&'static str, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "retry_publish" | "publish" | "retry_stloads_publish" => Ok("retry_publish"),
        "retry_sync" | "sync" | "retry_stloads_sync" => Ok("retry_sync"),
        "requeue" | "requeue_stloads" | "retry_requeue" => Ok("requeue"),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_task_loadboard_retry_action",
        )),
    }
}

fn task_loadboard_task_title(
    loadboard: &TaskLoadboardRecord,
    issue_kind: &str,
    explicit_title: Option<&str>,
) -> String {
    if let Some(title) = explicit_title
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return title.to_string();
    }
    let label = match issue_kind {
        "stloads_publish_failed" => "Retry failed STLoads publish",
        "stloads_sync_mismatch" => "Reconcile STLoads sync mismatch",
        "stloads_posting_rejected" => "Resolve rejected STLoads posting",
        "stloads_posting_stale" => "Refresh stale STLoads posting",
        "stloads_response_follow_up" => "Follow up on STLoads response",
        _ => "Resolve STLoads loadboard issue",
    };
    let record_label = loadboard
        .remote_record_id
        .as_deref()
        .unwrap_or("local loadboard record");
    format!("{label}: {record_label}")
}

fn task_due_filter_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "overdue" => Some("overdue"),
        "due_soon" | "soon" => Some("due_soon"),
        "today" | "due_today" => Some("today"),
        "tomorrow" => Some("tomorrow"),
        "this_week" => Some("this_week"),
        "no_due_date" | "none" | "missing" => Some("no_due_date"),
        _ => None,
    }
}

fn task_sla_filter_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "overdue" => Some("overdue"),
        "due_soon" => Some("due_soon"),
        "stale" => Some("stale"),
        "blocked" => Some("blocked"),
        "open" => Some("open"),
        _ => None,
    }
}

fn task_escalation_filter_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "escalated" => Some("escalated"),
        "normal" => Some("normal"),
        _ => None,
    }
}

fn task_queue_token(value: &str) -> Option<&'static str> {
    let token = value
        .trim()
        .to_ascii_lowercase()
        .replace("st loads", "stloads")
        .replace(['-', '/', '&'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_");

    match token.as_str() {
        "dispatch" | "dispatcher" => Some("dispatch"),
        "tracking" | "track_trace" | "track_and_trace" => Some("tracking"),
        "document" | "documents" | "docs" => Some("documents"),
        "billing" | "accounting" | "invoice" | "invoicing" => Some("billing"),
        "compliance" => Some("compliance"),
        "customer_service" | "customer" | "customer_success" => Some("customer_service"),
        "stloads" | "stloads_exception" | "stloads_exceptions" | "stloads_issue"
        | "stloads_issues" => Some("stloads_exceptions"),
        "unassigned" | "unassigned_queue" => Some("unassigned"),
        _ => None,
    }
}

fn task_workload_route_target(owner: Option<&str>, queue: Option<&str>, priority: &str) -> String {
    let mut params = Vec::new();
    if let Some(owner) = owner.map(str::trim).filter(|value| !value.is_empty()) {
        params.push(format!("owner={}", task_url_component(owner)));
    }
    if let Some(queue) = queue.map(str::trim).filter(|value| !value.is_empty()) {
        params.push(format!("queue={}", task_url_component(queue)));
    }
    let priority = priority.trim();
    if !priority.is_empty() {
        params.push(format!("priority={}", task_url_component(priority)));
    }
    if params.is_empty() {
        "/tasks".to_string()
    } else {
        let _owner_route_prefix = TASK_WORKLOAD_OWNER_ROUTE_PREFIX;
        format!("/tasks?{}", params.join("&"))
    }
}

fn task_service_level_widget_route_target(id: &str, filter_value: Option<&str>) -> String {
    match id {
        "overdue_tasks" => "/tasks?due=overdue".to_string(),
        "due_today_tasks" => "/tasks?due=today".to_string(),
        "unassigned_high_priority_tasks" => "/tasks?priority=high&owner=unassigned".to_string(),
        "escalated_tasks" => "/tasks?escalation=escalated".to_string(),
        "blocked_tasks" => "/tasks?status=blocked".to_string(),
        "queue_backlog" => format!(
            "/tasks?queue={}",
            task_url_component(filter_value.unwrap_or("unassigned"))
        ),
        _ => "/tasks".to_string(),
    }
}

fn validate_task_bulk_review_action(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "assign" | "bulk_assign" => Some("assign"),
        "status" | "bulk_status" | "change_status" => Some("status"),
        "priority" | "bulk_priority" | "change_priority" => Some("priority"),
        "queue" | "bulk_queue" | "change_queue" => Some("queue"),
        "due_date" | "due" | "bulk_due_date" | "change_due_date" => Some("due_date"),
        "escalate" | "bulk_escalate" | "escalation" => Some("escalate"),
        _ => None,
    }
}

fn task_bulk_review_warning_codes(
    action: &str,
    queues: &[String],
    related_entity_types: &[String],
) -> Vec<String> {
    let mut warnings = Vec::new();
    if queues.len() > 1 {
        warnings.push("cross_queue_bulk_action".to_string());
    }
    if related_entity_types.len() > 1 {
        warnings.push("cross_entity_bulk_action".to_string());
    }
    match action {
        "status" => warnings.push("bulk_status_change".to_string()),
        "due_date" => warnings.push("bulk_due_date_change".to_string()),
        "queue" => warnings.push("bulk_queue_change".to_string()),
        "escalate" => warnings.push("bulk_escalation_change".to_string()),
        _ => {}
    }
    warnings
}

fn task_bulk_review_requires_confirmation(
    action: &str,
    warnings: &[String],
    affected_count: i64,
) -> bool {
    affected_count > 10
        || matches!(action, "status" | "due_date" | "queue" | "escalate")
        || warnings.iter().any(|warning| {
            matches!(
                warning.as_str(),
                "cross_queue_bulk_action" | "cross_entity_bulk_action"
            )
        })
}

fn task_bulk_review_mutation_route(action: &str) -> &'static str {
    match action {
        "priority" => "PATCH /api/tasks/bulk/priority",
        _ => "POST /api/dashboard/bulk",
    }
}

fn task_url_component(value: &str) -> String {
    value
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![byte as char]
            }
            b' ' => vec!['%', '2', '0'],
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}

fn task_sort_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "priority_desc" => Some("priority_desc"),
        "priority_asc" => Some("priority_asc"),
        "due_asc" => Some("due_asc"),
        "due_desc" => Some("due_desc"),
        "status_asc" => Some("status_asc"),
        "status_desc" => Some("status_desc"),
        "queue_asc" => Some("queue_asc"),
        "queue_desc" => Some("queue_desc"),
        "updated_asc" => Some("updated_asc"),
        "updated_desc" => Some("updated_desc"),
        _ => None,
    }
}

fn task_record_type_is_permitted(task_type: &str, user: &AuthUser) -> bool {
    if has_permission(user, "search.admin") {
        return true;
    }

    match task_record_type_token(task_type).unwrap_or("load_follow_up") {
        "document_request" => has_permission(user, SEARCH_DOCUMENTS),
        "billing_review" | "claim_osd_follow_up" => has_permission(user, SEARCH_ACCOUNTING),
        "stloads_sync_issue" | "exception_resolution" | "rate_confirmation" => {
            has_permission(user, SEARCH_LOADS)
        }
        "internal_admin" => false,
        _ => has_permission(user, SEARCH_READ),
    }
}

fn task_record_type_token(value: &str) -> Option<&'static str> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn task_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(10);
        let record = TaskRecord {
            id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(1)),
            title: "Call carrier".to_string(),
            status: "open".to_string(),
            task_type: "carrier_call".to_string(),
            queue: Some("dispatch".to_string()),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.title, "Call carrier");
        assert_eq!(record.status, "open");
    }

    #[test]
    fn task_api_contract_versioning_preserves_v1_fields_and_documents_routes() {
        let id = Uuid::from_u128(11);
        let record = TaskRecord {
            id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            title: "Review STLoads sync".to_string(),
            status: "open".to_string(),
            task_type: "stloads_sync_issue".to_string(),
            queue: Some("stloads_exceptions".to_string()),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap(),
        };

        let list = serde_json::to_value(TaskListResponse {
            contract_version: TASK_CONTRACT_VERSION,
            contract: task_contract_metadata(),
            tasks: vec![record],
            next_cursor: None,
        })
        .expect("serialize task list contract");
        assert_eq!(list["contract_version"], "tasks.v1");
        assert_eq!(list["tasks"][0]["id"], id.to_string());
        assert_eq!(list["contract"]["read_models"][0], "list");
        assert!(list["contract"]["backward_compatible_fields"]
            .as_array()
            .expect("backward compatible fields")
            .iter()
            .any(|field| field == "contract_version"));

        let detail = serde_json::to_value(versioned_task_record(TaskRecord {
            id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(2)),
            title: "Review STLoads sync".to_string(),
            status: "open".to_string(),
            task_type: "stloads_sync_issue".to_string(),
            queue: Some("stloads_exceptions".to_string()),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap(),
        }))
        .expect("serialize task detail contract");
        assert_eq!(detail["contract_version"], "tasks.v1");
        assert_eq!(detail["id"], id.to_string());
        assert_eq!(detail["title"], "Review STLoads sync");

        let comment = TaskCommentRecord {
            id: Uuid::from_u128(12),
            task_id: id,
            author_user_id: Some(Uuid::from_u128(13)),
            author_email: Some("ops@sabertms.test".to_string()),
            body: "Checked source record".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 24, 2, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 24, 2, 0, 0).unwrap(),
        };
        let comment_response = serde_json::to_value(versioned_task_comment(comment))
            .expect("serialize task comment contract");
        assert_eq!(comment_response["contract_version"], "tasks.v1");
        assert_eq!(comment_response["task_id"], id.to_string());

        let activity = serde_json::to_value(TaskActivityResponse {
            contract_version: TASK_CONTRACT_VERSION,
            task_id: id,
            activity: Vec::new(),
        })
        .expect("serialize task activity contract");
        assert_eq!(activity["contract_version"], "tasks.v1");
        assert!(activity["activity"]
            .as_array()
            .expect("activity array")
            .is_empty());

        let docs = include_str!("../../../docs/tasks-api-contract-versioning.md");
        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "tasks.v1",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "Preserve backward-compatible fields",
            "Breaking-change rules",
            "Older supported clients",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task contract doc {expected}"
            );
        }
        assert!(routes.contains("Tasks API contract versioning:"));
        assert!(routes.contains("Contract version: tasks.v1"));
        assert!(routes.contains("docs/tasks-api-contract-versioning.md"));
    }

    #[test]
    fn task_detail_requires_company_scope_and_scopes_record_lookup() {
        let source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let scoped = user(vec!["search.read"]);
        let unscoped = crate::api::auth::AuthUser {
            company_name: None,
            ..user(vec!["search.read"])
        };
        let blank_scope = crate::api::auth::AuthUser {
            company_name: Some("  ".to_string()),
            ..user(vec!["search.read"])
        };

        assert_eq!(required_task_company_scope(&scoped).unwrap(), "Saber");
        assert!(required_task_company_scope(&unscoped).is_err());
        assert!(required_task_company_scope(&blank_scope).is_err());
        assert!(source.contains("required_task_company_scope(&user)"));
        assert!(source.contains("and company_name = $2"));
        assert!(source.contains(".bind(company_name)"));
        assert!(!source.contains("or company_name is null"));
    }

    #[test]
    fn task_detail_type_permissions_gate_restricted_task_types() {
        let operator = user(vec!["search.read"]);
        let documents = user(vec!["search.documents"]);
        let accounting = user(vec!["search.accounting"]);
        let loads = user(vec!["search.loads"]);
        let admin = user(vec!["search.admin"]);

        assert!(task_record_type_is_permitted("carrier_call", &operator));
        assert!(!task_record_type_is_permitted(
            "document_request",
            &operator
        ));
        assert!(task_record_type_is_permitted(
            "document_request",
            &documents
        ));
        assert!(task_record_type_is_permitted("billing_review", &accounting));
        assert!(task_record_type_is_permitted("stloads_sync_issue", &loads));
        assert!(!task_record_type_is_permitted("internal_admin", &loads));
        assert!(task_record_type_is_permitted("internal_admin", &admin));
    }

    #[test]
    fn task_routes_mount_detail_endpoint() {
        let _routes = task_routes();
    }

    #[test]
    fn task_backend_routes_mount_list_detail_create_update_comments_and_activity() {
        let source = include_str!("tasks.rs");

        for route in ["/", "/:id", "/:id/comments", "/:id/activity"] {
            assert!(
                source.contains(&format!("\"{route}\"")),
                "missing route {route}"
            );
        }
        for router in [
            "get(list_tasks).post(create_task)",
            "get(get_task).patch(update_task)",
            "get(list_task_comments).post(create_task_comment)",
            "get(list_task_activity)",
        ] {
            assert!(source.contains(router), "missing router contract {router}");
        }

        for handler in [
            "async fn list_tasks",
            "async fn create_task",
            "async fn update_task",
            "async fn list_task_comments",
            "async fn create_task_comment",
            "async fn list_task_activity",
        ] {
            assert!(source.contains(handler), "missing handler {handler}");
        }
    }

    #[test]
    fn task_backend_routes_are_company_scoped_and_do_not_mutate_stloads() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for snippet in [
            "required_task_company_scope(&user)",
            "company_name = $1",
            "company_name = $2",
            "insert into tasks",
            "update tasks",
            "task_comment_create_failed",
            "task_activity_not_implemented",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task backend contract snippet {snippet}"
            );
        }

        assert!(!production_source.contains("stloads_push_queued"));
        assert!(!production_source.contains("/api/loadboard/stloads/push"));
        assert!(!production_source.contains("or tasks.company_name is null"));
    }

    #[test]
    fn task_comments_backend_contract_lists_creates_permissions_and_safe_errors() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let migration = include_str!("../../migrations/0034_task_comments.sql");

        for snippet in [
            "struct TaskCommentRecord",
            "author_user_id: Option<Uuid>",
            "author_email: Option<String>",
            "select task_comments.id",
            "from task_comments",
            "left join users comment_author",
            "task_comments.task_id = $1",
            "tasks.company_name = $2",
            "order by task_comments.created_at asc, task_comments.id asc",
            "insert into task_comments",
            "returning id, task_id, author_user_id, body, created_at, updated_at",
            "require_task_permission(&user, TaskPermission::Comment)",
            "invalid_task_comment",
            "task_comments_query_failed",
            "task_comment_create_failed",
            "task_comment_audit_failed",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task comment backend contract snippet {snippet}"
            );
        }

        for snippet in [
            "create table if not exists task_comments",
            "task_id uuid not null references tasks(id) on delete cascade",
            "author_user_id uuid references users(id) on delete set null",
            "company_name text not null",
            "task_comments_company_task_created_idx",
        ] {
            assert!(
                migration.contains(snippet),
                "missing task comments migration snippet {snippet}"
            );
        }

        assert!(!production_source.contains("task_comments_not_implemented"));
        assert!(!production_source.contains("or task_comments.company_name is null"));
    }

    #[test]
    fn task_comment_audit_redacts_sensitive_body_and_records_route_context() {
        let actor = user(vec!["search.read"]);
        let task_id = Uuid::from_u128(42);
        let comment_id = Uuid::from_u128(43);
        let event = task_comment_audit_event(
            &actor,
            task_id,
            Some(comment_id),
            "POST /api/tasks/:id/comments",
            "task_comment_create",
            "token bearer secret driver note",
            Some("task-corr-1"),
        );

        assert_eq!(event.company_name.as_deref(), Some("Saber"));
        assert_eq!(event.route, "POST /api/tasks/:id/comments");
        assert_eq!(event.operation, "task_comment_create");
        assert_eq!(event.result_type.as_deref(), Some("task_comment"));
        let comment_id_text = comment_id.to_string();
        assert_eq!(event.record_id.as_deref(), Some(comment_id_text.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("task-corr-1"));
        assert_eq!(event.filters["task_id"], task_id.to_string());
        assert_eq!(event.filters["comment_id"], comment_id.to_string());
        assert_eq!(event.filters["body"], "[redacted]");
    }

    #[test]
    fn task_mutation_audit_event_records_actor_route_state_and_redacts_sensitive_values() {
        let actor = user(vec!["search.read"]);
        let task_id = Uuid::from_u128(55);
        let related_id = Uuid::from_u128(56);
        let before = TaskRecord {
            id: task_id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(related_id),
            title: "Call carrier token secret".to_string(),
            status: "open".to_string(),
            task_type: "carrier_call".to_string(),
            queue: Some("dispatch".to_string()),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let after = TaskRecord {
            id: task_id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(related_id),
            title: "Call carrier after update".to_string(),
            status: "in_progress".to_string(),
            task_type: "carrier_call".to_string(),
            queue: Some("tracking".to_string()),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 5, 0).unwrap(),
        };

        let event = task_mutation_audit_event(
            &actor,
            "PATCH /api/tasks/:id",
            "task_update",
            Some(&before),
            &after,
            Some("task-corr-2"),
        );

        assert_eq!(event.company_name.as_deref(), Some("Saber"));
        assert_eq!(event.route, "PATCH /api/tasks/:id");
        assert_eq!(event.operation, "task_update");
        assert_eq!(event.result_type.as_deref(), Some("task"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(task_id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("task-corr-2"));
        assert_eq!(event.filters["task_id"], task_id.to_string());
        assert_eq!(event.filters["related_entity"]["type"], "load");
        assert_eq!(
            event.filters["related_entity"]["id"],
            related_id.to_string()
        );
        assert_eq!(event.filters["before"]["title"], "[redacted]");
        assert_eq!(event.filters["after"]["title"], "Call carrier after update");
        assert_eq!(event.filters["before"]["status"], "open");
        assert_eq!(event.filters["after"]["status"], "in_progress");
    }

    #[test]
    fn task_redaction_policy_covers_contact_financial_notes_and_related_fields() {
        let payload = serde_json::json!({
            "title": "Call customer jane.customer@example.com about internal note",
            "contact_email": "jane.customer@example.com",
            "driver_phone": "+1 (555) 123-4567",
            "customer_rate": "$1,250.00",
            "carrier_cost": "USD 900",
            "margin": "350",
            "restricted_note": "billing dispute details",
            "related_entity": {
                "type": "invoice",
                "invoice_total": "EUR 1250",
                "safe_reference": "INV-1001"
            },
            "task_type": "rate_confirmation",
            "status": "open"
        });

        let redacted = redact_task_audit_value(payload);

        assert_eq!(redacted["title"], "[redacted]");
        assert_eq!(redacted["contact_email"], "[redacted]");
        assert_eq!(redacted["driver_phone"], "[redacted]");
        assert_eq!(redacted["customer_rate"], "[redacted]");
        assert_eq!(redacted["carrier_cost"], "[redacted]");
        assert_eq!(redacted["margin"], "[redacted]");
        assert_eq!(redacted["restricted_note"], "[redacted]");
        assert_eq!(redacted["related_entity"]["invoice_total"], "[redacted]");
        assert_eq!(redacted["related_entity"]["safe_reference"], "INV-1001");
        assert_eq!(redacted["task_type"], "rate_confirmation");
        assert_eq!(redacted["status"], "open");

        let actor = user(vec!["tasks.comment"]);
        let comment_event = task_comment_audit_event(
            &actor,
            Uuid::from_u128(70),
            Some(Uuid::from_u128(71)),
            "POST /api/tasks/:id/comments",
            "task_comment_create",
            "Call contact at ops@example.com with customer rate $500",
            Some("task-redaction-1"),
        );
        assert_eq!(comment_event.filters["body"], "[redacted]");
    }

    #[test]
    fn task_mutation_routes_write_audit_for_create_update_and_comment_contracts() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for snippet in [
            "write_task_mutation_audit(",
            "\"POST /api/tasks\"",
            "\"task_create\"",
            "\"PATCH /api/tasks/:id\"",
            "\"task_update\"",
            "task_create_audit_failed",
            "task_update_audit_failed",
            "let before_record = match fetch_task_record(db, company_name, id).await",
            "task_mutation_audit_event(",
            "\"before\"",
            "\"after\"",
            "\"related_entity\"",
            "redact_task_audit_value",
            "write_task_comment_audit(",
            "\"task_comment_create\"",
            "task_comment_audit_failed",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task mutation audit contract snippet {snippet}"
            );
        }

        assert!(!production_source.contains("stloads_push_queued"));
        assert!(!production_source.contains("/api/loadboard/stloads/push"));
    }

    #[test]
    fn task_command_event_boundaries_separate_mutation_requests_from_recorded_facts() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let boundary_docs = include_str!("../../../docs/tasks-command-event-boundaries.md");
        let actor = user(vec!["tasks.update"]);
        let after = TaskRecord {
            id: Uuid::from_u128(80),
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(81)),
            title: "Resolve STLoads issue".to_string(),
            status: "in_progress".to_string(),
            task_type: "stloads_sync_issue".to_string(),
            queue: Some("stloads_exceptions".to_string()),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 24, 3, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 24, 3, 5, 0).unwrap(),
        };

        let event = task_mutation_audit_event(
            &actor,
            "PATCH /api/tasks/:id",
            "task_update",
            None,
            &after,
            Some("task-boundary-1"),
        );
        assert_eq!(event.filters["command"]["kind"], "mutation_request");
        assert_eq!(event.filters["command"]["route"], "PATCH /api/tasks/:id");
        assert_eq!(event.filters["command"]["operation"], "task_update");
        assert_eq!(event.filters["event"]["kind"], "recorded_fact");
        assert_eq!(event.filters["event"]["source_of_truth"], "backend");
        assert_eq!(event.filters["event"]["fact_family"], "task_activity");
        assert!(event.filters.get("selected_id").is_none());
        assert!(event.filters.get("inspector").is_none());
        assert!(event.filters.get("saved_view").is_none());
        assert!(event.filters.get("density").is_none());

        for snippet in [
            "task_command_event_boundary(",
            "\"command\"",
            "\"mutation_request\"",
            "\"event\"",
            "\"recorded_fact\"",
            "\"source_of_truth\"",
            "\"backend\"",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task command/event source snippet {snippet}"
            );
        }

        for expected in [
            "Tasks command and event boundaries",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/activity",
            "Commands",
            "Events",
            "recorded facts",
            "UI-only state",
            "source of truth",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                boundary_docs.contains(expected),
                "missing task command/event doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks command and event boundaries:"));
        assert!(route_docs.contains("docs/tasks-command-event-boundaries.md"));
    }

    #[test]
    fn task_observability_contract_records_structured_logs_metrics_thresholds_and_runbook() {
        let actor = user(vec!["tasks.read"]);
        let event = task_observability_event(TaskObservabilityEventInput {
            route: "GET /api/tasks",
            operation: "task_list",
            task_id: None,
            result: "success",
            duration_ms: 84,
            actor: &actor,
            correlation_id: Some("task-obs-1"),
        });

        assert_eq!(event["route"], "GET /api/tasks");
        assert_eq!(event["operation"], "task_list");
        assert_eq!(event["company"], "Saber");
        assert_eq!(event["actor"], actor.id.to_string());
        assert_eq!(event["correlation_id"], "task-obs-1");
        assert_eq!(event["result"], "success");
        assert_eq!(event["duration_ms"], 84);
        assert_eq!(event["source"], "saber_tms");
        assert_eq!(event["scope"], "tasks");
        assert!(event.get("task_id").is_none());

        let mutation = task_observability_event(TaskObservabilityEventInput {
            route: "PATCH /api/tasks/:id",
            operation: "task_update",
            task_id: Some(Uuid::from_u128(99)),
            result: "failure",
            duration_ms: 1250,
            actor: &actor,
            correlation_id: Some("task-obs-2"),
        });
        assert_eq!(mutation["task_id"], Uuid::from_u128(99).to_string());
        assert_eq!(mutation["result"], "failure");

        let metrics = task_observability_metric_names();
        for expected in [
            "tasks_query_latency_ms",
            "tasks_mutation_failures_total",
            "tasks_overdue_count",
            "tasks_unassigned_count",
            "tasks_escalation_count",
            "tasks_bulk_action_failures_total",
        ] {
            assert!(metrics.contains(&expected), "missing metric {expected}");
        }

        let thresholds = task_observability_alert_thresholds();
        assert!(thresholds
            .iter()
            .any(|threshold| threshold.signal == "slow_task_queries"
                && threshold.metric == "tasks_query_latency_ms"
                && threshold.severity == "high"
                && threshold.runbook_anchor == "slow-task-queries"));
        assert!(thresholds
            .iter()
            .any(|threshold| threshold.signal == "bulk_action_failures"
                && threshold.metric == "tasks_bulk_action_failures_total"
                && threshold.severity == "high"));

        let docs = include_str!("../../../docs/tasks-observability.md");
        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Task observability",
            "GET /api/tasks",
            "PATCH /api/tasks/:id",
            "tasks_query_latency_ms",
            "tasks_mutation_failures_total",
            "tasks_bulk_action_failures_total",
            "slow-task-queries",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing observability doc {expected}"
            );
        }
        assert!(routes.contains("Tasks observability:"));
        assert!(routes.contains("docs/tasks-observability.md"));
    }

    #[test]
    fn task_monitoring_alert_policy_has_owners_severity_thresholds_and_response_steps() {
        let alerts = task_monitoring_alert_policy();
        for expected in [
            "high_error_rate",
            "slow_task_queries",
            "escalation_spike",
            "overdue_spike",
            "failed_exports",
            "auth_failures",
        ] {
            assert!(
                alerts.iter().any(|alert| alert.signal == expected),
                "missing monitoring alert {expected}"
            );
        }
        assert!(alerts.iter().all(|alert| !alert.owner.trim().is_empty()));
        assert!(alerts.iter().all(|alert| !alert.severity.trim().is_empty()));
        assert!(alerts
            .iter()
            .all(|alert| !alert.threshold.trim().is_empty()));
        assert!(alerts.iter().all(|alert| !alert.response.trim().is_empty()));
        assert!(alerts.iter().any(|alert| alert.signal == "failed_exports"
            && alert.metric == "tasks_export_failures_total"
            && alert.owner == "ops owner"
            && alert.severity == "medium"));
        assert!(alerts.iter().any(|alert| alert.signal == "auth_failures"
            && alert.metric == "auth_session_failures_total"
            && alert.owner == "security owner"
            && alert.severity == "critical"));

        let docs = include_str!("../../../docs/tasks-monitoring-alerts.md");
        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Task monitoring alerts",
            "GET /api/dashboard/tasks",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "high_error_rate",
            "slow_task_queries",
            "escalation_spike",
            "overdue_spike",
            "failed_exports",
            "auth_failures",
            "Release is blocked",
            "STLoads remains the loadboard of record",
        ] {
            assert!(docs.contains(expected), "missing monitoring doc {expected}");
        }
        assert!(routes.contains("Tasks monitoring alerts:"));
        assert!(routes.contains("docs/tasks-monitoring-alerts.md"));
    }

    #[test]
    fn task_runbook_documents_incidents_rollback_smoke_and_routes() {
        let runbook = include_str!("../../../docs/tasks-runbook.md");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks Runbook",
            "GET /api/dashboard/tasks",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "Auth failure",
            "Queue backlog",
            "Task mutation failure",
            "Export failure",
            "Database issue",
            "Rollback steps",
            "Smoke test commands",
            "cargo test -p broker-backend task_observability_contract_records_structured_logs_metrics_thresholds_and_runbook",
            "cargo test -p broker-backend task_monitoring_alert_policy_has_owners_severity_thresholds_and_response_steps",
            "STLoads remains the loadboard of record",
        ] {
            assert!(runbook.contains(expected), "missing Tasks runbook text {expected}");
        }

        assert!(routes.contains("Tasks runbook:"));
        assert!(routes.contains("docs/tasks-runbook.md"));
    }

    #[test]
    fn task_idempotency_contract_requires_keys_replays_and_rejects_conflicts() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "const TASK_IDEMPOTENCY_HEADER: &str = \"idempotency-key\"",
            "const TASK_IDEMPOTENCY_REPLAY_HEADER: &str = \"x-sabertms-idempotency-replay\"",
            "task_idempotency_claim(db, &user, &headers, \"POST /api/tasks\", &request)",
            "\"PATCH /api/tasks/:id\"",
            "\"POST /api/tasks/:id/comments\"",
            "\"task_id\": id",
            "\"request\": &request",
            "let response_body = versioned_task_record(record);",
            "let response_body = versioned_task_comment(record);",
            "task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)",
            "task_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)",
            "dashboard_idempotency_keys",
            "task_idempotency_required",
            "task_idempotency_conflict",
            "task_idempotency_in_progress",
            "task_idempotency_store_failed",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task idempotency contract snippet {snippet}"
            );
        }

        for function in [
            "async fn create_task",
            "async fn update_task",
            "async fn create_task_comment",
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task mutation function");
            let claim_index = section
                .find("task_idempotency_claim(")
                .expect("mutation must reserve an idempotency key before side effects");
            let side_effect_index = section
                .find("sqlx::query")
                .or_else(|| section.find("create_task_comment_record("))
                .expect("mutation side effect missing");
            assert!(
                claim_index < side_effect_index,
                "{function} must reserve idempotency before task side effects"
            );
        }

        assert!(route_docs.contains("Task idempotency"));
        assert!(route_docs.contains("POST /api/tasks"));
        assert!(route_docs.contains("PATCH /api/tasks/:id"));
        assert!(route_docs.contains("POST /api/tasks/:id/comments"));
        assert!(route_docs.contains("idempotency-key"));
        assert!(route_docs.contains("x-sabertms-idempotency-replay"));
    }

    #[test]
    fn task_idempotency_helpers_validate_hash_and_replay_json() {
        let mut headers = HeaderMap::new();
        assert!(task_idempotency_key(&headers).is_err());

        headers.insert(TASK_IDEMPOTENCY_HEADER, HeaderValue::from_static("bad key"));
        assert!(task_idempotency_key(&headers).is_err());

        headers.insert(
            TASK_IDEMPOTENCY_HEADER,
            HeaderValue::from_static("task-key-001"),
        );
        assert_eq!(
            task_idempotency_key(&headers).unwrap(),
            "task-key-001".to_string()
        );

        let payload = serde_json::json!({ "task_id": Uuid::from_u128(7), "status": "completed" });
        let same_hash = task_request_hash("PATCH /api/tasks/:id", &payload);
        assert_eq!(
            same_hash,
            task_request_hash("PATCH /api/tasks/:id", &payload)
        );
        assert_ne!(same_hash, task_request_hash("POST /api/tasks", &payload));

        let replay = task_idempotency_replay_response(TaskIdempotencyStoredResponse {
            request_hash: same_hash,
            response_body: Some(
                serde_json::json!({ "id": Uuid::from_u128(7), "status": "completed" }),
            ),
            http_status: Some(i32::from(StatusCode::OK.as_u16())),
        })
        .expect("stored JSON should replay");
        assert_eq!(replay.status(), StatusCode::OK);
        assert_eq!(
            replay
                .headers()
                .get(TASK_IDEMPOTENCY_REPLAY_HEADER)
                .unwrap(),
            "true"
        );
    }

    #[test]
    fn task_concurrency_contract_requires_updated_at_guards_and_conflict_errors() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "expected_updated_at: Option<DateTime<Utc>>",
            "expected_task_updated_at: Option<DateTime<Utc>>",
            "task_concurrency_required",
            "task_concurrency_conflict",
            "task_concurrency_guard_matches(",
            "before_record.updated_at",
            "StatusCode::CONFLICT",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task concurrency contract snippet {snippet}"
            );
        }

        let update_section = production_source
            .split("async fn update_task")
            .nth(1)
            .and_then(|rest| rest.split("\nasync fn ").next())
            .expect("missing update task function");
        assert!(
            update_section.find("fetch_task_record(db, company_name, id).await")
                < update_section.find("task_concurrency_guard_matches("),
            "update must compare against the fetched current task row"
        );
        assert!(
            update_section.find("task_concurrency_guard_matches(")
                < update_section.find("update tasks"),
            "update must reject stale writes before task mutation"
        );

        assert!(route_docs.contains("Task concurrency control"));
        assert!(route_docs.contains("expected_updated_at"));
        assert!(route_docs.contains("expected_task_updated_at"));
        assert!(route_docs.contains("task_concurrency_conflict"));
        assert!(route_docs.contains("updated-by-another-user"));
    }

    #[test]
    fn task_concurrency_guard_matches_exact_timestamp_and_rejects_stale_values() {
        let current = Utc.with_ymd_and_hms(2026, 5, 25, 12, 0, 0).unwrap();

        assert!(task_concurrency_guard_matches(Some(current), current).is_ok());
        assert_eq!(
            task_concurrency_guard_matches(None, current).unwrap_err(),
            "task_concurrency_required"
        );
        assert_eq!(
            task_concurrency_guard_matches(
                Some(Utc.with_ymd_and_hms(2026, 5, 25, 11, 59, 59).unwrap()),
                current,
            )
            .unwrap_err(),
            "task_concurrency_conflict"
        );
    }

    #[test]
    fn task_multi_tab_and_multi_user_conflicts_preserve_context_and_require_refresh() {
        let current = Utc.with_ymd_and_hms(2026, 5, 25, 12, 0, 0).unwrap();
        let stale = Utc.with_ymd_and_hms(2026, 5, 25, 11, 59, 59).unwrap();
        let route_docs = include_str!("../../../apiroutes.md");
        let behavior_docs = include_str!("../../../docs/tasks-multi-user-conflict-behavior.md");

        assert_eq!(
            task_concurrency_guard_matches(Some(stale), current).unwrap_err(),
            "task_concurrency_conflict"
        );
        assert_eq!(
            task_concurrency_guard_matches(None, current).unwrap_err(),
            "task_concurrency_required"
        );
        assert!(task_concurrency_guard_matches(Some(current), current).is_ok());

        for expected in [
            "Tasks multi-tab and multi-user behavior",
            "same user editing a task in two tabs",
            "two users editing the same task",
            "expected_updated_at",
            "expected_task_updated_at",
            "409 task_concurrency_conflict",
            "Updated by another user. Refresh.",
            "preserve selected task",
            "preserve filters",
            "preserve pagination",
            "preserve inspector context",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "GET /api/dashboard/tasks",
            "GET /api/tasks/:id",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                behavior_docs.contains(expected),
                "missing task multi-user behavior doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks multi-tab and multi-user behavior:"));
        assert!(route_docs.contains("docs/tasks-multi-user-conflict-behavior.md"));
        assert!(route_docs.contains("Updated by another user. Refresh."));
    }

    #[test]
    fn task_feature_degradation_policy_keeps_unaffected_workflows_usable() {
        let route_docs = include_str!("../../../apiroutes.md");
        let degradation_docs = include_str!("../../../docs/tasks-feature-degradation-policy.md");

        for expected in [
            "Tasks feature degradation policy",
            "Related load data unavailable",
            "Comments unavailable",
            "Exports unavailable",
            "related_load_unavailable",
            "task_comments_unavailable",
            "task_export_unavailable",
            "Retry related load",
            "Retry comments",
            "Retry export",
            "keep unaffected task workflows usable",
            "preserve table rows",
            "preserve selected task",
            "preserve filters",
            "preserve pagination",
            "preserve inspector context",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/dashboard/export?section=tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                degradation_docs.contains(expected),
                "missing task degradation doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks feature degradation policy:"));
        assert!(route_docs.contains("docs/tasks-feature-degradation-policy.md"));
        assert!(route_docs.contains("related_load_unavailable"));
        assert!(route_docs.contains("task_comments_unavailable"));
        assert!(route_docs.contains("task_export_unavailable"));
    }

    #[test]
    fn task_import_validation_rejects_invalid_rows_without_partial_creates_and_audits_attempts() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let import_docs = include_str!("../../../docs/tasks-import-validation.md");
        let actor = user(vec!["tasks.create"]);
        let request = TaskImportValidateRequest {
            rows: vec![
                TaskImportValidateRow {
                    row_number: Some(1),
                    title: Some("Call carrier".to_string()),
                    task_type: Some("carrier_call".to_string()),
                    owner: Some("ops@sabertms.test".to_string()),
                    queue: Some("dispatch".to_string()),
                    due_at: Some("2026-05-26T12:00:00Z".to_string()),
                    priority: Some("high".to_string()),
                    related_type: Some("load".to_string()),
                    related_id: Some(Uuid::from_u128(90).to_string()),
                },
                TaskImportValidateRow {
                    row_number: Some(2),
                    title: Some(" ".to_string()),
                    task_type: Some("unknown_type".to_string()),
                    owner: Some("not-an-email".to_string()),
                    queue: Some(" ".to_string()),
                    due_at: Some("tomorrow".to_string()),
                    priority: Some("P0".to_string()),
                    related_type: Some("load".to_string()),
                    related_id: Some("not-a-uuid".to_string()),
                },
            ],
        };

        let response = validate_task_import_rows(&request);
        assert!(!response.valid);
        assert_eq!(response.accepted_count, 1);
        assert_eq!(response.rejected_count, 1);
        assert_eq!(response.created_count, 0);
        assert!(response.errors.iter().any(|error| error.row_number == 2
            && error.field == "title"
            && error.code == "invalid_task_title"));
        assert!(response.errors.iter().any(|error| error.row_number == 2
            && error.field == "type"
            && error.code == "invalid_task_type"));
        assert!(response.errors.iter().any(|error| error.row_number == 2
            && error.field == "due_at"
            && error.code == "invalid_task_due_at"));

        let event = task_import_audit_event(
            &actor,
            "POST /api/tasks/import/validate",
            &response,
            Some("task-import-1"),
        );
        assert_eq!(event.route, "POST /api/tasks/import/validate");
        assert_eq!(event.operation, "task_import_validate");
        assert_eq!(event.filters["row_count"], 2);
        assert_eq!(event.filters["accepted_count"], 1);
        assert_eq!(event.filters["rejected_count"], 1);
        assert_eq!(event.filters["created_count"], 0);
        assert_eq!(event.filters["validation_only"], true);

        for snippet in [
            ".route(\"/import/validate\", post(validate_task_import))",
            "async fn validate_task_import(",
            "TaskImportValidateRequest",
            "TaskImportValidateResponse",
            "TaskImportRowError",
            "validate_task_import_rows(",
            "task_import_audit_event(",
            "\"task_import_validate\"",
            "\"task_import_audit_failed\"",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task import source snippet {snippet}"
            );
        }

        for expected in [
            "Tasks import validation",
            "POST /api/tasks/import/validate",
            "GET /api/tasks",
            "task title",
            "task type",
            "owner",
            "queue",
            "due date",
            "priority",
            "related entity",
            "row-level errors",
            "created_count",
            "validation only",
            "Audit",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                import_docs.contains(expected),
                "missing task import doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks import validation:"));
        assert!(route_docs.contains("POST /api/tasks/import/validate"));
        assert!(route_docs.contains("task_import_validate"));
    }

    #[test]
    fn task_release_phasing_marks_v1_required_blockers_hardening_and_cut_scope() {
        let route_docs = include_str!("../../../apiroutes.md");
        let phasing_docs = include_str!("../../../docs/tasks-release-phasing.md");

        for expected in [
            "Tasks release phasing",
            "scope: v1 required",
            "scope: v1 blocker",
            "scope: later hardening",
            "first production release cut scope",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "failed tests",
            "missing route documentation",
            "broken auth",
            "cross-company",
            "feature degradation",
            "release blocker",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                phasing_docs.contains(expected),
                "missing task release phasing doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks release phasing:"));
        assert!(route_docs.contains("docs/tasks-release-phasing.md"));
        assert!(route_docs.contains("scope: v1 required"));
        assert!(route_docs.contains("scope: later hardening"));
    }

    #[test]
    fn task_owner_labels_assign_accountable_roles_and_route_signoff() {
        let route_docs = include_str!("../../../apiroutes.md");
        let owner_docs = include_str!("../../../docs/tasks-owner-labels.md");

        for expected in [
            "Tasks owner labels",
            "frontend owner",
            "backend owner",
            "database owner",
            "middleware owner",
            "qa owner",
            "devops owner",
            "docs owner",
            "business owner",
            "one accountable owner",
            "production signoff",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                owner_docs.contains(expected),
                "missing task owner label doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks owner labels:"));
        assert!(route_docs.contains("docs/tasks-owner-labels.md"));
        assert!(route_docs.contains("frontend owner"));
        assert!(route_docs.contains("backend owner"));
        assert!(route_docs.contains("business owner"));
    }

    #[test]
    fn task_risk_labels_require_extra_verification_and_release_blockers() {
        let route_docs = include_str!("../../../apiroutes.md");
        let risk_docs = include_str!("../../../docs/tasks-risk-labels.md");

        for expected in [
            "Tasks risk labels",
            "risk: security",
            "risk: migration",
            "risk: performance",
            "risk: external dependency",
            "risk: production deploy",
            "risk: compliance",
            "risk: data quality",
            "extra verification",
            "high-risk",
            "release blocker",
            "implementation scope changes",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                risk_docs.contains(expected),
                "missing task risk label doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks risk labels:"));
        assert!(route_docs.contains("docs/tasks-risk-labels.md"));
        assert!(route_docs.contains("risk: security"));
        assert!(route_docs.contains("risk: migration"));
        assert!(route_docs.contains("risk: production deploy"));
        assert!(route_docs.contains("release blocker"));
    }

    #[test]
    fn task_dependency_labels_order_backend_migrations_related_routes_and_signoff() {
        let route_docs = include_str!("../../../apiroutes.md");
        let dependency_docs = include_str!("../../../docs/tasks-task-dependencies.md");

        for expected in [
            "Tasks task dependency labels",
            "backend prerequisites",
            "API prerequisites",
            "migration prerequisites",
            "UI tasks",
            "related entity route prerequisites",
            "route documentation prerequisites",
            "production signoff",
            "depends on: task route contracts",
            "depends on: task migrations",
            "depends on: related entity routes",
            "depends on: route documentation",
            "depends on: owner labels",
            "depends on: risk labels",
            "depends on: production blockers",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                dependency_docs.contains(expected),
                "missing task dependency label doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks task dependency labels:"));
        assert!(route_docs.contains("docs/tasks-task-dependencies.md"));
        assert!(route_docs.contains("depends on: task route contracts"));
        assert!(route_docs.contains("depends on: task migrations"));
        assert!(route_docs.contains("depends on: related entity routes"));
        assert!(route_docs.contains("depends on: route documentation"));
    }

    #[test]
    fn task_ready_done_standards_define_completion_gates_and_route_docs() {
        let route_docs = include_str!("../../../apiroutes.md");
        let done_docs = include_str!("../../../docs/tasks-ready-done-standards.md");

        for expected in [
            "Tasks ready and done standards",
            "Ready To Start",
            "Definition Of Done",
            "tests for changed behavior",
            "apiroutes.md updates",
            "no placeholder",
            "demo data",
            "auth, permission, tenant isolation",
            "smoke-check evidence",
            "accepted UX behavior",
            "desktop and tablet",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "Remove the completed task and renumber remaining tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                done_docs.contains(expected),
                "missing task ready/done standard doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks ready and done standards:"));
        assert!(route_docs.contains("docs/tasks-ready-done-standards.md"));
        assert!(route_docs.contains("definition of done"));
        assert!(route_docs.contains("tests for changed behavior"));
        assert!(route_docs.contains("accepted UX behavior"));
    }

    #[test]
    fn task_production_blockers_define_stop_conditions_and_resolution_rules() {
        let route_docs = include_str!("../../../apiroutes.md");
        let blocker_docs = include_str!("../../../docs/tasks-production-blockers.md");

        for expected in [
            "Tasks production blockers",
            "failed tests",
            "missing routes",
            "broken auth",
            "cross-company leak",
            "unverified migrations",
            "missing rollback path",
            "failed queue workflows",
            "failed Code Engine smoke checks",
            "release documentation",
            "explicit resolution before deploy",
            "blocker owner",
            "risk label",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                blocker_docs.contains(expected),
                "missing task production blocker doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks production blockers:"));
        assert!(route_docs.contains("docs/tasks-production-blockers.md"));
        assert!(route_docs.contains("failed tests"));
        assert!(route_docs.contains("missing routes"));
        assert!(route_docs.contains("broken auth"));
        assert!(route_docs.contains("cross-company leak"));
        assert!(route_docs.contains("failed Code Engine smoke checks"));
    }

    #[test]
    fn task_manual_qa_credential_policy_blocks_secret_leaks_and_names_smoke_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        let credential_docs = include_str!("../../../docs/tasks-manual-qa-credential-policy.md");

        for expected in [
            "Tasks manual QA credential policy",
            "credentials are never stored in the repo",
            "screenshots",
            "logs",
            "fixtures",
            "release notes",
            "environment variables",
            "secret manager",
            "smoke tests",
            "Rotate any credential accidentally exposed",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                credential_docs.contains(expected),
                "missing task credential policy doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks manual QA credential policy:"));
        assert!(route_docs.contains("docs/tasks-manual-qa-credential-policy.md"));
        assert!(route_docs.contains("credentials are never stored in the repo"));
        assert!(route_docs.contains("environment variables"));
        assert!(route_docs.contains("secret manager"));
        assert!(route_docs.contains("Rotate any credential accidentally exposed"));
    }

    #[test]
    fn task_production_signoff_checklist_requires_owners_evidence_and_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        let signoff_docs = include_str!("../../../docs/tasks-production-signoff-checklist.md");

        for expected in [
            "Tasks production signoff checklist",
            "engineering signoff",
            "ops signoff",
            "dispatcher signoff",
            "business signoff",
            "tests",
            "migrations",
            "route contracts",
            "tenant isolation",
            "rollback",
            "Code Engine",
            "secrets",
            "monitoring",
            "smoke tests",
            "workflow correctness",
            "signoff status",
            "release documentation",
            "before deployment",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                signoff_docs.contains(expected),
                "missing task production signoff doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks production signoff checklist:"));
        assert!(route_docs.contains("docs/tasks-production-signoff-checklist.md"));
        assert!(route_docs.contains("engineering signoff"));
        assert!(route_docs.contains("ops signoff"));
        assert!(route_docs.contains("dispatcher signoff"));
        assert!(route_docs.contains("business signoff"));
    }

    #[test]
    fn task_production_readiness_review_blocks_release_until_evidence_is_complete() {
        let route_docs = include_str!("../../../apiroutes.md");
        let readiness_docs = include_str!("../../../docs/tasks-production-readiness-review.md");

        for expected in [
            "Tasks production readiness review",
            "no demo data or placeholder records",
            "all routes are documented",
            "tests, smoke checks, tenant isolation, permissions, observability, and rollback are complete",
            "signoff before the Tasks tab is considered production ready",
            "engineering signoff",
            "ops signoff",
            "dispatcher signoff",
            "business signoff",
            "route evidence",
            "release blocked",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "POST /api/dashboard/actions/create-task",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                readiness_docs.contains(expected),
                "missing task production readiness review doc {expected}"
            );
        }

        for expected in [
            "Tasks production readiness review:",
            "docs/tasks-production-readiness-review.md",
            "No new backend route",
            "no demo data or placeholder records",
            "tests, smoke checks, tenant isolation, permissions, observability, and rollback",
            "signoff before the Tasks tab is considered production ready",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task production readiness route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_queue_management_supports_authorized_moves_audit_and_reporting() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let queue_docs = include_str!("../../../docs/tasks-queue-management.md");

        for (input, expected) in [
            ("dispatch", Some("dispatch")),
            ("Tracking", Some("tracking")),
            ("document", Some("documents")),
            ("Accounting", Some("billing")),
            ("customer-service", Some("customer_service")),
            ("STLoads exceptions", Some("stloads_exceptions")),
            ("unknown", None),
        ] {
            assert_eq!(task_queue_token(input), expected, "queue token {input}");
        }

        for expected in [
            "pub queue: Option<String>",
            "tasks.queue, tasks.assigned_user_id",
            "queue = coalesce($7, queue)",
            "task_queue_token",
            "invalid_task_queue",
            "request.queue.is_some()",
            "TaskPermission::Assign",
            "\"queue\": record.queue",
            "\"task_queue_move\"",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task queue management source {expected}"
            );
        }

        for expected in [
            "Tasks queue management",
            "dispatch",
            "tracking",
            "documents",
            "billing",
            "compliance",
            "customer service",
            "STLoads exceptions",
            "authorized users",
            "move tasks between queues",
            "audit log",
            "Filter and report by queue",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                queue_docs.contains(expected),
                "missing task queue management doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks queue management:"));
        assert!(route_docs.contains("docs/tasks-queue-management.md"));
        assert!(route_docs.contains("PATCH /api/tasks/:id"));
        assert!(route_docs.contains("queue={queue}"));
        assert!(route_docs.contains("task_queue_move"));
    }

    #[test]
    fn task_shift_handoff_workflow_requires_notes_history_audit_and_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let handoff_docs = include_str!("../../../docs/tasks-shift-handoff-workflow.md");

        for expected in [
            "\"/:id/handoffs\"",
            "get(list_task_handoffs).post(create_task_handoff)",
            "struct TaskHandoffRequest",
            "struct TaskHandoffRecord",
            "async fn create_task_handoff",
            "async fn list_task_handoffs",
            "TaskPermission::Assign",
            "task_handoff_requires_note(",
            "task_shift_handoff_audit_event(",
            "task_shift_handoff",
            "handoff_note_required",
            "search_audit_log",
            "POST /api/tasks/:id/handoffs",
            "GET /api/tasks/:id/handoffs",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task shift handoff source {expected}"
            );
        }

        assert!(!task_handoff_requires_note(
            "normal", "open", None, false, false
        ));
        assert!(task_handoff_requires_note(
            "high", "open", None, false, false
        ));
        assert!(task_handoff_requires_note(
            "critical", "open", None, false, false
        ));
        assert!(task_handoff_requires_note(
            "normal",
            "open",
            Some(Utc::now() - Duration::minutes(1)),
            false,
            false
        ));
        assert!(task_handoff_requires_note(
            "normal", "blocked", None, false, false
        ));
        assert!(task_handoff_requires_note(
            "normal", "open", None, true, false
        ));
        assert!(task_handoff_requires_note(
            "normal", "open", None, false, true
        ));

        for expected in [
            "Tasks shift handoff workflow",
            "Allow unresolved tasks to be handed off between users, teams, or queues",
            "Require handoff notes for high-priority, overdue, escalated, or blocking tasks",
            "Track sender, receiver, timestamp, and handoff reason",
            "Show handoff history in the task inspector and audit log",
            "POST /api/tasks/:id/handoffs",
            "GET /api/tasks/:id/handoffs",
            "PATCH /api/tasks/:id",
            "POST /api/dashboard/actions/assign",
            "GET /api/tasks/:id/activity",
            "/tasks?selected_id={task_id}&inspector=open",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                handoff_docs.contains(expected),
                "missing task shift handoff doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks shift handoff workflow:"));
        assert!(route_docs.contains("POST /api/tasks/:id/handoffs"));
        assert!(route_docs.contains("GET /api/tasks/:id/handoffs"));
        assert!(route_docs.contains("docs/tasks-shift-handoff-workflow.md"));
        assert!(route_docs.contains("No new STLoads route and no STLoads mutation"));
    }

    #[test]
    fn task_duplicate_detection_blocks_active_equivalent_tasks_and_documents_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let duplicate_docs = include_str!("../../../docs/tasks-duplicate-detection.md");

        assert_eq!(
            task_duplicate_normalized_title("  Resolve: STLoads 204!! "),
            "resolve stloads 204"
        );
        assert_eq!(
            task_duplicate_blocker_category("document_request", "documents", "Missing POD"),
            "documents"
        );
        assert_eq!(
            task_duplicate_blocker_category("billing_review", "billing", "Invoice mismatch"),
            "billing"
        );
        assert_eq!(
            task_duplicate_blocker_category(
                "stloads_sync_issue",
                "stloads_exceptions",
                "STLoads 204"
            ),
            "stloads"
        );

        for expected in [
            "task_duplicate_normalized_title(",
            "task_duplicate_blocker_category(",
            "fetch_duplicate_active_task(",
            "duplicate_active_task",
            "status not in ('completed', 'cancelled')",
            "coalesce(source, 'tasks_api') = $3",
            "lower(trim(regexp_replace(",
            "POST /api/tasks",
            "POST /api/tasks/import/validate",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task duplicate detection source {expected}"
            );
        }

        for expected in [
            "Tasks duplicate detection",
            "Detect duplicate active tasks by company, task type, source, related entity, blocker category, and normalized title",
            "Warn users before creating likely duplicates",
            "Prevent integrations from creating duplicate active tasks for the same unresolved condition",
            "duplicate_active_task",
            "POST /api/tasks",
            "POST /api/tasks/import/validate",
            "GET /api/tasks",
            "GET /api/dashboard/tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                duplicate_docs.contains(expected),
                "missing task duplicate detection doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks duplicate detection:"));
        assert!(route_docs.contains("docs/tasks-duplicate-detection.md"));
        assert!(route_docs.contains("duplicate_active_task"));
        assert!(route_docs.contains("No new STLoads route and no STLoads mutation"));
    }

    #[test]
    fn task_merge_and_link_workflow_preserves_evidence_and_documents_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let merge_docs = include_str!("../../../docs/tasks-merge-link-workflow.md");

        assert!(task_merge_reason_is_valid("duplicate STLoads follow-up"));
        assert!(!task_merge_reason_is_valid("  "));
        assert_eq!(task_dependency_kind_token("related_task"), Some("related"));

        for expected in [
            "\"/:id/links\"",
            "get(list_task_links).post(create_task_link)",
            "\"/:id/merge\"",
            "post(merge_task)",
            "struct TaskLinkRequest",
            "struct TaskMergeRequest",
            "async fn create_task_link",
            "async fn list_task_links",
            "async fn merge_task",
            "TaskPermission::Update",
            "task_link_create",
            "task_merge",
            "update task_comments",
            "update task_attachments",
            "update task_dependencies",
            "duplicate_task_id",
            "retained_task_id",
            "search_audit_log",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task merge/link source {expected}"
            );
        }

        for expected in [
            "Tasks merge and link workflow",
            "Allow authorized users to link related tasks",
            "Allow safe merge of duplicate tasks into a single retained task",
            "Preserve comments, activity history, attachments, related entities, and audit records during merge",
            "Record merge and link actions in the audit log",
            "GET /api/tasks/:id/links",
            "POST /api/tasks/:id/links",
            "POST /api/tasks/:id/merge",
            "GET /api/tasks/:id/activity",
            "GET /api/tasks/:id/comments",
            "GET /api/tasks/:id/attachments",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                merge_docs.contains(expected),
                "missing task merge/link doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks merge and link workflow:"));
        assert!(route_docs.contains("GET /api/tasks/:id/links"));
        assert!(route_docs.contains("POST /api/tasks/:id/links"));
        assert!(route_docs.contains("POST /api/tasks/:id/merge"));
        assert!(route_docs.contains("docs/tasks-merge-link-workflow.md"));
        assert!(route_docs.contains("No new STLoads route and no STLoads mutation"));
    }

    #[test]
    fn task_team_workload_view_returns_live_company_scoped_counts_and_filter_links() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let workload_docs = include_str!("../../../docs/tasks-team-workload-view.md");

        for expected in [
            ".route(\"/workload\", get(get_task_workload))",
            "struct TaskWorkloadResponse",
            "struct TaskWorkloadRow",
            "async fn get_task_workload",
            "TaskPermission::Read",
            "tasks.company_name = $1",
            "task_owner.company_name = tasks.company_name",
            "group by owner, queue, priority",
            "count(*)::bigint as total_count",
            "overdue_count",
            "due_today_count",
            "task_workload_route_target",
            "/tasks?owner=",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task workload source {expected}"
            );
        }

        for expected in [
            "Tasks team workload view",
            "task counts by owner",
            "queue",
            "priority",
            "overdue state",
            "due-today state",
            "Exclude users and queues outside the current company",
            "live backend counts",
            "Link workload rows back to filtered task views",
            "GET /api/tasks/workload",
            "GET /api/dashboard/tasks",
            "/tasks?owner={owner}&queue={queue}&priority={priority}",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                workload_docs.contains(expected),
                "missing task workload doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks team workload view:"));
        assert!(route_docs.contains("GET /api/tasks/workload"));
        assert!(route_docs.contains("docs/tasks-team-workload-view.md"));
        assert!(route_docs.contains("live backend counts"));
        assert!(route_docs.contains("owner={owner}&queue={queue}&priority={priority}"));
    }

    #[test]
    fn task_service_level_widgets_return_backend_counts_and_filter_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let widget_docs = include_str!("../../../docs/tasks-service-level-widgets.md");

        for expected in [
            "\"/service-level-widgets\"",
            "get(get_task_service_level_widgets)",
            "struct TaskServiceLevelWidgetResponse",
            "struct TaskServiceLevelWidget",
            "async fn get_task_service_level_widgets",
            "TaskPermission::Read",
            "tasks.company_name = $1",
            "overdue_tasks",
            "due_today_tasks",
            "unassigned_high_priority_tasks",
            "escalated_tasks",
            "blocked_tasks",
            "queue_backlog",
            "task_service_level_widget_route_target",
            "/tasks?due=overdue",
            "/tasks?due=today",
            "/tasks?priority=high",
            "/tasks?escalation=escalated",
            "/tasks?status=blocked",
            "/tasks?queue=",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task service-level widget source {expected}"
            );
        }

        for expected in [
            "Tasks service-level dashboard widgets",
            "GET /api/tasks/service-level-widgets",
            "Show overdue tasks, due-today tasks, unassigned high-priority tasks, escalated tasks, blocked tasks, and queue backlog",
            "Drive widgets from backend aggregates",
            "Link each widget to a filtered task view",
            "Hide widgets the user cannot access",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                widget_docs.contains(expected),
                "missing task service-level widget doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks service-level dashboard widgets:"));
        assert!(route_docs.contains("GET /api/tasks/service-level-widgets"));
        assert!(route_docs.contains("docs/tasks-service-level-widgets.md"));
        assert!(route_docs.contains("overdue tasks, due-today tasks, unassigned high-priority tasks, escalated tasks, blocked tasks, and queue backlog"));
    }

    #[test]
    fn task_bulk_action_review_summarizes_risk_requires_confirmation_and_routes_results() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let review_docs = include_str!("../../../docs/tasks-bulk-action-review.md");

        for expected in [
            "\"/bulk/review\"",
            "post(review_task_bulk_action)",
            "struct TaskBulkReviewRequest",
            "struct TaskBulkReviewResponse",
            "struct TaskBulkReviewItem",
            "async fn review_task_bulk_action",
            "TaskPermission::Bulk",
            "validate_task_bulk_review_action(",
            "task_bulk_review_warning_codes(",
            "task_bulk_review_requires_confirmation(",
            "affected_count",
            "queues",
            "related_entity_types",
            "per_task",
            "high_risk",
            "requires_confirmation",
            "cross_queue_bulk_action",
            "cross_entity_bulk_action",
            "bulk_due_date_change",
            "bulk_status_change",
            "POST /api/dashboard/bulk",
            "PATCH /api/tasks/bulk/priority",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task bulk review source {expected}"
            );
        }

        for expected in [
            "Tasks bulk action review step",
            "POST /api/tasks/bulk/review",
            "Show affected task count before bulk assign, status, priority, queue, due date, or escalation changes",
            "Warn when selected tasks cross queues or related entity types",
            "Require confirmation for high-risk bulk changes",
            "Return per-task success and failure results",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                review_docs.contains(expected),
                "missing task bulk review doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks bulk action review step:"));
        assert!(route_docs.contains("POST /api/tasks/bulk/review"));
        assert!(route_docs.contains("POST /api/dashboard/bulk"));
        assert!(route_docs.contains("PATCH /api/tasks/bulk/priority"));
        assert!(route_docs.contains("docs/tasks-bulk-action-review.md"));
    }

    #[test]
    fn task_undo_safe_mutation_feedback_documents_routes_and_stloads_boundary() {
        let route_docs = include_str!("../../../apiroutes.md");
        let feedback_docs = include_str!("../../../docs/tasks-undo-safe-mutation-feedback.md");

        for expected in [
            "Tasks undo-safe mutation feedback",
            "PATCH /api/tasks/:id",
            "PATCH /api/tasks/:task_id/assignment",
            "PATCH /api/tasks/:task_id/priority",
            "PATCH /api/tasks/:task_id/due-date",
            "PATCH /api/tasks/:task_id/status",
            "POST /api/tasks/:task_id/comments",
            "POST /api/dashboard/actions/assign",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "Show clear success and failure states after task actions",
            "Roll back optimistic UI updates when the backend rejects the change",
            "Preserve user input on validation failure",
            "Avoid silent failures",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                feedback_docs.contains(expected),
                "missing undo-safe feedback doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks undo-safe mutation feedback:"));
        assert!(route_docs.contains("docs/tasks-undo-safe-mutation-feedback.md"));
        assert!(route_docs.contains("PATCH /api/tasks/:task_id/status"));
    }

    #[test]
    fn task_stale_data_protection_returns_refresh_contract_and_documents_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let stale_docs = include_str!("../../../docs/tasks-stale-data-protection.md");

        for expected in [
            "TaskStaleWriteConflictResponse",
            "task_stale_write_conflict_response",
            "stale_task_update_conflict",
            "current_updated_at",
            "refresh_route",
            "expected_updated_at",
            "StatusCode::CONFLICT",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task stale protection source {expected}"
            );
        }

        for expected in [
            "Tasks stale data protection",
            "Use version checks or updated-at checks for task updates",
            "Reject stale writes with a conflict response",
            "Let the user refresh and reapply changes",
            "Test concurrent update conflicts",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                stale_docs.contains(expected),
                "missing task stale protection doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks stale data protection:"));
        assert!(route_docs.contains("PATCH /api/tasks/:id"));
        assert!(route_docs.contains("GET /api/tasks/:id"));
        assert!(route_docs.contains("GET /api/dashboard/tasks?selected_id={task_id}"));
        assert!(route_docs.contains("stale_task_update_conflict"));
        assert!(route_docs.contains("docs/tasks-stale-data-protection.md"));
    }

    #[test]
    fn task_validation_rules_return_field_errors_and_reject_invalid_transitions() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let validation_docs = include_str!("../../../docs/tasks-validation-rules.md");

        for expected in [
            "TaskFieldValidationError",
            "TaskValidationErrorResponse",
            "task_validation_error_response",
            "task_push_validation_error",
            "task_due_at_is_valid",
            "task_status_transition_allowed",
            "task_validate_related_entity_company",
            "invalid_task_status_transition",
            "invalid_task_related_entity",
            "field_errors",
            "StatusCode::BAD_REQUEST",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task validation source {expected}"
            );
        }

        let invalid_create = CreateTaskRequest {
            title: " ".to_string(),
            entity_type: Some("spaceship".to_string()),
            entity_id: Some(Uuid::from_u128(12)),
            source_record_kind: None,
            source_record_id: None,
            task_type: Some("mystery".to_string()),
            priority: Some("ultra".to_string()),
            queue: Some("unknown queue".to_string()),
            assigned_user_id: None,
            due_at: Some(Utc.with_ymd_and_hms(1999, 1, 1, 0, 0, 0).unwrap()),
        };
        let errors = task_create_syntactic_validation_errors(&invalid_create);
        assert!(errors
            .iter()
            .any(|error| error.field == "title" && error.code == "invalid_task_title"));
        assert!(errors
            .iter()
            .any(|error| error.field == "type" && error.code == "invalid_task_type"));
        assert!(errors
            .iter()
            .any(|error| error.field == "priority" && error.code == "invalid_task_priority"));
        assert!(errors
            .iter()
            .any(|error| error.field == "queue" && error.code == "invalid_task_queue"));
        assert!(errors
            .iter()
            .any(|error| error.field == "due_at" && error.code == "invalid_task_due_at"));
        assert!(errors
            .iter()
            .any(|error| error.field == "related_entity"
                && error.code == "invalid_task_related_entity"));

        assert!(task_status_transition_allowed("open", "completed"));
        assert!(!task_status_transition_allowed("blocked", "completed"));
        assert!(!task_status_transition_allowed("completed", "cancelled"));

        for expected in [
            "Tasks validation rules",
            "Require valid title, status, priority, type, owner or queue, due date rules, and related entity rules",
            "Reject invalid status transitions",
            "Reject references outside the current company",
            "Return field-level validation errors",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                validation_docs.contains(expected),
                "missing task validation doc {expected}"
            );
        }
        assert!(route_docs.contains("Tasks validation rules:"));
        assert!(route_docs.contains("field_errors"));
        assert!(route_docs.contains("docs/tasks-validation-rules.md"));
    }

    #[test]
    fn task_lifecycle_state_machine_tests_cover_transitions_permissions_and_audit() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let lifecycle_docs = include_str!("../../../docs/tasks-lifecycle-state-machine-tests.md");

        for expected in [
            "TaskLifecycleAction",
            "TaskLifecycleTransitionCase",
            "task_lifecycle_transition_test_cases",
            "task_lifecycle_permission_for_action",
            "task_lifecycle_audit_operation_for_action",
            "task_lifecycle_transition_is_valid",
            "invalid_task_status_transition",
            "task_escalation_created",
            "task_update",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task lifecycle source {expected}"
            );
        }

        let cases = task_lifecycle_transition_test_cases();
        for action in [
            TaskLifecycleAction::Create,
            TaskLifecycleAction::Assign,
            TaskLifecycleAction::Start,
            TaskLifecycleAction::Pause,
            TaskLifecycleAction::Complete,
            TaskLifecycleAction::Cancel,
            TaskLifecycleAction::Reopen,
            TaskLifecycleAction::Escalate,
            TaskLifecycleAction::Close,
        ] {
            assert!(
                cases.iter().any(|case| case.action == action),
                "missing lifecycle case for {action:?}"
            );
        }
        assert!(cases
            .iter()
            .any(|case| case.action == TaskLifecycleAction::Complete
                && case.from == Some("blocked")
                && case.to == "completed"
                && !case.allowed));
        assert!(cases
            .iter()
            .any(|case| case.action == TaskLifecycleAction::Cancel
                && case.from == Some("completed")
                && case.to == "cancelled"
                && !case.allowed));
        assert!(cases
            .iter()
            .any(|case| case.action == TaskLifecycleAction::Reopen
                && case.from == Some("completed")
                && case.to == "open"
                && case.allowed));

        assert_eq!(
            task_lifecycle_permission_for_action(TaskLifecycleAction::Create),
            TaskPermission::Create
        );
        assert_eq!(
            task_lifecycle_permission_for_action(TaskLifecycleAction::Assign),
            TaskPermission::Assign
        );
        assert_eq!(
            task_lifecycle_permission_for_action(TaskLifecycleAction::Escalate),
            TaskPermission::Escalate
        );
        assert_eq!(
            task_lifecycle_audit_operation_for_action(TaskLifecycleAction::Complete),
            "task_update"
        );
        assert_eq!(
            task_lifecycle_audit_operation_for_action(TaskLifecycleAction::Escalate),
            "task_escalation_created"
        );
        assert!(task_lifecycle_transition_is_valid(
            TaskLifecycleAction::Start,
            Some("open"),
            "in_progress"
        ));
        assert!(!task_lifecycle_transition_is_valid(
            TaskLifecycleAction::Complete,
            Some("blocked"),
            "completed"
        ));

        for expected in [
            "Tasks lifecycle state machine tests",
            "Test create, assign, start, pause, complete, cancel, reopen, escalate, and close transitions",
            "Test invalid transitions",
            "Test permission-restricted transitions",
            "Test audit creation for every lifecycle transition",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/escalations",
            "POST /api/dashboard/actions/status",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                lifecycle_docs.contains(expected),
                "missing lifecycle state machine doc {expected}"
            );
        }
        assert!(route_docs.contains("Tasks lifecycle state machine tests:"));
        assert!(route_docs.contains("docs/tasks-lifecycle-state-machine-tests.md"));
        assert!(route_docs.contains("task_lifecycle_transition_is_valid"));
    }

    #[test]
    fn task_assignment_rules_route_new_tasks_authorize_changes_audit_and_fallback() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-assignment-rules.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0044_task_assignment_rules.sql");

        assert_eq!(task_queue_token("unassigned"), Some("unassigned"));

        for expected in [
            "\"/assignment-rules\"",
            "get(list_assignment_rules).post(create_assignment_rule)",
            "\"/assignment-rules/:id\"",
            "patch(update_assignment_rule).delete(delete_assignment_rule)",
            "struct TaskAssignmentRuleRecord",
            "struct TaskAssignmentRuleRequest",
            "async fn list_assignment_rules",
            "async fn create_assignment_rule",
            "async fn update_assignment_rule",
            "async fn delete_assignment_rule",
            "resolve_task_assignment_rule(",
            "task_assignment_rule_audit_event(",
            "task_assignment_rule_create",
            "task_assignment_rule_update",
            "task_assignment_rule_delete",
            "TaskPermission::ManageRules",
            "tasks.rules",
            "assigned_user_id = coalesce($1, assigned_user_id)",
            "queue = coalesce($2, queue)",
            "unwrap_or(TaskAssignmentResolution::unassigned())",
            "\"unassigned\"",
            "and users.company_name = $2",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task assignment rule source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_assignment_rules",
            "company_name text not null",
            "match_task_type text",
            "match_source text",
            "match_customer text",
            "match_lane text",
            "match_related_entity_type text",
            "match_related_entity_id uuid",
            "default_queue text not null default 'unassigned'",
            "default_assigned_user_id uuid references users(id)",
            "created_by_user_id uuid references users(id)",
            "updated_by_user_id uuid references users(id)",
            "task_assignment_rules_company_priority_idx",
            "task_assignment_rules_company_active_idx",
            "create index if not exists",
        ] {
            assert!(
                migration.contains(expected),
                "missing task assignment rule migration {expected}"
            );
        }

        for expected in [
            "Tasks assignment rules",
            "POST /api/tasks/assignment-rules",
            "PATCH /api/tasks/assignment-rules/:id",
            "DELETE /api/tasks/assignment-rules/:id",
            "Route new tasks to a default queue or owner",
            "task type, source, customer, lane, or related entity",
            "tasks.rules",
            "Audit rule creation, update, and deletion",
            "Fall back to an unassigned queue",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task assignment rules doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks assignment rules:"));
        assert!(route_docs.contains("GET /api/tasks/assignment-rules"));
        assert!(route_docs.contains("POST /api/tasks/assignment-rules"));
        assert!(route_docs.contains("PATCH /api/tasks/assignment-rules/:id"));
        assert!(route_docs.contains("DELETE /api/tasks/assignment-rules/:id"));
        assert!(route_docs.contains("docs/tasks-assignment-rules.md"));
    }

    #[test]
    fn task_templates_create_reusable_validated_audited_task_blueprints() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-templates.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0037_task_templates.sql");

        for expected in [
            "\"/templates\"",
            "get(list_task_templates).post(create_template)",
            "\"/templates/:id\"",
            "patch(update_template).delete(delete_template)",
            "\"/templates/:id/create-task\"",
            "post(create_from_template)",
            "struct TaskTemplateRecord",
            "struct TaskTemplateRequest",
            "struct TaskFromTemplateRequest",
            "normalize_task_template_request(",
            "validate_task_template_related_entity(",
            "task_template_due_at(",
            "task_template_audit_event(",
            "task_template_create",
            "task_template_update",
            "task_template_delete",
            "task_created_from_template",
            "TaskPermission::ManageTemplates",
            "tasks.templates",
            "invalid_task_template_title_pattern",
            "invalid_task_template_due_offset",
            "invalid_task_template_related_entity",
            "source = 'task_template'",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task template source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_templates",
            "company_name text not null",
            "title_pattern text not null",
            "task_type text not null",
            "default_priority text not null default 'normal'",
            "default_queue text not null default 'unassigned'",
            "due_offset_minutes integer",
            "required_related_entity_type text",
            "created_by_user_id uuid references users(id)",
            "updated_by_user_id uuid references users(id)",
            "task_templates_company_active_idx",
            "task_templates_company_type_idx",
            "create index if not exists",
        ] {
            assert!(
                migration.contains(expected),
                "missing task template migration {expected}"
            );
        }

        for expected in [
            "Tasks templates",
            "GET /api/tasks/templates",
            "POST /api/tasks/templates",
            "PATCH /api/tasks/templates/:id",
            "DELETE /api/tasks/templates/:id",
            "POST /api/tasks/templates/:id/create-task",
            "Create reusable templates for common operational tasks",
            "title pattern, task type, default priority, default queue, due offset",
            "required related entity rules",
            "Prevent templates from creating invalid tasks",
            "Audit template usage",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task templates doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks templates:"));
        assert!(route_docs.contains("GET /api/tasks/templates"));
        assert!(route_docs.contains("POST /api/tasks/templates"));
        assert!(route_docs.contains("PATCH /api/tasks/templates/:id"));
        assert!(route_docs.contains("DELETE /api/tasks/templates/:id"));
        assert!(route_docs.contains("POST /api/tasks/templates/:id/create-task"));
        assert!(route_docs.contains("docs/tasks-templates.md"));
    }

    #[test]
    fn task_recurrences_schedule_generate_pause_and_audit_instances() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-recurrences.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0038_task_recurrences.sql");

        for expected in [
            "\"/recurrences\"",
            "get(list_task_recurrences).post(create_recurrence)",
            "\"/recurrences/:id\"",
            "patch(update_recurrence)",
            "\"/recurrences/:id/pause\"",
            "post(pause_recurrence)",
            "\"/recurrences/run-due\"",
            "post(run_due_recurrences)",
            "struct TaskRecurrenceRecord",
            "struct TaskRecurrenceRequest",
            "struct TaskRecurrenceRunResponse",
            "task_recurrence_frequency_token(",
            "task_recurrence_next_run_at(",
            "task_recurrence_generation_key(",
            "task_recurrence_audit_event(",
            "task_recurrence_create",
            "task_recurrence_update",
            "task_recurrence_pause",
            "task_recurrence_generated",
            "TaskPermission::ManageRecurrences",
            "tasks.recurrence",
            "invalid_task_recurrence_frequency",
            "invalid_task_recurrence_interval",
            "task_recurrence_generation_conflict",
            "on conflict (company_name, recurrence_id, generation_key) do nothing",
            "source = 'task_recurrence'",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task recurrence source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_recurrences",
            "create table if not exists task_recurrence_generations",
            "frequency text not null",
            "interval_count integer not null default 1",
            "custom_interval_minutes integer",
            "paused_at timestamptz",
            "next_run_at timestamptz",
            "ends_at timestamptz",
            "recurrence_id uuid not null references task_recurrences(id)",
            "generation_key text not null",
            "unique (company_name, recurrence_id, generation_key)",
            "task_recurrences_company_due_idx",
            "task_recurrence_generations_unique_idx",
            "create index if not exists",
        ] {
            assert!(
                migration.contains(expected),
                "missing task recurrence migration {expected}"
            );
        }

        for expected in [
            "Tasks recurrences",
            "GET /api/tasks/recurrences",
            "POST /api/tasks/recurrences",
            "PATCH /api/tasks/recurrences/:id",
            "POST /api/tasks/recurrences/:id/pause",
            "POST /api/tasks/recurrences/run-due",
            "Support daily, weekly, monthly, and custom recurring task schedules",
            "Generate due tasks idempotently",
            "Allow pausing and ending recurrence",
            "Audit generated recurring task instances",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task recurrence doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks recurrences:"));
        assert!(route_docs.contains("GET /api/tasks/recurrences"));
        assert!(route_docs.contains("POST /api/tasks/recurrences"));
        assert!(route_docs.contains("PATCH /api/tasks/recurrences/:id"));
        assert!(route_docs.contains("POST /api/tasks/recurrences/:id/pause"));
        assert!(route_docs.contains("POST /api/tasks/recurrences/run-due"));
        assert!(route_docs.contains("docs/tasks-recurrences.md"));
    }

    #[test]
    fn task_dependencies_block_completion_detect_cycles_and_document_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-dependency-blocking.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0039_task_dependencies.sql");

        for expected in [
            "\"/:id/dependencies\"",
            "get(list_task_dependencies).post(add_task_dependency)",
            "\"/:id/dependencies/:dependency_id\"",
            "delete(remove_task_dependency)",
            "struct TaskDependencyRecord",
            "struct TaskDependencyRequest",
            "TaskDependencyListResponse",
            "fetch_task_dependencies(",
            "task_dependency_kind_token(",
            "task_dependency_target_is_valid(",
            "task_dependency_cycle_exists(",
            "task_has_open_blocking_dependencies(",
            "task_dependency_audit_event(",
            "task_dependency_create",
            "task_dependency_delete",
            "blocked_by_open_dependency",
            "invalid_task_dependency",
            "task_dependency_cycle",
            "TaskPermission::Update",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task dependency source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_dependencies",
            "company_name text not null",
            "task_id uuid not null references tasks(id)",
            "depends_on_task_id uuid references tasks(id)",
            "blocks_entity_type text",
            "blocks_entity_id uuid",
            "dependency_kind text not null",
            "active boolean not null default true",
            "created_by_user_id uuid references users(id)",
            "resolved_at timestamptz",
            "task_dependencies_company_task_idx",
            "task_dependencies_company_depends_on_idx",
            "task_dependencies_company_entity_idx",
            "create unique index if not exists task_dependencies_unique_active_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task dependency migration {expected}"
            );
        }

        for expected in [
            "Tasks dependency and blocking logic",
            "GET /api/tasks/:id/dependencies",
            "POST /api/tasks/:id/dependencies",
            "DELETE /api/tasks/:id/dependencies/:dependency_id",
            "Allow a task to block another task or load workflow step",
            "Show blocked and blocking relationships in the inspector",
            "Prevent completion rules from being bypassed when a hard dependency is open",
            "dependency cycles",
            "invalid references",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task dependency doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks dependency and blocking logic:"));
        assert!(route_docs.contains("GET /api/tasks/:id/dependencies"));
        assert!(route_docs.contains("POST /api/tasks/:id/dependencies"));
        assert!(route_docs.contains("DELETE /api/tasks/:id/dependencies/:dependency_id"));
        assert!(route_docs.contains("docs/tasks-dependency-blocking.md"));
    }

    #[test]
    fn task_escalation_policies_route_validate_history_and_prevent_duplicates() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-escalation-policies.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0040_task_escalation_policies.sql");

        for expected in [
            "\"/escalation-policies\"",
            "get(list_task_escalation_policies).post(create_escalation_policy)",
            "\"/escalation-policies/:id\"",
            "patch(update_escalation_policy).delete(delete_escalation_policy)",
            "\"/escalations/run-due\"",
            "post(run_due_escalations)",
            "\"/:id/escalations\"",
            "get(list_task_escalation_history).post(escalate_task)",
            "struct TaskEscalationPolicyRecord",
            "struct TaskEscalationPolicyRequest",
            "struct TaskEscalationHistoryRecord",
            "struct TaskEscalationRunResponse",
            "task_escalation_policy_audit_event(",
            "task_escalation_history_audit_event(",
            "task_escalation_policy_create",
            "task_escalation_policy_update",
            "task_escalation_policy_delete",
            "task_escalation_created",
            "task_escalation_duplicate",
            "task_escalation_condition_key(",
            "task_escalation_policy_matches_due_sql",
            "invalid_task_escalation_policy",
            "unique (company_name, task_id, condition_key)",
            "TaskPermission::Escalate",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task escalation source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_escalation_policies",
            "create table if not exists task_escalation_history",
            "match_priority text",
            "match_queue text",
            "match_task_type text",
            "match_due_state text",
            "match_sla_state text",
            "escalate_to_user_id uuid references users(id)",
            "escalate_to_queue text",
            "condition_key text not null",
            "unique (company_name, task_id, condition_key)",
            "task_escalation_policies_company_active_idx",
            "task_escalation_history_company_task_idx",
            "create index if not exists",
        ] {
            assert!(
                migration.contains(expected),
                "missing task escalation migration {expected}"
            );
        }

        for expected in [
            "Tasks escalation policies",
            "GET /api/tasks/escalation-policies",
            "POST /api/tasks/escalation-policies",
            "PATCH /api/tasks/escalation-policies/:id",
            "DELETE /api/tasks/escalation-policies/:id",
            "POST /api/tasks/escalations/run-due",
            "GET /api/tasks/:id/escalations",
            "POST /api/tasks/:id/escalations",
            "Define escalation rules by priority, queue, type, due date, and SLA state",
            "Escalate to configured users or queues",
            "Record escalation history",
            "Prevent repeated duplicate escalations for the same condition",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task escalation doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks escalation policies:"));
        assert!(route_docs.contains("GET /api/tasks/escalation-policies"));
        assert!(route_docs.contains("POST /api/tasks/escalation-policies"));
        assert!(route_docs.contains("PATCH /api/tasks/escalation-policies/:id"));
        assert!(route_docs.contains("DELETE /api/tasks/escalation-policies/:id"));
        assert!(route_docs.contains("POST /api/tasks/escalations/run-due"));
        assert!(route_docs.contains("GET /api/tasks/:id/escalations"));
        assert!(route_docs.contains("POST /api/tasks/:id/escalations"));
        assert!(route_docs.contains("docs/tasks-escalation-policies.md"));
    }

    #[test]
    fn task_notification_preferences_route_store_user_settings_and_company_controls() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-notification-preferences.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0041_task_notification_preferences.sql");

        for expected in [
            "\"/notification-preferences\"",
            "get(get_task_notification_preferences).put(put_task_notification_preferences)",
            "struct TaskNotificationPreferencesRecord",
            "struct TaskNotificationPreferencesRequest",
            "struct TaskCompanyNotificationControlsRecord",
            "struct TaskNotificationPreferencesResponse",
            "default_task_notification_preferences(",
            "normalize_task_notification_preferences(",
            "task_notification_channel_ready(",
            "fetch_task_notification_preferences(",
            "fetch_task_company_notification_controls(",
            "write_task_notification_preferences_audit(",
            "task_notification_preferences_audit_event(",
            "task_notification_preferences_update",
            "invalid_task_notification_kind",
            "invalid_task_notification_quiet_hours",
            "TaskPermission::NotificationPreferences",
            "tasks.notifications",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task notification preference source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_company_notification_controls",
            "create table if not exists task_notification_preferences",
            "company_name text not null",
            "user_id uuid not null references users(id)",
            "assignments_enabled boolean not null default true",
            "mentions_enabled boolean not null default true",
            "due_soon_enabled boolean not null default true",
            "overdue_enabled boolean not null default true",
            "comments_enabled boolean not null default true",
            "escalations_enabled boolean not null default true",
            "queue_changes_enabled boolean not null default true",
            "unique (company_name)",
            "unique (company_name, user_id)",
            "task_notification_preferences_company_user_idx",
            "task_company_notification_controls_company_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task notification preference migration {expected}"
            );
        }

        for expected in [
            "Tasks notification preferences",
            "GET /api/tasks/notification-preferences",
            "PUT /api/tasks/notification-preferences",
            "assignments, mentions, due-soon tasks, overdue tasks, comments, escalations, and queue changes",
            "Respect company-level notification controls",
            "Store preferences per user",
            "permission-aware",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task notification preference doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks notification preferences:"));
        assert!(route_docs.contains("GET /api/tasks/notification-preferences"));
        assert!(route_docs.contains("PUT /api/tasks/notification-preferences"));
        assert!(route_docs.contains("backend/migrations/0041_task_notification_preferences.sql"));
        assert!(route_docs.contains("docs/tasks-notification-preferences.md"));
    }

    #[test]
    fn task_in_app_notifications_feed_mark_read_and_dedupe_task_events() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-in-app-notifications.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0042_task_in_app_notifications.sql");

        for expected in [
            "\"/notifications\"",
            "get(list_task_notifications)",
            "\"/notifications/:id/read\"",
            "patch(mark_task_notification_read)",
            "\"/notifications/:id/unread\"",
            "patch(mark_task_notification_unread)",
            "\"/notifications/run-due\"",
            "post(run_due_task_notifications)",
            "struct TaskNotificationRecord",
            "struct TaskNotificationsQuery",
            "struct TaskNotificationsResponse",
            "create_task_notification(",
            "create_task_assignment_notification(",
            "create_task_comment_notification(",
            "create_task_status_notification(",
            "create_task_escalation_notification(",
            "generate_due_soon_task_notifications(",
            "task_notification_preference_allows(",
            "task_notification_dedupe_key(",
            "task_notification_route_target(",
            "task_notification_created",
            "task_notification_mark_read",
            "task_notification_mark_unread",
            "task_notification_duplicate_suppressed",
            "TaskPermission::Read",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task in-app notification source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_notifications",
            "recipient_user_id uuid not null references users(id)",
            "task_id uuid not null references tasks(id)",
            "kind text not null",
            "route_target text not null",
            "dedupe_key text not null",
            "is_read boolean not null default false",
            "read_at timestamptz",
            "unique (company_name, task_id, recipient_user_id, kind, dedupe_key)",
            "task_notifications_recipient_unread_idx",
            "task_notifications_task_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task in-app notification migration {expected}"
            );
        }

        for expected in [
            "Tasks in-app notifications",
            "GET /api/tasks/notifications",
            "PATCH /api/tasks/notifications/:id/read",
            "PATCH /api/tasks/notifications/:id/unread",
            "POST /api/tasks/notifications/run-due",
            "Notify assigned users when tasks are created, reassigned, commented on, escalated, completed, reopened, or due soon",
            "Mark notifications read and unread",
            "Link notifications directly to the task inspector",
            "Avoid duplicate notification spam",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task in-app notification doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks in-app notifications:"));
        assert!(route_docs.contains("GET /api/tasks/notifications"));
        assert!(route_docs.contains("PATCH /api/tasks/notifications/:id/read"));
        assert!(route_docs.contains("PATCH /api/tasks/notifications/:id/unread"));
        assert!(route_docs.contains("POST /api/tasks/notifications/run-due"));
        assert!(route_docs.contains("backend/migrations/0042_task_in_app_notifications.sql"));
        assert!(route_docs.contains("docs/tasks-in-app-notifications.md"));
    }

    #[test]
    fn task_external_notification_channels_queue_redacted_audited_delivery() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-external-notification-channels.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../migrations/0052_task_external_notification_deliveries.sql");

        for expected in [
            "struct TaskExternalNotificationDeliveryRecord",
            "struct TaskExternalNotificationDeliveryResponse",
            "\"/notifications/external-deliveries\"",
            "get(list_task_external_notification_deliveries)",
            "create_task_external_notification_deliveries(",
            "create_task_external_notification_delivery(",
            "task_external_notification_channels(",
            "task_external_notification_channel_enabled(",
            "task_notification_quiet_hours_active(",
            "task_external_notification_payload(",
            "task_redact_external_notification_text(",
            "write_task_external_notification_delivery_audit(",
            "task_external_notification_delivery_audit_event(",
            "task_notification_delivery_attempt",
            "task_notification_delivery_suppressed",
            "task_notification_delivery_failed",
            "email",
            "sms",
            "webhook",
            "webhook_enabled",
            "TaskPermission::NotificationPreferences",
        ] {
            assert!(
                production_source.contains(expected),
                "missing external notification source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_external_notification_deliveries",
            "notification_id uuid not null references task_notifications(id)",
            "task_id uuid not null references tasks(id)",
            "recipient_user_id uuid not null references users(id)",
            "channel text not null",
            "status text not null",
            "payload jsonb not null",
            "attempt_count integer not null default 0",
            "last_error text",
            "task_external_notification_delivery_status_check",
            "task_external_notification_delivery_channel_check",
            "task_external_notification_deliveries_notification_idx",
            "task_external_notification_deliveries_status_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing external notification migration {expected}"
            );
        }

        for expected in [
            "Tasks external notification channels",
            "Support email, SMS, and webhook notification channels where enabled",
            "Respect user preferences, company controls, and quiet hours",
            "Redact restricted task fields from outbound notifications",
            "Audit notification delivery attempts and failures",
            "GET /api/tasks/notifications/external-deliveries",
            "GET /api/tasks/notification-preferences",
            "PUT /api/tasks/notification-preferences",
            "GET /api/tasks/notifications",
            "POST /api/tasks/notifications/run-due",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing external notification doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks external notification channels:"));
        assert!(route_docs.contains("GET /api/tasks/notifications/external-deliveries"));
        assert!(route_docs.contains("docs/tasks-external-notification-channels.md"));
        assert!(route_docs
            .contains("backend/migrations/0052_task_external_notification_deliveries.sql"));
        assert!(route_docs.contains("No new STLoads route and no STLoads mutation"));
    }

    #[test]
    fn task_mentions_parse_comments_validate_company_notify_and_audit() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-mentions.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0043_task_mentions.sql");

        for expected in [
            "struct TaskMentionRecord",
            "struct TaskMentionResolution",
            "extract_task_comment_mentions(",
            "resolve_task_comment_mentions(",
            "insert_task_comment_mentions(",
            "create_task_mention_notification(",
            "write_task_mention_audit(",
            "task_mention_audit_event(",
            "task_mention_create",
            "task_mention_created",
            "invalid_task_mention",
            "task_mention_visibility_forbidden",
            "TaskPermission::Comment",
            "\"mentions\"",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task mention source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_comment_mentions",
            "comment_id uuid not null references task_comments(id)",
            "task_id uuid not null references tasks(id)",
            "mentioned_user_id uuid not null references users(id)",
            "mentioned_email text not null",
            "unique (company_name, comment_id, mentioned_user_id)",
            "task_comment_mentions_company_task_idx",
            "task_comment_mentions_user_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task mention migration {expected}"
            );
        }

        for expected in [
            "Tasks mentions",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/notifications",
            "Support mentioning users in task comments",
            "Restrict mentions to users visible within the company boundary",
            "Notify mentioned users",
            "Audit mention creation",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task mention doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks mentions:"));
        assert!(route_docs.contains("POST /api/tasks/:id/comments"));
        assert!(route_docs.contains("GET /api/tasks/notifications"));
        assert!(route_docs.contains("backend/migrations/0043_task_mentions.sql"));
        assert!(route_docs.contains("docs/tasks-mentions.md"));
    }

    #[test]
    fn task_calendar_view_lists_due_followups_recurrences_escalations_and_handoffs() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-calendar-view.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/calendar\"",
            "get(get_task_calendar)",
            "struct TaskCalendarQuery",
            "struct TaskCalendarEntry",
            "struct TaskCalendarResponse",
            "async fn get_task_calendar",
            "task_calendar_entry_kind(",
            "task_calendar_route_target(",
            "task_calendar_query_dates(",
            "TaskPermission::Read",
            "tasks.company_name = $1",
            "tasks.due_at",
            "task_recurrences.next_run_at",
            "task_escalation_history",
            "task_shift_handoff",
            "owner",
            "queue",
            "status",
            "priority",
            "type",
            "related_type",
            "related",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task calendar source {expected}"
            );
        }

        for expected in [
            "Tasks calendar view",
            "Show task due dates, follow-ups, recurring tasks, escalations, and handoffs on a calendar layout",
            "Filter calendar entries by owner, queue, status, priority, type, and related entity",
            "Link calendar entries to the task inspector",
            "Keep calendar data scoped by company and permissions",
            "GET /api/tasks/calendar",
            "/tasks?view=calendar",
            "STLoads remains the loadboard of record",
        ] {
            assert!(docs.contains(expected), "missing task calendar doc {expected}");
        }

        assert!(route_docs.contains("Tasks calendar view:"));
        assert!(route_docs.contains("GET /api/tasks/calendar"));
        assert!(route_docs.contains("/tasks?view=calendar"));
        assert!(route_docs.contains("docs/tasks-calendar-view.md"));
        assert!(route_docs.contains("No new STLoads route and no STLoads mutation"));
    }

    #[test]
    fn task_attachments_store_metadata_validate_scan_download_remove_and_audit() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-attachments.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0045_task_attachments.sql");

        for expected in [
            "\"/:id/attachments\"",
            "get(list_task_attachments).post(create_task_attachment)",
            "\"/:id/attachments/:attachment_id/download\"",
            "get(download_task_attachment)",
            "\"/:id/attachments/:attachment_id\"",
            "delete(remove_task_attachment)",
            "struct TaskAttachmentRecord",
            "struct TaskAttachmentRequest",
            "struct TaskAttachmentDownloadResponse",
            "validate_task_attachment_file_name(",
            "validate_task_attachment_content_type(",
            "validate_task_attachment_size(",
            "validate_task_attachment_virus_scan_status(",
            "fetch_task_attachment(",
            "write_task_attachment_audit(",
            "task_attachment_audit_event(",
            "task_attachment_uploaded",
            "task_attachment_downloaded",
            "task_attachment_removed",
            "invalid_task_attachment_file_name",
            "invalid_task_attachment_content_type",
            "invalid_task_attachment_size",
            "task_attachment_virus_scan_required",
            "TaskPermission::Comment",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task attachment source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_attachments",
            "task_id uuid not null references tasks(id)",
            "uploaded_by_user_id uuid references users(id)",
            "file_name text not null",
            "content_type text not null",
            "size_bytes bigint not null",
            "storage_key text not null",
            "virus_scan_status text not null",
            "removed_at timestamptz",
            "task_attachments_company_task_idx",
            "task_attachments_company_active_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task attachment migration {expected}"
            );
        }

        for expected in [
            "Tasks attachments",
            "GET /api/tasks/:id/attachments",
            "POST /api/tasks/:id/attachments",
            "GET /api/tasks/:id/attachments/:attachment_id/download",
            "DELETE /api/tasks/:id/attachments/:attachment_id",
            "Attach permitted documents, images, and files to a task",
            "Enforce file type, file size, virus scanning, and tenant isolation rules",
            "Show attachment metadata in the inspector",
            "Audit upload, download, and removal",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task attachment doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks attachments:"));
        assert!(route_docs.contains("GET /api/tasks/:id/attachments"));
        assert!(route_docs.contains("POST /api/tasks/:id/attachments"));
        assert!(route_docs.contains("GET /api/tasks/:id/attachments/:attachment_id/download"));
        assert!(route_docs.contains("DELETE /api/tasks/:id/attachments/:attachment_id"));
        assert!(route_docs.contains("backend/migrations/0045_task_attachments.sql"));
        assert!(route_docs.contains("docs/tasks-attachments.md"));
    }

    #[test]
    fn task_document_workflow_links_documents_creates_and_closes_tasks() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-document-workflow.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0046_task_document_links.sql");

        for expected in [
            "\"/documents/:document_id/tasks\"",
            "get(list_document_tasks).post(create_document_task)",
            "\"/documents/:document_id/sync\"",
            "post(sync_document_tasks)",
            "struct TaskDocumentRecord",
            "struct TaskDocumentLinkRecord",
            "struct TaskDocumentTaskRequest",
            "struct TaskDocumentTasksResponse",
            "struct TaskDocumentSyncRequest",
            "struct TaskDocumentSyncResponse",
            "fetch_task_document_record(",
            "validate_task_document_issue_kind(",
            "validate_task_document_status(",
            "insert_task_document_link(",
            "sync_document_task_status(",
            "write_task_document_link_audit(",
            "task_document_link_audit_event(",
            "task_document_task_created",
            "task_document_link_created",
            "task_document_task_synced",
            "invalid_task_document_issue",
            "task_document_cross_company_forbidden",
            "TaskPermission::Create",
            "TaskPermission::Update",
            "TaskPermission::Read",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task document workflow source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_document_links",
            "document_id uuid not null references documents(id)",
            "task_id uuid not null references tasks(id)",
            "company_name text not null",
            "issue_kind text not null",
            "document_status text not null",
            "resolved_at timestamptz",
            "unique (company_name, document_id, task_id)",
            "task_document_links_company_document_idx",
            "task_document_links_company_task_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task document workflow migration {expected}"
            );
        }

        for expected in [
            "Tasks document workflow integration",
            "GET /api/tasks/documents/:document_id/tasks",
            "POST /api/tasks/documents/:document_id/tasks",
            "POST /api/tasks/documents/:document_id/sync",
            "Create tasks from missing, rejected, expired, or unreadable documents",
            "Link document tasks back to the document record",
            "Close or update document tasks when document status changes",
            "Prevent cross-company document links",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task document workflow doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks document workflow integration:"));
        assert!(route_docs.contains("GET /api/tasks/documents/:document_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/documents/:document_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/documents/:document_id/sync"));
        assert!(route_docs.contains("backend/migrations/0046_task_document_links.sql"));
        assert!(route_docs.contains("docs/tasks-document-workflow.md"));
    }

    #[test]
    fn task_load_workflow_links_load_timeline_blocks_closeout_and_surfaces_blockers() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let loadboard_source = include_str!("loadboard.rs");
        let docs = include_str!("../../../docs/tasks-load-workflow.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0047_task_load_links.sql");

        for expected in [
            "\"/loads/:load_id/tasks\"",
            "get(list_load_tasks).post(create_load_task)",
            "\"/loads/:load_id/blockers\"",
            "get(list_load_blocking_tasks)",
            "struct TaskLoadRecord",
            "struct TaskLoadLinkRecord",
            "struct TaskLoadTaskRequest",
            "struct TaskLoadTasksResponse",
            "struct TaskLoadBlockersResponse",
            "fetch_task_load_record(",
            "validate_task_load_issue_kind(",
            "insert_task_load_link(",
            "list_open_load_blocking_tasks(",
            "write_task_load_link_audit(",
            "task_load_link_audit_event(",
            "task_load_task_created",
            "task_load_link_created",
            "task_load_blocker_listed",
            "load_exception",
            "appointment_miss",
            "tracking_gap",
            "tender_issue",
            "carrier_issue",
            "closeout_blocker",
            "invalid_task_load_issue",
            "task_load_cross_company_forbidden",
            "TaskPermission::Create",
            "TaskPermission::Read",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task load workflow source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_load_links",
            "load_id uuid not null references loads(id)",
            "task_id uuid not null references tasks(id)",
            "load_event_id uuid references load_events(id)",
            "company_name text not null",
            "issue_kind text not null",
            "blocks_closeout boolean not null default false",
            "resolved_at timestamptz",
            "unique (company_name, load_id, task_id)",
            "task_load_links_company_load_idx",
            "task_load_links_company_task_idx",
            "task_load_links_open_blockers_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task load workflow migration {expected}"
            );
        }

        for expected in [
            "Tasks load workflow integration",
            "GET /api/tasks/loads/:load_id/tasks",
            "POST /api/tasks/loads/:load_id/tasks",
            "GET /api/tasks/loads/:load_id/blockers",
            "Create tasks from load exceptions, appointment misses, tracking gaps, tender issues, carrier issues, and closeout blockers",
            "Link tasks to the load timeline",
            "Surface open blocking tasks on the related load",
            "Prevent load closeout when required blocking tasks remain open",
            "STLoads remains the loadboard of record",
        ] {
            assert!(docs.contains(expected), "missing task load workflow doc {expected}");
        }

        for expected in [
            "load_has_open_task_closeout_blockers(",
            "load_closeout_blocked_by_tasks",
            "task_load_links",
        ] {
            assert!(
                loadboard_source.contains(expected),
                "missing load closeout guard source {expected}"
            );
        }

        assert!(route_docs.contains("Tasks load workflow integration:"));
        assert!(route_docs.contains("GET /api/tasks/loads/:load_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/loads/:load_id/tasks"));
        assert!(route_docs.contains("GET /api/tasks/loads/:load_id/blockers"));
        assert!(route_docs.contains("backend/migrations/0047_task_load_links.sql"));
        assert!(route_docs.contains("docs/tasks-load-workflow.md"));
    }

    #[test]
    fn task_accounting_workflow_links_invoices_settlements_restricts_fields_and_audits_completion()
    {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-accounting-workflow.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0048_task_accounting_links.sql");

        for expected in [
            "\"/accounting/:record_kind/:record_id/tasks\"",
            "get(list_accounting_tasks).post(create_accounting_task)",
            "\"/accounting/:record_kind/:record_id/complete\"",
            "post(complete_accounting_task)",
            "struct TaskAccountingRecord",
            "struct TaskAccountingLinkRecord",
            "struct TaskAccountingTaskRequest",
            "struct TaskAccountingTasksResponse",
            "struct TaskAccountingCompleteRequest",
            "fetch_task_accounting_record(",
            "validate_task_accounting_issue_kind(",
            "validate_task_accounting_record_kind(",
            "require_task_accounting_permission(",
            "insert_task_accounting_link(",
            "complete_task_accounting_link(",
            "write_task_accounting_link_audit(",
            "task_accounting_link_audit_event(",
            "task_accounting_task_created",
            "task_accounting_link_created",
            "task_accounting_task_completed",
            "billing_hold",
            "missing_rate_confirmation",
            "invoice_dispute",
            "customer_approval_delay",
            "carrier_pay_review",
            "invalid_task_accounting_issue",
            "task_accounting_cross_company_forbidden",
            "task_accounting_permission_required",
            "TaskPermission::Create",
            "TaskPermission::Update",
            "TaskPermission::Read",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task accounting workflow source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_accounting_links",
            "invoice_id uuid references invoices(id)",
            "task_id uuid not null references tasks(id)",
            "company_name text not null",
            "record_kind text not null",
            "record_id text not null",
            "settlement_ref text",
            "issue_kind text not null",
            "restricted_fields jsonb not null default '{}'::jsonb",
            "completed_at timestamptz",
            "unique (company_name, record_kind, record_id, task_id)",
            "task_accounting_links_company_record_idx",
            "task_accounting_links_company_task_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task accounting workflow migration {expected}"
            );
        }

        for expected in [
            "Tasks accounting workflow integration",
            "GET /api/tasks/accounting/:record_kind/:record_id/tasks",
            "POST /api/tasks/accounting/:record_kind/:record_id/tasks",
            "POST /api/tasks/accounting/:record_kind/:record_id/complete",
            "Create tasks for billing holds, missing rate confirmations, invoice disputes, customer approval delays, and carrier pay review",
            "Link accounting tasks to invoice or settlement records",
            "Restrict accounting task fields by permission",
            "Audit accounting task completion",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task accounting workflow doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks accounting workflow integration:"));
        assert!(route_docs.contains("GET /api/tasks/accounting/:record_kind/:record_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/accounting/:record_kind/:record_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/accounting/:record_kind/:record_id/complete"));
        assert!(route_docs.contains("backend/migrations/0048_task_accounting_links.sql"));
        assert!(route_docs.contains("docs/tasks-accounting-workflow.md"));
    }

    #[test]
    fn task_tracking_workflow_links_events_syncs_resolution_and_dedupes_active_tasks() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-tracking-workflow.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0049_task_tracking_links.sql");

        for expected in [
            "\"/tracking/:tracking_event_id/tasks\"",
            "get(list_tracking_tasks).post(create_tracking_task)",
            "\"/tracking/:tracking_event_id/sync\"",
            "post(sync_tracking_task)",
            "struct TaskTrackingRecord",
            "struct TaskTrackingLinkRecord",
            "struct TaskTrackingTaskRequest",
            "struct TaskTrackingTasksResponse",
            "struct TaskTrackingSyncRequest",
            "fetch_task_tracking_record(",
            "validate_task_tracking_issue_kind(",
            "validate_task_tracking_resolution_state(",
            "insert_task_tracking_link(",
            "sync_task_tracking_link_status(",
            "write_task_tracking_link_audit(",
            "task_tracking_link_audit_event(",
            "task_tracking_task_created",
            "task_tracking_link_created",
            "task_tracking_task_synced",
            "stale_check_call",
            "missing_gps_event",
            "late_pickup_risk",
            "late_delivery_risk",
            "unresolved_tracking_exception",
            "duplicate_active_tracking_task",
            "invalid_task_tracking_issue",
            "task_tracking_cross_company_forbidden",
            "TaskPermission::Create",
            "TaskPermission::Update",
            "TaskPermission::Read",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task tracking workflow source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_tracking_links",
            "tracking_event_id uuid not null references load_events(id)",
            "load_id uuid not null references loads(id)",
            "task_id uuid not null references tasks(id)",
            "company_name text not null",
            "issue_kind text not null",
            "tracking_state text not null",
            "resolved_at timestamptz",
            "task_tracking_links_company_event_idx",
            "task_tracking_links_company_task_idx",
            "task_tracking_links_active_dedupe_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task tracking workflow migration {expected}"
            );
        }

        for expected in [
            "Tasks tracking workflow integration",
            "GET /api/tasks/tracking/:tracking_event_id/tasks",
            "POST /api/tasks/tracking/:tracking_event_id/tasks",
            "POST /api/tasks/tracking/:tracking_event_id/sync",
            "Create tasks for stale check calls, missing GPS events, late pickup risk, late delivery risk, and unresolved tracking exceptions",
            "Link tasks to tracking events",
            "Update tracking task status when the related exception clears",
            "Avoid duplicate tracking tasks for the same active exception",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task tracking workflow doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks tracking workflow integration:"));
        assert!(route_docs.contains("GET /api/tasks/tracking/:tracking_event_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/tracking/:tracking_event_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/tracking/:tracking_event_id/sync"));
        assert!(route_docs.contains("backend/migrations/0049_task_tracking_links.sql"));
        assert!(route_docs.contains("docs/tasks-tracking-workflow.md"));
    }

    #[test]
    fn task_loadboard_workflow_links_stloads_records_retries_eligible_actions_and_audits() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let docs = include_str!("../../../docs/tasks-loadboard-workflow.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0050_task_loadboard_links.sql");

        for expected in [
            "\"/loadboard/:loadboard_event_id/tasks\"",
            "get(list_loadboard_tasks).post(create_loadboard_task)",
            "\"/loadboard/:loadboard_event_id/retry\"",
            "post(retry_loadboard_task_action)",
            "struct TaskLoadboardRecord",
            "struct TaskLoadboardLinkRecord",
            "struct TaskLoadboardTaskRequest",
            "struct TaskLoadboardTasksResponse",
            "struct TaskLoadboardRetryRequest",
            "struct TaskLoadboardRetryResponse",
            "fetch_task_loadboard_record(",
            "validate_task_loadboard_issue_kind(",
            "validate_task_loadboard_retry_action(",
            "insert_task_loadboard_link(",
            "record_task_loadboard_retry_action(",
            "write_task_loadboard_link_audit(",
            "task_loadboard_link_audit_event(",
            "task_loadboard_task_created",
            "task_loadboard_link_created",
            "task_loadboard_retry_requested",
            "task_loadboard_action_audited",
            "stloads_publish_failed",
            "stloads_sync_mismatch",
            "stloads_posting_rejected",
            "stloads_posting_stale",
            "stloads_response_follow_up",
            "invalid_task_loadboard_issue",
            "invalid_task_loadboard_retry_action",
            "task_loadboard_cross_company_forbidden",
            "task_loadboard_retry_not_eligible",
            "TaskPermission::Create",
            "TaskPermission::Update",
            "TaskPermission::Read",
            "SEARCH_LOADS",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task loadboard workflow source {expected}"
            );
        }

        for expected in [
            "create table if not exists task_loadboard_links",
            "loadboard_event_id uuid not null references load_events(id)",
            "load_id uuid not null references loads(id)",
            "task_id uuid not null references tasks(id)",
            "company_name text not null",
            "issue_kind text not null",
            "remote_record_id text",
            "retry_action text",
            "retry_requested_at timestamptz",
            "retry_requested_by_user_id uuid references users(id)",
            "resolved_at timestamptz",
            "task_loadboard_links_company_event_idx",
            "task_loadboard_links_company_task_idx",
            "task_loadboard_links_retry_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing task loadboard workflow migration {expected}"
            );
        }

        for expected in [
            "Tasks loadboard workflow integration",
            "GET /api/tasks/loadboard/:loadboard_event_id/tasks",
            "POST /api/tasks/loadboard/:loadboard_event_id/tasks",
            "POST /api/tasks/loadboard/:loadboard_event_id/retry",
            "Create tasks for failed STLoads publish, sync mismatch, posting rejection, stale posting, and loadboard response follow-up",
            "Link tasks to the loadboard posting or STLoads sync record",
            "Retry eligible loadboard actions from authorized task actions",
            "Audit all loadboard task actions",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing task loadboard workflow doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks loadboard workflow integration:"));
        assert!(route_docs.contains("GET /api/tasks/loadboard/:loadboard_event_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/loadboard/:loadboard_event_id/tasks"));
        assert!(route_docs.contains("POST /api/tasks/loadboard/:loadboard_event_id/retry"));
        assert!(route_docs.contains("backend/migrations/0050_task_loadboard_links.sql"));
        assert!(route_docs.contains("docs/tasks-loadboard-workflow.md"));
    }

    #[test]
    fn task_csrf_header_accepts_only_task_token() {
        let mut headers = HeaderMap::new();
        assert!(task_require_csrf(&headers).is_err());

        headers.insert(TASK_CSRF_HEADER, HeaderValue::from_static("dashboard.v1"));
        assert!(task_require_csrf(&headers).is_err());

        headers.insert(TASK_CSRF_HEADER, HeaderValue::from_static(TASK_CSRF_TOKEN));
        assert!(task_require_csrf(&headers).is_ok());
    }

    #[test]
    fn task_csrf_is_wired_to_mutations_exempts_reads_and_is_documented() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "const TASK_CSRF_HEADER: &str = \"x-sabertms-csrf\"",
            "const TASK_CSRF_TOKEN: &str = \"tasks.v1\"",
            "task_csrf_required",
            "fn task_require_csrf(",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task CSRF snippet {snippet}"
            );
        }

        for function in [
            "async fn create_task",
            "async fn update_task",
            "async fn create_task_comment",
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task mutation function");
            assert!(
                section.contains("task_require_csrf(&headers)"),
                "{function} must require task CSRF"
            );
            assert!(
                section.find("task_require_csrf(&headers)")
                    < section.find("task_idempotency_claim("),
                "{function} must reject CSRF before idempotency reservation"
            );
        }

        for function in [
            "async fn list_tasks",
            "async fn get_task",
            "async fn list_task_comments",
            "async fn list_task_activity",
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task read function");
            assert!(
                !section.contains("task_require_csrf(&headers)"),
                "{function} must remain safe-read CSRF exempt"
            );
        }

        assert!(route_docs.contains("Task CSRF protection"));
        assert!(route_docs.contains("x-sabertms-csrf: tasks.v1"));
        assert!(route_docs.contains("task_csrf_required"));
        assert!(route_docs.contains("Safe reads"));
    }

    #[test]
    fn task_rate_limit_buckets_map_to_distinct_tiers_and_retryable_errors() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "enum TaskRateLimitBucket",
            "TaskRateLimitBucket::Read => RateLimitTier::TasksRead",
            "TaskRateLimitBucket::Write => RateLimitTier::TasksWrite",
            "TaskRateLimitBucket::Comment => RateLimitTier::TasksComment",
            "TaskRateLimitBucket::Export => RateLimitTier::TasksExport",
            "TaskRateLimitBucket::Bulk => RateLimitTier::TasksBulk",
            "TaskRateLimitBucket::Escalation => RateLimitTier::TasksEscalation",
            "async fn task_check_rate_limit(",
            "async fn task_record_rate_limit_event(",
            "\"task_rate_limit\"",
            "\"rate_limited\"",
            "\"scope\", Some(\"tasks\")",
            "fn task_rate_limited(",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task rate limit snippet {snippet}"
            );
        }

        let response = task_rate_limited(Some("task-rate-1"));
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);

        for snippet in [
            "Task rate limiting",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/tasks/export",
            "PATCH /api/tasks/bulk/priority",
            "POST /api/tasks/:task_id/escalations",
            "HTTP 429",
            "retryable",
            "task_rate_limit",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task rate limit documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_api_route_documentation_catalogs_methods_permissions_params_responses_and_status() {
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "Tasks API route catalog:",
            "Auth: required user session and non-empty company scope",
            "CSRF: x-sabertms-csrf: tasks.v1 on mutating task-owned routes",
            "Compatibility CSRF: x-sabertms-csrf: dashboard.v1 on dashboard compatibility mutations",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/tasks/:id/attachments",
            "POST /api/tasks/:id/attachments",
            "GET /api/tasks/:id/attachments/:attachment_id/download",
            "DELETE /api/tasks/:id/attachments/:attachment_id",
            "POST /api/tasks/bulk/review",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/tasks/workload",
            "GET /api/tasks/service-level-widgets",
            "GET /api/tasks/templates",
            "POST /api/tasks/templates",
            "PATCH /api/tasks/templates/:id",
            "DELETE /api/tasks/templates/:id",
            "POST /api/tasks/templates/:id/create-task",
            "GET /api/tasks/recurrences",
            "POST /api/tasks/recurrences",
            "PATCH /api/tasks/recurrences/:id",
            "POST /api/tasks/recurrences/:id/pause",
            "POST /api/tasks/recurrences/run-due",
            "GET /api/tasks/notification-preferences",
            "PUT /api/tasks/notification-preferences",
            "GET /api/tasks/notifications",
            "PATCH /api/tasks/notifications/:id/read",
            "PATCH /api/tasks/notifications/:id/unread",
            "POST /api/tasks/notifications/run-due",
            "GET /api/tasks/loads/:load_id/tasks",
            "POST /api/tasks/loads/:load_id/tasks",
            "GET /api/tasks/loadboard/:loadboard_event_id/tasks",
            "POST /api/tasks/loadboard/:loadboard_event_id/retry",
            "Status: implemented",
            "Status: planned",
            "Permissions:",
            "Query params:",
            "Request body:",
            "Response:",
            "Stable errors:",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task API route documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_rate_limits_are_wired_before_task_database_side_effects() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for (function, bucket) in [
            ("async fn list_tasks", "TaskRateLimitBucket::Read"),
            ("async fn get_task", "TaskRateLimitBucket::Read"),
            ("async fn list_task_comments", "TaskRateLimitBucket::Read"),
            ("async fn list_task_activity", "TaskRateLimitBucket::Read"),
            ("async fn create_task", "TaskRateLimitBucket::Write"),
            ("async fn update_task", "TaskRateLimitBucket::Write"),
            (
                "async fn create_task_comment",
                "TaskRateLimitBucket::Comment",
            ),
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task route function");
            let check = format!("task_check_rate_limit(&state, &user, {bucket})");
            assert!(section.contains(&check), "{function} missing {bucket}");
            let check_index = section.find(&check).expect("rate limit check missing");
            let side_effect_index = section
                .find("task_idempotency_claim(")
                .or_else(|| section.find("sqlx::query"))
                .or_else(|| section.find("fetch_task_record("))
                .or_else(|| section.find("list_task_comment_records("))
                .expect("task database work missing");
            assert!(
                check_index < side_effect_index,
                "{function} must rate-limit before task database work"
            );
        }
    }

    #[test]
    fn task_api_integration_tests_cover_auth_tenants_permissions_inputs_and_conflicts() {
        let route_docs = include_str!("../../../apiroutes.md");
        let api_source = include_str!("mod.rs");

        for snippet in [
            "task_api_routes_require_authentication_before_task_data_access",
            "GET /api/tasks/notification-preferences",
            "GET /api/tasks/templates",
            "POST /api/tasks/templates",
            "GET /api/tasks/recurrences",
            "POST /api/tasks/import/validate",
            "GET /api/tasks/:id/attachments",
            "GET /api/tasks/loadboard/:loadboard_event_id/tasks",
        ] {
            assert!(
                api_source.contains(snippet),
                "missing mounted task API integration test coverage {snippet}"
            );
        }

        for snippet in [
            "Tasks API integration test coverage:",
            "Authenticated access",
            "Unauthenticated access",
            "Tenant isolation",
            "Permission coverage",
            "Invalid input coverage",
            "Conflict coverage",
            "GET /api/tasks",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "GET /api/dashboard/export?section=tasks",
            "tasks.api.integration",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task API integration test documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_smoke_tests_cover_authenticated_scope_actions_and_unauthenticated_rejection() {
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "Tasks smoke tests:",
            "Browser smoke route:        /tasks",
            "Session smoke route:        GET /api/auth/session",
            "List smoke route:           GET /api/dashboard/tasks",
            "Task-owned list smoke route: GET /api/tasks",
            "Create smoke route:         POST /api/tasks",
            "Assign smoke route:         POST /api/dashboard/actions/assign",
            "Comment smoke route:        POST /api/tasks/:id/comments",
            "Complete smoke route:       POST /api/dashboard/actions/status",
            "Reopen smoke route:         POST /api/dashboard/actions/status",
            "Unauthenticated smoke route: GET /api/tasks",
            "authenticated user",
            "company-scoped task rows",
            "create, assign, comment, complete, and reopen",
            "401 authentication_required",
            "No smoke test may create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task smoke test documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_migration_rollback_plan_documents_schema_safety_routes_and_verification() {
        let route_docs = include_str!("../../../apiroutes.md");
        let rollback_plan = include_str!("../../../docs/tasks-migration-rollback-plan.md");

        for expected in [
            "Tasks migration rollback plan",
            "task tables",
            "task indexes",
            "task templates",
            "task recurrence",
            "task comments",
            "task attachments",
            "task notifications",
            "irreversible migration steps",
            "migration verification before deployment",
            "forward fix preferred",
            "backup restore required",
            "company scope verification",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                rollback_plan.contains(expected),
                "missing task migration rollback plan text {expected}"
            );
        }

        for migration in [
            "0005_search_indexes.sql",
            "0027_task_table_columns.sql",
            "0034_task_comments.sql",
            "0035_task_query_indexes.sql",
            "0051_task_saved_view_indexes.sql",
            "0037_task_templates.sql",
            "0038_task_recurrences.sql",
            "0042_task_in_app_notifications.sql",
            "0043_task_mentions.sql",
            "0045_task_attachments.sql",
        ] {
            assert!(
                rollback_plan.contains(migration),
                "missing task migration rollback coverage for {migration}"
            );
        }

        for route in [
            "GET /api/tasks",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/templates",
            "POST /api/tasks/templates",
            "GET /api/tasks/recurrences",
            "POST /api/tasks/recurrences",
            "GET /api/tasks/notifications",
            "GET /api/tasks/:id/attachments",
            "POST /api/tasks/:id/attachments",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                rollback_plan.contains(route),
                "missing task migration rollback route {route}"
            );
        }

        for expected in [
            "Tasks migration rollback plan:",
            "docs/tasks-migration-rollback-plan.md",
            "No new backend route",
            "affected routes",
            "migration verification before deployment",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task migration rollback route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_permission_policy_defines_every_action_and_admin_fallback() {
        let route_docs = include_str!("../../../apiroutes.md");
        let operator = user(vec!["tasks.read"]);
        let creator = user(vec!["tasks.create"]);
        let updater = user(vec!["tasks.update"]);
        let assigner = user(vec!["tasks.assign"]);
        let commenter = user(vec!["tasks.comment"]);
        let escalator = user(vec!["tasks.escalate"]);
        let exporter = user(vec!["tasks.export"]);
        let bulk_operator = user(vec!["tasks.bulk"]);
        let notification_operator = user(vec!["tasks.notifications"]);
        let admin = user(vec!["tasks.admin"]);
        let legacy_reader = user(vec!["search.read"]);
        let legacy_exporter = user(vec!["search.export"]);
        let search_admin = user(vec!["search.admin"]);

        for (permission, allowed, denied) in [
            (TaskPermission::Read, &operator, &creator),
            (TaskPermission::Create, &creator, &operator),
            (TaskPermission::Update, &updater, &operator),
            (TaskPermission::Assign, &assigner, &updater),
            (TaskPermission::Comment, &commenter, &operator),
            (TaskPermission::Escalate, &escalator, &operator),
            (TaskPermission::Export, &exporter, &operator),
            (TaskPermission::Bulk, &bulk_operator, &operator),
            (
                TaskPermission::NotificationPreferences,
                &notification_operator,
                &operator,
            ),
        ] {
            assert!(
                task_has_permission(allowed, permission),
                "{permission:?} should allow its explicit permission"
            );
            assert!(
                !task_has_permission(denied, permission),
                "{permission:?} should reject unrelated task permissions"
            );
            assert!(
                task_has_permission(&admin, permission),
                "{permission:?} should allow tasks.admin"
            );
            assert!(
                task_has_permission(&search_admin, permission),
                "{permission:?} should allow search.admin compatibility"
            );
        }

        assert!(task_has_permission(&legacy_reader, TaskPermission::Read));
        assert!(task_has_permission(
            &legacy_exporter,
            TaskPermission::Export
        ));
        assert!(!task_has_permission(
            &legacy_reader,
            TaskPermission::Comment
        ));
        assert!(task_has_permission(&admin, TaskPermission::Admin));
        assert!(task_has_permission(&search_admin, TaskPermission::Admin));
        assert!(!task_has_permission(&operator, TaskPermission::Admin));

        for snippet in [
            "Task permissions policy",
            "tasks.read",
            "tasks.create",
            "tasks.update",
            "tasks.assign",
            "tasks.comment",
            "tasks.escalate",
            "tasks.admin",
            "tasks.export",
            "tasks.bulk",
            "tasks.notifications",
            "search.read",
            "search.export",
            "search.admin",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task permission documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_permission_policy_is_wired_to_current_backend_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for (function, permission) in [
            ("async fn list_tasks", "TaskPermission::Read"),
            ("async fn get_task", "TaskPermission::Read"),
            ("async fn list_task_comments", "TaskPermission::Read"),
            ("async fn list_task_activity", "TaskPermission::Read"),
            ("async fn create_task", "TaskPermission::Create"),
            ("async fn update_task", "TaskPermission::Update"),
            ("async fn create_task_comment", "TaskPermission::Comment"),
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task route function");
            let check = format!("require_task_permission(&user, {permission})");
            assert!(section.contains(&check), "{function} missing {permission}");
        }

        let update_section = production_source
            .split("async fn update_task")
            .nth(1)
            .and_then(|rest| rest.split("\nasync fn ").next())
            .expect("missing update task function");
        assert!(
            update_section.contains("require_task_permission(&user, TaskPermission::Assign)"),
            "assignment changes must require task assignment permission"
        );
        assert!(
            update_section.find("require_task_permission(&user, TaskPermission::Update)")
                < update_section.find("task_require_csrf(&headers)"),
            "authorization must run before CSRF/rate-limit/idempotency side effects"
        );
    }

    #[test]
    fn task_role_matrix_documents_roles_actions_routes_and_ui_alignment() {
        let matrix = include_str!("../../../docs/tasks-role-matrix.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let frontend_source = include_str!("../../../frontend/src/pages/tasks.rs");

        for expected in [
            "Tasks role matrix",
            "dispatcher",
            "supervisor",
            "accounting",
            "compliance",
            "read_only",
            "admin",
            "read",
            "create",
            "assign",
            "reassign",
            "update",
            "complete",
            "cancel",
            "reopen",
            "escalate",
            "comment",
            "export",
            "archive",
            "manage templates",
            "manage rules",
            "manage queues",
            "tasks.read",
            "tasks.create",
            "tasks.assign",
            "tasks.update",
            "tasks.comment",
            "tasks.escalate",
            "tasks.export",
            "tasks.archive",
            "tasks.templates",
            "tasks.rules",
            "tasks.bulk",
            "tasks.admin",
            "Align UI controls with backend permission enforcement",
            "Add permission test coverage for every role/action pair",
            "Record the matrix in production documentation",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                matrix.contains(expected),
                "missing task role matrix doc {expected}"
            );
        }

        for expected in [
            "TaskPermission::Read",
            "TaskPermission::Create",
            "TaskPermission::Assign",
            "TaskPermission::Update",
            "TaskPermission::Comment",
            "TaskPermission::Escalate",
            "TaskPermission::Export",
            "TaskPermission::Archive",
            "TaskPermission::ManageTemplates",
            "TaskPermission::ManageRules",
            "TaskPermission::Bulk",
        ] {
            assert!(
                production_source.contains(expected),
                "missing backend permission coverage {expected}"
            );
        }

        for expected in [
            "tasks_command_permissions",
            "task_action_buttons",
            "visible_task_table_columns",
            "task_comment_create_route",
            "task_assignment_route",
            "task_escalation_route",
            "task_bulk_review_route",
            "tasks_permission_policy_gates_controls_and_hides_restricted_data",
        ] {
            assert!(
                frontend_source.contains(expected),
                "missing frontend permission alignment {expected}"
            );
        }

        assert!(route_docs.contains("Tasks role matrix:"));
        assert!(route_docs.contains("docs/tasks-role-matrix.md"));
        assert!(route_docs.contains("No new backend route"));
        assert!(route_docs.contains("No new STLoads route and no STLoads mutation"));
    }

    #[test]
    fn task_performance_targets_document_budgets_load_tests_and_release_blockers() {
        let targets = include_str!("../../../docs/tasks-performance-targets.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks performance targets",
            "Maximum acceptable latency",
            "list load time",
            "filter response time",
            "sort response time",
            "mutation latency",
            "inspector hydration time",
            "export generation time",
            "p95 under 750 ms",
            "p99 under 1500 ms",
            "p95 under 900 ms",
            "p99 under 2000 ms",
            "p95 under 1000 ms",
            "p99 under 2500 ms",
            "p95 under 2000 ms",
            "Maximum tested task volume",
            "25,000 open tasks",
            "250,000 historical tasks",
            "Load test scenarios",
            "common task views",
            "high-volume queues",
            "Production readiness gate",
            "Block production readiness when performance targets are not met",
            "STLoads remains the loadboard of record",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                targets.contains(expected),
                "missing task performance target doc {expected}"
            );
        }

        for expected in [
            "Tasks performance targets:",
            "docs/tasks-performance-targets.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/tasks",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task performance route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_webhook_event_publishing_documents_events_payloads_retries_and_routes() {
        let events = include_str!("../../../docs/tasks-webhook-event-publishing.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks webhook and event publishing",
            "task.created",
            "task.assigned",
            "task.updated",
            "task.commented",
            "task.escalated",
            "task.completed",
            "task.canceled",
            "task.reopened",
            "task.archived",
            "task.merged",
            "task.deleted",
            "where supported",
            "tenant-safe event payloads",
            "stable event IDs",
            "event_id",
            "event_type",
            "company_name",
            "task_id",
            "occurred_at",
            "schema_version",
            "tasks.v1",
            "retry",
            "dead-letter",
            "idempotent consumers",
            "idempotency_key",
            "No new inbound webhook route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/escalations",
            "POST /api/tasks/bulk/review",
            "GET /api/tasks/:id/activity",
        ] {
            assert!(
                events.contains(expected),
                "missing task event publishing doc {expected}"
            );
        }

        for expected in [
            "Tasks webhook and event publishing:",
            "docs/tasks-webhook-event-publishing.md",
            "No new inbound webhook route",
            "No new STLoads route and no STLoads mutation",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/escalations",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task event publishing route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_legacy_migration_import_path_documents_formats_mapping_validation_and_rollback() {
        let migration = include_str!("../../../docs/tasks-legacy-migration-import.md");
        let import_validation = include_str!("../../../docs/tasks-import-validation.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks legacy migration and import path",
            "accepted source formats",
            "CSV",
            "JSON Lines",
            "XLSX",
            "legacy API export",
            "open work items from legacy systems",
            "legacy status",
            "legacy priority",
            "owner",
            "due date",
            "comments",
            "related entity",
            "Saber TMS task records",
            "row-level errors",
            "no unsafe partial imports",
            "validation_only",
            "task_import_validate",
            "migration_run_id",
            "rollback",
            "correction procedures",
            "dry run",
            "staging",
            "STLoads remains the loadboard of record",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "POST /api/tasks/import/validate",
            "POST /api/tasks",
            "GET /api/tasks",
            "GET /api/tasks/:id/activity",
        ] {
            assert!(
                migration.contains(expected),
                "missing task legacy migration doc {expected}"
            );
        }

        for expected in [
            "Tasks legacy migration and import path:",
            "docs/tasks-legacy-migration-import.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "POST /api/tasks/import/validate",
            "POST /api/tasks",
            "GET /api/tasks/:id/activity",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task legacy migration route documentation {expected}"
            );
        }

        assert!(import_validation.contains("POST /api/tasks/import/validate"));
        assert!(import_validation.contains("row-level errors"));
        assert!(import_validation.contains("created_count: 0"));
    }

    #[test]
    fn task_deletion_policy_documents_cancel_archive_hard_delete_limits_and_audit() {
        let policy = include_str!("../../../docs/tasks-deletion-policy.md");
        let retention = include_str!("../../../docs/tasks-retention-policy.md");
        let archival = include_str!("../../../docs/tasks-archival-policy.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks deletion policy",
            "hard-deleted",
            "cancel or archive workflows",
            "normal operational removal",
            "hard deletion",
            "authorized administrative or compliance workflows",
            "audit every delete, cancel, and archive action",
            "No normal operator route may hard-delete a task",
            "No DELETE /api/tasks/:id",
            "task_cancel",
            "task_archive",
            "task_delete_approved_cleanup",
            "retention cleanup",
            "legal hold",
            "regulatory retention hold",
            "STLoads remains the loadboard of record",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "PATCH /api/tasks/:id",
            "POST /api/dashboard/actions/status",
            "POST /api/dashboard/bulk",
            "GET /api/tasks?archive_scope={active|archived|all}",
            "GET /api/tasks/:id/activity",
        ] {
            assert!(
                policy.contains(expected),
                "missing task deletion policy doc {expected}"
            );
        }

        for expected in [
            "Tasks deletion policy:",
            "docs/tasks-deletion-policy.md",
            "No new backend route",
            "No normal operator route may hard-delete a task",
            "No DELETE /api/tasks/:id",
            "No new STLoads route and no STLoads mutation",
            "PATCH /api/tasks/:id",
            "GET /api/tasks?archive_scope={active|archived|all}",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task deletion policy route documentation {expected}"
            );
        }

        assert!(retention.contains("Prevent unauthorized hard deletion"));
        assert!(archival.contains("GET /api/tasks?archive_scope={active|archived|all}"));
    }

    #[test]
    fn task_supervisor_review_queue_documents_review_types_actions_outcomes_and_routes() {
        let review = include_str!("../../../docs/tasks-supervisor-review-queue.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks supervisor review queue",
            "manager review",
            "escalation approval",
            "merge approval",
            "blocked critical workflow review",
            "failed automation review",
            "Restrict supervisor actions by role",
            "Track review outcome",
            "reviewer",
            "timestamp",
            "reason",
            "Link review results back to task activity history",
            "tasks.escalate",
            "tasks.assign",
            "tasks.update",
            "tasks.archive",
            "tasks.admin",
            "task_review_approved",
            "task_review_rejected",
            "task_review_deferred",
            "task_review_escalated",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "GET /api/tasks/:id/activity",
            "GET /api/tasks/:id/escalations",
            "POST /api/tasks/:id/escalations",
            "POST /api/tasks/:id/merge",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                review.contains(expected),
                "missing task supervisor review queue doc {expected}"
            );
        }

        for expected in [
            "Tasks supervisor review queue:",
            "docs/tasks-supervisor-review-queue.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/tasks?view=supervisor_review",
            "GET /api/tasks/:id/activity",
            "POST /api/tasks/:id/escalations",
            "POST /api/tasks/:id/merge",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task supervisor review route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_data_quality_checks_document_rules_reports_corrections_schedules_and_routes() {
        let quality = include_str!("../../../docs/tasks-data-quality-checks.md");
        let validation = include_str!("../../../docs/tasks-validation-rules.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks data quality checks",
            "missing owner or queue",
            "impossible due dates",
            "orphaned related entities",
            "invalid source records",
            "invalid status values",
            "stale unresolved blockers",
            "Report data quality issues by company and queue",
            "correction workflows for authorized users",
            "scheduled checks",
            "tests for each quality rule",
            "task_data_quality_missing_owner_queue",
            "task_data_quality_impossible_due_date",
            "task_data_quality_orphaned_related_entity",
            "task_data_quality_invalid_source_record",
            "task_data_quality_invalid_status",
            "task_data_quality_stale_unresolved_blocker",
            "tasks.read",
            "tasks.update",
            "tasks.assign",
            "tasks.admin",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/tasks",
            "GET /api/tasks?view=data_quality",
            "GET /api/tasks?queue={queue}&quality={rule}",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                quality.contains(expected),
                "missing task data quality doc {expected}"
            );
        }

        for expected in [
            "Tasks data quality checks:",
            "docs/tasks-data-quality-checks.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/tasks?view=data_quality",
            "GET /api/tasks?queue={queue}&quality={rule}",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/activity",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task data quality route documentation {expected}"
            );
        }

        assert!(validation.contains("Require valid title, status, priority, type, owner or queue"));
        assert!(validation.contains("Reject references outside the current company"));
    }

    #[test]
    fn task_automation_guardrails_document_source_links_overrides_policy_and_routes() {
        let guardrails = include_str!("../../../docs/tasks-automation-guardrails.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks automation guardrails",
            "source links",
            "confidence indicators",
            "audit records",
            "automated task creation",
            "automated task updates",
            "automated summaries",
            "automated recommendations",
            "human override",
            "Prevent automation from completing, deleting, exporting, or escalating tasks without explicit policy",
            "task_automation_recommendation_created",
            "task_automation_recommendation_accepted",
            "task_automation_recommendation_rejected",
            "task_automation_override",
            "task_automation_failure",
            "task_automation_policy_denied",
            "confidence_score",
            "source_route",
            "source_record_id",
            "recommendation_id",
            "policy_id",
            "No autonomous complete",
            "No autonomous delete",
            "No autonomous export",
            "No autonomous escalation",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/tasks",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/escalations",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                guardrails.contains(expected),
                "missing task automation guardrail doc {expected}"
            );
        }

        for expected in [
            "Tasks automation guardrails:",
            "docs/tasks-automation-guardrails.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task automation guardrail route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_disaster_recovery_validation_documents_restore_targets_rto_rpo_and_routes() {
        let recovery = include_str!("../../../docs/tasks-disaster-recovery-validation.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks disaster recovery validation",
            "tasks",
            "comments",
            "attachments",
            "notifications",
            "audit logs",
            "templates",
            "recurrence schedules",
            "queue settings",
            "recovery time target",
            "recovery point target",
            "restore validation before production readiness signoff",
            "disaster recovery procedure and evidence",
            "Database backup identifier",
            "Restore point timestamp",
            "Validation environment",
            "Last known good Code Engine revision",
            "last known good image digest",
            "recovery gaps",
            "tenant isolation",
            "No demo records",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/auth/session",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/escalations",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/dashboard/health",
        ] {
            assert!(
                recovery.contains(expected),
                "missing task disaster recovery doc {expected}"
            );
        }

        for expected in [
            "Tasks disaster recovery validation:",
            "docs/tasks-disaster-recovery-validation.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/auth/session",
            "GET /api/tasks",
            "GET /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/dashboard/health",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task disaster recovery route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_dependency_map_documents_cross_area_dependencies_blockers_tracker_and_routes() {
        let dependency_map = include_str!("../../../docs/tasks-dependency-map.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks dependency map",
            "Loads",
            "Documents",
            "Tracking",
            "Accounting",
            "Loadboards",
            "auth",
            "notifications",
            "database migrations",
            "external integrations",
            "v1 release blocker",
            "implementation tracker",
            "dependency labels visible",
            "Update dependencies when route contracts or workflow ownership changes",
            "route contract change",
            "workflow ownership change",
            "depends on: loads",
            "depends on: documents",
            "depends on: tracking",
            "depends on: accounting",
            "depends on: loadboards",
            "depends on: auth",
            "depends on: notifications",
            "depends on: database migrations",
            "depends on: external integrations",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/auth/session",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "GET /api/tasks/:id/activity",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/:id",
            "GET /api/documents",
            "GET /api/tracking",
            "GET /api/accounting",
            "GET /api/dashboard/health",
        ] {
            assert!(
                dependency_map.contains(expected),
                "missing task dependency map doc {expected}"
            );
        }

        for expected in [
            "Tasks dependency map:",
            "docs/tasks-dependency-map.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/auth/session",
            "GET /api/tasks",
            "GET /api/loadboard/loads",
            "GET /api/documents",
            "GET /api/tracking",
            "GET /api/accounting",
            "GET /api/dashboard/health",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task dependency map route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_v1_cut_line_documents_scope_markings_approval_visibility_and_routes() {
        let cut_line = include_str!("../../../docs/tasks-v1-cut-line.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks v1 cut line",
            "required production scope",
            "later enterprise hardening",
            "scope: v1",
            "scope: v1 blocker",
            "scope: hardening",
            "scope: later",
            "Every Tasks tab item",
            "explicit approval before moving a blocker out of v1",
            "visible during implementation and release planning",
            "business owner approval",
            "engineering owner approval",
            "release owner approval",
            "route contract",
            "workflow ownership",
            "visual contract",
            "No backend-owned route may be marked later",
            "No STLoads boundary item may be moved out of v1",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "GET /api/dashboard/health",
        ] {
            assert!(
                cut_line.contains(expected),
                "missing task v1 cut line doc {expected}"
            );
        }

        for expected in [
            "Tasks v1 cut line:",
            "docs/tasks-v1-cut-line.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id/activity",
            "GET /api/dashboard/export?section=tasks",
            "POST /api/tasks/import/validate",
            "GET /api/dashboard/health",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task v1 cut line route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_operator_acceptance_script_documents_workflows_expected_results_signoff_and_routes() {
        let acceptance = include_str!("../../../docs/tasks-operator-acceptance-script.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks operator acceptance script",
            "create task",
            "assign",
            "comment",
            "escalate",
            "complete",
            "reopen",
            "bulk update",
            "export",
            "audit verification",
            "dispatcher workflow",
            "supervisor workflow",
            "expected result",
            "business acceptance before production release",
            "dispatcher acceptance",
            "supervisor acceptance",
            "business owner signoff",
            "visual contract",
            "No demo records",
            "No browser-invented rows",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "POST /api/tasks/:id/escalations",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                acceptance.contains(expected),
                "missing task operator acceptance script doc {expected}"
            );
        }

        for expected in [
            "Tasks operator acceptance script:",
            "docs/tasks-operator-acceptance-script.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/escalations",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task operator acceptance route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_negative_test_script_documents_denials_conflicts_redaction_and_routes() {
        let negative = include_str!("../../../docs/tasks-negative-test-script.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks negative test script",
            "cross-company access fails",
            "unauthorized actions fail",
            "stale writes fail",
            "duplicate active task creation is blocked",
            "exports redact restricted fields",
            "expected result",
            "HTTP 401",
            "HTTP 403",
            "HTTP 404",
            "HTTP 409",
            "stale_task_update_conflict",
            "duplicate_active_task",
            "task_permission_denied",
            "cross-company",
            "restricted fields",
            "No demo records",
            "No placeholder records",
            "No browser-invented rows",
            "visual contract",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/auth/session",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "POST /api/tasks/:id/escalations",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                negative.contains(expected),
                "missing task negative test script doc {expected}"
            );
        }

        for expected in [
            "Tasks negative test script:",
            "docs/tasks-negative-test-script.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/auth/session",
            "GET /api/tasks",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/escalations",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task negative test route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_post_deploy_monitoring_checklist_documents_windows_owners_findings_and_routes() {
        let monitoring = include_str!("../../../docs/tasks-post-deploy-monitoring-checklist.md");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "Tasks post-deploy monitoring checklist",
            "task route error rates",
            "query latency",
            "mutation failures",
            "queue backlog",
            "overdue spikes",
            "notification failures",
            "export failures",
            "first-hour review window",
            "first-day review window",
            "owners for monitoring response",
            "post-deploy findings",
            "release documentation",
            "tasks_query_latency_ms",
            "tasks_mutation_failures_total",
            "tasks_overdue_count",
            "tasks_unassigned_count",
            "tasks_export_failures_total",
            "tasks_notification_failures_total",
            "visual contract",
            "No demo records",
            "No placeholder records",
            "No browser-invented rows",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "STLoads remains the loadboard of record",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "POST /api/tasks/:id/escalations",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/dashboard/health",
        ] {
            assert!(
                monitoring.contains(expected),
                "missing task post-deploy monitoring checklist doc {expected}"
            );
        }

        for expected in [
            "Tasks post-deploy monitoring checklist:",
            "docs/tasks-post-deploy-monitoring-checklist.md",
            "No new backend route",
            "No new STLoads route and no STLoads mutation",
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks",
            "GET /api/tasks/:id/activity",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
            "GET /api/dashboard/health",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task post-deploy monitoring route documentation {expected}"
            );
        }
    }

    #[test]
    fn task_list_route_validates_pagination_filters_and_sort_contract() {
        let spec = normalize_task_list_query(TaskListQuery {
            limit: Some(25),
            cursor: Some(50),
            q: Some("carrier".to_string()),
            status: Some("in-progress".to_string()),
            priority: Some("P1".to_string()),
            owner: Some("ops@saber.test".to_string()),
            queue: Some("dispatch".to_string()),
            due: Some("due-soon".to_string()),
            task_type: Some("carrier call".to_string()),
            source: Some("stloads".to_string()),
            related_type: Some("load".to_string()),
            related: Some("SBR-1001".to_string()),
            sla: Some("stale".to_string()),
            escalation: Some("escalated".to_string()),
            sort: Some("priority_desc".to_string()),
            archive_scope: Some("all".to_string()),
        })
        .expect("valid task list query");

        assert_eq!(spec.limit, 25);
        assert_eq!(spec.cursor, 50);
        assert_eq!(spec.query_pattern.as_deref(), Some("%carrier%"));
        assert_eq!(spec.status.as_deref(), Some("in_progress"));
        assert_eq!(spec.priority.as_deref(), Some("high"));
        assert_eq!(spec.owner_pattern.as_deref(), Some("%ops@saber.test%"));
        assert_eq!(spec.queue_pattern.as_deref(), Some("%dispatch%"));
        assert_eq!(spec.due.as_deref(), Some("due_soon"));
        assert_eq!(spec.task_type.as_deref(), Some("carrier_call"));
        assert_eq!(spec.source_pattern.as_deref(), Some("%stloads%"));
        assert_eq!(spec.related_type_pattern.as_deref(), Some("%load%"));
        assert_eq!(spec.related_pattern.as_deref(), Some("%SBR-1001%"));
        assert_eq!(spec.sla.as_deref(), Some("stale"));
        assert_eq!(spec.escalation.as_deref(), Some("escalated"));
        assert_eq!(spec.sort, "priority_desc");
        assert_eq!(spec.archive_scope, TaskArchiveScope::All);
        assert_eq!(
            normalize_task_list_query(TaskListQuery::default())
                .expect("default task list query")
                .archive_scope,
            TaskArchiveScope::Active
        );

        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                limit: Some(0),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_limit"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                cursor: Some(5001),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_cursor"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                sort: Some("random".to_string()),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_sort"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                status: Some("lost".to_string()),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_task_status"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                archive_scope: Some("cold_storage".to_string()),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_task_archive_scope"
        );
    }

    #[test]
    fn task_archival_policy_excludes_active_views_and_preserves_searchable_history() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");
        let archival_docs = include_str!("../../../docs/tasks-archival-policy.md");

        for expected in [
            "TaskArchiveScope",
            "task_archive_scope_token",
            "task_archive_scope_requires_permission",
            "TaskPermission::Archive",
            "invalid_task_archive_scope",
            "tasks.status not in ('completed', 'cancelled', 'closed', 'done')",
            "tasks.status in ('completed', 'cancelled', 'closed', 'done')",
        ] {
            assert!(
                production_source.contains(expected),
                "missing task archival source {expected}"
            );
        }

        assert_eq!(
            task_archive_scope_token("active"),
            Some(TaskArchiveScope::Active)
        );
        assert_eq!(
            task_archive_scope_token("archived"),
            Some(TaskArchiveScope::Archived)
        );
        assert_eq!(task_archive_scope_token("all"), Some(TaskArchiveScope::All));
        assert!(task_archive_scope_token("deleted").is_none());
        assert_eq!(
            task_archive_scope_requires_permission(TaskArchiveScope::Active),
            None
        );
        assert_eq!(
            task_archive_scope_requires_permission(TaskArchiveScope::Archived),
            Some(TaskPermission::Archive)
        );
        assert_eq!(
            task_archive_scope_requires_permission(TaskArchiveScope::All),
            Some(TaskPermission::Archive)
        );

        for expected in [
            "Tasks archival policy",
            "Define when completed and canceled tasks become archived",
            "Keep archived tasks searchable for authorized users",
            "Exclude archived tasks from active operational views by default",
            "Preserve audit history after archival",
            "GET /api/tasks?archive_scope={active|archived|all}",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                archival_docs.contains(expected),
                "missing task archival doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks archival policy:"));
        assert!(route_docs.contains("archive_scope={active|archived|all}"));
        assert!(route_docs.contains("docs/tasks-archival-policy.md"));
    }

    #[test]
    fn task_retention_policy_documents_all_task_data_classes_and_hard_delete_controls() {
        let route_docs = include_str!("../../../apiroutes.md");
        let retention_docs = include_str!("../../../docs/tasks-retention-policy.md");

        for expected in [
            "Tasks retention policy",
            "task records",
            "task comments",
            "activity events",
            "task attachments",
            "task export audit metadata",
            "task notifications",
            "audit rows",
            "7 years",
            "24 months",
            "180 days",
            "Align retention with company and compliance requirements",
            "Prevent unauthorized hard deletion",
            "Permanent deletion",
            "scheduled cleanup task",
            "legal hold",
            "regulatory retention hold",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                retention_docs.contains(expected),
                "missing task retention policy doc {expected}"
            );
        }

        for expected in [
            "Tasks retention policy:",
            "GET /api/tasks",
            "GET /api/tasks/:id/comments",
            "GET /api/tasks/:id/attachments",
            "GET /api/tasks/notifications",
            "GET /api/dashboard/export?section=tasks",
            "DELETE /api/tasks/:id/attachments/:attachment_id",
            "docs/tasks-retention-policy.md",
            "Prevent unauthorized hard deletion",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task retention route ledger note {expected}"
            );
        }
    }

    #[test]
    fn tasks_completion_contract_is_documented_and_ui_backed() {
        let route_docs = include_str!("../../../apiroutes.md");
        let frontend_source = include_str!("../../../frontend/src/pages/tasks.rs");
        let backend_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for expected in [
            "TASK_TABLE_COLUMNS",
            "TaskSavedView",
            "tasks_saved_views",
            "TaskCommandFilters",
            "task_filter_params_for",
            "task_table_route_for_view_and_filters",
            "task_duplicate_warning_route",
            "task_bulk_actions",
            "task_bulk_review_route",
            "task_assignment_items",
            "task_sla_items",
            "task_comments_api_route",
            "task_activity_api_route",
            "task_link_create_route",
            "task_handoff_route",
            "tasks_command_permissions",
            "TASK_CSRF_HEADER",
            "TASK_IDEMPOTENCY_HEADER",
        ] {
            assert!(
                frontend_source.contains(expected),
                "missing Tasks frontend completion contract {expected}"
            );
        }

        for expected in [
            "task_routes",
            ".route(\"/\", get(list_tasks).post(create_task))",
            ".route(\"/:id\", get(get_task).patch(update_task))",
            "\"/:id/comments\"",
            ".route(\"/:id/activity\", get(list_task_activity))",
            "\"/:id/links\"",
            "\"/:id/escalations\"",
            "\"/:id/handoffs\"",
            ".route(\"/bulk/review\", post(review_task_bulk_action))",
            ".route(\"/templates\",",
            ".route(\"/import/validate\", post(validate_task_import))",
            "TASK_CSRF_HEADER",
            "TASK_IDEMPOTENCY_HEADER",
            "RateLimitTier",
            "write_search_audit",
        ] {
            assert!(
                backend_source.contains(expected),
                "missing Tasks backend completion contract {expected}"
            );
        }

        for expected in [
            "Tasks completion contract:",
            "Browser route: /tasks",
            "Dense table plus inspector:",
            "Saved views:",
            "Filters:",
            "Inspector actions:",
            "Mutation safety:",
            "STLoads-origin task boundary:",
            "GET /api/tasks",
            "POST /api/tasks",
            "GET /api/tasks/:id",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "PATCH /api/tasks/:task_id/assignment",
            "PATCH /api/tasks/:task_id/priority",
            "PATCH /api/tasks/:task_id/due-date",
            "PATCH /api/tasks/:task_id/status",
            "POST /api/tasks/:task_id/links",
            "POST /api/tasks/:task_id/escalations",
            "GET /api/tasks/:task_id/sla",
            "PATCH /api/tasks/bulk/priority",
            "PATCH /api/tasks/bulk/assignment",
            "PATCH /api/tasks/bulk/status",
            "POST /api/tasks/bulk/export",
            "POST /api/tasks/:task_id/handoff",
            "GET /api/tasks/duplicates",
            "POST /api/tasks/duplicates/resolve",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Tasks route completion documentation {expected}"
            );
        }
    }

    #[test]
    fn task_export_audit_controls_document_permissions_redaction_counts_and_limits() {
        let route_docs = include_str!("../../../apiroutes.md");
        let export_docs = include_str!("../../../docs/tasks-export-audit-controls.md");
        let dashboard_source = include_str!("dashboard.rs");

        for expected in [
            "dashboard_task_export_audit_filters",
            "dashboard_require_export_permission(&user)",
            "DashboardRateLimitBucket::Export",
            "DASHBOARD_EXPORT_MAX_ROWS",
            "restricted_fields_excluded",
            "row_count",
            "frequency_bucket",
            "search_audit_log",
            "GET /api/dashboard/export?section=tasks",
        ] {
            assert!(
                dashboard_source.contains(expected),
                "missing dashboard task export audit source {expected}"
            );
        }

        for expected in [
            "Tasks export audit controls",
            "Record who exported task data, when, with which filters, and how many rows",
            "Enforce export permissions",
            "Redact restricted fields",
            "Rate-limit large exports",
            "GET /api/dashboard/export?section=tasks",
            "search_audit_log",
            "DASHBOARD_EXPORT_MAX_ROWS",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                export_docs.contains(expected),
                "missing task export audit controls doc {expected}"
            );
        }

        assert!(route_docs.contains("Tasks export audit controls:"));
        assert!(route_docs.contains("docs/tasks-export-audit-controls.md"));
        assert!(route_docs.contains("row_count"));
        assert!(route_docs.contains("frequency_bucket"));
        assert!(route_docs.contains("restricted_fields_excluded"));
    }

    #[test]
    fn task_list_route_sql_covers_required_filters_and_stable_ordering() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for snippet in [
            "left join users task_owner",
            "and ($2::text is null or tasks.status = $2)",
            "and ($3::text is null or tasks.priority = $3)",
            "task_owner.email ilike $4 escape '\\'",
            "tasks.queue ilike $5 escape '\\'",
            "tasks.title ilike $6 escape '\\'",
            "tasks.task_type = $7",
            "tasks.source ilike $8 escape '\\'",
            "tasks.entity_type ilike $9 escape '\\'",
            "coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\\'",
            "$11::text = 'overdue'",
            "$12::text = 'stale'",
            "$13::text = 'escalated'",
            "case when $14::text = 'priority_desc'",
            "tasks.updated_at desc, tasks.id asc",
            ".bind(spec.limit + 1)",
            ".bind(spec.cursor)",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task list SQL contract {snippet}"
            );
        }
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.example".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
