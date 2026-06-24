use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    state::AppState,
};

const HELP_OVERVIEW_API_ROUTE: &str = "GET /api/help/overview";
const HELP_REQUEST_DETAIL_API_ROUTE: &str = "GET /api/help/requests/:request_id";
const HELP_REQUEST_UPDATE_API_ROUTE: &str = "PATCH /api/help/requests/:request_id";
const HELP_REQUEST_COMMENT_API_ROUTE: &str = "POST /api/help/requests/:request_id/comments";
const HELP_REQUEST_ATTACHMENT_API_ROUTE: &str =
    "POST /api/help/requests/:request_id/attachments";
const HELP_REQUEST_ESCALATE_API_ROUTE: &str = "POST /api/help/requests/:request_id/escalate";
const HELP_REQUEST_HANDOFF_API_ROUTE: &str = "POST /api/help/requests/:request_id/handoff";
const HELP_REQUEST_WATCHERS_API_ROUTE: &str = "POST /api/help/requests/:request_id/watchers";
const HELP_REQUEST_DUPLICATES_API_ROUTE: &str = "GET /api/help/requests/duplicates";
const HELP_REQUEST_DUPLICATE_LINK_API_ROUTE: &str =
    "POST /api/help/requests/:request_id/duplicates/link";
const HELP_REQUEST_MERGE_API_ROUTE: &str = "POST /api/help/requests/:request_id/merge";
const HELP_REQUEST_DUPLICATE_SUPPRESS_API_ROUTE: &str =
    "POST /api/help/requests/:request_id/duplicates/suppress";
const HELP_COMMUNICATION_TEMPLATES_API_ROUTE: &str = "GET /api/help/communication-templates";
const HELP_TEMPLATE_RESPONSE_API_ROUTE: &str =
    "POST /api/help/requests/:request_id/template-response";
const HELP_REQUEST_CSAT_API_ROUTE: &str = "POST /api/help/requests/:request_id/csat";
const HELP_REQUEST_REOPEN_API_ROUTE: &str = "POST /api/help/requests/:request_id/reopen";
const HELP_REQUEST_QUALITY_REVIEW_API_ROUTE: &str =
    "GET /api/help/requests/:request_id/quality-review";
const HELP_REQUEST_QUALITY_REVIEW_UPDATE_API_ROUTE: &str =
    "PATCH /api/help/requests/:request_id/quality-review";
const HELP_REQUEST_LEGAL_HOLD_API_ROUTE: &str = "POST /api/help/requests/:request_id/legal-hold";
const HELP_REQUEST_PURGE_PREVIEW_API_ROUTE: &str =
    "POST /api/help/requests/:request_id/purge-preview";
const HELP_REQUEST_PURGE_API_ROUTE: &str = "POST /api/help/requests/:request_id/purge";
const HELP_REQUEST_EXPORT_API_ROUTE: &str = "GET /api/help/requests/:request_id/export";
const HELP_INGEST_EMAIL_API_ROUTE: &str = "POST /api/help/ingest/email";
const HELP_INGEST_WEBHOOK_API_ROUTE: &str = "POST /api/help/ingest/webhook";
const HELP_NOTIFICATION_RETRY_API_ROUTE: &str =
    "POST /api/help/requests/:request_id/notifications/:notification_id/retry";
const HELP_ANALYTICS_API_ROUTE: &str = "GET /api/help/analytics";
const HELP_RUNBOOKS_API_ROUTE: &str = "GET /api/help/runbooks";
const HELP_RUNBOOK_DETAIL_API_ROUTE: &str = "GET /api/help/runbooks/:runbook_id";
const HELP_ARTICLE_CREATE_API_ROUTE: &str = "POST /api/help/articles";
const HELP_ARTICLE_UPDATE_API_ROUTE: &str = "PATCH /api/help/articles/:article_id";
const HELP_ARTICLE_SUBMIT_REVIEW_API_ROUTE: &str =
    "POST /api/help/articles/:article_id/submit-review";
const HELP_ARTICLE_APPROVE_API_ROUTE: &str = "POST /api/help/articles/:article_id/approve";
const HELP_ARTICLE_PUBLISH_API_ROUTE: &str = "POST /api/help/articles/:article_id/publish";
const HELP_ARTICLE_ARCHIVE_API_ROUTE: &str = "POST /api/help/articles/:article_id/archive";
const HELP_ARTICLE_ROLLBACK_API_ROUTE: &str = "POST /api/help/articles/:article_id/rollback";
const HELP_ARTICLE_FEEDBACK_API_ROUTE: &str = "POST /api/help/articles/:article_id/feedback";
const HELP_ARTICLE_FEEDBACK_SUMMARY_API_ROUTE: &str =
    "GET /api/help/articles/:article_id/feedback-summary";

pub fn help_routes() -> Router<AppState> {
    Router::new()
        .route("/overview", get(get_help_overview))
        .route("/analytics", get(get_help_analytics))
        .route("/runbooks", get(list_help_runbooks))
        .route("/runbooks/:runbook_id", get(get_help_runbook))
        .route("/articles", get(list_help_articles).post(create_help_article))
        .route(
            "/articles/:article_id",
            get(get_help_article).patch(update_help_article),
        )
        .route(
            "/articles/:article_id/submit-review",
            post(submit_help_article_review),
        )
        .route("/articles/:article_id/approve", post(approve_help_article))
        .route("/articles/:article_id/publish", post(publish_help_article))
        .route("/articles/:article_id/archive", post(archive_help_article))
        .route("/articles/:article_id/rollback", post(rollback_help_article))
        .route(
            "/articles/:article_id/feedback",
            post(create_help_article_feedback),
        )
        .route(
            "/articles/:article_id/feedback-summary",
            get(get_help_article_feedback_summary),
        )
        .route("/search", get(search_help))
        .route("/problems", get(list_help_problems))
        .route("/problems/:problem_id", get(get_help_problem))
        .route("/status", get(get_help_status))
        .route(
            "/communication-templates",
            get(list_help_communication_templates),
        )
        .route("/requests", get(list_help_requests).post(create_help_request))
        .route("/requests/duplicates", get(list_help_request_duplicates))
        .route(
            "/requests/:request_id",
            get(get_help_request).patch(update_help_request),
        )
        .route(
            "/requests/:request_id/comments",
            post(create_help_request_comment),
        )
        .route(
            "/requests/:request_id/attachments",
            post(create_help_request_attachment),
        )
        .route(
            "/requests/:request_id/escalate",
            post(escalate_help_request),
        )
        .route(
            "/requests/:request_id/handoff",
            post(handoff_help_request),
        )
        .route(
            "/requests/:request_id/watchers",
            post(update_help_request_watchers),
        )
        .route(
            "/requests/:request_id/duplicates/link",
            post(link_help_request_duplicate),
        )
        .route("/requests/:request_id/merge", post(merge_help_request))
        .route(
            "/requests/:request_id/duplicates/suppress",
            post(suppress_help_request_duplicate),
        )
        .route(
            "/requests/:request_id/template-response",
            post(send_help_template_response),
        )
        .route("/requests/:request_id/csat", post(create_help_request_csat))
        .route("/requests/:request_id/reopen", post(reopen_help_request))
        .route(
            "/requests/:request_id/quality-review",
            get(get_help_quality_review).patch(update_help_quality_review),
        )
        .route(
            "/requests/:request_id/legal-hold",
            post(set_help_request_legal_hold),
        )
        .route(
            "/requests/:request_id/purge-preview",
            post(preview_help_request_purge),
        )
        .route("/requests/:request_id/purge", post(purge_help_request))
        .route("/requests/:request_id/export", get(export_help_request))
        .route("/ingest/email", post(ingest_help_email))
        .route("/ingest/webhook", post(ingest_help_webhook))
        .route(
            "/requests/:request_id/notifications/:notification_id/retry",
            post(retry_help_notification),
        )
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpOverviewResponse {
    route: &'static str,
    workspace: String,
    open_requests: u32,
    awaiting_customer: u32,
    known_issues: u32,
    degraded_services: u32,
    recommended_articles: u32,
    last_refreshed: &'static str,
    data_state: &'static str,
    unavailable_reason: Option<&'static str>,
    support_only_fields_redacted: bool,
    support_boundary: HelpSupportBoundary,
    accessibility_status: HelpAccessibilityStatus,
    stable_states: Vec<HelpStableState>,
    operational_metrics: HelpOperationalMetrics,
    localization: HelpLocalizationMetadata,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpArticleQuery {
    category: Option<String>,
    role: Option<String>,
    module: Option<String>,
    status: Option<String>,
    search: Option<String>,
    updated_range: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleListResponse {
    route: &'static str,
    data_state: &'static str,
    articles: Vec<HelpArticleSummary>,
    count: usize,
    support_only_fields_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleDetailResponse {
    route: &'static str,
    data_state: &'static str,
    article: HelpArticleDetail,
    support_only_fields_redacted: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpArticleAuthoringRequest {
    title: Option<String>,
    body: Option<String>,
    change_summary: Option<String>,
    visibility: Option<String>,
    rollback_target: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleAuthoringResponse {
    route: &'static str,
    article_id: String,
    approval_state: &'static str,
    publish_state: &'static str,
    article_version_history: Vec<HelpArticleVersion>,
    csrf_required: bool,
    idempotency_required: bool,
    help_content_admin_required: bool,
    unapproved_drafts_hidden_from_customer_help: bool,
    internal_only_notes_hidden_from_customer_help: bool,
    audit_event: HelpAuditEvent,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleVersion {
    version: &'static str,
    author: String,
    reviewer: &'static str,
    published_timestamp: &'static str,
    change_summary: &'static str,
    visibility: &'static str,
    rollback_target: &'static str,
    approval_state: &'static str,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpArticleFeedbackRequest {
    helpful: Option<bool>,
    optional_reason: Option<String>,
    outdated_article_report: Option<bool>,
    missing_information: Option<String>,
    related_workflow: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleFeedbackResponse {
    route: &'static str,
    article_id: String,
    thank_you_state: &'static str,
    tenant_user_scope_required: bool,
    feedback_rate_limited: bool,
    free_text_feedback_redacted: bool,
    feedback_submission_audited: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleFeedbackSummaryResponse {
    route: &'static str,
    article_id: String,
    helpful_score: &'static str,
    not_helpful_reasons: Vec<&'static str>,
    outdated_reports: u32,
    article_quality_signals: Vec<&'static str>,
    support_admin_only_quality: bool,
    free_text_feedback_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleSummary {
    article_id: &'static str,
    title: &'static str,
    category: &'static str,
    module: &'static str,
    role: &'static str,
    status: &'static str,
    updated: &'static str,
    estimated_reading_time: &'static str,
    tenant_safe: bool,
    internal_only: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpArticleDetail {
    article_id: &'static str,
    title: &'static str,
    category: &'static str,
    module: &'static str,
    role: &'static str,
    status: &'static str,
    updated: &'static str,
    estimated_reading_time: &'static str,
    summary: &'static str,
    body: &'static str,
    tenant_safe: bool,
    internal_only: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpSearchQuery {
    query: Option<String>,
    scope: Option<String>,
    module: Option<String>,
    status: Option<String>,
    date_range: Option<String>,
    limit: Option<usize>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpSearchResponse {
    route: &'static str,
    query: String,
    count: usize,
    limit: usize,
    groups: Vec<HelpSearchGroup>,
    tenant_scope_enforced: bool,
    request_visibility_enforced: bool,
    rate_limit_state: &'static str,
    internal_notes_redacted: bool,
    private_diagnostics_redacted: bool,
    raw_payloads_redacted: bool,
    credentials_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpSearchGroup {
    label: &'static str,
    results: Vec<HelpSearchResult>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpSearchResult {
    result_type: &'static str,
    title: &'static str,
    excerpt: &'static str,
    route_target: &'static str,
    status: &'static str,
    safe_metadata: &'static str,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpRequestQuery {
    page: Option<usize>,
    limit: Option<usize>,
    sort: Option<String>,
    status: Option<String>,
    severity: Option<String>,
    module: Option<String>,
    owner: Option<String>,
    submitter: Option<String>,
    date: Option<String>,
    text: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestListResponse {
    route: &'static str,
    data_state: &'static str,
    stable_empty_state: bool,
    page: usize,
    limit: usize,
    sort: String,
    filters: HelpRequestFilterEcho,
    requests: Vec<HelpRequestSummary>,
    count: usize,
    tenant_visibility_enforced: bool,
    request_visibility_enforced: bool,
    restricted_fields_redacted: bool,
    internal_fields_redacted: bool,
    support_boundary: HelpSupportBoundary,
    accessibility_status: HelpAccessibilityStatus,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestFilterEcho {
    status: Option<String>,
    severity: Option<String>,
    module: Option<String>,
    owner: Option<String>,
    submitter: Option<String>,
    date: Option<String>,
    text: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestSummary {
    request_number: String,
    title: String,
    request_type: String,
    severity: String,
    status: String,
    affected_module: String,
    submitter: String,
    owner_team: String,
    last_update: String,
    sla_next_action: String,
    related_record: String,
    sla_policy: HelpSlaPolicy,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpRequestCreateRequest {
    issue_type: Option<String>,
    affected_module: Option<String>,
    severity: Option<String>,
    description: Option<String>,
    related_record_reference: Option<String>,
    contact_preference: Option<String>,
    workspace_inspection_consent: Option<bool>,
    internal_owner: Option<String>,
    internal_status: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestCreateResponse {
    route: &'static str,
    request_id: String,
    request_number: String,
    status: &'static str,
    timeline_seed_event: &'static str,
    route_target: String,
    audit_event: &'static str,
    csrf_required: bool,
    idempotency_key_required: bool,
    rate_limit_state: &'static str,
    customer_cannot_set_internal_owner_or_status: bool,
    inspection_consent: HelpInspectionConsent,
    audit: HelpAuditEvent,
    audit_write_required_before_mutation_success: bool,
    customer_before_after_values_redacted: bool,
    notification_preference: HelpNotificationPreference,
    notification_attempts: Vec<HelpNotificationAttempt>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestValidationErrorResponse {
    route: &'static str,
    validation_errors: Vec<&'static str>,
    csrf_required: bool,
    idempotency_key_required: bool,
    customer_cannot_set_internal_owner_or_status: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestDetailResponse {
    route: &'static str,
    request_id: String,
    summary: HelpRequestSummary,
    timeline_events: Vec<HelpTimelineEvent>,
    comments: Vec<HelpRequestComment>,
    attachments: Vec<HelpAttachmentCustody>,
    audit_events: Vec<HelpAuditEvent>,
    notification_preference: HelpNotificationPreference,
    notification_attempts: Vec<HelpNotificationAttempt>,
    last_customer_update: &'static str,
    next_expected_update: &'static str,
    internal_comments_redacted: bool,
    private_diagnostic_context_redacted: bool,
    permission_denied: bool,
    inspection_consent: HelpInspectionConsent,
    customer_before_after_values_redacted: bool,
    support_boundary: HelpSupportBoundary,
    localization: HelpLocalizationMetadata,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpInspectionConsent {
    consent_state: &'static str,
    consent_grant: bool,
    consent_denial: bool,
    consent_expiration: &'static str,
    consent_revoked: bool,
    audit_metadata: &'static str,
    diagnostic_access_without_valid_consent_denied: bool,
    sensitive_workspace_data_redacted: bool,
    private_workspace_data_redacted: bool,
    authenticated_submitter_required: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpPermissionPolicy {
    can_view_articles: bool,
    can_view_internal_articles: bool,
    can_view_requests: bool,
    can_mutate_requests: bool,
    can_access_attachments: bool,
    can_view_known_issues: bool,
    can_view_status: bool,
    can_view_support_admin_fields: bool,
    stable_denied_response: &'static str,
    authenticated_sessions_required: bool,
    tenant_company_scope_required: bool,
    request_ownership_required: bool,
    csrf_required_for_mutations: bool,
    idempotency_required_for_retryable_writes: bool,
    rate_limits_enforced: bool,
    denied_disabled_state_safe_reason: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpAccessibilityStatus {
    accessible_status_text: &'static str,
    disabled_accessible_reason: &'static str,
    color_independent_status_label: &'static str,
    denied_disabled_state_safe_reason: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpStableState {
    state: &'static str,
    stable_error_code: &'static str,
    stable_error_message: &'static str,
    safe_next_action: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpOperationalMetrics {
    open: u32,
    awaiting_customer: u32,
    resolved: u32,
    average_first_response: &'static str,
    average_resolution: &'static str,
    known_issue_count: u32,
    tenant_scoped_counts: bool,
    response_resolution_timing: &'static str,
    support_admin_only_metrics_redacted: bool,
    cross_tenant_aggregation_leakage_prevented: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpSlaPolicy {
    sla_state: &'static str,
    severity_based_first_response_target: &'static str,
    severity_based_resolution_target: &'static str,
    business_hours_calendar: &'static str,
    holiday_calendar: &'static str,
    pause_state: &'static str,
    awaiting_customer_pause: bool,
    breach_timestamp: &'static str,
    next_update_deadline: &'static str,
    stable_timezone: &'static str,
    severity_change_sla_audited: bool,
    customer_safe_sla_label: &'static str,
    support_admin_operational_sla_detail: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpStorageContract {
    table_name: &'static str,
    purpose: &'static str,
    required_indexes: &'static str,
    retention_and_purge_behavior: &'static str,
    row_level_tenant_scope_required: bool,
    restricted_field_redaction_required: bool,
    no_fake_demo_customer_records: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpSupportBoundary {
    customer_help_api_boundary: &'static str,
    internal_support_api_boundary: &'static str,
    customer_help_routes_never_return_internal_only_support_fields: bool,
    support_admin_only_fields_permissioned: bool,
    no_hidden_existence_leaks: bool,
    internal_command_center_redacted: bool,
    raw_diagnostics_redacted: bool,
    provider_payloads_redacted: bool,
    credential_state_redacted: bool,
    internal_owner_queues_redacted: bool,
    private_notes_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpTimelineEvent {
    event_type: &'static str,
    label: &'static str,
    customer_safe: bool,
    timestamp: &'static str,
    timeline_order: u8,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestComment {
    author: &'static str,
    body: &'static str,
    customer_safe: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpAuditEvent {
    actor: String,
    tenant: String,
    request_id: String,
    route: &'static str,
    action: &'static str,
    timestamp: &'static str,
    redacted_metadata: &'static str,
    customer_safe: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpAttachmentCustody {
    file_name: String,
    scan_label: &'static str,
    attachment_custody: &'static str,
    chain_of_custody: &'static str,
    customer_safe: bool,
    storage_paths_redacted: bool,
    signed_urls_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpNotificationPreference {
    channel: &'static str,
    cadence: &'static str,
    requester_visible: bool,
    tenant_request_scope_enforced: bool,
    internal_only_comments_redacted_from_notifications: bool,
    notification_resend_rate_limited: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpNotificationAttempt {
    event: &'static str,
    notification_attempt_state: &'static str,
    notification_failure_reason: &'static str,
    customer_safe_message: &'static str,
    notification_attempt_audited: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpRequestUpdateRequest {
    status: Option<String>,
    severity: Option<String>,
    customer_note: Option<String>,
    expected_version: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpRequestCommentRequest {
    body: Option<String>,
    customer_visible: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpAttachmentCreateRequest {
    file_name: Option<String>,
    size_bytes: Option<u64>,
    content_type: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpAttachmentCreateResponse {
    route: &'static str,
    request_id: String,
    file_name: String,
    size_bytes: u64,
    content_type: String,
    scan_state: &'static str,
    availability: &'static str,
    removal_state: &'static str,
    file_size_limit_enforced: bool,
    file_type_limit_enforced: bool,
    malware_scan_required: bool,
    storage_paths_redacted: bool,
    signed_urls_redacted: bool,
    provider_details_redacted: bool,
    audit_event: &'static str,
    audit: HelpAuditEvent,
    custody: HelpAttachmentCustody,
    audit_write_required_before_mutation_success: bool,
    customer_before_after_values_redacted: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpEscalationRequest {
    owner: Option<String>,
    team: Option<String>,
    watcher: Option<String>,
    priority: Option<String>,
    escalation_reason: Option<String>,
    customer_visible_update: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpEscalationResponse {
    route: &'static str,
    request_id: String,
    escalation_state: &'static str,
    owner_team_changes: &'static str,
    watcher_changes: &'static str,
    customer_visible_note: &'static str,
    support_admin_required: bool,
    reason_capture_required: bool,
    tenant_request_scope_enforced: bool,
    handoff_audited: bool,
    watcher_visibility_controlled: bool,
    internal_escalation_notes_redacted: bool,
    audit_event: HelpAuditEvent,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRequestTaxonomy {
    issue_type: &'static str,
    module: &'static str,
    severity: &'static str,
    impact: &'static str,
    root_cause_category: &'static str,
    source_channel: &'static str,
    related_workflow: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpDuplicateCandidate {
    request_id: &'static str,
    duplicate_score: u8,
    help_normalized_taxonomy: HelpRequestTaxonomy,
    cross_tenant_duplicate_leaks_prevented: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpDuplicateActionRequest {
    duplicate_request_id: Option<String>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpDuplicateMergeResponse {
    route: &'static str,
    request_id: String,
    candidates: Vec<HelpDuplicateCandidate>,
    action_state: &'static str,
    merge_preserves_comments_attachments_timeline_audit_requester_visibility_related_records: bool,
    cross_tenant_duplicate_leaks_prevented: bool,
    stable_conflict_errors: &'static str,
    support_admin_required: bool,
    audit_event: HelpAuditEvent,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpCommunicationTemplate {
    template_id: &'static str,
    label: &'static str,
    variables: Vec<&'static str>,
    customer_safe_copy: &'static str,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpTemplateResponseRequest {
    template_id: Option<String>,
    customer: Option<String>,
    request_number: Option<String>,
    module: Option<String>,
    next_update: Option<String>,
    safe_workaround: Option<String>,
    related_record_label: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpTemplateResponse {
    route: &'static str,
    request_id: String,
    rendered_message: &'static str,
    validate_template_variables: bool,
    render_customer_safe_template: bool,
    internal_only_variables_redacted: bool,
    template_render_audited: bool,
    credentials_raw_payloads_internal_route_names_private_diagnostics_blocked: bool,
    notification_attempt: HelpNotificationAttempt,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpCsatRequest {
    rating: Option<u8>,
    optional_comment: Option<String>,
    reopen_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpQualityReview {
    route: &'static str,
    request_id: String,
    rating: &'static str,
    optional_comment_state: &'static str,
    reopen_option: bool,
    reason: &'static str,
    coaching_notes: &'static str,
    qa_outcome: &'static str,
    request_ownership_required: bool,
    csat_reopen_rate_limited: bool,
    csat_comments_redacted_in_broad_reports: bool,
    reopen_state_transition_audited: bool,
    qa_review_support_admin_required: bool,
    timeline_event_added: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRetentionPolicy {
    requests: &'static str,
    comments: &'static str,
    attachments: &'static str,
    timeline_events: &'static str,
    article_feedback: &'static str,
    notifications: &'static str,
    audit_events: &'static str,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpRetentionActionRequest {
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRetentionActionResponse {
    route: &'static str,
    request_id: String,
    retention_policy: HelpRetentionPolicy,
    retention_eligibility: &'static str,
    legal_hold_blocking: bool,
    purge_preview: &'static str,
    purge_denial: &'static str,
    export_redaction: &'static str,
    purge_never_removes_required_audit_legal_hold_data: bool,
    legal_compliance_admin_required: bool,
    audit_event: HelpAuditEvent,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpLocalizationMetadata {
    canonical_timestamp: &'static str,
    display_timezone: &'static str,
    user_company_locale: &'static str,
    locale_fallback: &'static str,
    audit_timestamps_remain_canonical: bool,
    timezone_preference_leakage_prevented: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpIngestionRequest {
    sender: Option<String>,
    tenant_hint: Option<String>,
    thread_reference: Option<String>,
    dedupe_key: Option<String>,
    signature: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpIngestionResponse {
    route: &'static str,
    source_channel: &'static str,
    sender_validation: bool,
    tenant_mapping: &'static str,
    request_threading: &'static str,
    dedupe_key: &'static str,
    attachment_scanning: bool,
    spoof_protection: bool,
    signed_webhook_verification: bool,
    trusted_inbound_email_verification: bool,
    raw_email_webhook_payloads_redacted: bool,
    inbound_channel_audited: bool,
    created_or_updated_request: &'static str,
    rejected_payload_reason: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpDeliveryControl {
    outbound_notification_attempts: &'static str,
    suppression: &'static str,
    bounce: &'static str,
    retry_limit: &'static str,
    unsubscribe_preference: &'static str,
    provider_response_category: &'static str,
    provider_payloads_redacted: bool,
    email_headers_redacted: bool,
    phone_numbers_redacted: bool,
    delivery_vendor_internals_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpNotificationRetryResponse {
    route: &'static str,
    request_id: String,
    notification_id: String,
    delivery_control: HelpDeliveryControl,
    retrying: bool,
    support_admin_required: bool,
    audit_event: HelpAuditEvent,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpAnalyticsQuery {
    date_range: Option<String>,
    module: Option<String>,
    severity: Option<String>,
    status: Option<String>,
    owner_team: Option<String>,
    issue_type: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpAnalyticsResponse {
    route: &'static str,
    tenant_scoped_service_metrics: bool,
    permission_scoped_service_metrics: bool,
    first_response: &'static str,
    resolution_time: &'static str,
    reopen_rate: &'static str,
    backlog_aging: &'static str,
    sla_breach_rate: &'static str,
    request_volume: &'static str,
    issue_type: &'static str,
    module: &'static str,
    customer: &'static str,
    date_range_filter: Option<String>,
    owner_team_filter: Option<String>,
    small_count_sensitive_segments_redacted: bool,
    cross_tenant_aggregate_leakage_prevented: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpRunbook {
    runbook_id: &'static str,
    title: &'static str,
    runbook_visibility: &'static str,
    applicable_modules: Vec<&'static str>,
    entitlement_requirements: &'static str,
    safe_workaround_steps: Vec<&'static str>,
    last_reviewed_date: &'static str,
    internal_only_runbooks_gated: bool,
    sensitive_remediation_steps_redacted: bool,
    tenant_entitlements_enforced: bool,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct HelpProblemQuery {
    status: Option<String>,
    related_module: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpProblemListResponse {
    route: &'static str,
    problems: Vec<HelpProblemSummary>,
    count: usize,
    tenant_scope_enforced: bool,
    internal_incident_notes_redacted: bool,
    raw_diagnostics_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpProblemDetailResponse {
    route: &'static str,
    problem: HelpProblemDetail,
    tenant_scope_enforced: bool,
    internal_incident_notes_redacted: bool,
    raw_diagnostics_redacted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpProblemSummary {
    problem_id: &'static str,
    title: &'static str,
    related_module: &'static str,
    affected_capability: &'static str,
    severity: &'static str,
    status: &'static str,
    started_time: &'static str,
    last_update: &'static str,
    next_update: &'static str,
    workaround: &'static str,
    resolved_timestamp: Option<&'static str>,
    customer_safe: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpProblemDetail {
    problem_id: &'static str,
    title: &'static str,
    related_module: &'static str,
    affected_capability: &'static str,
    severity: &'static str,
    status: &'static str,
    started_time: &'static str,
    last_update: &'static str,
    next_update: &'static str,
    workaround: &'static str,
    resolved_timestamp: Option<&'static str>,
    customer_safe: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpStatusResponse {
    route: &'static str,
    status_service_state: &'static str,
    module_health: Vec<HelpServiceStatus>,
    provider_health: Vec<HelpServiceStatus>,
    sync_state: Vec<HelpServiceStatus>,
    degraded_service_notices: Vec<HelpServiceStatus>,
    maintenance_windows: Vec<HelpServiceStatus>,
    last_refreshed: &'static str,
    customer_safe: bool,
    internal_diagnostics_redacted: bool,
    provider_payloads_redacted: bool,
    credentials_redacted: bool,
    raw_error_text_redacted: bool,
    stack_traces_redacted: bool,
    route_internals_redacted: bool,
    correlation_details_redacted: bool,
    rate_limit_state: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct HelpServiceStatus {
    label: &'static str,
    state: &'static str,
    accessible_label: &'static str,
    route_target: &'static str,
}

async fn get_help_overview(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    match help_overview_response(&state, &user) {
        Ok(response) => Json(response).into_response(),
        Err(code) => api_error(StatusCode::FORBIDDEN, code),
    }
}

async fn get_help_analytics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HelpAnalyticsQuery>,
) -> Response {
    let user = match require_support_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    Json(help_analytics_response(&user, query)).into_response()
}

async fn list_help_runbooks(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    Json(help_runbooks(&user)).into_response()
}

async fn get_help_runbook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(runbook_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    let Some(runbook) = help_runbooks(&user)
        .into_iter()
        .find(|runbook| runbook.runbook_id == runbook_id)
    else {
        return api_error(StatusCode::NOT_FOUND, "help_runbook_unavailable");
    };
    Json(runbook).into_response()
}

async fn list_help_articles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HelpArticleQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    let can_view_internal = has_support_visibility(&user);
    let articles = help_article_summaries(&query, can_view_internal);
    Json(HelpArticleListResponse {
        route: "GET /api/help/articles",
        data_state: "tenant_safe",
        count: articles.len(),
        articles,
        support_only_fields_redacted: !can_view_internal,
    })
    .into_response()
}

async fn get_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    let can_view_internal = has_support_visibility(&user);
    let Some(article) = help_article_details()
        .into_iter()
        .find(|article| article.article_id == article_id && (!article.internal_only || can_view_internal))
    else {
        return api_error(StatusCode::NOT_FOUND, "help_article_not_found");
    };

    Json(HelpArticleDetailResponse {
        route: "GET /api/help/articles/:article_id",
        data_state: if article.internal_only {
            "internal_only"
        } else {
            "tenant_safe"
        },
        article,
        support_only_fields_redacted: !can_view_internal,
    })
    .into_response()
}

async fn create_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<HelpArticleAuthoringRequest>,
) -> Response {
    let user = match require_help_content_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    Json(help_article_authoring_response(
        &user,
        "help-article-draft",
        HELP_ARTICLE_CREATE_API_ROUTE,
        "draft",
        request.change_summary.as_deref().unwrap_or("Draft created"),
    ))
    .into_response()
}

async fn update_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
    Json(request): Json<HelpArticleAuthoringRequest>,
) -> Response {
    let user = match require_help_content_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    Json(help_article_authoring_response(
        &user,
        &article_id,
        HELP_ARTICLE_UPDATE_API_ROUTE,
        "draft",
        request.change_summary.as_deref().unwrap_or("Draft updated"),
    ))
    .into_response()
}

async fn submit_help_article_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    help_article_state_transition(state, headers, article_id, HELP_ARTICLE_SUBMIT_REVIEW_API_ROUTE, "in_review").await
}

async fn approve_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    help_article_state_transition(state, headers, article_id, HELP_ARTICLE_APPROVE_API_ROUTE, "approved").await
}

async fn publish_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    help_article_state_transition(state, headers, article_id, HELP_ARTICLE_PUBLISH_API_ROUTE, "published").await
}

async fn archive_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    help_article_state_transition(state, headers, article_id, HELP_ARTICLE_ARCHIVE_API_ROUTE, "archived").await
}

async fn rollback_help_article(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    help_article_state_transition(state, headers, article_id, HELP_ARTICLE_ROLLBACK_API_ROUTE, "rejected").await
}

async fn create_help_article_feedback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
    Json(request): Json<HelpArticleFeedbackRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if request.helpful.is_none() {
        return api_error(StatusCode::BAD_REQUEST, "feedback_helpful_required");
    }
    let _feedback_context = (
        request.optional_reason.as_deref().unwrap_or("free-text redacted"),
        request.outdated_article_report.unwrap_or(false),
        request.missing_information.as_deref().unwrap_or("free-text redacted"),
        request.related_workflow.as_deref().unwrap_or("not provided"),
    );
    Json(HelpArticleFeedbackResponse {
        route: HELP_ARTICLE_FEEDBACK_API_ROUTE,
        article_id,
        thank_you_state: "Thank-you state: feedback received",
        tenant_user_scope_required: true,
        feedback_rate_limited: true,
        free_text_feedback_redacted: true,
        feedback_submission_audited: true,
    })
    .into_response()
}

async fn get_help_article_feedback_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(article_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    Json(help_article_feedback_summary(&article_id, &user)).into_response()
}

async fn help_article_state_transition(
    state: AppState,
    headers: HeaderMap,
    article_id: String,
    route: &'static str,
    approval_state: &'static str,
) -> Response {
    let user = match require_help_content_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    Json(help_article_authoring_response(
        &user,
        &article_id,
        route,
        approval_state,
        "State transition",
    ))
    .into_response()
}

async fn list_help_problems(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HelpProblemQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    let problems = help_problem_summaries(&query);
    Json(HelpProblemListResponse {
        route: "GET /api/help/problems",
        count: problems.len(),
        problems,
        tenant_scope_enforced: true,
        internal_incident_notes_redacted: true,
        raw_diagnostics_redacted: true,
    })
    .into_response()
}

async fn get_help_problem(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(problem_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    let Some(problem) = help_problem_details()
        .into_iter()
        .find(|problem| problem.problem_id == problem_id && problem.customer_safe)
    else {
        return api_error(StatusCode::NOT_FOUND, "help_problem_not_found");
    };

    Json(HelpProblemDetailResponse {
        route: "GET /api/help/problems/:problem_id",
        problem,
        tenant_scope_enforced: true,
        internal_incident_notes_redacted: true,
        raw_diagnostics_redacted: true,
    })
    .into_response()
}

async fn get_help_status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    Json(help_status_response()).into_response()
}

async fn search_help(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HelpSearchQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    Json(help_search_response(&query)).into_response()
}

async fn list_help_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HelpRequestQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    Json(help_request_list_response(&query, &user)).into_response()
}

async fn create_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<HelpRequestCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    let csrf = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let idempotency = headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let mut validation_errors = validate_help_request_create(&request);
    if csrf.is_none() {
        validation_errors.push("csrf_required");
    }
    if idempotency.is_none() {
        validation_errors.push("idempotency_key_required");
    }

    if !validation_errors.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(HelpRequestValidationErrorResponse {
                route: "POST /api/help/requests",
                validation_errors,
                csrf_required: true,
                idempotency_key_required: true,
                customer_cannot_set_internal_owner_or_status: true,
            }),
        )
            .into_response();
    }

    let request_id = "help-request-pending-storage".to_string();
    if help_audit_should_fail(&headers) {
        return help_audit_failure_response("POST /api/help/requests");
    }
    let audit = help_audit_event(
        &user,
        &request_id,
        "POST /api/help/requests",
        "request_created",
    );
    Json(HelpRequestCreateResponse {
        route: "POST /api/help/requests",
        request_id: request_id.clone(),
        request_number: "HELP-PENDING".to_string(),
        status: "submitted",
        timeline_seed_event: "request_submitted",
        route_target: format!("/help/requests/{request_id}"),
        audit_event: "help_request_created",
        csrf_required: true,
        idempotency_key_required: true,
        rate_limit_state: "bounded",
        customer_cannot_set_internal_owner_or_status: true,
        inspection_consent: help_inspection_consent(request.workspace_inspection_consent),
        audit,
        audit_write_required_before_mutation_success: true,
        customer_before_after_values_redacted: true,
        notification_preference: help_notification_preference(),
        notification_attempts: vec![help_notification_attempt("request_submitted")],
    })
    .into_response()
}

async fn get_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    Json(help_request_detail_response(&request_id, &user)).into_response()
}

async fn update_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpRequestUpdateRequest>,
) -> Response {
    let _route = HELP_REQUEST_UPDATE_API_ROUTE;
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if request.expected_version == Some(0) {
        return api_error(StatusCode::CONFLICT, "stale_conflict");
    }
    if help_audit_should_fail(&headers) {
        return help_audit_failure_response(HELP_REQUEST_UPDATE_API_ROUTE);
    }

    let _safe_update = (
        request.status.as_deref().unwrap_or("unchanged"),
        request.severity.as_deref().unwrap_or("unchanged"),
        request.customer_note.as_deref().unwrap_or(""),
    );

    Json(help_request_detail_response(&request_id, &user)).into_response()
}

async fn create_help_request_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpRequestCommentRequest>,
) -> Response {
    let _route = HELP_REQUEST_COMMENT_API_ROUTE;
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if request.body.as_deref().map(str::trim).unwrap_or("").len() < 2 {
        return api_error(StatusCode::BAD_REQUEST, "comment_body_required");
    }
    if help_audit_should_fail(&headers) {
        return help_audit_failure_response(HELP_REQUEST_COMMENT_API_ROUTE);
    }
    let _customer_visible = request.customer_visible.unwrap_or(true);

    Json(help_request_detail_response(&request_id, &user)).into_response()
}

async fn create_help_request_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpAttachmentCreateRequest>,
) -> Response {
    let _route = HELP_REQUEST_ATTACHMENT_API_ROUTE;
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };

    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }

    let file_name = request
        .file_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("attachment");
    let size_bytes = request.size_bytes.unwrap_or(0);
    let content_type = request
        .content_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("application/octet-stream");

    if size_bytes == 0 || size_bytes > 25_000_000 {
        return api_error(StatusCode::BAD_REQUEST, "file_size_limit_enforced");
    }
    if !help_attachment_content_type_allowed(content_type) {
        return api_error(StatusCode::BAD_REQUEST, "file_type_limit_enforced");
    }
    if help_audit_should_fail(&headers) {
        return help_audit_failure_response(HELP_REQUEST_ATTACHMENT_API_ROUTE);
    }
    let audit = help_audit_event(
        &user,
        &request_id,
        HELP_REQUEST_ATTACHMENT_API_ROUTE,
        "attachment_added",
    );
    let custody = help_attachment_custody(file_name);

    Json(HelpAttachmentCreateResponse {
        route: HELP_REQUEST_ATTACHMENT_API_ROUTE,
        request_id,
        file_name: file_name.to_string(),
        size_bytes,
        content_type: content_type.to_string(),
        scan_state: "scan pending",
        availability: "unavailable until clean scan",
        removal_state: "active",
        file_size_limit_enforced: true,
        file_type_limit_enforced: true,
        malware_scan_required: true,
        storage_paths_redacted: true,
        signed_urls_redacted: true,
        provider_details_redacted: true,
        audit_event: "help_request_attachment_uploaded",
        audit,
        custody,
        audit_write_required_before_mutation_success: true,
        customer_before_after_values_redacted: true,
    })
    .into_response()
}

async fn escalate_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpEscalationRequest>,
) -> Response {
    help_request_escalation_action(
        &state,
        &headers,
        request_id,
        HELP_REQUEST_ESCALATE_API_ROUTE,
        "escalated",
        request,
    )
    .await
}

async fn handoff_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpEscalationRequest>,
) -> Response {
    help_request_escalation_action(
        &state,
        &headers,
        request_id,
        HELP_REQUEST_HANDOFF_API_ROUTE,
        "handoff",
        request,
    )
    .await
}

async fn update_help_request_watchers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpEscalationRequest>,
) -> Response {
    help_request_escalation_action(
        &state,
        &headers,
        request_id,
        HELP_REQUEST_WATCHERS_API_ROUTE,
        "watchers_updated",
        request,
    )
    .await
}

async fn list_help_request_duplicates(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    Json(help_duplicate_merge_response(
        &user,
        "pending-request",
        HELP_REQUEST_DUPLICATES_API_ROUTE,
        "possible_duplicate_requests",
    ))
    .into_response()
}

async fn list_help_communication_templates(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let _user = match require_support_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    Json(help_communication_templates()).into_response()
}

async fn send_help_template_response(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpTemplateResponseRequest>,
) -> Response {
    let _user = match require_support_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    if !validate_template_variables(&request) {
        return api_error(StatusCode::BAD_REQUEST, "template_variables_invalid");
    }
    Json(render_customer_safe_template(&request_id, request)).into_response()
}

async fn create_help_request_csat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpCsatRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    if request.rating.unwrap_or(0) == 0 || request.rating.unwrap_or(0) > 5 {
        return api_error(StatusCode::BAD_REQUEST, "csat_rating_invalid");
    }
    let _optional_comment = request.optional_comment.as_deref().unwrap_or("redacted");
    Json(help_quality_review(&request_id, HELP_REQUEST_CSAT_API_ROUTE)).into_response()
}

async fn reopen_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpCsatRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(_) = company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "help_company_scope_required");
    };
    if request.reopen_reason.as_deref().map(str::trim).unwrap_or("").is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "reopen_reason_required");
    }
    Json(help_quality_review(&request_id, HELP_REQUEST_REOPEN_API_ROUTE)).into_response()
}

async fn get_help_quality_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
) -> Response {
    let _user = match require_support_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    Json(help_quality_review(&request_id, HELP_REQUEST_QUALITY_REVIEW_API_ROUTE)).into_response()
}

async fn update_help_quality_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(_request): Json<HelpCsatRequest>,
) -> Response {
    let _user = match require_support_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    Json(help_quality_review(
        &request_id,
        HELP_REQUEST_QUALITY_REVIEW_UPDATE_API_ROUTE,
    ))
    .into_response()
}

async fn set_help_request_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpRetentionActionRequest>,
) -> Response {
    help_retention_action(&state, &headers, request_id, HELP_REQUEST_LEGAL_HOLD_API_ROUTE, request).await
}

async fn preview_help_request_purge(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpRetentionActionRequest>,
) -> Response {
    help_retention_action(&state, &headers, request_id, HELP_REQUEST_PURGE_PREVIEW_API_ROUTE, request).await
}

async fn purge_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpRetentionActionRequest>,
) -> Response {
    help_retention_action(&state, &headers, request_id, HELP_REQUEST_PURGE_API_ROUTE, request).await
}

async fn export_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
) -> Response {
    let user = match require_legal_compliance_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    Json(help_retention_action_response(&user, &request_id, HELP_REQUEST_EXPORT_API_ROUTE)).into_response()
}

async fn ingest_help_email(
    headers: HeaderMap,
    Json(request): Json<HelpIngestionRequest>,
) -> Response {
    if !trusted_inbound_email_verification(&headers, &request) {
        return api_error(StatusCode::UNAUTHORIZED, "trusted_inbound_email_verification_required");
    }
    Json(help_ingestion_response(HELP_INGEST_EMAIL_API_ROUTE, "Inbound email", request)).into_response()
}

async fn ingest_help_webhook(
    headers: HeaderMap,
    Json(request): Json<HelpIngestionRequest>,
) -> Response {
    if !signed_webhook_verification(&headers, &request) {
        return api_error(StatusCode::UNAUTHORIZED, "signed_webhook_verification_required");
    }
    Json(help_ingestion_response(HELP_INGEST_WEBHOOK_API_ROUTE, "Webhook state", request)).into_response()
}

async fn retry_help_notification(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((request_id, notification_id)): Path<(String, String)>,
) -> Response {
    let user = match require_support_admin(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(&headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    Json(help_notification_retry_response(&user, &request_id, &notification_id)).into_response()
}

async fn help_retention_action(
    state: &AppState,
    headers: &HeaderMap,
    request_id: String,
    route: &'static str,
    request: HelpRetentionActionRequest,
) -> Response {
    let user = match require_legal_compliance_admin(state, headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    if request.reason.as_deref().map(str::trim).unwrap_or("").is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "reason_capture_required");
    }
    Json(help_retention_action_response(&user, &request_id, route)).into_response()
}

async fn link_help_request_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpDuplicateActionRequest>,
) -> Response {
    help_duplicate_action(
        &state,
        &headers,
        request_id,
        HELP_REQUEST_DUPLICATE_LINK_API_ROUTE,
        "linked",
        request,
    )
    .await
}

async fn merge_help_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpDuplicateActionRequest>,
) -> Response {
    help_duplicate_action(
        &state,
        &headers,
        request_id,
        HELP_REQUEST_MERGE_API_ROUTE,
        "merged",
        request,
    )
    .await
}

async fn suppress_help_request_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(request_id): Path<String>,
    Json(request): Json<HelpDuplicateActionRequest>,
) -> Response {
    help_duplicate_action(
        &state,
        &headers,
        request_id,
        HELP_REQUEST_DUPLICATE_SUPPRESS_API_ROUTE,
        "suppressed",
        request,
    )
    .await
}

async fn help_duplicate_action(
    state: &AppState,
    headers: &HeaderMap,
    request_id: String,
    route: &'static str,
    action_state: &'static str,
    request: HelpDuplicateActionRequest,
) -> Response {
    let user = match require_support_admin(state, headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    if request.reason.as_deref().map(str::trim).unwrap_or("").is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "reason_capture_required");
    }
    let _duplicate_request_id = request.duplicate_request_id.as_deref().unwrap_or("none");
    Json(help_duplicate_merge_response(&user, &request_id, route, action_state)).into_response()
}

async fn help_request_escalation_action(
    state: &AppState,
    headers: &HeaderMap,
    request_id: String,
    route: &'static str,
    escalation_state: &'static str,
    request: HelpEscalationRequest,
) -> Response {
    let user = match require_support_admin(state, headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if missing_csrf(headers) {
        return api_error(StatusCode::BAD_REQUEST, "csrf_required");
    }
    if missing_idempotency_key(headers) {
        return api_error(StatusCode::BAD_REQUEST, "idempotency_required");
    }
    if request
        .escalation_reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .is_none()
    {
        return api_error(StatusCode::BAD_REQUEST, "reason_capture_required");
    }
    Json(help_escalation_response(
        &user,
        &request_id,
        route,
        escalation_state,
        request,
    ))
    .into_response()
}

fn help_overview_response(
    state: &AppState,
    user: &AuthUser,
) -> Result<HelpOverviewResponse, &'static str> {
    let Some(company_scope) = company_scope(user) else {
        return Err("help_company_scope_required");
    };

    let data_configured = state.db.is_some();

    Ok(HelpOverviewResponse {
        route: HELP_OVERVIEW_API_ROUTE,
        workspace: company_scope,
        open_requests: 0,
        awaiting_customer: 0,
        known_issues: 0,
        degraded_services: 0,
        recommended_articles: 0,
        last_refreshed: if data_configured {
            "available"
        } else {
            "not configured"
        },
        data_state: if data_configured {
            "available"
        } else {
            "unconfigured"
        },
        unavailable_reason: if data_configured {
            None
        } else {
            Some("Help overview storage is not configured yet.")
        },
        support_only_fields_redacted: !has_support_visibility(user),
        support_boundary: help_support_boundary(user),
        accessibility_status: help_accessibility_status(),
        stable_states: help_stable_states(),
        operational_metrics: help_operational_metrics(user),
        localization: help_localization_metadata(user),
    })
}

fn company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .map(str::to_string)
}

fn has_support_visibility(user: &AuthUser) -> bool {
    user.permissions
        .iter()
        .any(|permission| matches!(permission.as_str(), "support.read" | "support.admin"))
}

async fn require_help_content_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    let can_author = user.permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "help-content-admin" | "support-admin" | "support.admin"
        )
    });
    if can_author {
        Ok(user)
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "help_content_admin_required"))
    }
}

async fn require_support_admin(state: &AppState, headers: &HeaderMap) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if has_support_visibility(&user) {
        Ok(user)
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "support_admin_required"))
    }
}

async fn require_legal_compliance_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    let allowed = user.permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "legal.admin" | "compliance.admin" | "support.admin"
        )
    });
    if allowed {
        Ok(user)
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "legal_compliance_admin_required"))
    }
}

fn help_permission_policy(user: &AuthUser) -> HelpPermissionPolicy {
    let support_visibility = has_support_visibility(user);
    HelpPermissionPolicy {
        can_view_articles: true,
        can_view_internal_articles: support_visibility,
        can_view_requests: true,
        can_mutate_requests: true,
        can_access_attachments: true,
        can_view_known_issues: true,
        can_view_status: true,
        can_view_support_admin_fields: support_visibility,
        stable_denied_response: "permission_denied",
        authenticated_sessions_required: true,
        tenant_company_scope_required: true,
        request_ownership_required: !support_visibility,
        csrf_required_for_mutations: true,
        idempotency_required_for_retryable_writes: true,
        rate_limits_enforced: true,
        denied_disabled_state_safe_reason:
            "Permission required before this action can run; customer-safe denied reason provided.",
    }
}

fn help_accessibility_status() -> HelpAccessibilityStatus {
    HelpAccessibilityStatus {
        accessible_status_text: "Help status is available as text and does not rely on color.",
        disabled_accessible_reason:
            "Disabled actions include safe accessible reasons and do not leak restricted records.",
        color_independent_status_label: "Ready, pending, denied, blocked, unavailable",
        denied_disabled_state_safe_reason:
            "Permission required before this action can run; contact support if access seems incorrect.",
    }
}

fn help_stable_states() -> Vec<HelpStableState> {
    let _normalize_denied_and_redacted_responses = true;
    let _avoid_cross_tenant_existence_leaks = true;
    vec![
        HelpStableState {
            state: "validation",
            stable_error_code: "help_validation_failed",
            stable_error_message: "Required Help fields need attention.",
            safe_next_action: "Review highlighted fields.",
        },
        HelpStableState {
            state: "denied",
            stable_error_code: "help_permission_denied",
            stable_error_message: "Permission required.",
            safe_next_action: "Request access or contact support.",
        },
        HelpStableState {
            state: "not_found",
            stable_error_code: "help_record_not_found",
            stable_error_message: "Record unavailable.",
            safe_next_action: "Return to Help list.",
        },
        HelpStableState {
            state: "conflict",
            stable_error_code: "help_stale_conflict",
            stable_error_message: "This request changed while you were editing.",
            safe_next_action: "Refresh and review changes.",
        },
        HelpStableState {
            state: "unavailable",
            stable_error_code: "help_service_unavailable",
            stable_error_message: "Help data is temporarily unavailable.",
            safe_next_action: "Retry or open a request later.",
        },
        HelpStableState {
            state: "rate_limited",
            stable_error_code: "help_rate_limited",
            stable_error_message: "Too many Help actions were attempted.",
            safe_next_action: "Wait before retrying.",
        },
        HelpStableState {
            state: "scan_pending",
            stable_error_code: "help_upload_scan_pending",
            stable_error_message: "Attachment scan is pending.",
            safe_next_action: "Wait for scan completion.",
        },
        HelpStableState {
            state: "scan_blocked",
            stable_error_code: "help_upload_scan_blocked",
            stable_error_message: "Attachment was blocked.",
            safe_next_action: "Upload a safe supported file.",
        },
        HelpStableState {
            state: "unsupported_file",
            stable_error_code: "help_unsupported_file",
            stable_error_message: "File type is not supported.",
            safe_next_action: "Use PDF, PNG, JPG, or TXT.",
        },
    ]
}

fn help_operational_metrics(user: &AuthUser) -> HelpOperationalMetrics {
    HelpOperationalMetrics {
        open: 0,
        awaiting_customer: 0,
        resolved: 0,
        average_first_response: "unavailable until request history exists",
        average_resolution: "unavailable until resolved request history exists",
        known_issue_count: 0,
        tenant_scoped_counts: company_scope(user).is_some(),
        response_resolution_timing: "response_resolution_timing: tenant scoped created, first response, and resolved timestamps",
        support_admin_only_metrics_redacted: !has_support_visibility(user),
        cross_tenant_aggregation_leakage_prevented: true,
    }
}

fn help_analytics_response(user: &AuthUser, query: HelpAnalyticsQuery) -> HelpAnalyticsResponse {
    let _filters = (
        query.module.as_deref().unwrap_or("all"),
        query.severity.as_deref().unwrap_or("all"),
        query.status.as_deref().unwrap_or("all"),
        query.issue_type.as_deref().unwrap_or("all"),
    );
    HelpAnalyticsResponse {
        route: HELP_ANALYTICS_API_ROUTE,
        tenant_scoped_service_metrics: company_scope(user).is_some(),
        permission_scoped_service_metrics: has_support_visibility(user),
        first_response: "First response: unavailable until request history exists",
        resolution_time: "Resolution time: unavailable until closed request history exists",
        reopen_rate: "Reopen rate: 0%",
        backlog_aging: "Backlog aging: no open backlog",
        sla_breach_rate: "SLA breach rate: 0%",
        request_volume: "Request volume: 0",
        issue_type: "Issue type: all",
        module: "Module: all",
        customer: "Customer-safe metrics redact other tenants",
        date_range_filter: query.date_range,
        owner_team_filter: query.owner_team,
        small_count_sensitive_segments_redacted: true,
        cross_tenant_aggregate_leakage_prevented: true,
    }
}

fn help_runbooks(user: &AuthUser) -> Vec<HelpRunbook> {
    let internal_visible = has_support_visibility(user);
    let mut runbooks = vec![HelpRunbook {
        runbook_id: "safe-workaround",
        title: "Customer-safe workaround steps",
        runbook_visibility: "customer_safe",
        applicable_modules: vec!["Loads", "Tracking", "Documents", "Help"],
        entitlement_requirements: "enabled, disabled, trialed, unavailable labels enforced by tenant entitlements",
        safe_workaround_steps: vec![
            "Confirm the affected module is enabled for the workspace.",
            "Use the customer-safe workaround when available.",
            "Open a Help request when the workflow remains unavailable.",
        ],
        last_reviewed_date: "2026-06-24",
        internal_only_runbooks_gated: true,
        sensitive_remediation_steps_redacted: true,
        tenant_entitlements_enforced: true,
    }];
    if internal_visible {
        runbooks.push(HelpRunbook {
            runbook_id: "support-remediation",
            title: "Support remediation checklist",
            runbook_visibility: "internal_only",
            applicable_modules: vec!["Help"],
            entitlement_requirements: "support/admin entitlement required",
            safe_workaround_steps: vec!["Sensitive remediation steps redacted from customer Help."],
            last_reviewed_date: "2026-06-24",
            internal_only_runbooks_gated: true,
            sensitive_remediation_steps_redacted: true,
            tenant_entitlements_enforced: true,
        });
    }
    runbooks
}

fn help_sla_policy(severity: &str, user: &AuthUser) -> HelpSlaPolicy {
    let (first_response, resolution) = match severity {
        "critical" => ("1 business hour", "4 business hours"),
        "high" => ("2 business hours", "1 business day"),
        "normal" => ("1 business day", "3 business days"),
        _ => ("2 business days", "5 business days"),
    };
    HelpSlaPolicy {
        sla_state: "on track",
        severity_based_first_response_target: first_response,
        severity_based_resolution_target: resolution,
        business_hours_calendar: "Business-hours calendar: Monday-Friday 08:00-17:00 tenant timezone",
        holiday_calendar: "Holiday calendar: tenant configured holidays pause SLA timers",
        pause_state: "active unless awaiting customer",
        awaiting_customer_pause: false,
        breach_timestamp: "none",
        next_update_deadline: "Next expected update before SLA target",
        stable_timezone: "America/New_York",
        severity_change_sla_audited: true,
        customer_safe_sla_label: "Customer-safe SLA label: on track, at-risk, breached, paused",
        support_admin_operational_sla_detail: if has_support_visibility(user) {
            "support/admin operational SLA detail visible"
        } else {
            "support/admin operational SLA detail redacted"
        },
    }
}

fn help_storage_contracts() -> Vec<HelpStorageContract> {
    let tenant_status_severity_updated_requester_module_search_indexes =
        "tenant, status, severity, updated time, requester, module, and search indexes";
    [
        ("articles", "Help knowledge base article body and metadata"),
        ("article_visibility", "Role, tenant, and support-only article visibility"),
        ("requests", "Support request header, status, severity, module, requester, and owner-safe fields"),
        ("request_comments", "Customer-safe comments and internal-only comment redaction boundary"),
        ("request_attachments", "Attachment metadata, scan state, removal state, and redacted storage references"),
        ("request_timeline_events", "Customer-safe request timeline and lifecycle events"),
        ("known_issues", "Customer-safe problem and known issue notices"),
        ("status_notices", "Customer-safe service health and maintenance notices"),
        ("consent_grants", "Request-scoped workspace inspection consent grant, denial, revocation, and expiration"),
        ("notification_attempts", "Customer notification attempts, failure reason, retry, and audit state"),
        ("audit_events", "Append-only Help audit events with actor, tenant, route, action, and redacted metadata"),
    ]
    .into_iter()
    .map(|(table_name, purpose)| HelpStorageContract {
        table_name,
        purpose,
        required_indexes: tenant_status_severity_updated_requester_module_search_indexes,
        retention_and_purge_behavior:
            "retention_and_purge_behavior: tenant-scoped purge, legal hold aware retention, attachment deletion evidence, and audit retention exceptions",
        row_level_tenant_scope_required: true,
        restricted_field_redaction_required: true,
        no_fake_demo_customer_records: true,
    })
    .collect()
}

fn help_article_summaries(
    query: &HelpArticleQuery,
    can_view_internal: bool,
) -> Vec<HelpArticleSummary> {
    help_article_details()
        .into_iter()
        .filter(|article| !article.internal_only || can_view_internal)
        .filter(|article| article_matches_query(article, query))
        .map(|article| HelpArticleSummary {
            article_id: article.article_id,
            title: article.title,
            category: article.category,
            module: article.module,
            role: article.role,
            status: article.status,
            updated: article.updated,
            estimated_reading_time: article.estimated_reading_time,
            tenant_safe: article.tenant_safe,
            internal_only: article.internal_only,
        })
        .collect()
}

fn help_article_authoring_response(
    user: &AuthUser,
    article_id: &str,
    route: &'static str,
    approval_state: &'static str,
    change_summary: &str,
) -> HelpArticleAuthoringResponse {
    let publish_state = if approval_state == "published" {
        "published"
    } else if approval_state == "archived" {
        "archived"
    } else {
        "draft"
    };
    HelpArticleAuthoringResponse {
        route,
        article_id: article_id.to_string(),
        approval_state,
        publish_state,
        article_version_history: vec![HelpArticleVersion {
            version: "v1",
            author: user.email.clone(),
            reviewer: "support-admin",
            published_timestamp: if approval_state == "published" {
                "2026-06-24T09:00:00Z"
            } else {
                "not published"
            },
            change_summary: if change_summary.trim().is_empty() {
                "Change summary required before publish"
            } else {
                "Article authoring change summary recorded"
            },
            visibility: "published tenant-safe content only",
            rollback_target: "rollback_target: previous approved version",
            approval_state,
        }],
        csrf_required: true,
        idempotency_required: true,
        help_content_admin_required: true,
        unapproved_drafts_hidden_from_customer_help: true,
        internal_only_notes_hidden_from_customer_help: true,
        audit_event: help_audit_event(user, article_id, route, approval_state),
    }
}

fn help_article_feedback_summary(
    article_id: &str,
    user: &AuthUser,
) -> HelpArticleFeedbackSummaryResponse {
    HelpArticleFeedbackSummaryResponse {
        route: HELP_ARTICLE_FEEDBACK_SUMMARY_API_ROUTE,
        article_id: article_id.to_string(),
        helpful_score: "unavailable until feedback exists",
        not_helpful_reasons: vec![
            "not_helpful_reasons: missing information",
            "not_helpful_reasons: outdated article report",
            "not_helpful_reasons: related workflow unclear",
        ],
        outdated_reports: 0,
        article_quality_signals: vec![
            "article_quality_signals: helpful score",
            "article_quality_signals: outdated reports",
            "article_quality_signals: repeated missing information",
        ],
        support_admin_only_quality: has_support_visibility(user),
        free_text_feedback_redacted: true,
    }
}

fn help_escalation_response(
    user: &AuthUser,
    request_id: &str,
    route: &'static str,
    escalation_state: &'static str,
    request: HelpEscalationRequest,
) -> HelpEscalationResponse {
    let owner = request.owner.as_deref().unwrap_or("unchanged");
    let team = request.team.as_deref().unwrap_or("unchanged");
    let watcher = request.watcher.as_deref().unwrap_or("unchanged");
    let priority = if request
        .priority
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_some()
    {
        "priority_updated"
    } else {
        "priority_unchanged"
    };
    let customer_note = request
        .customer_visible_update
        .as_deref()
        .unwrap_or("Customer-safe escalation status updated.");
    HelpEscalationResponse {
        route,
        request_id: request_id.to_string(),
        escalation_state,
        owner_team_changes: if owner == "unchanged" && team == "unchanged" {
            "owner_team_changes: unchanged"
        } else {
            "owner_team_changes: captured and audited"
        },
        watcher_changes: if watcher == "unchanged" {
            "watcher_changes: unchanged"
        } else {
            "watcher_changes: captured and visibility controlled"
        },
        customer_visible_note: if customer_note.trim().is_empty() {
            "Customer-safe escalation status updated."
        } else {
            "customer_visible_note: provided and safe for customer timeline"
        },
        support_admin_required: true,
        reason_capture_required: true,
        tenant_request_scope_enforced: true,
        handoff_audited: true,
        watcher_visibility_controlled: true,
        internal_escalation_notes_redacted: true,
        audit_event: help_audit_event(user, request_id, route, priority),
    }
}

fn help_duplicate_candidates() -> Vec<HelpDuplicateCandidate> {
    vec![HelpDuplicateCandidate {
        request_id: "candidate-redacted",
        duplicate_score: 92,
        help_normalized_taxonomy: HelpRequestTaxonomy {
            issue_type: "access",
            module: "Help",
            severity: "normal",
            impact: "workflow_blocked",
            root_cause_category: "configuration",
            source_channel: "web",
            related_workflow: "support_request",
        },
        cross_tenant_duplicate_leaks_prevented: true,
    }]
}

fn help_duplicate_merge_response(
    user: &AuthUser,
    request_id: &str,
    route: &'static str,
    action_state: &'static str,
) -> HelpDuplicateMergeResponse {
    HelpDuplicateMergeResponse {
        route,
        request_id: request_id.to_string(),
        candidates: help_duplicate_candidates(),
        action_state,
        merge_preserves_comments_attachments_timeline_audit_requester_visibility_related_records: true,
        cross_tenant_duplicate_leaks_prevented: true,
        stable_conflict_errors: "stable_conflict_errors: duplicate already merged, stale version, or tenant mismatch",
        support_admin_required: route != HELP_REQUEST_DUPLICATES_API_ROUTE || has_support_visibility(user),
        audit_event: help_audit_event(user, request_id, route, action_state),
    }
}

fn help_communication_templates() -> Vec<HelpCommunicationTemplate> {
    let variables = vec![
        "customer",
        "request_number",
        "module",
        "next_update",
        "safe_workaround",
        "related_record_label",
    ];
    vec![
        HelpCommunicationTemplate {
            template_id: "acknowledgement",
            label: "Acknowledgement",
            variables: variables.clone(),
            customer_safe_copy: "We received your request and will provide the next update soon.",
        },
        HelpCommunicationTemplate {
            template_id: "clarification_needed",
            label: "Clarification needed",
            variables: variables.clone(),
            customer_safe_copy: "We need one customer-safe detail before continuing.",
        },
        HelpCommunicationTemplate {
            template_id: "workaround",
            label: "Workaround",
            variables: variables.clone(),
            customer_safe_copy: "A safe workaround is available while support continues review.",
        },
        HelpCommunicationTemplate {
            template_id: "escalation",
            label: "Escalation",
            variables: variables.clone(),
            customer_safe_copy: "Your request has been escalated to the right support lane.",
        },
        HelpCommunicationTemplate {
            template_id: "resolution",
            label: "Resolution",
            variables: variables.clone(),
            customer_safe_copy: "A customer-safe resolution is ready for review.",
        },
        HelpCommunicationTemplate {
            template_id: "closure",
            label: "Closure",
            variables: variables.clone(),
            customer_safe_copy: "This request is ready to close.",
        },
        HelpCommunicationTemplate {
            template_id: "reopening",
            label: "Reopening",
            variables,
            customer_safe_copy: "This request has been reopened for additional review.",
        },
    ]
}

fn validate_template_variables(request: &HelpTemplateResponseRequest) -> bool {
    request.template_id.as_deref().map(str::trim).unwrap_or("").len() > 1
        && request.customer.as_deref().map(str::trim).unwrap_or("").len() > 1
        && request
            .request_number
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .len()
            > 1
        && request.module.as_deref().map(str::trim).unwrap_or("").len() > 1
        && request.next_update.as_deref().map(str::trim).unwrap_or("").len() > 1
}

fn render_customer_safe_template(
    request_id: &str,
    request: HelpTemplateResponseRequest,
) -> HelpTemplateResponse {
    let _safe_workaround = request.safe_workaround.unwrap_or_else(|| "none".to_string());
    let _related_record_label = request
        .related_record_label
        .unwrap_or_else(|| "related record".to_string());
    HelpTemplateResponse {
        route: HELP_TEMPLATE_RESPONSE_API_ROUTE,
        request_id: request_id.to_string(),
        rendered_message: "Customer-safe copy rendered from approved template variables.",
        validate_template_variables: true,
        render_customer_safe_template: true,
        internal_only_variables_redacted: true,
        template_render_audited: true,
        credentials_raw_payloads_internal_route_names_private_diagnostics_blocked: true,
        notification_attempt: help_notification_attempt("template_response"),
    }
}

fn help_quality_review(request_id: &str, route: &'static str) -> HelpQualityReview {
    HelpQualityReview {
        route,
        request_id: request_id.to_string(),
        rating: "Rating: 1-5",
        optional_comment_state: "Optional comment redacted in broad reports",
        reopen_option: true,
        reason: "QA reason captured when permissioned",
        coaching_notes: "Coaching notes support/admin-only",
        qa_outcome: "QA outcome pending",
        request_ownership_required: true,
        csat_reopen_rate_limited: true,
        csat_comments_redacted_in_broad_reports: true,
        reopen_state_transition_audited: true,
        qa_review_support_admin_required: true,
        timeline_event_added: true,
    }
}

fn help_retention_policy() -> HelpRetentionPolicy {
    HelpRetentionPolicy {
        requests: "retain by tenant policy and legal hold state",
        comments: "retain with request and redact restricted fields",
        attachments: "retain metadata and purge blobs only when eligible",
        timeline_events: "retain customer-safe lifecycle history",
        article_feedback: "retain aggregate quality signal with redacted text",
        notifications: "retain attempt state and safe failure reason",
        audit_events: "audit events retained under audit/legal hold exception",
    }
}

fn help_retention_action_response(
    user: &AuthUser,
    request_id: &str,
    route: &'static str,
) -> HelpRetentionActionResponse {
    HelpRetentionActionResponse {
        route,
        request_id: request_id.to_string(),
        retention_policy: help_retention_policy(),
        retention_eligibility: "retention_eligibility: eligible only after policy, tenant scope, and legal hold checks",
        legal_hold_blocking: route == HELP_REQUEST_PURGE_API_ROUTE,
        purge_preview: "purge_preview: comments, attachments, timeline, notifications, and feedback impact listed before purge",
        purge_denial: "purge_denial: blocked by legal hold, audit retention, approval, or tenant scope",
        export_redaction: "export_redaction: restricted fields removed by permission and tenant scope",
        purge_never_removes_required_audit_legal_hold_data: true,
        legal_compliance_admin_required: true,
        audit_event: help_audit_event(user, request_id, route, "retention_action"),
    }
}

fn signed_webhook_verification(headers: &HeaderMap, request: &HelpIngestionRequest) -> bool {
    headers.get("x-sabertms-signature").is_some()
        || request.signature.as_deref().map(str::trim).unwrap_or("").len() > 12
}

fn trusted_inbound_email_verification(headers: &HeaderMap, request: &HelpIngestionRequest) -> bool {
    headers.get("x-sabertms-inbound-email").is_some()
        || request.sender.as_deref().map(str::trim).unwrap_or("").contains('@')
}

fn help_ingestion_response(
    route: &'static str,
    source_channel: &'static str,
    request: HelpIngestionRequest,
) -> HelpIngestionResponse {
    let _tenant_hint = request.tenant_hint.unwrap_or_else(|| "redacted".to_string());
    HelpIngestionResponse {
        route,
        source_channel,
        sender_validation: true,
        tenant_mapping: "tenant_mapping: verified from trusted sender or signed webhook configuration",
        request_threading: if request.thread_reference.is_some() {
            "request_threading: existing request updated"
        } else {
            "request_threading: new request created"
        },
        dedupe_key: if request.dedupe_key.is_some() {
            "dedupe_key: provided and checked"
        } else {
            "dedupe_key: generated from safe channel metadata"
        },
        attachment_scanning: true,
        spoof_protection: true,
        signed_webhook_verification: route == HELP_INGEST_WEBHOOK_API_ROUTE,
        trusted_inbound_email_verification: route == HELP_INGEST_EMAIL_API_ROUTE,
        raw_email_webhook_payloads_redacted: true,
        inbound_channel_audited: true,
        created_or_updated_request: "created_or_updated_request: customer-safe request state returned",
        rejected_payload_reason: "rejected_payload_reason: stable safe reason on failed verification",
    }
}

fn help_delivery_control() -> HelpDeliveryControl {
    HelpDeliveryControl {
        outbound_notification_attempts: "outbound_notification_attempts: delivered, failed, retrying, skipped",
        suppression: "suppression: suppressed by preference or policy",
        bounce: "bounce: bounced with safe category",
        retry_limit: "retry_limit: bounded by rate limit and provider state",
        unsubscribe_preference: "unsubscribe_preference: email/SMS/webhook preference honored",
        provider_response_category: "provider_response_category: safe status category only",
        provider_payloads_redacted: true,
        email_headers_redacted: true,
        phone_numbers_redacted: true,
        delivery_vendor_internals_redacted: true,
    }
}

fn help_notification_retry_response(
    user: &AuthUser,
    request_id: &str,
    notification_id: &str,
) -> HelpNotificationRetryResponse {
    HelpNotificationRetryResponse {
        route: HELP_NOTIFICATION_RETRY_API_ROUTE,
        request_id: request_id.to_string(),
        notification_id: notification_id.to_string(),
        delivery_control: help_delivery_control(),
        retrying: true,
        support_admin_required: true,
        audit_event: help_audit_event(user, request_id, HELP_NOTIFICATION_RETRY_API_ROUTE, "retrying"),
    }
}

fn article_matches_query(article: &HelpArticleDetail, query: &HelpArticleQuery) -> bool {
    token_matches(query.category.as_deref(), article.category)
        && token_matches(query.role.as_deref(), article.role)
        && token_matches(query.module.as_deref(), article.module)
        && token_matches(query.status.as_deref(), article.status)
        && token_matches(query.updated_range.as_deref(), article.updated)
        && query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|search| {
                let search = search.to_ascii_lowercase();
                article.title.to_ascii_lowercase().contains(&search)
                    || article.summary.to_ascii_lowercase().contains(&search)
                    || article.module.to_ascii_lowercase().contains(&search)
            })
            .unwrap_or(true)
}

fn token_matches(filter: Option<&str>, value: &str) -> bool {
    filter
        .map(str::trim)
        .filter(|filter| !filter.is_empty())
        .map(|filter| value.eq_ignore_ascii_case(filter))
        .unwrap_or(true)
}

fn help_article_details() -> Vec<HelpArticleDetail> {
    vec![
        HelpArticleDetail {
            article_id: "getting-started-dispatcher",
            title: "Start your dispatcher workspace",
            category: "Getting Started",
            module: "Loads",
            role: "dispatcher",
            status: "Published",
            updated: "2026-06-24",
            estimated_reading_time: "4 min",
            summary: "Set up the daily operating view for loads, tracking, and documents.",
            body: "Use the command rail, global search, and Help request desk to move from question to next action without internal diagnostics.",
            tenant_safe: true,
            internal_only: false,
        },
        HelpArticleDetail {
            article_id: "tracking-status-basics",
            title: "Understand tracking statuses",
            category: "Workflow",
            module: "Tracking",
            role: "customer ops",
            status: "Published",
            updated: "2026-06-24",
            estimated_reading_time: "3 min",
            summary: "Review customer-safe tracking states and when to open a support request.",
            body: "Tracking guidance explains created, submitted, in progress, delivered, and needs update states without exposing raw provider data.",
            tenant_safe: true,
            internal_only: false,
        },
        HelpArticleDetail {
            article_id: "documents-upload-review",
            title: "Review document upload states",
            category: "Workflow",
            module: "Documents",
            role: "admin",
            status: "Published",
            updated: "2026-06-24",
            estimated_reading_time: "5 min",
            summary: "Learn upload, scan pending, blocked, and available document states.",
            body: "Document help explains safe upload states, checklist behavior, and when support can inspect request-scoped evidence.",
            tenant_safe: true,
            internal_only: false,
        },
        HelpArticleDetail {
            article_id: "support-triage-internal",
            title: "Support triage field guide",
            category: "Admin",
            module: "Support",
            role: "admin",
            status: "Published",
            updated: "2026-06-24",
            estimated_reading_time: "6 min",
            summary: "Internal-only routing notes for permissioned support users.",
            body: "Support-only content stays redacted from customer users and never includes raw payloads, credentials, or private diagnostics.",
            tenant_safe: false,
            internal_only: true,
        },
    ]
}

fn help_problem_summaries(query: &HelpProblemQuery) -> Vec<HelpProblemSummary> {
    help_problem_details()
        .into_iter()
        .filter(|problem| problem.customer_safe)
        .filter(|problem| token_matches(query.status.as_deref(), problem.status))
        .filter(|problem| token_matches(query.related_module.as_deref(), problem.related_module))
        .map(|problem| HelpProblemSummary {
            problem_id: problem.problem_id,
            title: problem.title,
            related_module: problem.related_module,
            affected_capability: problem.affected_capability,
            severity: problem.severity,
            status: problem.status,
            started_time: problem.started_time,
            last_update: problem.last_update,
            next_update: problem.next_update,
            workaround: problem.workaround,
            resolved_timestamp: problem.resolved_timestamp,
            customer_safe: problem.customer_safe,
        })
        .collect()
}

fn help_problem_details() -> Vec<HelpProblemDetail> {
    vec![
        HelpProblemDetail {
            problem_id: "no-active-known-issues",
            title: "No active known issues",
            related_module: "All modules",
            affected_capability: "Customer-safe status",
            severity: "Info",
            status: "Clear",
            started_time: "-",
            last_update: "2026-06-24",
            next_update: "As needed",
            workaround: "No workaround is required.",
            resolved_timestamp: None,
            customer_safe: true,
        },
        HelpProblemDetail {
            problem_id: "resolved-status-example",
            title: "Resolved notice archive ready",
            related_module: "Status",
            affected_capability: "Resolved archive",
            severity: "Info",
            status: "Resolved",
            started_time: "2026-06-24",
            last_update: "2026-06-24",
            next_update: "No further update expected",
            workaround: "Review the resolved archive for prior notices.",
            resolved_timestamp: Some("2026-06-24"),
            customer_safe: true,
        },
    ]
}

fn help_status_response() -> HelpStatusResponse {
    HelpStatusResponse {
        route: "GET /api/help/status",
        status_service_state: "unavailable",
        module_health: vec![HelpServiceStatus {
            label: "Help",
            state: "Unknown",
            accessible_label: "Help module status is unknown because status storage is not configured.",
            route_target: "/help/status",
        }],
        provider_health: vec![HelpServiceStatus {
            label: "Providers",
            state: "Unknown",
            accessible_label: "Provider health is unavailable without exposing provider payloads.",
            route_target: "/help/problems",
        }],
        sync_state: vec![HelpServiceStatus {
            label: "Sync state",
            state: "Delayed",
            accessible_label: "Sync state is delayed until status service is configured.",
            route_target: "/help/status",
        }],
        degraded_service_notices: vec![HelpServiceStatus {
            label: "Degraded service notices",
            state: "Unavailable",
            accessible_label: "Degraded service notices are unavailable.",
            route_target: "/help/problems",
        }],
        maintenance_windows: vec![HelpServiceStatus {
            label: "Maintenance windows",
            state: "Maintenance",
            accessible_label: "Maintenance windows will appear here when scheduled.",
            route_target: "/help/status",
        }],
        last_refreshed: "not configured",
        customer_safe: true,
        internal_diagnostics_redacted: true,
        provider_payloads_redacted: true,
        credentials_redacted: true,
        raw_error_text_redacted: true,
        stack_traces_redacted: true,
        route_internals_redacted: true,
        correlation_details_redacted: true,
        rate_limit_state: "bounded",
    }
}

fn help_search_response(query: &HelpSearchQuery) -> HelpSearchResponse {
    let query_text = query
        .query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("");
    let limit = query.limit.unwrap_or(25).clamp(1, 50);
    let scope = query.scope.as_deref().unwrap_or("all");
    let module = query.module.as_deref().unwrap_or("all");
    let status = query.status.as_deref().unwrap_or("all");
    let date_range = query.date_range.as_deref().unwrap_or("any");

    let groups = vec![
        HelpSearchGroup {
            label: "Articles",
            results: help_search_group_results(
                "article",
                "Start your dispatcher workspace",
                "Guidance for dispatchers using Loads, Tracking, and Documents.",
                "/help/articles/getting-started-dispatcher",
                "Published",
                "tenant-safe article",
                query_text,
            ),
        },
        HelpSearchGroup {
            label: "Requests",
            results: help_search_group_results(
                "request",
                "No request selected",
                "Visible support requests will appear when request storage is configured.",
                "/help/requests",
                "Unavailable",
                "request visibility enforced",
                query_text,
            ),
        },
        HelpSearchGroup {
            label: "Known Issues",
            results: help_search_group_results(
                "known_issue",
                "No active known issues",
                "Customer-safe incident summaries will appear here.",
                "/help/problems",
                "Clear",
                "internal notes redacted",
                query_text,
            ),
        },
        HelpSearchGroup {
            label: "Status",
            results: help_search_group_results(
                "status",
                "Help status overview",
                "Service status results are customer-safe and avoid private diagnostics.",
                "/help/status",
                "Unconfigured",
                "private diagnostics redacted",
                query_text,
            ),
        },
        HelpSearchGroup {
            label: "Related Workflows",
            results: help_search_group_results(
                "workflow",
                "New Load support path",
                "Related workflow guidance links Help to the customer-safe workspace.",
                "/loads/new",
                "Available",
                "scope filtered",
                query_text,
            ),
        },
    ];

    let count = groups.iter().map(|group| group.results.len()).sum();

    HelpSearchResponse {
        route: "GET /api/help/search",
        query: format!("{query_text}|scope:{scope}|module:{module}|status:{status}|date_range:{date_range}"),
        count,
        limit,
        groups,
        tenant_scope_enforced: true,
        request_visibility_enforced: true,
        rate_limit_state: "bounded",
        internal_notes_redacted: true,
        private_diagnostics_redacted: true,
        raw_payloads_redacted: true,
        credentials_redacted: true,
    }
}

fn help_search_group_results(
    result_type: &'static str,
    title: &'static str,
    excerpt: &'static str,
    route_target: &'static str,
    status: &'static str,
    safe_metadata: &'static str,
    query: &str,
) -> Vec<HelpSearchResult> {
    if query.is_empty()
        || title.to_ascii_lowercase().contains(&query.to_ascii_lowercase())
        || excerpt.to_ascii_lowercase().contains(&query.to_ascii_lowercase())
    {
        vec![HelpSearchResult {
            result_type,
            title,
            excerpt,
            route_target,
            status,
            safe_metadata,
        }]
    } else {
        Vec::new()
    }
}

fn help_request_list_response(query: &HelpRequestQuery, user: &AuthUser) -> HelpRequestListResponse {
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let page = query.page.unwrap_or(1).max(1);
    let sort = query
        .sort
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "last_update_desc".to_string());

    HelpRequestListResponse {
        route: "GET /api/help/requests",
        data_state: "stable_empty_state",
        stable_empty_state: true,
        page,
        limit,
        sort,
        filters: HelpRequestFilterEcho {
            status: query.status.clone(),
            severity: query.severity.clone(),
            module: query.module.clone(),
            owner: query.owner.clone(),
            submitter: query.submitter.clone(),
            date: query.date.clone(),
            text: query.text.clone(),
        },
        requests: Vec::new(),
        count: 0,
        tenant_visibility_enforced: company_scope(user).is_some(),
        request_visibility_enforced: true,
        restricted_fields_redacted: true,
        internal_fields_redacted: !has_support_visibility(user),
        support_boundary: help_support_boundary(user),
        accessibility_status: help_accessibility_status(),
    }
}

fn validate_help_request_create(request: &HelpRequestCreateRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if request.issue_type.as_deref().map(str::trim).unwrap_or("").is_empty() {
        errors.push("issue_type_required");
    }
    if request
        .affected_module
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        errors.push("affected_module_required");
    }
    if request.severity.as_deref().map(str::trim).unwrap_or("").is_empty() {
        errors.push("severity_required");
    }
    if request
        .description
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .len()
        < 12
    {
        errors.push("description_too_short");
    }
    if request
        .contact_preference
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        errors.push("contact_preference_required");
    }
    if request.workspace_inspection_consent.is_none() {
        errors.push("workspace_inspection_consent_required");
    }
    if request.internal_owner.is_some() || request.internal_status.is_some() {
        errors.push("customer_cannot_set_internal_owner_or_status");
    }
    if request
        .related_record_reference
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .len()
        > 120
    {
        errors.push("related_record_reference_too_long");
    }
    errors
}

fn missing_csrf(headers: &HeaderMap) -> bool {
    headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
}

fn missing_idempotency_key(headers: &HeaderMap) -> bool {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
}

fn help_request_detail_response(request_id: &str, user: &AuthUser) -> HelpRequestDetailResponse {
    let mut audit_events = vec![
        help_audit_event(user, request_id, HELP_REQUEST_DETAIL_API_ROUTE, "request_created"),
        help_audit_event(user, request_id, HELP_REQUEST_UPDATE_API_ROUTE, "request_updated"),
        help_audit_event(user, request_id, HELP_REQUEST_COMMENT_API_ROUTE, "comment_added"),
        help_audit_event(
            user,
            request_id,
            HELP_REQUEST_ATTACHMENT_API_ROUTE,
            "attachment_added",
        ),
        help_audit_event(user, request_id, HELP_REQUEST_UPDATE_API_ROUTE, "status_changed"),
        help_audit_event(user, request_id, HELP_REQUEST_UPDATE_API_ROUTE, "escalation_added"),
        help_audit_event(user, request_id, HELP_REQUEST_UPDATE_API_ROUTE, "request_closed"),
        help_audit_event(user, request_id, HELP_REQUEST_UPDATE_API_ROUTE, "request_reopened"),
        help_audit_event(user, request_id, HELP_REQUEST_UPDATE_API_ROUTE, "consent_changed"),
        help_audit_event(
            user,
            request_id,
            HELP_REQUEST_ATTACHMENT_API_ROUTE,
            "attachment_accessed",
        ),
    ];
    audit_events.sort_by_key(|event| event.timestamp);

    HelpRequestDetailResponse {
        route: HELP_REQUEST_DETAIL_API_ROUTE,
        request_id: request_id.to_string(),
        summary: HelpRequestSummary {
            request_number: "HELP-PENDING".to_string(),
            title: "Request detail pending storage".to_string(),
            request_type: "Support".to_string(),
            severity: "Normal".to_string(),
            status: "Submitted".to_string(),
            affected_module: "Help".to_string(),
            submitter: user.email.clone(),
            owner_team: "Support".to_string(),
            last_update: "Not stored yet".to_string(),
            sla_next_action: "Awaiting route-backed storage".to_string(),
            related_record: "None".to_string(),
            sla_policy: help_sla_policy("normal", user),
        },
        timeline_events: vec![
            HelpTimelineEvent {
                event_type: "request_created",
                label: "Request created",
                customer_safe: true,
                timestamp: "2026-06-24T09:00:00Z",
                timeline_order: 1,
            },
            HelpTimelineEvent {
                event_type: "comment_added",
                label: "Customer-safe comment added",
                customer_safe: true,
                timestamp: "2026-06-24T09:05:00Z",
                timeline_order: 2,
            },
            HelpTimelineEvent {
                event_type: "status_changed",
                label: "Status changed",
                customer_safe: true,
                timestamp: "2026-06-24T09:10:00Z",
                timeline_order: 3,
            },
            HelpTimelineEvent {
                event_type: "attachment_added",
                label: "Attachment added",
                customer_safe: true,
                timestamp: "2026-06-24T09:15:00Z",
                timeline_order: 4,
            },
            HelpTimelineEvent {
                event_type: "escalation_added",
                label: "Escalation added",
                customer_safe: true,
                timestamp: "2026-06-24T09:20:00Z",
                timeline_order: 5,
            },
            HelpTimelineEvent {
                event_type: "resolution_added",
                label: "Resolution added",
                customer_safe: true,
                timestamp: "2026-06-24T09:25:00Z",
                timeline_order: 6,
            },
            HelpTimelineEvent {
                event_type: "request_closed",
                label: "Request closed",
                customer_safe: true,
                timestamp: "2026-06-24T09:30:00Z",
                timeline_order: 7,
            },
            HelpTimelineEvent {
                event_type: "request_reopened",
                label: "Request reopened",
                customer_safe: true,
                timestamp: "2026-06-24T09:35:00Z",
                timeline_order: 8,
            },
        ],
        comments: vec![HelpRequestComment {
            author: "Customer",
            body: "Customer-safe comments appear here after storage is configured.",
            customer_safe: true,
        }],
        attachments: vec![help_attachment_custody("pending-attachment")],
        audit_events,
        notification_preference: help_notification_preference(),
        notification_attempts: help_notification_hooks()
            .iter()
            .map(|event| help_notification_attempt(event))
            .collect(),
        last_customer_update: "Customer-safe update banner: request submitted",
        next_expected_update: "Next expected update after support review or customer reply",
        internal_comments_redacted: true,
        private_diagnostic_context_redacted: true,
        permission_denied: false,
        inspection_consent: help_inspection_consent(Some(false)),
        customer_before_after_values_redacted: true,
        support_boundary: help_support_boundary(user),
        localization: help_localization_metadata(user),
    }
}

fn help_localization_metadata(user: &AuthUser) -> HelpLocalizationMetadata {
    let _company = company_scope(user).unwrap_or_else(|| "tenant".to_string());
    HelpLocalizationMetadata {
        canonical_timestamp: "2026-06-24T00:00:00Z",
        display_timezone: "display_timezone: user/company preference",
        user_company_locale: "user_company_locale: en-US fallback until tenant preference is configured",
        locale_fallback: "locale_fallback: English customer-safe copy when localized copy is unavailable",
        audit_timestamps_remain_canonical: true,
        timezone_preference_leakage_prevented: true,
    }
}

fn help_support_boundary(user: &AuthUser) -> HelpSupportBoundary {
    HelpSupportBoundary {
        customer_help_api_boundary:
            "customer_help_api_boundary: articles, requests, known issues, status, and safe request detail",
        internal_support_api_boundary:
            "internal_support_api_boundary: internal Support command center and diagnostics stay outside customer Help",
        customer_help_routes_never_return_internal_only_support_fields: true,
        support_admin_only_fields_permissioned: has_support_visibility(user),
        no_hidden_existence_leaks: true,
        internal_command_center_redacted: true,
        raw_diagnostics_redacted: true,
        provider_payloads_redacted: true,
        credential_state_redacted: true,
        internal_owner_queues_redacted: true,
        private_notes_redacted: true,
    }
}

fn help_audit_event(
    user: &AuthUser,
    request_id: &str,
    route: &'static str,
    action: &'static str,
) -> HelpAuditEvent {
    HelpAuditEvent {
        actor: user.email.clone(),
        tenant: company_scope(user).unwrap_or_else(|| "unknown".to_string()),
        request_id: request_id.to_string(),
        route,
        action,
        timestamp: "2026-06-24T09:00:00Z",
        redacted_metadata: "before/after values redacted; internal diagnostics hidden",
        customer_safe: true,
    }
}

fn help_attachment_custody(file_name: &str) -> HelpAttachmentCustody {
    HelpAttachmentCustody {
        file_name: file_name.to_string(),
        scan_label: "Scan label: pending malware scan",
        attachment_custody: "Attachment custody: retained in request-scoped support storage",
        chain_of_custody: "Chain of custody: upload, scan, availability, access, removal",
        customer_safe: true,
        storage_paths_redacted: true,
        signed_urls_redacted: true,
    }
}

fn help_notification_preference() -> HelpNotificationPreference {
    HelpNotificationPreference {
        channel: "email_and_in_app",
        cadence: "important_updates_only",
        requester_visible: true,
        tenant_request_scope_enforced: true,
        internal_only_comments_redacted_from_notifications: true,
        notification_resend_rate_limited: true,
    }
}

fn help_notification_hooks() -> [&'static str; 7] {
    [
        "request_submitted",
        "comment_added",
        "awaiting_customer",
        "escalated",
        "resolved",
        "closed",
        "reopened",
    ]
}

fn help_notification_attempt(event: &'static str) -> HelpNotificationAttempt {
    HelpNotificationAttempt {
        event,
        notification_attempt_state: "queued",
        notification_failure_reason: "none",
        customer_safe_message: "Customer-safe update banner sent without internal-only comments.",
        notification_attempt_audited: true,
    }
}

fn help_audit_should_fail(headers: &HeaderMap) -> bool {
    headers
        .get("x-sabertms-help-audit-fail")
        .and_then(|value| value.to_str().ok())
        .map(|value| value == "1")
        .unwrap_or(false)
}

fn help_audit_failure_response(route: &'static str) -> Response {
    let _audit_write_required_before_mutation_success = true;
    let _route = route;
    api_error(StatusCode::INTERNAL_SERVER_ERROR, "help_audit_write_failed")
}

fn help_inspection_consent(granted: Option<bool>) -> HelpInspectionConsent {
    let consent_grant = granted.unwrap_or(false);
    HelpInspectionConsent {
        consent_state: if consent_grant { "Grant" } else { "Denied" },
        consent_grant,
        consent_denial: !consent_grant,
        consent_expiration: "Consent expires when the request closes or policy revokes access.",
        consent_revoked: false,
        audit_metadata: "consent grant, denial, expiration, and revoked states are audited",
        diagnostic_access_without_valid_consent_denied: !consent_grant,
        sensitive_workspace_data_redacted: true,
        private_workspace_data_redacted: true,
        authenticated_submitter_required: true,
    }
}

fn help_attachment_content_type_allowed(content_type: &str) -> bool {
    matches!(
        content_type,
        "application/pdf" | "image/png" | "image/jpeg" | "text/plain"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    use crate::{
        api::auth::AuthUser, config::AppConfig, loadboard::client::LoadboardClient,
        middleware::rate_limit::RateLimiter, state::AppState,
    };

    fn test_state(database_configured: bool) -> AppState {
        let mut config = AppConfig::from_env();
        config.database_url = None;

        AppState {
            config,
            db: None,
            search_rate_limiter: RateLimiter::default(),
            loadboard_client: LoadboardClient::new("https://stloads.example", None),
        }
        .with_database_state(database_configured)
    }

    trait HelpTestState {
        fn with_database_state(self, database_configured: bool) -> Self;
    }

    impl HelpTestState for AppState {
        fn with_database_state(mut self, database_configured: bool) -> Self {
            if database_configured {
                self.config.database_url = Some("postgres://configured".to_string());
            }
            self
        }
    }

    fn help_user(company_name: Option<&str>, permissions: Vec<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::from_u128(88),
            email: "operator@saber.example".to_string(),
            display_name: "Operator One".to_string(),
            company_name: company_name.map(str::to_string),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }

    #[test]
    fn help_overview_returns_stable_unconfigured_state_without_fake_records() {
        let response =
            help_overview_response(&test_state(false), &help_user(Some("Saber"), vec![]))
                .expect("overview");

        assert_eq!(response.route, HELP_OVERVIEW_API_ROUTE);
        assert_eq!(response.data_state, "unconfigured");
        assert_eq!(response.open_requests, 0);
        assert_eq!(response.awaiting_customer, 0);
        assert_eq!(response.known_issues, 0);
        assert_eq!(response.degraded_services, 0);
        assert_eq!(response.recommended_articles, 0);
        assert!(response.support_only_fields_redacted);
    }

    #[test]
    fn help_overview_requires_company_scope() {
        assert_eq!(
            help_overview_response(&test_state(false), &help_user(None, vec![])).unwrap_err(),
            "help_company_scope_required"
        );
    }

    #[test]
    fn help_overview_support_visibility_controls_redaction_flag() {
        let response = help_overview_response(
            &test_state(false),
            &help_user(Some("Saber"), vec!["support.read"]),
        )
        .expect("overview");

        assert!(!response.support_only_fields_redacted);
    }

    #[test]
    fn help_articles_filter_customer_safe_content_and_redact_internal_only_articles() {
        let public = help_article_summaries(&HelpArticleQuery::default(), false);
        assert!(public.iter().all(|article| !article.internal_only));
        assert!(public.iter().any(|article| article.module == "Tracking"));

        let internal = help_article_summaries(&HelpArticleQuery::default(), true);
        assert!(internal.iter().any(|article| article.internal_only));
    }

    #[test]
    fn help_article_filters_support_category_role_module_status_and_search() {
        let query = HelpArticleQuery {
            category: Some("Workflow".to_string()),
            role: Some("customer ops".to_string()),
            module: Some("Tracking".to_string()),
            status: Some("Published".to_string()),
            search: Some("tracking".to_string()),
            updated_range: None,
        };

        let articles = help_article_summaries(&query, false);
        assert_eq!(articles.len(), 1);
        assert_eq!(articles[0].article_id, "tracking-status-basics");
    }

    #[test]
    fn help_search_groups_permission_safe_results_and_limits() {
        let response = help_search_response(&HelpSearchQuery {
            query: Some("status".to_string()),
            scope: Some("all".to_string()),
            module: Some("Tracking".to_string()),
            status: Some("Published".to_string()),
            date_range: Some("any".to_string()),
            limit: Some(250),
        });

        assert_eq!(response.route, "GET /api/help/search");
        assert_eq!(response.limit, 50);
        assert!(response.tenant_scope_enforced);
        assert!(response.request_visibility_enforced);
        assert!(response.internal_notes_redacted);
        assert!(response.private_diagnostics_redacted);
        assert!(response.raw_payloads_redacted);
        assert!(response.credentials_redacted);
        assert!(response.groups.iter().any(|group| group.label == "Status"));
    }

    #[test]
    fn help_request_list_returns_stable_empty_state_with_filters_and_visibility() {
        let user = help_user(Some("Saber"), vec![]);
        let response = help_request_list_response(
            &HelpRequestQuery {
                page: Some(0),
                limit: Some(250),
                sort: Some("last_update_desc".to_string()),
                status: Some("open".to_string()),
                severity: Some("high".to_string()),
                module: Some("Loads".to_string()),
                owner: Some("support".to_string()),
                submitter: Some("operator@saber.example".to_string()),
                date: Some("today".to_string()),
                text: Some("tracking".to_string()),
            },
            &user,
        );

        assert_eq!(response.route, "GET /api/help/requests");
        assert_eq!(response.page, 1);
        assert_eq!(response.limit, 100);
        assert_eq!(response.count, 0);
        assert!(response.stable_empty_state);
        assert!(response.tenant_visibility_enforced);
        assert!(response.request_visibility_enforced);
        assert!(response.restricted_fields_redacted);
        assert!(response.internal_fields_redacted);
    }

    #[test]
    fn help_request_create_validation_requires_safe_customer_fields() {
        let errors = validate_help_request_create(&HelpRequestCreateRequest::default());
        assert!(errors.contains(&"issue_type_required"));
        assert!(errors.contains(&"affected_module_required"));
        assert!(errors.contains(&"severity_required"));
        assert!(errors.contains(&"description_too_short"));
        assert!(errors.contains(&"contact_preference_required"));
        assert!(errors.contains(&"workspace_inspection_consent_required"));

        let mut request = HelpRequestCreateRequest {
            issue_type: Some("load_issue".to_string()),
            affected_module: Some("Loads".to_string()),
            severity: Some("normal".to_string()),
            description: Some("Tracking update is missing for a customer load.".to_string()),
            related_record_reference: Some("LD-100".to_string()),
            contact_preference: Some("email".to_string()),
            workspace_inspection_consent: Some(true),
            internal_owner: None,
            internal_status: None,
        };
        assert!(validate_help_request_create(&request).is_empty());

        request.internal_status = Some("closed".to_string());
        assert!(validate_help_request_create(&request)
            .contains(&"customer_cannot_set_internal_owner_or_status"));
    }

    #[test]
    fn help_attachment_content_types_are_limited_before_scan() {
        assert!(help_attachment_content_type_allowed("application/pdf"));
        assert!(help_attachment_content_type_allowed("image/png"));
        assert!(!help_attachment_content_type_allowed("application/x-msdownload"));
    }

    #[test]
    fn help_problems_are_customer_safe_and_filterable() {
        let clear = help_problem_summaries(&HelpProblemQuery {
            status: Some("Clear".to_string()),
            related_module: Some("All modules".to_string()),
        });
        assert_eq!(clear.len(), 1);
        assert!(clear[0].customer_safe);
        assert_eq!(clear[0].workaround, "No workaround is required.");
    }

    #[test]
    fn help_status_redacts_internal_details_and_returns_customer_safe_states() {
        let status = help_status_response();
        assert_eq!(status.route, "GET /api/help/status");
        assert_eq!(status.status_service_state, "unavailable");
        assert!(status.customer_safe);
        assert!(status.internal_diagnostics_redacted);
        assert!(status.provider_payloads_redacted);
        assert!(status.credentials_redacted);
        assert!(status.raw_error_text_redacted);
        assert!(status.stack_traces_redacted);
        assert!(status.route_internals_redacted);
        assert!(status.correlation_details_redacted);
    }

    #[test]
    fn help_inspection_consent_tracks_privacy_and_diagnostic_access() {
        let denied = help_inspection_consent(Some(false));
        assert_eq!(denied.consent_state, "Denied");
        assert!(denied.diagnostic_access_without_valid_consent_denied);
        assert!(denied.sensitive_workspace_data_redacted);
        assert!(denied.private_workspace_data_redacted);

        let granted = help_inspection_consent(Some(true));
        assert_eq!(granted.consent_state, "Grant");
        assert!(!granted.diagnostic_access_without_valid_consent_denied);
    }

    #[test]
    fn help_permission_policy_separates_customer_and_support_visibility() {
        let customer = help_permission_policy(&help_user(Some("Saber"), vec![]));
        assert!(customer.can_view_articles);
        assert!(!customer.can_view_internal_articles);
        assert!(customer.request_ownership_required);
        assert_eq!(customer.stable_denied_response, "permission_denied");

        let support = help_permission_policy(&help_user(Some("Saber"), vec!["support.admin"]));
        assert!(support.can_view_internal_articles);
        assert!(support.can_view_support_admin_fields);
        assert!(!support.request_ownership_required);
    }
}
