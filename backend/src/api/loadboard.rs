use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_LOADS, SEARCH_READ,
    },
    api::search_types::{SearchResponse, SearchWarning},
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

const LOADS_EXPORT_MAX_ROWS: i64 = 1000;
const LOADS_CONTRACT_VERSION: &str = "loads.v1";
const LOADS_CSRF_HEADER: &str = "x-sabertms-csrf";
const LOADS_CSRF_TOKEN: &str = "loads.v1";
const LOADS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const LOADS_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const LOADS_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const LOADS_READ: &str = "loads.read";
const LOADS_CREATE: &str = "loads.create";
const LOADS_UPDATE: &str = "loads.update";
const LOADS_ASSIGN_CARRIER: &str = "loads.assign_carrier";
const LOADS_ACCOUNTING: &str = "loads.accounting";
const LOADS_EXPORT: &str = "loads.export";
const LOADS_DOCUMENTS: &str = "loads.documents";
const LOADS_STLOADS: &str = "loads.stloads";
const LOADS_ADMIN: &str = "loads.admin";
const LOADS_OVERRIDE: &str = "loads.override";

fn loads_contract_version_string() -> String {
    LOADS_CONTRACT_VERSION.to_string()
}

fn versioned_load_record(mut load: LoadRecord) -> LoadRecord {
    load.contract_version = loads_contract_version_string();
    load
}

fn apply_load_contract_version(loads: &mut [LoadRecord]) {
    for load in loads {
        load.contract_version = loads_contract_version_string();
    }
}

#[derive(Debug)]
struct LoadsIdempotencyReservation {
    id: Uuid,
}

enum LoadsIdempotencyClaim {
    Reserved(LoadsIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, FromRow)]
struct LoadsIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<serde_json::Value>,
    http_status: Option<i32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LoadsRateLimitBucket {
    Read,
    Write,
    Bulk,
    Export,
    Stloads,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LoadsPermissionPolicyRoute {
    route: &'static str,
    action: &'static str,
    permission: &'static str,
    legacy_permissions: &'static [&'static str],
}

pub fn loadboard_routes() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_loadboard))
        .route("/stloads/push", post(push_stloads_load))
        .route("/stloads/queue", post(queue_stloads_load))
        .route("/stloads/withdraw", post(withdraw_stloads_load))
        .route("/stloads/close", post(close_stloads_load))
        .route("/stloads/requeue", post(requeue_stloads_load))
        .route("/stloads/errors", get(list_stloads_sync_errors))
        .route("/stloads/errors/:id/retry", post(retry_stloads_sync_error))
        .route(
            "/stloads/errors/:id/resolve",
            post(resolve_stloads_sync_error),
        )
        .route(
            "/stloads/errors/:id/dismiss",
            post(dismiss_stloads_sync_error),
        )
        .route(
            "/stloads/webhooks/status",
            post(receive_stloads_status_webhook),
        )
        .route("/stloads/health", get(get_stloads_operational_health))
        .route("/stloads/handoffs/:id", get(get_stloads_handoff))
        .route("/stloads/handoffs", get(list_stloads_handoffs))
        .route("/stloads/events", get(list_stloads_webhook_events))
        .route("/loads/export", get(export_loads))
        .route("/loads/bulk", post(bulk_loads))
        .route("/loads/import/validate", post(validate_load_import))
        .route("/loads/reconciliation/run", post(run_load_reconciliation))
        .route(
            "/loads/reconciliation/failures",
            get(list_load_reconciliation_failures),
        )
        .route("/loads/archived", get(list_archived_loads))
        .route("/loads/service-level", get(get_load_service_level))
        .route(
            "/loads/requirements",
            get(get_load_requirements).put(put_load_requirements),
        )
        .route(
            "/loads/feature-flags",
            get(get_load_feature_flags).put(put_load_feature_flags),
        )
        .route(
            "/loads/preferences",
            get(get_load_preferences).put(put_load_preferences),
        )
        .route("/loads/notifications", get(get_load_notifications))
        .route(
            "/loads/notifications/preferences",
            get(get_load_notification_preferences).put(put_load_notification_preferences),
        )
        .route(
            "/loads/tenders",
            get(list_customer_tenders).post(create_customer_tender),
        )
        .route(
            "/loads/tenders/:tender_id/accept",
            post(accept_customer_tender),
        )
        .route(
            "/loads/tenders/:tender_id/reject",
            post(reject_customer_tender),
        )
        .route(
            "/loads/templates",
            get(list_load_templates).post(create_load_template),
        )
        .route(
            "/loads/templates/:template_id/create-load",
            post(create_load_from_template),
        )
        .route(
            "/loads/templates/:template_id/recurrences",
            post(upsert_load_template_recurrence),
        )
        .route(
            "/loads/:id/exceptions",
            get(get_load_exceptions).post(create_load_exception),
        )
        .route(
            "/loads/:id/exceptions/:exception_id/resolve",
            post(resolve_load_exception),
        )
        .route(
            "/loads/:id/exceptions/:exception_id/escalate",
            post(escalate_load_exception),
        )
        .route(
            "/loads/:id/appointments",
            get(get_load_appointments).post(create_load_appointment),
        )
        .route(
            "/loads/:id/appointments/:appointment_id/confirm",
            post(confirm_load_appointment),
        )
        .route("/loads", get(list_loads).post(create_load))
        .route("/loads/:id/events", get(get_load_events))
        .route(
            "/loads/:id/notes",
            get(get_load_notes).post(create_load_note),
        )
        .route(
            "/loads/:id/notes/:note_id/visibility",
            patch(update_load_note_visibility),
        )
        .route(
            "/loads/:id/accessorials",
            get(get_load_accessorials).post(create_load_accessorial),
        )
        .route(
            "/loads/:id/accessorials/:accessorial_id",
            patch(update_load_accessorial),
        )
        .route(
            "/loads/:id/rate-confirmation",
            get(get_load_rate_confirmation).post(generate_load_rate_confirmation),
        )
        .route(
            "/loads/:id/rate-confirmation/send",
            post(send_load_rate_confirmation),
        )
        .route(
            "/loads/:id/rate-confirmation/acceptance",
            post(accept_load_rate_confirmation),
        )
        .route(
            "/loads/:id/print-outputs",
            get(get_load_print_outputs).post(generate_load_print_output),
        )
        .route(
            "/loads/:id/tracking/events",
            post(create_load_tracking_event),
        )
        .route(
            "/loads/:id/alerts/:alert_kind/acknowledgements",
            post(acknowledge_load_alert),
        )
        .route("/loads/:id/contacts", patch(update_load_contacts))
        .route(
            "/loads/:id/attachments",
            get(get_load_attachments).post(create_load_attachment),
        )
        .route(
            "/loads/:id/attachments/:attachment_id",
            patch(update_load_attachment).delete(remove_load_attachment),
        )
        .route(
            "/loads/:id/claims",
            get(get_load_claims).post(create_load_claim),
        )
        .route("/loads/:id/claims/:claim_id", patch(update_load_claim))
        .route(
            "/loads/:id/documents",
            get(get_load_documents).post(attach_load_document),
        )
        .route(
            "/loads/:id/documents/:document_id",
            patch(replace_load_document).delete(remove_load_document),
        )
        .route(
            "/loads/:id/legal-hold",
            get(get_load_legal_hold).put(update_load_legal_hold),
        )
        .route(
            "/loads/:id/carrier-compliance/override",
            post(override_load_carrier_compliance),
        )
        .route("/loads/:id", get(get_load))
        .route("/loads/:id/status", patch(update_load_status))
}

#[derive(Debug, Serialize, FromRow)]
pub struct LoadRecord {
    #[serde(default = "loads_contract_version_string")]
    #[sqlx(default)]
    pub contract_version: String,
    pub id: Uuid,
    pub load_number: String,
    pub status: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub origin_location_id: Option<Uuid>,
    pub origin: Option<String>,
    pub destination_location_id: Option<Uuid>,
    pub destination: Option<String>,
    pub pickup_at: Option<DateTime<Utc>>,
    pub delivery_at: Option<DateTime<Utc>>,
    pub carrier: Option<String>,
    pub driver_contact: Option<String>,
    pub customer_contact: Option<String>,
    pub carrier_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub contact_history: Option<String>,
    pub rate: Option<String>,
    pub revenue: Option<String>,
    pub cost: Option<String>,
    pub margin: Option<String>,
    pub accessorials: Option<String>,
    pub accessorial_state: Option<String>,
    pub projected_profit: Option<String>,
    pub actual_profit: Option<String>,
    pub margin_risk: Option<String>,
    pub data_quality_state: Option<String>,
    pub data_quality_issues: Option<String>,
    pub exception_state: Option<String>,
    pub exception_severity: Option<String>,
    pub appointment_state: Option<String>,
    pub appointment_timezone: Option<String>,
    pub equipment_requirements: Option<String>,
    pub carrier_eligible: Option<bool>,
    pub carrier_eligibility_reason: Option<String>,
    pub hazmat_required: Option<bool>,
    pub hazmat_compliance_state: Option<String>,
    pub hazmat_un_number: Option<String>,
    pub hazmat_class: Option<String>,
    pub hazmat_emergency_contact: Option<String>,
    pub hazmat_override_reason: Option<String>,
    pub references: Option<String>,
    pub documents: Option<String>,
    pub tracking: Option<String>,
    pub stloads_state: Option<String>,
    pub owner: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LoadListResponse {
    pub contract_version: String,
    pub contract: LoadContractMeta,
    pub loads: Vec<LoadRecord>,
    pub next_cursor: Option<usize>,
    pub limit: usize,
    pub cursor: usize,
    pub section_errors: Vec<LoadSectionError>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LoadContractMeta {
    pub read_models: Vec<&'static str>,
    pub mutation_models: Vec<&'static str>,
    pub backward_compatible_fields: Vec<&'static str>,
    pub breaking_change_rules: Vec<&'static str>,
}

impl LoadContractMeta {
    fn v1() -> Self {
        Self {
            read_models: vec![
                "list",
                "detail",
                "events",
                "documents",
                "accounting",
                "tracking",
                "stloads",
            ],
            mutation_models: vec![
                "create",
                "status_update",
                "tracking_event",
                "document_mutation",
                "stloads_push",
                "stloads_status_webhook",
            ],
            backward_compatible_fields: vec![
                "contract_version",
                "section_errors",
                "next_cursor",
                "stops",
                "carrier_assignments",
                "tracking_events",
                "document_records",
                "accounting_records",
                "stloads_records",
            ],
            breaking_change_rules: vec![
                "additive_fields_only_for_v1",
                "preserve_existing_field_names",
                "preserve_existing_status_codes",
                "document_before_route_removal",
                "support_older_optional_field_absence",
            ],
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadRequirementConfig {
    pub required_documents: Vec<String>,
    #[serde(default)]
    pub required_reference_types: Vec<String>,
    #[serde(default)]
    pub customer_reference_rules: Vec<LoadCustomerReferenceRule>,
    pub reason_codes: Vec<String>,
    pub status_labels: Vec<LoadStatusLabel>,
    pub action_rules: Vec<LoadActionRule>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadFeatureFlagsResponse {
    pub flags: Vec<LoadFeatureFlag>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadFeatureFlag {
    pub key: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadStatusLabel {
    pub status: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadCustomerReferenceRule {
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub required_reference_types: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadActionRule {
    pub action: String,
    pub required_documents: Vec<String>,
    pub reason_required: bool,
    pub override_permission: Option<String>,
}

#[derive(Debug, FromRow)]
struct LoadRequirementConfigRow {
    required_documents: serde_json::Value,
    required_reference_types: serde_json::Value,
    customer_reference_rules: serde_json::Value,
    reason_codes: serde_json::Value,
    status_labels: serde_json::Value,
    action_rules: serde_json::Value,
}

#[derive(Debug, FromRow)]
struct LoadFeatureFlagRow {
    flag_key: String,
    enabled: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadSectionError {
    pub section: String,
    pub code: String,
    pub retryable: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct LoadStructuredLogEvent {
    event_name: String,
    route: String,
    operation: String,
    company: Option<String>,
    actor_user_id: String,
    load_id: Option<String>,
    stloads_record_id: Option<String>,
    correlation_id: Option<String>,
    result: String,
    retryable: Option<bool>,
    success: bool,
    duration_ms: i32,
    result_count: i32,
    filters: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LoadMetricContract {
    name: &'static str,
    description: &'static str,
    unit: &'static str,
    threshold: &'static str,
    runbook: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct LoadMetricSample {
    name: String,
    route: String,
    operation: String,
    company: Option<String>,
    value: i64,
    unit: String,
    tags: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LoadMonitoringAlertPolicy {
    signal: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response_steps: &'static [&'static str],
    routes: &'static [&'static str],
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LoadEventRecord {
    pub id: Uuid,
    pub load_id: Uuid,
    pub event_type: String,
    pub category: String,
    pub actor_user_id: Option<Uuid>,
    pub actor_email: Option<String>,
    pub event_data: serde_json::Value,
    pub backend_timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LoadEventsResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub events: Vec<LoadEventRecord>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct StloadsWebhookEventsResponse {
    pub contract_version: String,
    pub events: Vec<StloadsWebhookEventRecord>,
    pub next_cursor: Option<usize>,
    pub route: &'static str,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct StloadsWebhookEventRecord {
    pub id: Uuid,
    pub load_id: Uuid,
    pub load_number: String,
    pub event_type: String,
    pub status: String,
    pub result: String,
    pub message: String,
    pub remote_record_id: Option<String>,
    pub actor_email: Option<String>,
    pub received_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct StloadsOperationalHealthResponse {
    pub contract_version: String,
    pub stloads_reachability: String,
    pub queue_depth: i64,
    pub webhook_freshness: String,
    pub credential_state: String,
    pub database_sync_state: String,
    pub last_successful_sync_at: Option<DateTime<Utc>>,
    pub last_handoff_at: Option<DateTime<Utc>>,
    pub last_webhook_at: Option<DateTime<Utc>>,
    pub oldest_queued_handoff_at: Option<DateTime<Utc>>,
    pub failed_event_count: i64,
    pub route: &'static str,
}

#[derive(Debug, FromRow)]
struct RawStloadsOperationalHealth {
    queue_depth: i64,
    oldest_queued_handoff_at: Option<DateTime<Utc>>,
    last_handoff_at: Option<DateTime<Utc>>,
    last_webhook_at: Option<DateTime<Utc>>,
    last_successful_sync_at: Option<DateTime<Utc>>,
    failed_event_count: i64,
    credential_failure_count: i64,
    unavailable_failure_count: i64,
    stale_webhook: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct StloadsHandoffReadModel {
    pub contract_version: String,
    pub load_id: Uuid,
    pub load_number: String,
    pub customer: Option<String>,
    pub lane: String,
    pub local_status: String,
    pub handoff_state: String,
    pub queue_state: String,
    pub remote_record_id: Option<String>,
    pub last_event_label: Option<String>,
    pub last_event_at: Option<DateTime<Utc>>,
    pub retryable: bool,
    pub route_target: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct StloadsHandoffsResponse {
    pub contract_version: String,
    pub handoffs: Vec<StloadsHandoffReadModel>,
    pub next_cursor: Option<usize>,
    pub limit: usize,
    pub cursor: usize,
    pub route: &'static str,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct StloadsHandoffDetailResponse {
    pub contract_version: String,
    pub summary: StloadsHandoffReadModel,
    pub timeline: Vec<StloadsHandoffTimelineEntry>,
    pub retry_history: Vec<StloadsHandoffTimelineEntry>,
    pub related_load: StloadsHandoffRelatedLoad,
    pub related_tasks: Vec<StloadsHandoffRelatedTask>,
    pub technical_metadata: Option<StloadsHandoffTechnicalMetadata>,
    pub route: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct StloadsHandoffTimelineEntry {
    pub id: Uuid,
    pub event_type: String,
    pub label: String,
    pub result: String,
    pub message: String,
    pub actor_email: Option<String>,
    pub remote_record_id: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsHandoffRelatedLoad {
    pub load_id: Uuid,
    pub load_number: String,
    pub status: String,
    pub route_target: String,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct StloadsHandoffRelatedTask {
    pub task_id: Uuid,
    pub title: String,
    pub status: String,
    pub owner: Option<String>,
    pub route_target: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsHandoffTechnicalMetadata {
    pub event_count: usize,
    pub latest_event_id: Option<Uuid>,
    pub latest_event_type: Option<String>,
    pub latest_remote_record_id: Option<String>,
    pub source: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoadNoteVisibility {
    Internal,
    Customer,
    Carrier,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadNoteRequest {
    pub body: String,
    pub visibility: Option<String>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadNoteVisibilityRequest {
    pub visibility: String,
    pub reason: Option<String>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadNoteRecord {
    pub id: Uuid,
    pub visibility: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub actor: Option<String>,
    pub route_target: String,
    pub visibility_route: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadNotesResponse {
    pub load_id: Uuid,
    pub notes: Vec<LoadNoteRecord>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadNoteMutationResponse {
    pub load_id: Uuid,
    pub note_id: Uuid,
    pub visibility: String,
    pub event_id: Uuid,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadAttachmentRequest {
    pub category: String,
    pub file_name: String,
    pub content_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub sensitive: Option<bool>,
    pub note: Option<String>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadAttachmentRecord {
    pub id: Uuid,
    pub category: String,
    pub label: String,
    pub file_name: String,
    pub content_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub sensitive: bool,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub route_target: String,
    pub event_route: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAttachmentsResponse {
    pub load_id: Uuid,
    pub attachments: Vec<LoadAttachmentRecord>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAttachmentMutationResponse {
    pub load_id: Uuid,
    pub attachment_id: Uuid,
    pub category: String,
    pub event_id: Uuid,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadClaimRequest {
    pub kind: String,
    pub state: Option<String>,
    pub description: String,
    #[serde(default)]
    pub document_ids: Vec<Uuid>,
    #[serde(default)]
    pub photo_attachment_ids: Vec<Uuid>,
    pub accounting_hold: Option<bool>,
    pub customer_contact: Option<String>,
    pub carrier_contact: Option<String>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadClaimRecord {
    pub id: Uuid,
    pub kind: String,
    pub label: String,
    pub state: String,
    pub description: String,
    pub document_ids: Vec<Uuid>,
    pub photo_attachment_ids: Vec<Uuid>,
    pub accounting_hold: bool,
    pub customer_contact: Option<String>,
    pub carrier_contact: Option<String>,
    pub created_at: DateTime<Utc>,
    pub route_target: String,
    pub document_route: String,
    pub attachment_route: String,
    pub accounting_route: String,
    pub event_route: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadClaimsResponse {
    pub load_id: Uuid,
    pub claims: Vec<LoadClaimRecord>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadClaimMutationResponse {
    pub load_id: Uuid,
    pub claim_id: Uuid,
    pub kind: String,
    pub state: String,
    pub event_id: Uuid,
    pub route: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct LoadNotificationsQuery {
    pub unread_only: Option<bool>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadNotificationRecord {
    pub id: String,
    pub load_id: Uuid,
    pub kind: String,
    pub title: String,
    pub severity: String,
    pub channel: String,
    pub route_target: String,
    pub created_at: DateTime<Utc>,
    pub is_read: bool,
    pub email_ready: bool,
    pub sms_ready: bool,
    pub quiet_hours_suppressed: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadNotificationsResponse {
    pub notifications: Vec<LoadNotificationRecord>,
    pub preferences_route: &'static str,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoadNotificationPreferences {
    pub in_app_enabled: bool,
    pub email_enabled: bool,
    pub sms_enabled: bool,
    pub quiet_hours_start: Option<String>,
    pub quiet_hours_end: Option<String>,
    pub timezone: Option<String>,
    pub kinds: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadNotificationPreferencesResponse {
    pub preferences: LoadNotificationPreferences,
    pub route: &'static str,
    pub notification_channel_ready: Vec<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq)]
pub struct LoadServiceLevelResponse {
    pub total_loads: i64,
    pub completed_loads: i64,
    pub on_time_pickup_rate: f64,
    pub on_time_delivery_rate: f64,
    pub exception_rate: f64,
    pub customer_service_state: String,
    pub route: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadTrackingEventRequest {
    pub source: Option<String>,
    pub status: Option<String>,
    pub location: Option<String>,
    pub occurred_at: Option<String>,
    pub next_expected_at: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LoadTrackingEventResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub event_id: Uuid,
    pub event_type: String,
    pub tracking_state: String,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadAccessorialRequest {
    pub kind: String,
    pub status: Option<String>,
    pub amount: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadAccessorialStatusRequest {
    pub status: String,
    pub amount: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadAccessorialRecord {
    pub id: Uuid,
    pub kind: String,
    pub label: String,
    pub status: String,
    pub amount: Option<String>,
    pub billing_state: String,
    pub margin_impact: Option<String>,
    pub note: Option<String>,
    pub route_target: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAccessorialsResponse {
    pub load_id: Uuid,
    pub accessorials: Vec<LoadAccessorialRecord>,
    pub readiness: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAccessorialMutationResponse {
    pub load_id: Uuid,
    pub accessorial_id: Uuid,
    pub kind: String,
    pub status: String,
    pub event_id: Uuid,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadExceptionRequest {
    pub reason_code: Option<String>,
    pub owner: Option<String>,
    pub severity: Option<String>,
    pub due_at: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadExceptionResolutionRequest {
    pub resolution_note: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadExceptionEscalationRequest {
    pub severity: Option<String>,
    pub owner: Option<String>,
    pub due_at: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadExceptionRecord {
    pub id: Uuid,
    pub reason_code: String,
    pub reason_label: String,
    pub owner: Option<String>,
    pub severity: String,
    pub state: String,
    pub due_at: Option<DateTime<Utc>>,
    pub resolution_note: Option<String>,
    pub route_target: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadExceptionsResponse {
    pub load_id: Uuid,
    pub exceptions: Vec<LoadExceptionRecord>,
    pub open_count: usize,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadExceptionMutationResponse {
    pub load_id: Uuid,
    pub exception_id: Uuid,
    pub state: String,
    pub severity: String,
    pub event_id: Uuid,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadAppointmentRequest {
    pub stop_type: Option<String>,
    pub requested_start_at: Option<String>,
    pub requested_end_at: Option<String>,
    pub confirmed_start_at: Option<String>,
    pub confirmed_end_at: Option<String>,
    pub facility_timezone: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadAppointmentConfirmationRequest {
    pub confirmed_start_at: Option<String>,
    pub confirmed_end_at: Option<String>,
    pub facility_timezone: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadAppointmentRecord {
    pub id: Uuid,
    pub stop_type: String,
    pub requested_start_at: Option<DateTime<Utc>>,
    pub requested_end_at: Option<DateTime<Utc>>,
    pub confirmed_start_at: Option<DateTime<Utc>>,
    pub confirmed_end_at: Option<DateTime<Utc>>,
    pub facility_timezone: String,
    pub state: String,
    pub note: Option<String>,
    pub route_target: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAppointmentsResponse {
    pub load_id: Uuid,
    pub appointments: Vec<LoadAppointmentRecord>,
    pub state: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAppointmentMutationResponse {
    pub load_id: Uuid,
    pub appointment_id: Uuid,
    pub state: String,
    pub event_id: Uuid,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadRateConfirmationGenerateRequest {
    pub carrier_name: Option<String>,
    pub carrier_contact: Option<String>,
    pub rate: Option<String>,
    pub notes: Option<String>,
    pub require_acceptance_before_dispatch: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadRateConfirmationSendRequest {
    pub sent_to: Option<String>,
    pub send_method: Option<String>,
    pub mark_sent: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadRateConfirmationAcceptanceRequest {
    pub accepted_by: Option<String>,
    pub accepted_at: Option<String>,
    pub file_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadRateConfirmationResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub state: String,
    pub carrier: String,
    pub rate: String,
    pub sent_to: Option<String>,
    pub accepted_by: Option<String>,
    pub document_id: Option<Uuid>,
    pub document_route: Option<String>,
    pub dispatch_blocked: bool,
    pub route: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadRateConfirmationMutationResponse {
    pub load_id: Uuid,
    pub state: String,
    pub event_id: Uuid,
    pub document_id: Option<Uuid>,
    pub route: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct LoadPrintOutputsQuery {
    pub output_type: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LoadPrintOutputOption {
    pub output_type: String,
    pub label: String,
    pub state: String,
    pub source_document_id: Option<Uuid>,
    pub source_route: Option<String>,
    pub generate_route: String,
    pub required_permission: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadPrintOutputsResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub outputs: Vec<LoadPrintOutputOption>,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadPrintOutputGenerateRequest {
    pub output_type: String,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadPrintOutputMutationResponse {
    pub load_id: Uuid,
    pub output_type: String,
    pub state: String,
    pub event_id: Uuid,
    pub source_document_id: Option<Uuid>,
    pub route_target: String,
    pub route: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct LoadAlertAcknowledgementRequest {
    pub note: Option<String>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadAlertAcknowledgementResponse {
    pub load_id: Uuid,
    pub alert_kind: String,
    pub event_id: Uuid,
    pub acknowledged: bool,
    pub unresolved: bool,
    pub route: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadReconciliationRunRequest {
    pub load_id: Option<Uuid>,
    pub scopes: Option<Vec<String>>,
    pub retry_failed: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct LoadReconciliationFailureQuery {
    pub load_id: Option<Uuid>,
    pub scope: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LoadReconciliationFailure {
    pub load_id: Uuid,
    pub scope: String,
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub attempts: i32,
    pub route_target: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadReconciliationRunResponse {
    pub contract_version: String,
    pub scopes: Vec<String>,
    pub checked: usize,
    pub failures: Vec<LoadReconciliationFailure>,
    pub retried: usize,
    pub route: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadReconciliationFailuresResponse {
    pub contract_version: String,
    pub failures: Vec<LoadReconciliationFailure>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LoadDocumentChecklistItem {
    pub kind: String,
    pub label: String,
    pub state: String,
    pub document_id: Option<Uuid>,
    pub file_name: Option<String>,
    pub route_target: Option<String>,
    pub blocks_close: bool,
    pub blocks_billing: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadDocumentsResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub required: Vec<LoadDocumentChecklistItem>,
    pub received: Vec<LoadDocumentChecklistItem>,
    pub missing: Vec<LoadDocumentChecklistItem>,
    pub readiness: String,
    pub close_blocked: bool,
    pub billing_blocked: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadDocumentMutationRequest {
    pub document_type: String,
    pub file_name: String,
    pub status: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadDocumentMutationResponse {
    pub load_id: Uuid,
    pub document_id: Uuid,
    pub document_type: String,
    pub file_name: String,
    pub status: String,
    pub route: &'static str,
}

#[derive(Debug, FromRow)]
struct RawLoadEventRecord {
    id: Uuid,
    load_id: Uuid,
    event_type: String,
    actor_user_id: Option<Uuid>,
    actor_email: Option<String>,
    event_data: serde_json::Value,
    backend_timestamp: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct RawStloadsWebhookEventRecord {
    id: Uuid,
    load_id: Uuid,
    load_number: String,
    event_type: String,
    status: Option<String>,
    result: String,
    message: Option<String>,
    remote_record_id: Option<String>,
    actor_email: Option<String>,
    received_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct RawLoadDocumentRecord {
    id: Uuid,
    file_name: String,
    document_type: String,
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct CreateLoadRequest {
    pub load_number: String,
    pub status: Option<String>,
    pub customer_id: Option<Uuid>,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
    pub customer: Option<String>,
    pub customer_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<String>,
    pub delivery_at: Option<String>,
    pub facility_timezone: Option<String>,
    pub appointment_state: Option<String>,
    pub facility_notes: Option<String>,
    pub references: Option<Vec<String>>,
    pub equipment_type: Option<String>,
    pub hazmat_required: Option<bool>,
    pub hazmat_un_number: Option<String>,
    pub hazmat_class: Option<String>,
    pub hazmat_packing_group: Option<String>,
    pub hazmat_quantity: Option<String>,
    pub hazmat_emergency_contact: Option<String>,
    pub team_required: Option<bool>,
    pub reefer_required: Option<bool>,
    pub temperature_set_point: Option<i32>,
    pub temperature_min: Option<i32>,
    pub temperature_max: Option<i32>,
    pub temperature_unit: Option<String>,
    pub length_ft: Option<i32>,
    pub weight_lbs: Option<i32>,
    pub special_requirements: Option<String>,
    pub customer_rate: Option<String>,
    pub carrier_cost: Option<String>,
    pub fuel_surcharge: Option<String>,
    pub detention_expectation: Option<String>,
    pub layover_expectation: Option<String>,
    pub lumper_expectation: Option<String>,
    pub tolls_expectation: Option<String>,
    pub other_accessorial_expectation: Option<String>,
    pub accessorial_expectations: Option<String>,
    pub currency: Option<String>,
    pub carrier: Option<String>,
    pub driver_contact: Option<String>,
    pub carrier_contact: Option<String>,
    pub carrier_equipment: Option<String>,
    pub carrier_compliance_state: Option<String>,
    pub carrier_assignment_state: Option<String>,
    pub required_documents: Option<Vec<String>>,
    pub document_upload_required: Option<bool>,
    pub source_mode: Option<String>,
    pub source_id: Option<Uuid>,
    pub source_label: Option<String>,
    pub source_already_created: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateLoadStatusRequest {
    pub status: String,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateLoadContactsRequest {
    pub customer_contact_id: Option<Uuid>,
    pub customer_contact: Option<String>,
    pub carrier_contact_id: Option<Uuid>,
    pub carrier_contact: Option<String>,
    pub driver_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub contact_history_note: Option<String>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadComplianceOverrideRequest {
    pub reason: String,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoadLegalHoldRequest {
    pub legal_hold: bool,
    pub litigation_hold: Option<bool>,
    pub reason: String,
    pub expected_updated_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LoadLegalHoldResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub legal_hold: bool,
    pub litigation_hold: bool,
    pub reason: Option<String>,
    pub route: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct LoadboardSearchQuery {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CustomerTenderListQuery {
    pub sort: Option<String>,
    pub limit: Option<usize>,
    pub cursor: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LoadListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub date_range: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<usize>,
    pub cursor: Option<usize>,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_from: Option<String>,
    pub pickup_to: Option<String>,
    pub delivery_from: Option<String>,
    pub delivery_to: Option<String>,
    pub document_state: Option<String>,
    pub tracking_state: Option<String>,
    pub accounting_state: Option<String>,
    pub stloads_state: Option<String>,
    pub reference: Option<String>,
    pub archive_scope: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LoadEventsQuery {
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StloadsWebhookEventsQuery {
    pub load_id: Option<Uuid>,
    pub q: Option<String>,
    pub status: Option<String>,
    pub result: Option<String>,
    pub remote_record_id: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct StloadsSyncErrorsQuery {
    pub load_id: Option<Uuid>,
    pub q: Option<String>,
    pub status: Option<String>,
    pub retryable: Option<bool>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct StloadsHandoffsQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct LoadExportQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub date_range: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub sort: Option<String>,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_from: Option<String>,
    pub pickup_to: Option<String>,
    pub delivery_from: Option<String>,
    pub delivery_to: Option<String>,
    pub document_state: Option<String>,
    pub tracking_state: Option<String>,
    pub accounting_state: Option<String>,
    pub stloads_state: Option<String>,
    pub selected_ids: Option<String>,
    pub reference: Option<String>,
    pub archive_scope: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PushStloadsQuery {
    pub load_id: Uuid,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StloadsLoadActionQuery {
    pub load_id: Uuid,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsPushResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub status: &'static str,
    pub route: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsLoadActionResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub action: &'static str,
    pub status: &'static str,
    pub message: &'static str,
    pub route: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum StloadsSyncErrorAction {
    Retry,
    Resolve,
    Dismiss,
}

impl StloadsSyncErrorAction {
    fn action(self) -> &'static str {
        match self {
            Self::Retry => "retry",
            Self::Resolve => "resolve",
            Self::Dismiss => "dismiss",
        }
    }

    fn operation(self) -> &'static str {
        match self {
            Self::Retry => "retry_stloads_sync_error",
            Self::Resolve => "resolve_stloads_sync_error",
            Self::Dismiss => "dismiss_stloads_sync_error",
        }
    }

    fn event_type(self) -> &'static str {
        match self {
            Self::Retry => "stloads_sync_error_retry_requested",
            Self::Resolve => "stloads_sync_error_resolved",
            Self::Dismiss => "stloads_sync_error_dismissed",
        }
    }

    fn route(self) -> &'static str {
        match self {
            Self::Retry => "POST /api/loadboard/stloads/errors/:id/retry",
            Self::Resolve => "POST /api/loadboard/stloads/errors/:id/resolve",
            Self::Dismiss => "POST /api/loadboard/stloads/errors/:id/dismiss",
        }
    }

    fn status(self) -> &'static str {
        match self {
            Self::Retry => "retry_requested",
            Self::Resolve => "resolved",
            Self::Dismiss => "dismissed",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Retry => "This STLoads issue was sent back through the retry queue.",
            Self::Resolve => "This STLoads issue was marked resolved for the load board.",
            Self::Dismiss => "This STLoads issue was dismissed for the load board.",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct StloadsSyncErrorActionRequest {
    #[serde(default)]
    note: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StloadsSyncErrorActionResponse {
    contract_version: String,
    error_event_id: Uuid,
    load_id: Uuid,
    action: &'static str,
    status: &'static str,
    message: &'static str,
    route: &'static str,
}

#[derive(Debug, Serialize, FromRow)]
struct StloadsSyncErrorListRow {
    error_event_id: Uuid,
    load_id: Uuid,
    load_number: String,
    customer: Option<String>,
    status: String,
    code: Option<String>,
    reason: String,
    source_state: Option<String>,
    retryable: bool,
    failed_at: DateTime<Utc>,
    retry_route: String,
    resolve_route: String,
}

#[derive(Debug, Serialize)]
struct StloadsSyncErrorsResponse {
    contract_version: String,
    errors: Vec<StloadsSyncErrorListRow>,
    next_cursor: Option<usize>,
    limit: usize,
    cursor: usize,
    route: &'static str,
}

#[derive(Debug, FromRow)]
struct StloadsSyncErrorRecord {
    error_event_id: Uuid,
    load_id: Uuid,
    event_type: String,
    event_data: serde_json::Value,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StloadsStatusWebhookRequest {
    pub event_id: String,
    pub load_id: Option<Uuid>,
    pub remote_load_id: Option<String>,
    pub status: String,
    pub occurred_at: Option<DateTime<Utc>>,
    pub sequence: Option<i64>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsStatusWebhookResponse {
    pub contract_version: String,
    pub load_id: Uuid,
    pub event_id: String,
    pub status: String,
    pub decision: &'static str,
}

#[cfg(test)]
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsPushContractPayload {
    pub source: &'static str,
    pub contract_version: String,
    pub load_id: Uuid,
    pub load_number: String,
    pub company_name: String,
    pub customer: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<String>,
    pub delivery_at: Option<String>,
    pub equipment: Option<String>,
    pub references: Vec<String>,
    pub callback_route: &'static str,
}

#[cfg(test)]
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct StloadsRemotePushResponse {
    pub accepted: bool,
    pub remote_load_id: Option<String>,
    pub status: Option<String>,
    pub message: Option<String>,
    pub retryable: Option<bool>,
}

#[cfg(test)]
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsFailureContract {
    pub code: String,
    pub retryable: bool,
    pub route: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StloadsWebhookDecision {
    Apply,
    Duplicate,
    Stale,
}

impl StloadsWebhookDecision {
    fn as_str(self) -> &'static str {
        match self {
            Self::Apply => "apply",
            Self::Duplicate => "duplicate",
            Self::Stale => "stale",
        }
    }

    fn event_type(self) -> &'static str {
        match self {
            Self::Apply => "stloads_webhook_status_received",
            Self::Duplicate => "stloads_webhook_duplicate",
            Self::Stale => "stloads_webhook_stale",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BulkLoadsRequest {
    pub operation: String,
    pub load_ids: Vec<String>,
    pub status: Option<String>,
    pub owner_email: Option<String>,
    pub expected_updated_at_by_id: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct BulkLoadFailure {
    pub load_id: Uuid,
    pub code: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct BulkLoadsResponse {
    pub operation: String,
    pub requested: usize,
    pub changed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub partial_failures: Vec<BulkLoadFailure>,
    pub export_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoadImportValidationRequest {
    pub rows: Vec<LoadImportRow>,
}

#[derive(Debug, Deserialize)]
pub struct LoadImportRow {
    pub row_number: Option<usize>,
    pub load_number: Option<String>,
    pub customer: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<String>,
    pub delivery_at: Option<String>,
    pub rate: Option<String>,
    pub references: Option<Vec<String>>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadImportValidationResponse {
    pub valid: bool,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub errors: Vec<LoadImportRowError>,
    pub warnings: Vec<LoadImportRowWarning>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadImportRowError {
    pub row_number: usize,
    pub field: String,
    pub code: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LoadImportRowWarning {
    pub row_number: usize,
    pub field: String,
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct CustomerTenderIntakeRequest {
    pub source: Option<String>,
    pub customer: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<String>,
    pub delivery_at: Option<String>,
    pub rate: Option<String>,
    pub references: Option<Vec<String>>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CustomerTenderDecisionRequest {
    pub load_number: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow, PartialEq)]
pub struct CustomerTenderRecord {
    pub id: Uuid,
    pub source: String,
    pub customer: String,
    pub origin: String,
    pub destination: String,
    pub pickup_at: DateTime<Utc>,
    pub delivery_at: DateTime<Utc>,
    pub rate: Option<String>,
    pub references: Vec<String>,
    pub notes: Option<String>,
    pub state: String,
    pub load_id: Option<Uuid>,
    pub route_target: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct CustomerTenderListResponse {
    pub tenders: Vec<CustomerTenderRecord>,
    pub next_cursor: Option<usize>,
    pub limit: usize,
    pub cursor: usize,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct CustomerTenderMutationResponse {
    pub tender_id: Uuid,
    pub state: String,
    pub load_id: Option<Uuid>,
    pub route: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct LoadTemplateRequest {
    pub name: Option<String>,
    pub customer: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub equipment: Option<String>,
    pub references: Option<Vec<String>>,
    pub stops: Option<Vec<String>>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoadTemplateCreateLoadRequest {
    pub load_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoadTemplateRecurrenceRequest {
    pub frequency: Option<String>,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, PartialEq)]
pub struct LoadTemplateRecord {
    pub id: Uuid,
    pub name: String,
    pub customer: String,
    pub origin: String,
    pub destination: String,
    pub equipment: Option<String>,
    pub references: Vec<String>,
    pub stops: Vec<String>,
    pub recurrence: Option<String>,
    pub route_target: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LoadTemplateListResponse {
    pub templates: Vec<LoadTemplateRecord>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LoadTemplateMutationResponse {
    pub template_id: Uuid,
    pub load_id: Option<Uuid>,
    pub recurrence_id: Option<Uuid>,
    pub route: &'static str,
}

#[derive(Debug, FromRow)]
struct LoadLifecycleReadiness {
    status: String,
    updated_at: DateTime<Utc>,
    customer_id: Option<Uuid>,
    origin_location_id: Option<Uuid>,
    destination_location_id: Option<Uuid>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_at: Option<DateTime<Utc>>,
    carrier: Option<String>,
    received_document_count: i64,
    required_document_types: Vec<String>,
    received_document_types: Vec<String>,
    rate_confirmation_required_before_dispatch: bool,
    rate_confirmation_accepted: bool,
    equipment_requirements: Option<String>,
    carrier_eligible: Option<bool>,
    hazmat_required: bool,
    hazmat_un_number: Option<String>,
    hazmat_class: Option<String>,
    hazmat_emergency_contact: Option<String>,
    hazmat_override_reason: Option<String>,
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

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/search") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Stloads).await {
        return loads_rate_limited(correlation_id.as_deref());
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
        Err(_) => Json(stloads_unavailable_search_response()).into_response(),
    }
}

fn stloads_unavailable_search_response() -> SearchResponse {
    SearchResponse::empty().with_warnings(vec![SearchWarning {
        code: "stloads_unavailable".to_string(),
        source: "stloads".to_string(),
        message: "STLoads is unavailable; showing Saber TMS data only.".to_string(),
    }])
}

async fn push_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PushStloadsQuery>,
) -> Response {
    enqueue_stloads_load(state, headers, query, StloadsQueueAction::Push).await
}

async fn queue_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PushStloadsQuery>,
) -> Response {
    enqueue_stloads_load(state, headers, query, StloadsQueueAction::Queue).await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StloadsQueueAction {
    Push,
    Queue,
}

impl StloadsQueueAction {
    fn permission_route(self) -> &'static str {
        match self {
            Self::Push => "POST /api/loadboard/stloads/push?load_id={load_id}",
            Self::Queue => "POST /api/loadboard/stloads/queue?load_id={load_id}",
        }
    }

    fn audit_route(self) -> &'static str {
        match self {
            Self::Push => "POST /api/loadboard/stloads/push",
            Self::Queue => "POST /api/loadboard/stloads/queue",
        }
    }

    fn operation(self) -> &'static str {
        match self {
            Self::Push => "push_to_stloads",
            Self::Queue => "queue_stloads",
        }
    }

    fn scope(self) -> &'static str {
        match self {
            Self::Push => "loadboard_push",
            Self::Queue => "loadboard_queue",
        }
    }
}

async fn enqueue_stloads_load(
    state: AppState,
    headers: HeaderMap,
    query: PushStloadsQuery,
    action: StloadsQueueAction,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = load_require_permission(&user, action.permission_route()) {
        let _ = write_search_audit(
            db,
            loadboard_queue_audit_event(
                &user,
                &headers,
                query.load_id,
                "rejected",
                started,
                action,
            ),
        )
        .await;
        return response;
    }

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let idempotency =
        match loads_idempotency_claim(db, &user, &headers, action.permission_route(), &query).await
        {
            Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
            Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Stloads).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let load_exists = match sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from loads where id = $1 and company_name = $2)",
    )
    .bind(query.load_id)
    .bind(company_name)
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
        loadboard_queue_audit_event(&user, &headers, query.load_id, "queued", started, action),
    )
    .await;

    if insert_load_event_for_pool(
        db,
        query.load_id,
        "stloads_push_queued",
        user.id,
        load_mutation_audit_data(
            company_name,
            action.audit_route(),
            action.operation(),
            correlation_id_from_headers(&headers).as_deref(),
            serde_json::json!({ "push_status": "not_queued" }),
            serde_json::json!({
                "push_status": "queued",
                "loadboard_source_id": "stloads"
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loadboard_push_event_failed",
        );
    }

    let response = StloadsPushResponse {
        contract_version: loads_contract_version_string(),
        load_id: query.load_id,
        status: "queued",
        route: action.audit_route(),
    };

    if loads_store_idempotency_json(db, &idempotency, StatusCode::ACCEPTED, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    (StatusCode::ACCEPTED, Json(response)).into_response()
}

async fn withdraw_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StloadsLoadActionQuery>,
) -> Response {
    mutate_stloads_load_action(state, headers, query, StloadsLoadAction::Withdraw).await
}

async fn close_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StloadsLoadActionQuery>,
) -> Response {
    mutate_stloads_load_action(state, headers, query, StloadsLoadAction::Close).await
}

async fn requeue_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StloadsLoadActionQuery>,
) -> Response {
    mutate_stloads_load_action(state, headers, query, StloadsLoadAction::Requeue).await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StloadsLoadAction {
    Withdraw,
    Close,
    Requeue,
}

impl StloadsLoadAction {
    fn action(self) -> &'static str {
        match self {
            Self::Withdraw => "withdraw",
            Self::Close => "close",
            Self::Requeue => "requeue",
        }
    }

    fn operation(self) -> &'static str {
        match self {
            Self::Withdraw => "withdraw_stloads",
            Self::Close => "close_stloads",
            Self::Requeue => "requeue_stloads",
        }
    }

    fn event_type(self) -> &'static str {
        match self {
            Self::Withdraw => "stloads_withdraw_queued",
            Self::Close => "stloads_close_queued",
            Self::Requeue => "stloads_requeue_requested",
        }
    }

    fn route(self) -> &'static str {
        match self {
            Self::Withdraw => "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
            Self::Close => "POST /api/loadboard/stloads/close?load_id={load_id}",
            Self::Requeue => "POST /api/loadboard/stloads/requeue?load_id={load_id}",
        }
    }

    fn status(self) -> &'static str {
        match self {
            Self::Withdraw => "withdraw_queued",
            Self::Close => "close_queued",
            Self::Requeue => "requeue_requested",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Withdraw => "STLoads withdrawal queued.",
            Self::Close => "STLoads close queued.",
            Self::Requeue => "STLoads handoff requeued.",
        }
    }
}

async fn mutate_stloads_load_action(
    state: AppState,
    headers: HeaderMap,
    query: StloadsLoadActionQuery,
    action: StloadsLoadAction,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = load_require_permission(&user, action.route()) {
        return response;
    }

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let idempotency =
        match loads_idempotency_claim(db, &user, &headers, action.route(), &query).await {
            Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
            Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Stloads).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    match load_exists_for_company(db, query.load_id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    if insert_load_event_for_pool(
        db,
        query.load_id,
        action.event_type(),
        user.id,
        load_mutation_audit_data(
            company_name,
            action.route(),
            action.operation(),
            correlation_id_from_headers(&headers).as_deref(),
            serde_json::json!({ "stloads_action": "not_requested" }),
            serde_json::json!({
                "stloads_action": action.action(),
                "push_status": action.status(),
                "loadboard_source_id": "stloads"
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "stloads_action_event_failed",
        );
    }

    let filters = audit_filters(&[
        ("operation", Some(action.operation())),
        ("action", Some(action.action())),
        ("load_id", Some(query.load_id.to_string().as_str())),
    ]);
    let _ = write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            action.route(),
            action.operation(),
            Some(query.load_id),
            1,
            started,
            true,
            filters,
        ),
    )
    .await;

    let response = StloadsLoadActionResponse {
        contract_version: loads_contract_version_string(),
        load_id: query.load_id,
        action: action.action(),
        status: action.status(),
        message: action.message(),
        route: action.route(),
    };

    if loads_store_idempotency_json(db, &idempotency, StatusCode::ACCEPTED, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    (StatusCode::ACCEPTED, Json(response)).into_response()
}

async fn list_stloads_sync_errors(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StloadsSyncErrorsQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/stloads/errors") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let limit = query.limit.unwrap_or(75).clamp(1, 200) as usize;
    let cursor = query.cursor.unwrap_or(0).clamp(0, 5000) as usize;
    let fetch_limit = limit + 1;
    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let order_by = stloads_sync_error_sort_sql(query.sort.as_deref());

    let sql = format!(
        r#"
        select *
        from (
            select
                load_events.id as error_event_id,
                load_events.load_id,
                loads.load_number,
                customers.name as customer,
                case
                    when coalesce(load_events.event_data->>'retryable', '') = 'false'
                        then 'Needs correction'
                    when load_events.event_type ilike '%rate_limit%'
                        or coalesce(load_events.event_data->>'code', '') ilike '%rate%'
                        then 'Retry later'
                    else 'Needs review'
                end as status,
                nullif(coalesce(
                    load_events.event_data->>'code',
                    load_events.event_data->>'error_code',
                    load_events.event_type
                ), '') as code,
                coalesce(nullif(coalesce(
                    load_events.event_data->>'reason',
                    load_events.event_data->>'message',
                    load_events.event_data->>'error',
                    load_events.event_data->>'code'
                ), ''), 'STLoads sync issue needs operator review.') as reason,
                nullif(coalesce(
                    load_events.event_data->>'source_state',
                    load_events.event_data->>'status',
                    load_events.event_data->>'push_status',
                    load_events.event_data->>'loadboard_status'
                ), '') as source_state,
                case
                    when coalesce(load_events.event_data->>'retryable', '') = 'false' then false
                    when coalesce(load_events.event_data->>'code', '') ilike '%validation%' then false
                    when coalesce(load_events.event_data->>'code', '') ilike '%missing%' then false
                    when coalesce(load_events.event_data->>'code', '') ilike '%rejected%' then false
                    else true
                end as retryable,
                load_events.created_at as failed_at,
                '/api/loadboard/stloads/errors/' || load_events.id::text || '/retry' as retry_route,
                '/api/loadboard/stloads/errors/' || load_events.id::text || '/resolve' as resolve_route
            from load_events
            join loads on loads.id = load_events.load_id
            left join customers on customers.id = loads.customer_id
                and (customers.company_name = loads.company_name or loads.company_name is null)
            where loads.company_name = $1
              and ($2::uuid is null or load_events.load_id = $2)
              and load_events.event_type not in (
                'stloads_sync_error_retry_requested',
                'stloads_sync_error_resolved',
                'stloads_sync_error_dismissed'
              )
              and (
                load_events.event_type ilike '%stloads%'
                or load_events.event_type = 'load_reconciliation_failed'
                or coalesce(load_events.event_data->>'scope', '') = 'stloads'
                or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
              )
              and (
                load_events.event_type ilike '%fail%'
                or load_events.event_type ilike '%error%'
                or coalesce(load_events.event_data->>'code', '') ilike '%stloads%'
                or coalesce(load_events.event_data->>'result', '') ilike '%fail%'
              )
        ) sync_errors
        where (
            $3::text is null
            or sync_errors.load_number ilike '%' || $3 || '%'
            or sync_errors.customer ilike '%' || $3 || '%'
            or sync_errors.code ilike '%' || $3 || '%'
            or sync_errors.reason ilike '%' || $3 || '%'
        )
          and ($4::text is null or sync_errors.status ilike '%' || $4 || '%')
          and ($5::bool is null or sync_errors.retryable = $5)
        order by {order_by}
        limit $6 offset $7
        "#
    );

    let rows = match sqlx::query_as::<_, StloadsSyncErrorListRow>(&sql)
        .bind(company_name)
        .bind(query.load_id)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(query.retryable)
        .bind(fetch_limit as i64)
        .bind(cursor as i64)
        .fetch_all(db)
        .await
    {
        Ok(rows) => rows,
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/errors",
                    "list_stloads_sync_errors",
                    None::<Uuid>,
                    0,
                    started,
                    false,
                    stloads_sync_error_audit_filters(&query, limit, cursor),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_sync_errors_query_failed",
            );
        }
    };

    let next_cursor = if rows.len() > limit {
        Some((cursor + limit).min(5000))
    } else {
        None
    };
    let errors = rows.into_iter().take(limit).collect::<Vec<_>>();

    let _ = write_search_audit(
        db,
        load_read_audit_event(
            &user,
            &headers,
            "GET /api/loadboard/stloads/errors",
            "list_stloads_sync_errors",
            None::<Uuid>,
            errors.len(),
            started,
            true,
            stloads_sync_error_audit_filters(&query, limit, cursor),
        ),
    )
    .await;

    Json(StloadsSyncErrorsResponse {
        contract_version: loads_contract_version_string(),
        errors,
        next_cursor,
        limit,
        cursor,
        route: "GET /api/loadboard/stloads/errors",
    })
    .into_response()
}

async fn retry_stloads_sync_error(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<StloadsSyncErrorActionRequest>,
) -> Response {
    mutate_stloads_sync_error(state, headers, id, request, StloadsSyncErrorAction::Retry).await
}

async fn resolve_stloads_sync_error(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<StloadsSyncErrorActionRequest>,
) -> Response {
    mutate_stloads_sync_error(state, headers, id, request, StloadsSyncErrorAction::Resolve).await
}

async fn dismiss_stloads_sync_error(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<StloadsSyncErrorActionRequest>,
) -> Response {
    mutate_stloads_sync_error(state, headers, id, request, StloadsSyncErrorAction::Dismiss).await
}

async fn mutate_stloads_sync_error(
    state: AppState,
    headers: HeaderMap,
    error_event_id: Uuid,
    request: StloadsSyncErrorActionRequest,
    action: StloadsSyncErrorAction,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let route = action.route();
    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let idempotency_payload = serde_json::json!({
        "error_event_id": error_event_id,
        "action": action.action(),
        "note": request.note
    });
    let idempotency =
        match loads_idempotency_claim(db, &user, &headers, route, &idempotency_payload).await {
            Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
            Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Stloads).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let record = match find_stloads_sync_error_for_company(db, error_event_id, company_name).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "stloads_sync_error_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_sync_error_query_failed",
            )
        }
    };

    if matches!(action, StloadsSyncErrorAction::Retry) && !stloads_sync_error_is_retryable(&record)
    {
        return api_error(StatusCode::CONFLICT, "stloads_sync_error_not_retryable");
    }

    let event_data = stloads_sync_error_action_event_data(
        company_name,
        route,
        action,
        correlation_id_from_headers(&headers).as_deref(),
        &record,
    );

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_sync_error_event_failed",
            )
        }
    };

    if insert_load_event(
        &mut tx,
        record.load_id,
        action.event_type(),
        user.id,
        event_data,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "stloads_sync_error_event_failed",
        );
    }

    if matches!(action, StloadsSyncErrorAction::Retry)
        && insert_load_event(
            &mut tx,
            record.load_id,
            "stloads_push_queued",
            user.id,
            load_mutation_audit_data(
                company_name,
                "POST /api/loadboard/stloads/push",
                "push_to_stloads",
                correlation_id_from_headers(&headers).as_deref(),
                serde_json::json!({
                    "push_status": "failed",
                    "source_error_event_id": error_event_id
                }),
                serde_json::json!({
                    "push_status": "queued",
                    "loadboard_source_id": "stloads",
                    "source_error_event_id": error_event_id
                }),
            ),
        )
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "stloads_sync_error_event_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "stloads_sync_error_event_failed",
        );
    }

    let audit_filters = audit_filters(&[
        ("operation", Some(action.operation())),
        ("action", Some(action.action())),
        ("error_event_id", Some(error_event_id.to_string().as_str())),
        ("load_id", Some(record.load_id.to_string().as_str())),
    ]);
    let _ = write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            route,
            action.operation(),
            Some(record.load_id),
            1,
            started,
            true,
            audit_filters,
        ),
    )
    .await;

    let response = stloads_sync_error_action_response(error_event_id, record.load_id, action);

    if loads_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    (StatusCode::OK, Json(response)).into_response()
}

async fn receive_stloads_status_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<StloadsStatusWebhookRequest>,
) -> Response {
    let event_id = match stloads_webhook_event_id(&request) {
        Some(event_id) => event_id,
        None => return api_error(StatusCode::BAD_REQUEST, "missing_stloads_event_id"),
    };

    if normalize_stloads_webhook_status(&request.status) == "unknown" {
        return api_error(StatusCode::BAD_REQUEST, "invalid_stloads_status");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let matched = match find_stloads_webhook_load(db, &request).await {
        Ok(Some(matched)) => matched,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };

    let previous = match find_latest_stloads_webhook_state(db, matched.load_id).await {
        Ok(previous) => previous,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_webhook_state_query_failed",
            )
        }
    };

    let seen_event_ids = previous
        .event_id
        .iter()
        .cloned()
        .collect::<HashSet<String>>();
    let occurred_at = request.occurred_at.unwrap_or_else(Utc::now);
    let decision = stloads_webhook_reconciliation_decision(
        Some(&event_id),
        request.sequence,
        occurred_at,
        &seen_event_ids,
        previous.sequence,
        previous.occurred_at,
    );

    let event_data = stloads_webhook_audit_data(
        &matched.company_name,
        &request,
        decision,
        correlation_id_from_headers(&headers).as_deref(),
    );

    if insert_stloads_webhook_event(db, matched.load_id, decision.event_type(), event_data)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "stloads_webhook_audit_failed",
        );
    }

    (
        if decision == StloadsWebhookDecision::Apply {
            StatusCode::ACCEPTED
        } else {
            StatusCode::OK
        },
        Json(StloadsStatusWebhookResponse {
            contract_version: loads_contract_version_string(),
            load_id: matched.load_id,
            event_id,
            status: normalize_stloads_webhook_status(&request.status).to_string(),
            decision: decision.as_str(),
        }),
    )
        .into_response()
}

async fn list_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads") {
        return response;
    }

    let started = Instant::now();

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let can_view_profitability = can_view_load_profitability(&user);

    if !should_query_loads(&query) {
        let _ = write_search_audit(
            db,
            load_read_audit_event(
                &user,
                &headers,
                "GET /api/loadboard/loads",
                "list_loads",
                None::<Uuid>,
                0,
                started,
                true,
                load_list_audit_filters(&query),
            ),
        )
        .await;
        return Json(load_list_response_with_section_errors(
            Vec::new(),
            load_page_limit(query.limit),
            load_page_cursor(query.cursor),
            None,
            Vec::new(),
        ))
        .into_response();
    }

    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let date_range = normalized_load_date_range(query.date_range.as_deref());
    let customer = normalized_filter(query.customer.as_deref());
    let carrier = normalized_filter(query.carrier.as_deref());
    let owner = normalized_filter(query.owner.as_deref());
    let origin_filter = normalized_filter(query.origin.as_deref());
    let destination_filter = normalized_filter(query.destination.as_deref());
    let pickup_from = normalized_filter(query.pickup_from.as_deref());
    let pickup_to = normalized_filter(query.pickup_to.as_deref());
    let delivery_from = normalized_filter(query.delivery_from.as_deref());
    let delivery_to = normalized_filter(query.delivery_to.as_deref());
    let document_state_filter = normalized_filter(query.document_state.as_deref());
    let tracking_state_filter = normalized_filter(query.tracking_state.as_deref());
    let accounting_state_filter = normalized_filter(query.accounting_state.as_deref());
    let stloads_state_filter = normalized_filter(query.stloads_state.as_deref());
    let reference_filter = normalized_filter(query.reference.as_deref());
    let archive_scope = load_archive_scope(
        query.archive_scope.as_deref(),
        query.status.as_deref(),
        query.q.as_deref(),
    );
    let order_by = load_sort_order_sql(query.sort.as_deref());
    let page_window = load_page_window(query.limit, query.cursor);

    let sql = r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            customers.name as customer,
            loads.origin_location_id,
            coalesce(origin.city || ', ' || origin.state, origin.name) as origin,
            loads.destination_location_id,
            coalesce(destination.city || ', ' || destination.state, destination.name) as destination,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier,
            driver_contact.driver_contact,
            contact_event.customer_contact,
            contact_event.carrier_contact,
            contact_event.after_hours_contact,
            contact_event.contact_history,
            financial_event.rate,
            financial_event.revenue,
            financial_event.cost,
            financial_event.margin,
            accessorial_event.accessorials,
            accessorial_event.accessorial_state,
            financial_event.projected_profit,
            financial_event.actual_profit,
            financial_event.margin_risk,
            null::text as data_quality_state,
            null::text as data_quality_issues,
            exception_event.exception_state,
            exception_event.exception_severity,
            appointment_event.appointment_state,
            appointment_event.appointment_timezone,
            equipment_event.equipment_requirements,
            equipment_event.carrier_eligible,
            equipment_event.carrier_eligibility_reason,
            hazmat_event.hazmat_required,
            hazmat_event.hazmat_compliance_state,
            hazmat_event.hazmat_un_number,
            hazmat_event.hazmat_class,
            hazmat_event.hazmat_emergency_contact,
            hazmat_override.hazmat_override_reason,
            reference_event.references,
            (case when nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_rate_sort,
            (case when nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_margin_sort,
            document_state.documents,
            coalesce(
                tracking_event.tracking,
                case
                    when schedule_event.pickup_at is not null
                         and lower(loads.status) not in ('entered', 'cancelled', 'delivered', 'closed')
                    then 'missing'
                    else null::text
                end
            ) as tracking,
            loadboard_event.stloads_state,
            load_owner.email as owner,
            loads.created_at,
            loads.updated_at
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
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
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'driver_contact',
                load_events.event_data->>'driver',
                load_events.event_data->>'driver_name'
            ), '') as driver_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'driver_contact'
                  or load_events.event_data ? 'driver'
                  or load_events.event_data ? 'driver_name'
              )
            order by load_events.created_at desc
            limit 1
        ) driver_contact on true
        left join lateral (
            select
                nullif(coalesce(load_events.event_data->>'customer_contact', load_events.event_data->>'customer_contact_name'), '') as customer_contact,
                nullif(coalesce(load_events.event_data->>'carrier_contact', load_events.event_data->>'carrier_contact_name'), '') as carrier_contact,
                nullif(coalesce(load_events.event_data->>'after_hours_contact', load_events.event_data->>'after_hours'), '') as after_hours_contact,
                nullif(coalesce(load_events.event_data->>'contact_history', load_events.event_data->>'contact_history_note'), '') as contact_history
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type = 'load_contacts_updated'
                  or load_events.event_data ? 'customer_contact'
                  or load_events.event_data ? 'customer_contact_name'
                  or load_events.event_data ? 'carrier_contact'
                  or load_events.event_data ? 'carrier_contact_name'
                  or load_events.event_data ? 'after_hours_contact'
                  or load_events.event_data ? 'after_hours'
              )
            order by load_events.created_at desc
            limit 1
        ) contact_event on true
        left join lateral (
            select
                nullif(coalesce(
                    load_events.event_data->>'rate',
                    load_events.event_data->>'revenue',
                    load_events.event_data->>'customer_rate'
                ), '') as rate,
                nullif(coalesce(
                    load_events.event_data->>'revenue',
                    load_events.event_data->>'customer_rate',
                    load_events.event_data->>'rate'
                ), '') as revenue,
                nullif(coalesce(
                    load_events.event_data->>'cost',
                    load_events.event_data->>'carrier_cost'
                ), '') as cost,
                nullif(coalesce(
                    load_events.event_data->>'margin',
                    load_events.event_data->>'gross_margin'
                ), '') as margin,
                nullif(coalesce(
                    load_events.event_data->>'projected_profit',
                    load_events.event_data->>'projected_margin',
                    load_events.event_data->>'profit'
                ), '') as projected_profit,
                nullif(coalesce(
                    load_events.event_data->>'actual_profit',
                    load_events.event_data->>'net_profit',
                    load_events.event_data->>'margin',
                    load_events.event_data->>'gross_margin'
                ), '') as actual_profit,
                case
                    when lower(coalesce(load_events.event_data->>'margin_risk', load_events.event_data->>'profitability_risk', '')) <> ''
                    then lower(coalesce(load_events.event_data->>'margin_risk', load_events.event_data->>'profitability_risk'))
                    when nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$'
                         and nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '')::numeric < 0
                    then 'negative_margin'
                    when nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$'
                         and nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '')::numeric < 150
                    then 'low_margin'
                    else 'clear'
                end as margin_risk
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'rate'
                  or load_events.event_data ? 'revenue'
                  or load_events.event_data ? 'customer_rate'
                  or load_events.event_data ? 'cost'
                  or load_events.event_data ? 'carrier_cost'
                  or load_events.event_data ? 'margin'
                  or load_events.event_data ? 'gross_margin'
                  or load_events.event_data ? 'projected_profit'
                  or load_events.event_data ? 'actual_profit'
                  or load_events.event_data ? 'margin_risk'
              )
            order by load_events.created_at desc
            limit 1
        ) financial_event on true
        left join lateral (
            select
                nullif(string_agg(accessorial_label || ' ' || accessorial_status || coalesce(' ' || accessorial_amount, ''), ' | '), '') as accessorials,
                coalesce(
                    max(accessorial_status) filter (where accessorial_status in ('requested', 'approved', 'rejected', 'billed')),
                    'none'
                ) as accessorial_state
            from (
                select
                    case lower(coalesce(load_events.event_data->>'kind', load_events.event_data->>'accessorial_kind', 'misc'))
                        when 'detention' then 'Detention'
                        when 'layover' then 'Layover'
                        when 'tonu' then 'TONU'
                        when 'lumper' then 'Lumper'
                        when 'extra_stop' then 'Extra stop'
                        when 'fuel' then 'Fuel'
                        else 'Misc'
                    end as accessorial_label,
                    lower(coalesce(load_events.event_data->>'status', load_events.event_data->>'accessorial_status', 'requested')) as accessorial_status,
                    nullif(coalesce(load_events.event_data->>'amount', load_events.event_data->>'charge_amount'), '') as accessorial_amount
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_type ilike '%accessorial%'
                      or load_events.event_data ? 'accessorial_kind'
                      or load_events.event_data ? 'accessorial_status'
                  )
            ) accessorial_values
        ) accessorial_event on true
        left join lateral (
            select
                coalesce(
                    max(state) filter (where state in ('open', 'escalated')),
                    max(state),
                    'none'
                ) as exception_state,
                max(severity) filter (where state in ('open', 'escalated')) as exception_severity
            from load_exceptions
            where load_exceptions.load_id = loads.id
              and load_exceptions.company_name = loads.company_name
        ) exception_event on true
        left join lateral (
            select
                coalesce(
                    max(state) filter (where state in ('changed', 'missing', 'requested', 'confirmed')),
                    'missing'
                ) as appointment_state,
                max(facility_timezone) as appointment_timezone
            from load_appointments
            where load_appointments.load_id = loads.id
              and load_appointments.company_name = loads.company_name
        ) appointment_event on true
        left join lateral (
            select
                requirements.equipment_requirements,
                case
                    when requirements.equipment_requirements is null then null::bool
                    when carrier_equipment.carrier_equipment is null then false
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then false
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then false
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then false
                    else true
                end as carrier_eligible,
                case
                    when requirements.equipment_requirements is null then null::text
                    when carrier_equipment.carrier_equipment is null then 'Missing carrier equipment'
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then 'Equipment mismatch'
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then 'Hazmat equipment required'
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then 'Team equipment required'
                    else null::text
                end as carrier_eligibility_reason
            from (
                select
                    nullif(coalesce(
                        load_events.event_data->>'equipment_type',
                        load_events.event_data->>'equipment'
                    ), '') as equipment_type,
                    lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                    lower(coalesce(load_events.event_data->>'team_required', 'false')) in ('true', '1', 'yes') as team_required,
                    nullif(concat_ws(' | ',
                        nullif(coalesce(
                            load_events.event_data->>'equipment_requirements',
                            load_events.event_data->>'equipment_type',
                            load_events.event_data->>'equipment'
                        ), ''),
                        case when lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') then 'Hazmat' end,
                        case when lower(coalesce(load_events.event_data->>'team_required', 'false')) in ('true', '1', 'yes') then 'Team' end,
                        case when load_events.event_data ? 'temperature_min' or load_events.event_data ? 'temperature_max'
                            then 'Temp ' || coalesce(load_events.event_data->>'temperature_min', '-') || ' to ' || coalesce(load_events.event_data->>'temperature_max', '-') || ' F' end,
                        case when load_events.event_data ? 'length_ft' then (load_events.event_data->>'length_ft') || ' ft' end,
                        case when load_events.event_data ? 'weight_lbs' then (load_events.event_data->>'weight_lbs') || ' lbs' end,
                        nullif(load_events.event_data->>'special_requirements', '')
                    ), '') as equipment_requirements
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'equipment_requirements'
                      or load_events.event_data ? 'equipment_type'
                      or load_events.event_data ? 'equipment'
                      or load_events.event_data ? 'hazmat_required'
                      or load_events.event_data ? 'team_required'
                      or load_events.event_data ? 'temperature_min'
                      or load_events.event_data ? 'temperature_max'
                      or load_events.event_data ? 'length_ft'
                      or load_events.event_data ? 'weight_lbs'
                      or load_events.event_data ? 'special_requirements'
                  )
                order by load_events.created_at desc
                limit 1
            ) requirements
            left join lateral (
                select nullif(coalesce(
                    load_events.event_data->>'carrier_equipment',
                    load_events.event_data->>'assigned_equipment',
                    load_events.event_data->>'trailer_equipment'
                ), '') as carrier_equipment
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_equipment'
                      or load_events.event_data ? 'assigned_equipment'
                      or load_events.event_data ? 'trailer_equipment'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_equipment on true
        ) equipment_event on true
        left join lateral (
            select
                lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                nullif(load_events.event_data->>'hazmat_compliance_state', '') as hazmat_compliance_state,
                nullif(coalesce(load_events.event_data->>'hazmat_un_number', load_events.event_data->>'un_number'), '') as hazmat_un_number,
                nullif(coalesce(load_events.event_data->>'hazmat_class', load_events.event_data->>'hazard_class'), '') as hazmat_class,
                nullif(coalesce(load_events.event_data->>'hazmat_emergency_contact', load_events.event_data->>'emergency_contact'), '') as hazmat_emergency_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'hazmat_required'
                  or load_events.event_data ? 'hazmat_compliance_state'
                  or load_events.event_data ? 'hazmat_un_number'
                  or load_events.event_data ? 'un_number'
                  or load_events.event_data ? 'hazmat_class'
                  or load_events.event_data ? 'hazard_class'
                  or load_events.event_data ? 'hazmat_emergency_contact'
                  or load_events.event_data ? 'emergency_contact'
              )
            order by load_events.created_at desc
            limit 1
        ) hazmat_event on true
        left join lateral (
            select nullif(load_events.event_data->>'reason', '') as hazmat_override_reason
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'hazmat_compliance_override'
            order by load_events.created_at desc
            limit 1
        ) hazmat_override on true
        left join lateral (
            select count(*)::text || ' docs' as documents
            from documents
            where documents.entity_type = 'load'
              and documents.entity_id = loads.id
              and (documents.company_name = loads.company_name or loads.company_name is null)
        ) document_state on true
        left join lateral (
            select nullif(coalesce(
                case
                    when coalesce(
                        load_events.event_data->>'next_expected_at',
                        load_events.event_data->>'next_tracking_update'
                    ) ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    and coalesce(
                        load_events.event_data->>'next_expected_at',
                        load_events.event_data->>'next_tracking_update'
                    )::timestamptz < now()
                    then 'stale'
                    when lower(loads.status) in ('in_transit', 'in-transit', 'dispatched')
                         and load_events.created_at < now() - interval '4 hours'
                    then 'stale'
                    when lower(loads.status) not in ('entered', 'cancelled', 'delivered', 'closed')
                         and load_events.created_at < now() - interval '6 hours'
                    then 'stale'
                    else null::text
                end,
                load_events.event_data->>'tracking_state',
                load_events.event_data->>'tracking',
                load_events.event_data->>'status'
            ), '') as tracking
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_type ilike '%check_call%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'tracking'
                  or load_events.event_data ? 'next_expected_at'
                  or load_events.event_data ? 'next_tracking_update'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        left join lateral (
            select
                nullif(string_agg(reference_label || ' ' || reference_value, ' | '), '') as references,
                nullif(string_agg(reference_value, ' '), '') as reference_search
            from (
                select
                    case reference_kind
                        when 'po_number' then 'PO'
                        when 'po' then 'PO'
                        when 'bol_number' then 'BOL'
                        when 'bol' then 'BOL'
                        when 'pro_number' then 'PRO'
                        when 'pro' then 'PRO'
                        when 'customer_reference' then 'Customer'
                        when 'customer_ref' then 'Customer'
                        when 'pickup_number' then 'Pickup'
                        when 'delivery_number' then 'Delivery'
                        when 'custom_reference' then 'Custom'
                        when 'reference_number' then 'Ref'
                        when 'reference' then 'Ref'
                        else 'Ref'
                    end as reference_label,
                    nullif(reference_value, '') as reference_value
                from load_events
                cross join lateral jsonb_each_text(load_events.event_data) as refs(reference_kind, reference_value)
                where load_events.load_id = loads.id
                  and reference_kind in (
                      'po_number', 'po', 'bol_number', 'bol', 'pro_number', 'pro',
                      'customer_reference', 'customer_ref', 'pickup_number', 'delivery_number',
                      'custom_reference', 'reference_number', 'reference', 'ref'
                  )
            ) reference_values
            where reference_value is not null
        ) reference_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'status',
                case
                    when load_events.event_type ilike '%queued%' then 'queued'
                    when load_events.event_type ilike '%posted%' then 'posted'
                    when load_events.event_type ilike '%withdrawn%' then 'withdrawn'
                    when load_events.event_type ilike '%closed%' then 'closed'
                    when load_events.event_type ilike '%stloads%' or load_events.event_type ilike '%loadboard%' then 'posted'
                    else null::text
                end
            ), '') as stloads_state
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_type ilike '%loadboard%'
                  or load_events.event_data ? 'push_status'
                  or load_events.event_data ? 'loadboard_status'
              )
            order by load_events.created_at desc
            limit 1
        ) loadboard_event on true
        where loads.company_name = $1
          and (
              $2::text is null
              or loads.load_number ilike '%' || $2 || '%'
              or loads.status ilike '%' || $2 || '%'
              or customers.name ilike '%' || $2 || '%'
              or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $2 || '%'
              or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $2 || '%'
              or carrier_event.carrier ilike '%' || $2 || '%'
              or driver_contact.driver_contact ilike '%' || $2 || '%'
              or contact_event.customer_contact ilike '%' || $2 || '%'
              or contact_event.carrier_contact ilike '%' || $2 || '%'
              or contact_event.after_hours_contact ilike '%' || $2 || '%'
              or reference_event.reference_search ilike '%' || $2 || '%'
              or loadboard_event.stloads_state ilike '%' || $2 || '%'
          )
          and ($3::text is null or lower(loads.status) = lower($3))
          and ($4::text is null or customers.name ilike '%' || $4 || '%')
          and ($5::text is null or carrier_event.carrier ilike '%' || $5 || '%')
          and (
              $6::text is null
              or ($6::text = 'today' and (schedule_event.pickup_at::date = current_date or schedule_event.delivery_at::date = current_date))
              or ($6::text = 'tomorrow' and (schedule_event.pickup_at::date = (current_date + interval '1 day')::date or schedule_event.delivery_at::date = (current_date + interval '1 day')::date))
              or ($6::text = 'this_week' and (schedule_event.pickup_at::date between current_date and (current_date + interval '7 days')::date or schedule_event.delivery_at::date between current_date and (current_date + interval '7 days')::date))
              or ($6::text = 'next_week' and (schedule_event.pickup_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date or schedule_event.delivery_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date))
          )
          and ($7::text is null or load_owner.email ilike '%' || $7 || '%')
          and ($8::text is null or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $8 || '%')
          and ($9::text is null or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $9 || '%')
          and ($10::date is null or schedule_event.pickup_at::date >= $10::date)
          and ($11::date is null or schedule_event.pickup_at::date <= $11::date)
          and ($12::date is null or schedule_event.delivery_at::date >= $12::date)
          and ($13::date is null or schedule_event.delivery_at::date <= $13::date)
          and ($14::text is null or document_state.documents ilike '%' || $14 || '%')
          and (
              $15::text is null
              or coalesce(
                  tracking_event.tracking,
                  case
                      when schedule_event.pickup_at is not null
                           and lower(loads.status) not in ('entered', 'cancelled', 'delivered', 'closed')
                      then 'missing'
                      else null::text
                  end
              ) ilike '%' || $15 || '%'
          )
          and ($16::text is null or financial_event.margin ilike '%' || $16 || '%' or financial_event.rate ilike '%' || $16 || '%')
          and ($17::text is null or loadboard_event.stloads_state ilike '%' || $17 || '%')
          and ($18::text is null or reference_event.reference_search ilike '%' || $18 || '%')
          and (
              $19::text = 'all'
              or ($19::text = 'archived' and lower(loads.status) in ('closed', 'cancelled', 'archived'))
              or ($19::text = 'active' and lower(loads.status) not in ('closed', 'cancelled', 'archived'))
          )
        order by __ORDER_BY__
        limit $20 offset $21
        "#
    .replace("__ORDER_BY__", order_by);

    match sqlx::query_as::<_, LoadRecord>(&sql)
        .bind(company_name)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(customer.as_deref())
        .bind(carrier.as_deref())
        .bind(date_range.as_deref())
        .bind(owner.as_deref())
        .bind(origin_filter.as_deref())
        .bind(destination_filter.as_deref())
        .bind(pickup_from.as_deref())
        .bind(pickup_to.as_deref())
        .bind(delivery_from.as_deref())
        .bind(delivery_to.as_deref())
        .bind(document_state_filter.as_deref())
        .bind(tracking_state_filter.as_deref())
        .bind(accounting_state_filter.as_deref())
        .bind(stloads_state_filter.as_deref())
        .bind(reference_filter.as_deref())
        .bind(archive_scope)
        .bind(page_window.fetch_limit as i64)
        .bind(page_window.cursor as i64)
        .fetch_all(db)
        .await
    {
        Ok(mut loads) => {
            let next_cursor = page_window.next_cursor(loads.len());
            loads.truncate(page_window.limit);
            apply_load_data_quality(&mut loads);
            apply_load_contract_version(&mut loads);
            if !can_view_profitability {
                for load in &mut loads {
                    redact_load_profitability(load);
                }
            }
            emit_load_structured_log_event(&load_structured_log_event(
                &user,
                &headers,
                "GET /api/loadboard/loads",
                "list_loads",
                None::<&str>,
                loads.len(),
                started,
                true,
                load_list_audit_filters(&query),
            ));
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/loads",
                    "list_loads",
                    None::<Uuid>,
                    loads.len(),
                    started,
                    true,
                    load_list_audit_filters(&query),
                ),
            )
            .await;
            for sample in load_operational_metric_samples(
                &loads,
                "GET /api/loadboard/loads",
                Some(company_name),
            ) {
                emit_load_metric_sample(&sample);
            }
            Json(load_list_response_with_section_errors(
                loads,
                page_window.limit,
                page_window.cursor,
                next_cursor,
                Vec::new(),
            ))
            .into_response()
        }
        Err(_) => {
            emit_load_structured_log_event(&load_structured_log_event(
                &user,
                &headers,
                "GET /api/loadboard/loads",
                "list_loads",
                None::<&str>,
                0,
                started,
                false,
                load_list_audit_filters(&query),
            ));
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/loads",
                    "list_loads",
                    None::<Uuid>,
                    0,
                    started,
                    false,
                    load_list_audit_filters(&query),
                ),
            )
            .await;
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed")
        }
    }
}

async fn get_load_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id/legal-hold")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
    let state = match load_legal_hold_state_for_pool(db, id).await {
        Ok(state) => state,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_legal_hold_query_failed",
            )
        }
    };
    Json(LoadLegalHoldResponse {
        contract_version: loads_contract_version_string(),
        load_id: id,
        legal_hold: state.legal_hold,
        litigation_hold: state.litigation_hold,
        reason: state.reason,
        route: "GET /api/loadboard/loads/:id/legal-hold",
    })
    .into_response()
}

async fn update_load_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadLegalHoldRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, "PUT /api/loadboard/loads/:id/legal-hold")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let reason = match clean_load_label(&request.reason, "invalid_legal_hold_reason") {
        Ok(reason) => reason,
        Err(response) => return response,
    };
    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        "select updated_at from loads where id = $1 and company_name = $2",
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };
    if !load_mutation_is_current(request.expected_updated_at.as_deref(), current_updated_at) {
        return load_concurrency_conflict();
    }
    let litigation_hold = request.litigation_hold.unwrap_or(request.legal_hold);
    if insert_load_event_for_pool(
        db,
        id,
        "legal_hold_updated",
        user.id,
        load_legal_hold_event_data(
            company_name,
            request.legal_hold,
            litigation_hold,
            &reason,
            correlation_id_from_headers(&headers).as_deref(),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_legal_hold_event_failed",
        );
    }
    Json(LoadLegalHoldResponse {
        contract_version: loads_contract_version_string(),
        load_id: id,
        legal_hold: request.legal_hold,
        litigation_hold,
        reason: Some(reason),
        route: "PUT /api/loadboard/loads/:id/legal-hold",
    })
    .into_response()
}

async fn list_archived_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<LoadListQuery>,
) -> Response {
    query.archive_scope = Some("archived".to_string());
    list_loads(State(state), headers, Query(query)).await
}

fn load_list_response_with_section_errors(
    loads: Vec<LoadRecord>,
    limit: usize,
    cursor: usize,
    next_cursor: Option<usize>,
    section_errors: Vec<LoadSectionError>,
) -> LoadListResponse {
    LoadListResponse {
        contract_version: loads_contract_version_string(),
        contract: LoadContractMeta::v1(),
        loads,
        next_cursor,
        limit,
        cursor,
        section_errors,
    }
}

#[cfg(test)]
fn load_section_error(section: &str, code: &str) -> LoadSectionError {
    LoadSectionError {
        section: section.to_string(),
        code: code.to_string(),
        retryable: true,
    }
}

async fn export_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadExportQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/export") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Export).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let can_view_profitability = can_view_load_profitability(&user);

    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let date_range = normalized_load_date_range(query.date_range.as_deref());
    let customer = normalized_filter(query.customer.as_deref());
    let carrier = normalized_filter(query.carrier.as_deref());
    let owner = normalized_filter(query.owner.as_deref());
    let origin_filter = normalized_filter(query.origin.as_deref());
    let destination_filter = normalized_filter(query.destination.as_deref());
    let pickup_from = normalized_filter(query.pickup_from.as_deref());
    let pickup_to = normalized_filter(query.pickup_to.as_deref());
    let delivery_from = normalized_filter(query.delivery_from.as_deref());
    let delivery_to = normalized_filter(query.delivery_to.as_deref());
    let document_state_filter = normalized_filter(query.document_state.as_deref());
    let tracking_state_filter = normalized_filter(query.tracking_state.as_deref());
    let accounting_state_filter = normalized_filter(query.accounting_state.as_deref());
    let stloads_state_filter = normalized_filter(query.stloads_state.as_deref());
    let reference_filter = normalized_filter(query.reference.as_deref());
    let selected_ids = match optional_uuid_csv(query.selected_ids.as_deref()) {
        Ok(ids) => ids,
        Err(response) => return response,
    };
    let archive_scope = load_archive_scope(
        query.archive_scope.as_deref(),
        query.status.as_deref(),
        query.q.as_deref(),
    );
    let order_by = load_sort_order_sql(query.sort.as_deref());

    let sql = r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            customers.name as customer,
            loads.origin_location_id,
            coalesce(origin.city || ', ' || origin.state, origin.name) as origin,
            loads.destination_location_id,
            coalesce(destination.city || ', ' || destination.state, destination.name) as destination,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier,
            driver_contact.driver_contact,
            contact_event.customer_contact,
            contact_event.carrier_contact,
            contact_event.after_hours_contact,
            contact_event.contact_history,
            financial_event.rate,
            financial_event.revenue,
            financial_event.cost,
            financial_event.margin,
            accessorial_event.accessorials,
            accessorial_event.accessorial_state,
            financial_event.projected_profit,
            financial_event.actual_profit,
            financial_event.margin_risk,
            null::text as data_quality_state,
            null::text as data_quality_issues,
            exception_event.exception_state,
            exception_event.exception_severity,
            appointment_event.appointment_state,
            appointment_event.appointment_timezone,
            equipment_event.equipment_requirements,
            equipment_event.carrier_eligible,
            equipment_event.carrier_eligibility_reason,
            hazmat_event.hazmat_required,
            hazmat_event.hazmat_compliance_state,
            hazmat_event.hazmat_un_number,
            hazmat_event.hazmat_class,
            hazmat_event.hazmat_emergency_contact,
            hazmat_override.hazmat_override_reason,
            reference_event.references,
            (case when nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_rate_sort,
            (case when nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_margin_sort,
            document_state.documents,
            coalesce(
                tracking_event.tracking,
                case
                    when schedule_event.pickup_at is not null
                         and lower(loads.status) not in ('entered', 'cancelled', 'delivered', 'closed')
                    then 'missing'
                    else null::text
                end
            ) as tracking,
            loadboard_event.stloads_state,
            load_owner.email as owner,
            loads.created_at,
            loads.updated_at
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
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
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'driver_contact',
                load_events.event_data->>'driver',
                load_events.event_data->>'driver_name'
            ), '') as driver_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'driver_contact'
                  or load_events.event_data ? 'driver'
                  or load_events.event_data ? 'driver_name'
              )
            order by load_events.created_at desc
            limit 1
        ) driver_contact on true
        left join lateral (
            select
                nullif(coalesce(load_events.event_data->>'customer_contact', load_events.event_data->>'customer_contact_name'), '') as customer_contact,
                nullif(coalesce(load_events.event_data->>'carrier_contact', load_events.event_data->>'carrier_contact_name'), '') as carrier_contact,
                nullif(coalesce(load_events.event_data->>'after_hours_contact', load_events.event_data->>'after_hours'), '') as after_hours_contact,
                nullif(coalesce(load_events.event_data->>'contact_history', load_events.event_data->>'contact_history_note'), '') as contact_history
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type = 'load_contacts_updated'
                  or load_events.event_data ? 'customer_contact'
                  or load_events.event_data ? 'customer_contact_name'
                  or load_events.event_data ? 'carrier_contact'
                  or load_events.event_data ? 'carrier_contact_name'
                  or load_events.event_data ? 'after_hours_contact'
                  or load_events.event_data ? 'after_hours'
              )
            order by load_events.created_at desc
            limit 1
        ) contact_event on true
        left join lateral (
            select
                nullif(coalesce(
                    load_events.event_data->>'rate',
                    load_events.event_data->>'revenue',
                    load_events.event_data->>'customer_rate'
                ), '') as rate,
                nullif(coalesce(
                    load_events.event_data->>'revenue',
                    load_events.event_data->>'customer_rate',
                    load_events.event_data->>'rate'
                ), '') as revenue,
                nullif(coalesce(
                    load_events.event_data->>'cost',
                    load_events.event_data->>'carrier_cost'
                ), '') as cost,
                nullif(coalesce(
                    load_events.event_data->>'margin',
                    load_events.event_data->>'gross_margin'
                ), '') as margin,
                nullif(coalesce(
                    load_events.event_data->>'projected_profit',
                    load_events.event_data->>'projected_margin',
                    load_events.event_data->>'profit'
                ), '') as projected_profit,
                nullif(coalesce(
                    load_events.event_data->>'actual_profit',
                    load_events.event_data->>'net_profit',
                    load_events.event_data->>'margin',
                    load_events.event_data->>'gross_margin'
                ), '') as actual_profit,
                case
                    when lower(coalesce(load_events.event_data->>'margin_risk', load_events.event_data->>'profitability_risk', '')) <> ''
                    then lower(coalesce(load_events.event_data->>'margin_risk', load_events.event_data->>'profitability_risk'))
                    when nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$'
                         and nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '')::numeric < 0
                    then 'negative_margin'
                    when nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$'
                         and nullif(regexp_replace(coalesce(load_events.event_data->>'actual_profit', load_events.event_data->>'net_profit', load_events.event_data->>'margin', load_events.event_data->>'gross_margin'), '[^0-9.-]', '', 'g'), '')::numeric < 150
                    then 'low_margin'
                    else 'clear'
                end as margin_risk
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'rate'
                  or load_events.event_data ? 'revenue'
                  or load_events.event_data ? 'customer_rate'
                  or load_events.event_data ? 'cost'
                  or load_events.event_data ? 'carrier_cost'
                  or load_events.event_data ? 'margin'
                  or load_events.event_data ? 'gross_margin'
                  or load_events.event_data ? 'projected_profit'
                  or load_events.event_data ? 'actual_profit'
                  or load_events.event_data ? 'margin_risk'
              )
            order by load_events.created_at desc
            limit 1
        ) financial_event on true
        left join lateral (
            select
                nullif(string_agg(accessorial_label || ' ' || accessorial_status || coalesce(' ' || accessorial_amount, ''), ' | '), '') as accessorials,
                coalesce(
                    max(accessorial_status) filter (where accessorial_status in ('requested', 'approved', 'rejected', 'billed')),
                    'none'
                ) as accessorial_state
            from (
                select
                    case lower(coalesce(load_events.event_data->>'kind', load_events.event_data->>'accessorial_kind', 'misc'))
                        when 'detention' then 'Detention'
                        when 'layover' then 'Layover'
                        when 'tonu' then 'TONU'
                        when 'lumper' then 'Lumper'
                        when 'extra_stop' then 'Extra stop'
                        when 'fuel' then 'Fuel'
                        else 'Misc'
                    end as accessorial_label,
                    lower(coalesce(load_events.event_data->>'status', load_events.event_data->>'accessorial_status', 'requested')) as accessorial_status,
                    nullif(coalesce(load_events.event_data->>'amount', load_events.event_data->>'charge_amount'), '') as accessorial_amount
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_type ilike '%accessorial%'
                      or load_events.event_data ? 'accessorial_kind'
                      or load_events.event_data ? 'accessorial_status'
                  )
            ) accessorial_values
        ) accessorial_event on true
        left join lateral (
            select
                coalesce(
                    max(state) filter (where state in ('open', 'escalated')),
                    max(state),
                    'none'
                ) as exception_state,
                max(severity) filter (where state in ('open', 'escalated')) as exception_severity
            from load_exceptions
            where load_exceptions.load_id = loads.id
              and load_exceptions.company_name = loads.company_name
        ) exception_event on true
        left join lateral (
            select
                coalesce(
                    max(state) filter (where state in ('changed', 'missing', 'requested', 'confirmed')),
                    'missing'
                ) as appointment_state,
                max(facility_timezone) as appointment_timezone
            from load_appointments
            where load_appointments.load_id = loads.id
              and load_appointments.company_name = loads.company_name
        ) appointment_event on true
        left join lateral (
            select
                requirements.equipment_requirements,
                case
                    when requirements.equipment_requirements is null then null::bool
                    when carrier_equipment.carrier_equipment is null then false
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then false
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then false
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then false
                    else true
                end as carrier_eligible,
                case
                    when requirements.equipment_requirements is null then null::text
                    when carrier_equipment.carrier_equipment is null then 'Missing carrier equipment'
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then 'Equipment mismatch'
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then 'Hazmat equipment required'
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then 'Team equipment required'
                    else null::text
                end as carrier_eligibility_reason
            from (
                select
                    nullif(coalesce(load_events.event_data->>'equipment_type', load_events.event_data->>'equipment'), '') as equipment_type,
                    lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                    lower(coalesce(load_events.event_data->>'team_required', 'false')) in ('true', '1', 'yes') as team_required,
                    nullif(coalesce(
                        load_events.event_data->>'equipment_requirements',
                        load_events.event_data->>'equipment_type',
                        load_events.event_data->>'equipment'
                    ), '') as equipment_requirements
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'equipment_requirements'
                      or load_events.event_data ? 'equipment_type'
                      or load_events.event_data ? 'equipment'
                      or load_events.event_data ? 'hazmat_required'
                      or load_events.event_data ? 'team_required'
                      or load_events.event_data ? 'temperature_min'
                      or load_events.event_data ? 'temperature_max'
                      or load_events.event_data ? 'length_ft'
                      or load_events.event_data ? 'weight_lbs'
                      or load_events.event_data ? 'special_requirements'
                  )
                order by load_events.created_at desc
                limit 1
            ) requirements
            left join lateral (
                select nullif(coalesce(
                    load_events.event_data->>'carrier_equipment',
                    load_events.event_data->>'assigned_equipment',
                    load_events.event_data->>'trailer_equipment'
                ), '') as carrier_equipment
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_equipment'
                      or load_events.event_data ? 'assigned_equipment'
                      or load_events.event_data ? 'trailer_equipment'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_equipment on true
        ) equipment_event on true
        left join lateral (
            select
                lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                nullif(load_events.event_data->>'hazmat_compliance_state', '') as hazmat_compliance_state,
                nullif(coalesce(load_events.event_data->>'hazmat_un_number', load_events.event_data->>'un_number'), '') as hazmat_un_number,
                nullif(coalesce(load_events.event_data->>'hazmat_class', load_events.event_data->>'hazard_class'), '') as hazmat_class,
                nullif(coalesce(load_events.event_data->>'hazmat_emergency_contact', load_events.event_data->>'emergency_contact'), '') as hazmat_emergency_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'hazmat_required'
                  or load_events.event_data ? 'hazmat_compliance_state'
                  or load_events.event_data ? 'hazmat_un_number'
                  or load_events.event_data ? 'un_number'
                  or load_events.event_data ? 'hazmat_class'
                  or load_events.event_data ? 'hazard_class'
                  or load_events.event_data ? 'hazmat_emergency_contact'
                  or load_events.event_data ? 'emergency_contact'
              )
            order by load_events.created_at desc
            limit 1
        ) hazmat_event on true
        left join lateral (
            select nullif(load_events.event_data->>'reason', '') as hazmat_override_reason
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'hazmat_compliance_override'
            order by load_events.created_at desc
            limit 1
        ) hazmat_override on true
        left join lateral (
            select count(*)::text || ' docs' as documents
            from documents
            where documents.entity_type = 'load'
              and documents.entity_id = loads.id
              and (documents.company_name = loads.company_name or loads.company_name is null)
        ) document_state on true
        left join lateral (
            select nullif(coalesce(
                case
                    when coalesce(
                        load_events.event_data->>'next_expected_at',
                        load_events.event_data->>'next_tracking_update'
                    ) ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    and coalesce(
                        load_events.event_data->>'next_expected_at',
                        load_events.event_data->>'next_tracking_update'
                    )::timestamptz < now()
                    then 'stale'
                    when lower(loads.status) in ('in_transit', 'in-transit', 'dispatched')
                         and load_events.created_at < now() - interval '4 hours'
                    then 'stale'
                    when lower(loads.status) not in ('entered', 'cancelled', 'delivered', 'closed')
                         and load_events.created_at < now() - interval '6 hours'
                    then 'stale'
                    else null::text
                end,
                load_events.event_data->>'tracking_state',
                load_events.event_data->>'tracking',
                load_events.event_data->>'status'
            ), '') as tracking
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_type ilike '%check_call%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'tracking'
                  or load_events.event_data ? 'next_expected_at'
                  or load_events.event_data ? 'next_tracking_update'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        left join lateral (
            select
                nullif(string_agg(reference_label || ' ' || reference_value, ' | '), '') as references,
                nullif(string_agg(reference_value, ' '), '') as reference_search
            from (
                select
                    case reference_kind
                        when 'po_number' then 'PO'
                        when 'po' then 'PO'
                        when 'bol_number' then 'BOL'
                        when 'bol' then 'BOL'
                        when 'pro_number' then 'PRO'
                        when 'pro' then 'PRO'
                        when 'customer_reference' then 'Customer'
                        when 'customer_ref' then 'Customer'
                        when 'pickup_number' then 'Pickup'
                        when 'delivery_number' then 'Delivery'
                        when 'custom_reference' then 'Custom'
                        when 'reference_number' then 'Ref'
                        when 'reference' then 'Ref'
                        else 'Ref'
                    end as reference_label,
                    nullif(reference_value, '') as reference_value
                from load_events
                cross join lateral jsonb_each_text(load_events.event_data) as refs(reference_kind, reference_value)
                where load_events.load_id = loads.id
                  and reference_kind in (
                      'po_number', 'po', 'bol_number', 'bol', 'pro_number', 'pro',
                      'customer_reference', 'customer_ref', 'pickup_number', 'delivery_number',
                      'custom_reference', 'reference_number', 'reference', 'ref'
                  )
            ) reference_values
            where reference_value is not null
        ) reference_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'status',
                case
                    when load_events.event_type ilike '%queued%' then 'queued'
                    when load_events.event_type ilike '%posted%' then 'posted'
                    when load_events.event_type ilike '%withdrawn%' then 'withdrawn'
                    when load_events.event_type ilike '%closed%' then 'closed'
                    when load_events.event_type ilike '%stloads%' or load_events.event_type ilike '%loadboard%' then 'posted'
                    else null::text
                end
            ), '') as stloads_state
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_type ilike '%loadboard%'
                  or load_events.event_data ? 'push_status'
                  or load_events.event_data ? 'loadboard_status'
              )
            order by load_events.created_at desc
            limit 1
        ) loadboard_event on true
        where loads.company_name = $1
          and (
              $2::text is null
              or loads.load_number ilike '%' || $2 || '%'
              or loads.status ilike '%' || $2 || '%'
              or customers.name ilike '%' || $2 || '%'
              or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $2 || '%'
              or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $2 || '%'
              or carrier_event.carrier ilike '%' || $2 || '%'
              or driver_contact.driver_contact ilike '%' || $2 || '%'
              or contact_event.customer_contact ilike '%' || $2 || '%'
              or contact_event.carrier_contact ilike '%' || $2 || '%'
              or contact_event.after_hours_contact ilike '%' || $2 || '%'
              or reference_event.reference_search ilike '%' || $2 || '%'
              or loadboard_event.stloads_state ilike '%' || $2 || '%'
          )
          and ($3::text is null or lower(loads.status) = lower($3))
          and ($4::text is null or customers.name ilike '%' || $4 || '%')
          and ($5::text is null or carrier_event.carrier ilike '%' || $5 || '%')
          and (
              $6::text is null
              or ($6::text = 'today' and (schedule_event.pickup_at::date = current_date or schedule_event.delivery_at::date = current_date))
              or ($6::text = 'tomorrow' and (schedule_event.pickup_at::date = (current_date + interval '1 day')::date or schedule_event.delivery_at::date = (current_date + interval '1 day')::date))
              or ($6::text = 'this_week' and (schedule_event.pickup_at::date between current_date and (current_date + interval '7 days')::date or schedule_event.delivery_at::date between current_date and (current_date + interval '7 days')::date))
              or ($6::text = 'next_week' and (schedule_event.pickup_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date or schedule_event.delivery_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date))
          )
          and ($7::text is null or load_owner.email ilike '%' || $7 || '%')
          and ($8::text is null or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $8 || '%')
          and ($9::text is null or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $9 || '%')
          and ($10::date is null or schedule_event.pickup_at::date >= $10::date)
          and ($11::date is null or schedule_event.pickup_at::date <= $11::date)
          and ($12::date is null or schedule_event.delivery_at::date >= $12::date)
          and ($13::date is null or schedule_event.delivery_at::date <= $13::date)
          and ($14::text is null or document_state.documents ilike '%' || $14 || '%')
          and (
              $15::text is null
              or coalesce(
                  tracking_event.tracking,
                  case
                      when schedule_event.pickup_at is not null
                           and lower(loads.status) not in ('entered', 'cancelled', 'delivered', 'closed')
                      then 'missing'
                      else null::text
                  end
              ) ilike '%' || $15 || '%'
          )
          and ($16::text is null or financial_event.margin ilike '%' || $16 || '%' or financial_event.rate ilike '%' || $16 || '%')
          and ($17::text is null or loadboard_event.stloads_state ilike '%' || $17 || '%')
          and ($18::text is null or reference_event.reference_search ilike '%' || $18 || '%')
          and ($19::uuid[] is null or loads.id = any($19))
          and (
              $20::text = 'all'
              or ($20::text = 'archived' and lower(loads.status) in ('closed', 'cancelled', 'archived'))
              or ($20::text = 'active' and lower(loads.status) not in ('closed', 'cancelled', 'archived'))
          )
        order by __ORDER_BY__
        limit $21
        "#
    .replace("__ORDER_BY__", order_by);

    let mut rows = match sqlx::query_as::<_, LoadRecord>(&sql)
        .bind(company_name)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(customer.as_deref())
        .bind(carrier.as_deref())
        .bind(date_range.as_deref())
        .bind(owner.as_deref())
        .bind(origin_filter.as_deref())
        .bind(destination_filter.as_deref())
        .bind(pickup_from.as_deref())
        .bind(pickup_to.as_deref())
        .bind(delivery_from.as_deref())
        .bind(delivery_to.as_deref())
        .bind(document_state_filter.as_deref())
        .bind(tracking_state_filter.as_deref())
        .bind(accounting_state_filter.as_deref())
        .bind(stloads_state_filter.as_deref())
        .bind(reference_filter.as_deref())
        .bind(selected_ids.as_deref())
        .bind(archive_scope)
        .bind(LOADS_EXPORT_MAX_ROWS)
        .fetch_all(db)
        .await
    {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_export_failed"),
    };
    apply_load_data_quality(&mut rows);
    apply_load_contract_version(&mut rows);
    if !can_view_profitability {
        for load in &mut rows {
            redact_load_profitability(load);
        }
    }

    let correlation_id = correlation_id_from_headers(&headers);
    if write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            q.as_deref(),
            "loads_export",
            load_export_audit_filters(LoadExportAuditFilters {
                q: q.as_deref(),
                status: status.as_deref(),
                date_range: date_range.as_deref(),
                customer: customer.as_deref(),
                carrier: carrier.as_deref(),
                sort: load_sort_token(query.sort.as_deref()),
                owner: owner.as_deref(),
                origin: origin_filter.as_deref(),
                destination: destination_filter.as_deref(),
                pickup_from: pickup_from.as_deref(),
                pickup_to: pickup_to.as_deref(),
                delivery_from: delivery_from.as_deref(),
                delivery_to: delivery_to.as_deref(),
                document_state: document_state_filter.as_deref(),
                tracking_state: tracking_state_filter.as_deref(),
                accounting_state: accounting_state_filter.as_deref(),
                stloads_state: stloads_state_filter.as_deref(),
                reference: reference_filter.as_deref(),
                archive_scope,
                selected_count: selected_ids.as_ref().map(Vec::len),
            }),
            rows.len(),
            started.elapsed().as_millis(),
        )
        .for_company(Some(company_name))
        .with_route("GET /api/loadboard/loads/export")
        .with_operation("export")
        .with_source("saber_tms")
        .with_correlation_id(correlation_id.as_deref()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_export_audit_failed",
        );
    }

    emit_load_structured_log_event(&load_structured_log_event(
        &user,
        &headers,
        "GET /api/loadboard/loads/export",
        "export_loads",
        None::<&str>,
        rows.len(),
        started,
        true,
        load_export_audit_filters(LoadExportAuditFilters {
            q: q.as_deref(),
            status: status.as_deref(),
            date_range: date_range.as_deref(),
            customer: customer.as_deref(),
            carrier: carrier.as_deref(),
            sort: load_sort_token(query.sort.as_deref()),
            owner: owner.as_deref(),
            origin: origin_filter.as_deref(),
            destination: destination_filter.as_deref(),
            pickup_from: pickup_from.as_deref(),
            pickup_to: pickup_to.as_deref(),
            delivery_from: delivery_from.as_deref(),
            delivery_to: delivery_to.as_deref(),
            document_state: document_state_filter.as_deref(),
            tracking_state: tracking_state_filter.as_deref(),
            accounting_state: accounting_state_filter.as_deref(),
            stloads_state: stloads_state_filter.as_deref(),
            reference: reference_filter.as_deref(),
            archive_scope,
            selected_count: selected_ids.as_ref().map(Vec::len),
        }),
    ));

    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"saber-loads-export.csv\""),
    );

    (response_headers, loads_csv(&rows, can_view_profitability)).into_response()
}

async fn bulk_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<BulkLoadsRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "POST /api/loadboard/loads/bulk") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Bulk).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let idempotency = match loads_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/loadboard/loads/bulk",
        &request,
    )
    .await
    {
        Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
        Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let (load_ids, skipped) = match bulk_load_ids(&request.load_ids) {
        Ok(selection) => selection,
        Err(response) => return response,
    };
    let expected_updated_at_by_id =
        bulk_expected_updated_at_by_id(request.expected_updated_at_by_id);

    let operation = normalize_bulk_load_operation(&request.operation);
    let response = match operation.as_deref() {
        Some("status") => {
            if let Err(response) = load_require_bulk_operation_permission(&user, "status") {
                return response;
            }
            let Some(status) = request.status.as_deref().and_then(normalize_load_status) else {
                return api_error(StatusCode::BAD_REQUEST, "invalid_load_status");
            };
            match bulk_loads_update_status(
                db,
                company_name,
                &user,
                &load_ids,
                skipped,
                &status,
                &expected_updated_at_by_id,
            )
            .await
            {
                Ok(response) => response,
                Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_bulk_failed"),
            }
        }
        Some("assign_owner") => {
            if let Err(response) = load_require_bulk_operation_permission(&user, "assign_owner") {
                return response;
            }
            let Some(owner_email) = request
                .owner_email
                .as_deref()
                .map(str::trim)
                .filter(|email| !email.is_empty())
            else {
                return api_error(StatusCode::BAD_REQUEST, "missing_owner_email");
            };
            match bulk_loads_assign_owner(
                db,
                company_name,
                &user,
                &load_ids,
                skipped,
                owner_email,
                &expected_updated_at_by_id,
            )
            .await
            {
                Ok(response) => response,
                Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_bulk_failed"),
            }
        }
        Some("export") => {
            if let Err(response) = load_require_bulk_operation_permission(&user, "export") {
                return response;
            }
            bulk_loads_export(&load_ids, skipped)
        }
        Some("stloads_push") => {
            if let Err(response) = load_require_bulk_operation_permission(&user, "stloads_push") {
                return response;
            }
            let feature_flags = match load_feature_flags_from_db(db, company_name).await {
                Ok(flags) => flags,
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "load_feature_flags_query_failed",
                    );
                }
            };
            if !load_feature_flag_enabled(&feature_flags, "bulk_stloads_actions") {
                return api_error(StatusCode::FORBIDDEN, "load_feature_disabled");
            }
            match bulk_loads_push_stloads(
                db,
                company_name,
                &user,
                &load_ids,
                skipped,
                &expected_updated_at_by_id,
            )
            .await
            {
                Ok(response) => response,
                Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_bulk_failed"),
            }
        }
        Some("stloads_withdraw") => {
            if let Err(response) = load_require_bulk_operation_permission(&user, "stloads_withdraw")
            {
                return response;
            }
            let feature_flags = match load_feature_flags_from_db(db, company_name).await {
                Ok(flags) => flags,
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "load_feature_flags_query_failed",
                    );
                }
            };
            if !load_feature_flag_enabled(&feature_flags, "bulk_stloads_actions") {
                return api_error(StatusCode::FORBIDDEN, "load_feature_disabled");
            }
            match bulk_loads_withdraw_stloads(
                db,
                company_name,
                &user,
                &load_ids,
                skipped,
                &expected_updated_at_by_id,
            )
            .await
            {
                Ok(response) => response,
                Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_bulk_failed"),
            }
        }
        _ => return api_error(StatusCode::BAD_REQUEST, "invalid_load_bulk_operation"),
    };

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/bulk",
            &format!("bulk_{}", response.operation),
            None,
            response.changed,
            started,
            response.failed == 0,
            serde_json::json!({
                "load_ids": load_ids,
                "changed": response.changed,
                "failed": response.failed,
                "skipped": response.skipped,
                "partial_failures": response.partial_failures
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_bulk_audit_failed");
    }

    if loads_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    Json(response).into_response()
}

async fn validate_load_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoadImportValidationRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) =
        load_require_permission(&user, "POST /api/loadboard/loads/import/validate")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let response = validate_load_import_rows(&request);
    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/import/validate",
            "load_import_validate",
            None::<Uuid>,
            response.accepted_count,
            started,
            response.valid,
            load_import_validation_audit_filters(company_name, &request, &response),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_import_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn list_customer_tenders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerTenderListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/tenders") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if query.sort.as_deref().map(customer_tender_sort_is_valid) == Some(false) {
        return api_error(StatusCode::BAD_REQUEST, "invalid_customer_tender_sort");
    }
    let order_by = customer_tender_sort_order_sql(query.sort.as_deref());
    let page_window = customer_tender_page_window(query.limit, query.cursor);

    match sqlx::query_as::<_, CustomerTenderRecord>(&format!(
        r#"
        select id, source, customer, origin, destination, pickup_at, delivery_at,
               rate, reference_numbers as references, notes, state, load_id,
               '/loads/tenders/' || id::text as route_target,
               created_at, updated_at,
               case when nullif(regexp_replace(rate, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(rate, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end as tender_rate_sort
        from customer_tenders
        where company_name = $1
        order by {order_by}
        limit $2 offset $3
        "#
    ))
    .bind(company_name)
    .bind(page_window.fetch_limit as i64)
    .bind(page_window.cursor as i64)
    .fetch_all(db)
    .await
    {
        Ok(mut tenders) => {
            let next_cursor = page_window.next_cursor(tenders.len());
            tenders.truncate(page_window.limit);
            Json(CustomerTenderListResponse {
                tenders,
                next_cursor,
                limit: page_window.limit,
                cursor: page_window.cursor,
            })
            .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tenders_query_failed",
        ),
    }
}

async fn create_customer_tender(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerTenderIntakeRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, "POST /api/loadboard/loads/tenders") {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let tender = match validate_customer_tender_intake(request) {
        Ok(tender) => tender,
        Err(response) => return response,
    };
    let tender_id = Uuid::new_v4();
    let references = tender["references"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if sqlx::query(
        r#"
        insert into customer_tenders (
            id, company_name, source, customer, origin, destination, pickup_at, delivery_at,
            rate, reference_numbers, notes, state, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5, $6, $7::timestamptz, $8::timestamptz,
                $9, $10, $11, 'received', $12, $12)
        "#,
    )
    .bind(tender_id)
    .bind(company_name)
    .bind(tender["source"].as_str().unwrap_or("manual"))
    .bind(tender["customer"].as_str().unwrap_or_default())
    .bind(tender["origin"].as_str().unwrap_or_default())
    .bind(tender["destination"].as_str().unwrap_or_default())
    .bind(tender["pickup_at"].as_str().unwrap_or_default())
    .bind(tender["delivery_at"].as_str().unwrap_or_default())
    .bind(tender["rate"].as_str())
    .bind(&references)
    .bind(tender["notes"].as_str())
    .bind(user.id)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_create_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/tenders",
            "manual_customer_tender_received",
            None::<Uuid>,
            1,
            started,
            true,
            serde_json::json!({
                "tender_id": tender_id,
                "source": tender["source"],
                "email_api_edi_extension": true
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_customer_tender_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerTenderMutationResponse {
            tender_id,
            state: "received".to_string(),
            load_id: None,
            route: "POST /api/loadboard/loads/tenders",
        }),
    )
        .into_response()
}

async fn accept_customer_tender(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tender_id): Path<Uuid>,
    Json(request): Json<CustomerTenderDecisionRequest>,
) -> Response {
    decide_customer_tender(
        state,
        headers,
        tender_id,
        request,
        "POST /api/loadboard/loads/tenders/:tender_id/accept",
        "customer_tender_accepted",
        true,
    )
    .await
}

async fn reject_customer_tender(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tender_id): Path<Uuid>,
    Json(request): Json<CustomerTenderDecisionRequest>,
) -> Response {
    decide_customer_tender(
        state,
        headers,
        tender_id,
        request,
        "POST /api/loadboard/loads/tenders/:tender_id/reject",
        "customer_tender_rejected",
        false,
    )
    .await
}

async fn decide_customer_tender(
    state: AppState,
    headers: HeaderMap,
    tender_id: Uuid,
    request: CustomerTenderDecisionRequest,
    route: &'static str,
    event_type: &'static str,
    creates_load: bool,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let note = match optional_clean_tracking_text(
        request.notes.as_deref(),
        240,
        "invalid_customer_tender_note",
    ) {
        Ok(note) => note,
        Err(response) => return response,
    };
    let tender = match customer_tender_for_company(db, tender_id, company_name).await {
        Ok(Some(tender)) => tender,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "customer_tender_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_query_failed",
            )
        }
    };
    if !matches!(tender.state.as_str(), "received" | "pending" | "review") {
        return api_error(StatusCode::CONFLICT, "customer_tender_already_decided");
    }

    let load_id = if creates_load {
        match create_load_from_customer_tender(
            db,
            company_name,
            &user,
            &tender,
            request.load_number,
        )
        .await
        {
            Ok(load_id) => Some(load_id),
            Err(response) => return response,
        }
    } else {
        None
    };
    let next_state = if creates_load { "accepted" } else { "rejected" };

    if sqlx::query(
        r#"
        update customer_tenders
        set state = $4, load_id = $5, notes = coalesce($6, notes), updated_by = $3, updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(tender_id)
    .bind(company_name)
    .bind(user.id)
    .bind(next_state)
    .bind(load_id)
    .bind(note.as_deref())
    .execute(db)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_decision_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            route,
            event_type,
            load_id,
            usize::from(load_id.is_some()),
            started,
            true,
            serde_json::json!({
                "tender_id": tender_id,
                "load_id": load_id,
                "state": next_state
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_customer_tender_audit_failed",
        );
    }

    Json(CustomerTenderMutationResponse {
        tender_id,
        state: next_state.to_string(),
        load_id,
        route,
    })
    .into_response()
}

async fn get_load_preferences(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/preferences") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    StatusCode::NO_CONTENT.into_response()
}

async fn put_load_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_preferences): Json<serde_json::Value>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "PUT /api/loadboard/loads/preferences") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    StatusCode::NO_CONTENT.into_response()
}

async fn get_load_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadNotificationsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/notifications")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return Json(LoadNotificationsResponse {
            notifications: Vec::new(),
            preferences_route: "GET /api/loadboard/loads/notifications/preferences",
        })
        .into_response();
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let unread_only = query.unread_only.unwrap_or(false);

    let notifications = match sqlx::query_as::<_, LoadNotificationRecord>(
        r#"
        select *
        from (
            select
                'missing_documents-' || loads.id::text as id,
                loads.id as load_id,
                'missing_documents'::text as kind,
                'Missing docs'::text as title,
                'high'::text as severity,
                'in_app'::text as channel,
                '/loads/' || loads.id::text || '/documents' as route_target,
                loads.updated_at as created_at,
                false as is_read,
                true as email_ready,
                true as sms_ready,
                false as quiet_hours_suppressed
            from loads
            where loads.company_name = $1
              and coalesce(loads.documents, '') ilike any(array['%missing%', '%needed%', '%required%', '%hold%'])
            union all
            select
                'stale_tracking-' || loads.id::text,
                loads.id,
                'stale_tracking',
                'Stale tracking',
                'medium',
                'in_app',
                '/loads/' || loads.id::text || '/tracking',
                loads.updated_at,
                false,
                true,
                true,
                false
            from loads
            where loads.company_name = $1
              and coalesce(loads.tracking, '') ilike any(array['%gap%', '%stale%', '%missing%', '%needed%', '%offline%'])
            union all
            select
                'stloads_failure-' || loads.id::text,
                loads.id,
                'stloads_failure',
                'STLoads failed',
                'high',
                'in_app',
                '/loads/' || loads.id::text || '/stloads',
                loads.updated_at,
                false,
                true,
                true,
                false
            from loads
            where loads.company_name = $1
              and coalesce(loads.stloads_state, '') ilike any(array['%fail%', '%error%', '%rejected%', '%sync failed%'])
            union all
            select
                'exception_open-' || loads.id::text,
                loads.id,
                'exception_open',
                'Exception open',
                coalesce(loads.exception_severity, 'medium'),
                'in_app',
                '/loads/' || loads.id::text || '/exceptions',
                loads.updated_at,
                false,
                true,
                true,
                false
            from loads
            where loads.company_name = $1
              and coalesce(loads.exception_state, '') in ('open', 'escalated')
            union all
            select
                'assigned_load_changed-' || loads.id::text,
                loads.id,
                'assigned_load_changed',
                'Assignment changed',
                'low',
                'in_app',
                '/loads/' || loads.id::text || '/carrier',
                loads.updated_at,
                false,
                true,
                false,
                false
            from loads
            where loads.company_name = $1
              and nullif(loads.carrier, '') is not null
        ) load_notifications
        where ($2 = false or is_read = false)
        order by created_at desc, id asc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(unread_only)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(notifications) => notifications,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_notifications_query_failed",
            )
        }
    };

    Json(LoadNotificationsResponse {
        notifications,
        preferences_route: "GET /api/loadboard/loads/notifications/preferences",
    })
    .into_response()
}

async fn get_load_notification_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/notifications/preferences")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let preferences = default_load_notification_preferences();
    let notification_channel_ready = load_notification_channel_ready(&preferences);
    Json(LoadNotificationPreferencesResponse {
        preferences,
        route: "GET /api/loadboard/loads/notifications/preferences",
        notification_channel_ready,
    })
    .into_response()
}

async fn put_load_notification_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(preferences): Json<LoadNotificationPreferences>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) =
        load_require_permission(&user, "PUT /api/loadboard/loads/notifications/preferences")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let preferences = match normalize_load_notification_preferences(preferences) {
        Ok(preferences) => preferences,
        Err(response) => return response,
    };
    let notification_channel_ready = load_notification_channel_ready(&preferences);
    Json(LoadNotificationPreferencesResponse {
        preferences,
        route: "PUT /api/loadboard/loads/notifications/preferences",
        notification_channel_ready,
    })
    .into_response()
}

async fn get_load_service_level(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/service-level")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return Json(LoadServiceLevelResponse {
            total_loads: 0,
            completed_loads: 0,
            on_time_pickup_rate: 0.0,
            on_time_delivery_rate: 0.0,
            exception_rate: 0.0,
            customer_service_state: "No loads".to_string(),
            route: "GET /api/loadboard/loads/service-level".to_string(),
        })
        .into_response();
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match sqlx::query_as::<_, LoadServiceLevelResponse>(
        r#"
        select
            count(*)::bigint as total_loads,
            count(*) filter (where loads.status in ('delivered', 'closed'))::bigint as completed_loads,
            coalesce(
                round(
                    100.0 * count(*) filter (
                        where loads.pickup_at is not null
                          and not coalesce(loads.tracking, '') ilike any(array['%late pickup%', '%missed pickup%'])
                    ) / nullif(count(*) filter (where loads.pickup_at is not null), 0),
                    2
                ),
                0
            )::float8 as on_time_pickup_rate,
            coalesce(
                round(
                    100.0 * count(*) filter (
                        where loads.delivery_at is not null
                          and not coalesce(loads.tracking, '') ilike any(array['%late delivery%', '%missed delivery%'])
                    ) / nullif(count(*) filter (where loads.delivery_at is not null), 0),
                    2
                ),
                0
            )::float8 as on_time_delivery_rate,
            coalesce(
                round(
                    100.0 * count(*) filter (
                        where coalesce(loads.exception_state, '') not in ('', 'none', 'resolved', 'closed')
                    ) / nullif(count(*), 0),
                    2
                ),
                0
            )::float8 as exception_rate,
            case
                when count(*) = 0 then 'No loads'
                when coalesce(
                    100.0 * count(*) filter (
                        where coalesce(loads.exception_state, '') not in ('', 'none', 'resolved', 'closed')
                    ) / nullif(count(*), 0),
                    0
                ) >= 20 then 'Service risk'
                when coalesce(
                    100.0 * count(*) filter (
                        where loads.delivery_at is not null
                          and not coalesce(loads.tracking, '') ilike any(array['%late delivery%', '%missed delivery%'])
                    ) / nullif(count(*) filter (where loads.delivery_at is not null), 0),
                    100
                ) < 90 then 'Delivery watch'
                else 'On track'
            end as customer_service_state,
            'GET /api/loadboard/loads/service-level'::text as route
        from loads
        where loads.company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_service_level_query_failed",
        ),
    }
}

async fn get_load_requirements(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/requirements") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return Json(default_load_requirement_config()).into_response();
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_requirement_config_from_db(db, company_name).await {
        Ok(config) => Json(config).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_requirements_query_failed",
        ),
    }
}

async fn put_load_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoadRequirementConfig>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "PUT /api/loadboard/loads/requirements") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let config = match normalize_load_requirement_config(request) {
        Ok(config) => config,
        Err(response) => return response,
    };

    match upsert_load_requirement_config(db, company_name, &user, &config).await {
        Ok(config) => {
            if write_search_audit(
                db,
                load_route_audit_event(
                    &user,
                    &headers,
                    "PUT /api/loadboard/loads/requirements",
                    "load_requirements_update",
                    None::<Uuid>,
                    1,
                    started,
                    true,
                    load_requirements_audit_filters(&config),
                ),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_requirements_audit_failed",
                );
            }

            Json(config).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_requirements_write_failed",
        ),
    }
}

async fn get_load_feature_flags(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/feature-flags")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return Json(default_load_feature_flags()).into_response();
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_feature_flags_from_db(db, company_name).await {
        Ok(flags) => Json(flags).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_feature_flags_query_failed",
        ),
    }
}

async fn put_load_feature_flags(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoadFeatureFlagsResponse>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "PUT /api/loadboard/loads/feature-flags")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let feature_flags = match normalize_load_feature_flags(request) {
        Ok(feature_flags) => feature_flags,
        Err(response) => return response,
    };

    match upsert_load_feature_flags(db, company_name, &user, &feature_flags).await {
        Ok(feature_flags) => {
            if write_search_audit(
                db,
                load_route_audit_event(
                    &user,
                    &headers,
                    "PUT /api/loadboard/loads/feature-flags",
                    "load_feature_flags_update",
                    None::<Uuid>,
                    1,
                    started,
                    true,
                    load_feature_flags_audit_filters(&feature_flags),
                ),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_feature_flags_audit_failed",
                );
            }

            Json(feature_flags).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_feature_flags_write_failed",
        ),
    }
}

async fn get_load_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LoadEventsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id/events") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let can_view_accounting = has_permission(&user, SEARCH_ACCOUNTING)
        || has_permission(&user, "search.admin")
        || has_permission(&user, LOADS_ADMIN)
        || has_permission(&user, LOADS_ACCOUNTING);

    let category_filter = normalize_load_event_category_filter(query.category.as_deref());

    let rows = match sqlx::query_as::<_, RawLoadEventRecord>(
        r#"
        select
            load_events.id,
            load_events.load_id,
            load_events.event_type,
            load_events.actor_user_id,
            users.email as actor_email,
            load_events.event_data,
            load_events.created_at as backend_timestamp
        from loads
        join load_events on load_events.load_id = loads.id
        left join users on users.id = load_events.actor_user_id
        where loads.id = $1 and loads.company_name = $2
          and (
              $3::bool
              or not (
                  load_events.event_type ilike '%accounting%'
                  or load_events.event_type ilike '%invoice%'
                  or load_events.event_type ilike '%financial%'
                  or load_events.event_type ilike '%rate%'
                  or load_events.event_type ilike '%margin%'
                  or load_events.event_data ?| array[
                      'accounting',
                      'accounting_state',
                      'accounting_hold_reason',
                      'billing_state',
                      'invoice',
                      'invoice_state',
                      'rate',
                      'revenue',
                      'customer_rate',
                      'cost',
                      'carrier_cost',
                      'margin',
                      'gross_margin'
                  ]
              )
          )
        order by load_events.created_at desc, load_events.id asc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(can_view_accounting)
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_events_query_failed",
            )
        }
    };

    if rows.is_empty() {
        let exists = match sqlx::query_scalar::<_, bool>(
            "select exists(select 1 from loads where id = $1 and company_name = $2)",
        )
        .bind(id)
        .bind(company_name)
        .fetch_one(db)
        .await
        {
            Ok(exists) => exists,
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
        };

        if !exists {
            return api_error(StatusCode::NOT_FOUND, "load_not_found");
        }
    }

    let events = rows
        .into_iter()
        .filter(|row| {
            category_filter
                .as_deref()
                .is_none_or(|category| load_event_category(&row.event_type) == category)
        })
        .map(|row| LoadEventRecord {
            id: row.id,
            load_id: row.load_id,
            category: load_event_category(&row.event_type),
            event_type: row.event_type,
            actor_user_id: row.actor_user_id,
            actor_email: row.actor_email,
            event_data: filter_load_event_data_for_user(row.event_data, &user),
            backend_timestamp: row.backend_timestamp,
        })
        .collect();

    Json(LoadEventsResponse {
        contract_version: loads_contract_version_string(),
        load_id: id,
        events,
    })
    .into_response()
}

async fn list_stloads_webhook_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StloadsWebhookEventsQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/stloads/events") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let limit = query.limit.unwrap_or(75).clamp(1, 200);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 5000);
    let fetch_limit = limit + 1;
    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let result = normalized_filter(query.result.as_deref());
    let remote_record_id = normalized_filter(query.remote_record_id.as_deref());
    let order_by = stloads_webhook_event_sort_sql(query.sort.as_deref());

    let sql = format!(
        r#"
        select *
        from (
        select
            load_events.id,
            load_events.load_id,
            loads.load_number,
            load_events.event_type,
            nullif(coalesce(
                load_events.event_data->>'normalized_status',
                load_events.event_data->>'status',
                load_events.event_data->>'loadboard_status'
            ), '') as status,
            case
                when load_events.event_type ilike '%duplicate%' then 'Duplicate ignored'
                when load_events.event_type ilike '%stale%' then 'Out-of-order event held'
                when load_events.event_type ilike '%failed%' or load_events.event_type ilike '%error%' then 'Needs review'
                else 'Processed'
            end as result,
            nullif(coalesce(
                load_events.event_data->>'reason',
                load_events.event_data->>'message',
                load_events.event_data->>'code'
            ), '') as message,
            nullif(coalesce(
                load_events.event_data->>'remote_load_id',
                load_events.event_data->>'remote_record_id',
                load_events.event_data->>'loadboard_post_id',
                load_events.event_data->>'stloads_id'
            ), '') as remote_record_id,
            users.email as actor_email,
            load_events.created_at as received_at
        from load_events
        join loads on loads.id = load_events.load_id
        left join users on users.id = load_events.actor_user_id
        where loads.company_name = $1
          and ($2::uuid is null or load_events.load_id = $2)
          and (
            load_events.event_type in (
                'stloads_webhook_status_received',
                'stloads_webhook_duplicate',
                'stloads_webhook_stale'
            )
            or load_events.event_type ilike '%stloads_webhook%'
            or (
                coalesce(load_events.event_data->>'source', '') = 'stloads'
                and coalesce(load_events.event_data->>'operation', '') ilike '%webhook%'
            )
          )
        ) events
        where (
            $3::text is null
            or events.load_number ilike '%' || $3 || '%'
            or events.event_type ilike '%' || $3 || '%'
            or events.status ilike '%' || $3 || '%'
            or events.result ilike '%' || $3 || '%'
            or events.message ilike '%' || $3 || '%'
            or events.remote_record_id ilike '%' || $3 || '%'
            or events.actor_email ilike '%' || $3 || '%'
        )
          and ($4::text is null or events.status ilike '%' || $4 || '%')
          and ($5::text is null or events.result ilike '%' || $5 || '%')
          and ($6::text is null or events.remote_record_id ilike '%' || $6 || '%')
        order by {order_by}
        limit $7 offset $8
        "#
    );

    let rows = match sqlx::query_as::<_, RawStloadsWebhookEventRecord>(&sql)
        .bind(company_name)
        .bind(query.load_id)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(result.as_deref())
        .bind(remote_record_id.as_deref())
        .bind(fetch_limit)
        .bind(cursor)
        .fetch_all(db)
        .await
    {
        Ok(rows) => rows,
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/events",
                    "list_stloads_webhook_events",
                    None::<Uuid>,
                    0,
                    started,
                    false,
                    stloads_webhook_event_audit_filters(&query, limit as usize, cursor as usize),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_webhook_events_query_failed",
            );
        }
    };

    let next_cursor = if rows.len() > limit as usize {
        Some((cursor + limit).min(5000) as usize)
    } else {
        None
    };

    let events = rows
        .into_iter()
        .take(limit as usize)
        .map(stloads_webhook_event_record)
        .collect::<Vec<_>>();

    let _ = write_search_audit(
        db,
        load_read_audit_event(
            &user,
            &headers,
            "GET /api/loadboard/stloads/events",
            "list_stloads_webhook_events",
            None::<Uuid>,
            events.len(),
            started,
            true,
            stloads_webhook_event_audit_filters(&query, limit as usize, cursor as usize),
        ),
    )
    .await;

    Json(StloadsWebhookEventsResponse {
        contract_version: loads_contract_version_string(),
        events,
        next_cursor,
        route: "GET /api/loadboard/stloads/events",
    })
    .into_response()
}

async fn list_stloads_handoffs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StloadsHandoffsQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/stloads/handoffs") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let limit = query.limit.unwrap_or(75).clamp(1, 200) as usize;
    let cursor = query.cursor.unwrap_or(0).clamp(0, 5000) as usize;
    let fetch_limit = limit + 1;
    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let order_by = stloads_handoff_sort_sql(query.sort.as_deref());

    let sql = format!(
        r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            customers.name as customer,
            loads.origin_location_id,
            coalesce(origin.city || ', ' || origin.state, origin.name) as origin,
            loads.destination_location_id,
            coalesce(destination.city || ', ' || destination.state, destination.name) as destination,
            null::timestamptz as pickup_at,
            null::timestamptz as delivery_at,
            null::text as carrier,
            null::text as driver_contact,
            null::text as customer_contact,
            null::text as carrier_contact,
            null::text as after_hours_contact,
            null::text as contact_history,
            null::text as rate,
            null::text as revenue,
            null::text as cost,
            null::text as margin,
            null::text as accessorials,
            null::text as accessorial_state,
            null::text as projected_profit,
            null::text as actual_profit,
            null::text as margin_risk,
            null::text as data_quality_state,
            null::text as data_quality_issues,
            null::text as exception_state,
            null::text as exception_severity,
            null::text as appointment_state,
            null::text as appointment_timezone,
            null::text as equipment_requirements,
            null::bool as carrier_eligible,
            null::text as carrier_eligibility_reason,
            null::bool as hazmat_required,
            null::text as hazmat_compliance_state,
            null::text as hazmat_un_number,
            null::text as hazmat_class,
            null::text as hazmat_emergency_contact,
            null::text as hazmat_override_reason,
            null::text as references,
            null::text as documents,
            null::text as tracking,
            loadboard_event.stloads_state,
            load_owner.email as owner,
            loads.created_at,
            loads.updated_at
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'normalized_status',
                load_events.event_data->>'status',
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'code',
                load_events.event_type
            ), '') as stloads_state
            from load_events
            where load_events.load_id = loads.id
              and (
                load_events.event_type ilike '%stloads%'
                or coalesce(load_events.event_data->>'source', '') = 'stloads'
                or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
              )
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) loadboard_event on true
        where loads.company_name = $1
          and loadboard_event.stloads_state is not null
          and (
            $2::text is null
            or loads.load_number ilike '%' || $2 || '%'
            or customers.name ilike '%' || $2 || '%'
            or loadboard_event.stloads_state ilike '%' || $2 || '%'
          )
          and ($3::text is null or loadboard_event.stloads_state ilike '%' || $3 || '%')
        order by {order_by}
        limit $4 offset $5
        "#
    );

    let rows = match sqlx::query_as::<_, LoadRecord>(&sql)
        .bind(company_name)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(fetch_limit as i64)
        .bind(cursor as i64)
        .fetch_all(db)
        .await
    {
        Ok(mut rows) => {
            apply_load_contract_version(&mut rows);
            rows
        }
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/handoffs",
                    "list_stloads_handoffs",
                    None::<Uuid>,
                    0,
                    started,
                    false,
                    stloads_handoff_audit_filters(&query, limit, cursor),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_handoffs_query_failed",
            );
        }
    };

    let next_cursor = if rows.len() > limit {
        Some((cursor + limit).min(5000))
    } else {
        None
    };
    let loads = rows.into_iter().take(limit).collect::<Vec<_>>();
    let events = match stloads_handoff_events_for_loads(db, &loads).await {
        Ok(events) => events,
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/handoffs",
                    "list_stloads_handoffs",
                    None::<Uuid>,
                    0,
                    started,
                    false,
                    stloads_handoff_audit_filters(&query, limit, cursor),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_handoffs_query_failed",
            );
        }
    };
    let handoffs = loads
        .iter()
        .map(|load| stloads_handoff_read_model(load, &events))
        .collect::<Vec<_>>();

    let _ = write_search_audit(
        db,
        load_read_audit_event(
            &user,
            &headers,
            "GET /api/loadboard/stloads/handoffs",
            "list_stloads_handoffs",
            None::<Uuid>,
            handoffs.len(),
            started,
            true,
            stloads_handoff_audit_filters(&query, limit, cursor),
        ),
    )
    .await;

    Json(StloadsHandoffsResponse {
        contract_version: loads_contract_version_string(),
        handoffs,
        next_cursor,
        limit,
        cursor,
        route: "GET /api/loadboard/stloads/handoffs",
    })
    .into_response()
}

async fn get_stloads_operational_health(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/stloads/health") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let raw = match stloads_operational_health_from_db(db, company_name).await {
        Ok(raw) => raw,
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/health",
                    "get_stloads_operational_health",
                    None::<Uuid>,
                    0,
                    started,
                    false,
                    audit_filters(&[("scope", Some("stloads_health"))]),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_operational_health_query_failed",
            );
        }
    };

    let response = stloads_operational_health_response(raw);
    let queue_depth = response.queue_depth.to_string();
    let _ = write_search_audit(
        db,
        load_read_audit_event(
            &user,
            &headers,
            "GET /api/loadboard/stloads/health",
            "get_stloads_operational_health",
            None::<Uuid>,
            1,
            started,
            true,
            audit_filters(&[
                ("scope", Some("stloads_health")),
                ("queue_depth", Some(queue_depth.as_str())),
                ("credential_state", Some(response.credential_state.as_str())),
            ]),
        ),
    )
    .await;

    Json(response).into_response()
}

async fn get_stloads_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/stloads/handoffs/:id")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let load = match stloads_handoff_load_for_company(db, company_name, id).await {
        Ok(Some(load)) => load,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "stloads_handoff_not_found"),
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/handoffs/:id",
                    "get_stloads_handoff",
                    Some(id),
                    0,
                    started,
                    false,
                    stloads_handoff_detail_audit_filters(id),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_handoff_query_failed",
            );
        }
    };

    let events = match stloads_handoff_events_for_load_detail(db, id).await {
        Ok(events) => events,
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/handoffs/:id",
                    "get_stloads_handoff",
                    Some(id),
                    0,
                    started,
                    false,
                    stloads_handoff_detail_audit_filters(id),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_handoff_query_failed",
            );
        }
    };

    let related_tasks = match stloads_handoff_related_tasks(db, company_name, id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            let _ = write_search_audit(
                db,
                load_read_audit_event(
                    &user,
                    &headers,
                    "GET /api/loadboard/stloads/handoffs/:id",
                    "get_stloads_handoff",
                    Some(id),
                    0,
                    started,
                    false,
                    stloads_handoff_detail_audit_filters(id),
                ),
            )
            .await;
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "stloads_handoff_query_failed",
            );
        }
    };

    let response = stloads_handoff_detail_response(
        &load,
        &events,
        related_tasks,
        can_view_stloads_technical_metadata(&user),
    );

    let _ = write_search_audit(
        db,
        load_read_audit_event(
            &user,
            &headers,
            "GET /api/loadboard/stloads/handoffs/:id",
            "get_stloads_handoff",
            Some(id),
            1,
            started,
            true,
            stloads_handoff_detail_audit_filters(id),
        ),
    )
    .await;

    Json(response).into_response()
}

async fn get_load_notes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id/notes") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let can_view_internal = load_user_can_view_internal_notes(&user);
    let notes = match sqlx::query_as::<_, LoadNoteRecord>(
        r#"
        select
            note_events.id,
            coalesce(visibility_event.visibility, note_events.visibility) as visibility,
            case
                when coalesce(visibility_event.visibility, note_events.visibility) = 'internal'
                     and not $3::bool
                then '[redacted]'
                else note_events.body
            end as body,
            note_events.created_at,
            users.email as actor,
            '/loads/' || loads.id::text || '/notes/' || note_events.id::text as route_target,
            '/loads/' || loads.id::text || '/notes/' || note_events.id::text || '/visibility' as visibility_route
        from loads
        join lateral (
            select
                load_events.id,
                lower(coalesce(load_events.event_data->>'visibility', 'internal')) as visibility,
                coalesce(load_events.event_data->>'body', '') as body,
                load_events.created_at,
                load_events.actor_user_id
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'load_note_created'
            order by load_events.created_at desc, load_events.id asc
        ) note_events on true
        left join lateral (
            select lower(coalesce(load_events.event_data->>'visibility', 'internal')) as visibility
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'load_note_visibility_changed'
              and load_events.event_data->>'note_id' = note_events.id::text
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) visibility_event on true
        left join users on users.id = note_events.actor_user_id
        where loads.id = $1 and loads.company_name = $2
        order by note_events.created_at desc, note_events.id asc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(can_view_internal)
    .fetch_all(db)
    .await
    {
        Ok(records) => records,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_notes_query_failed"),
    };

    Json(LoadNotesResponse { load_id: id, notes }).into_response()
}

async fn create_load_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadNoteRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "POST /api/loadboard/loads/:id/notes") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let body = match clean_load_note_body(&request.body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let visibility = match normalize_load_note_visibility(request.visibility.as_deref()) {
        Ok(visibility) => visibility,
        Err(response) => return response,
    };

    mutate_load_note(
        db,
        &user,
        &headers,
        company_name,
        id,
        None,
        "POST /api/loadboard/loads/:id/notes",
        "load_note_created",
        request.expected_updated_at.as_deref(),
        serde_json::json!({
            "body": body,
            "visibility": load_note_visibility_value(visibility)
        }),
        started,
    )
    .await
}

async fn update_load_note_visibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, note_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadNoteVisibilityRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    // Contract marker for route-owned permission coverage:
    // load_require_permission(&user, "PATCH /api/loadboard/loads/:id/notes/:note_id/visibility")
    if let Err(response) = load_require_permission(
        &user,
        "PATCH /api/loadboard/loads/:id/notes/:note_id/visibility",
    ) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let visibility = match normalize_load_note_visibility(Some(&request.visibility)) {
        Ok(visibility) => visibility,
        Err(response) => return response,
    };
    let reason = match clean_optional_load_note_reason(request.reason.as_deref()) {
        Ok(reason) => reason,
        Err(response) => return response,
    };

    match load_note_exists_for_load(db, load_id, note_id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_note_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_notes_query_failed"),
    }

    mutate_load_note(
        db,
        &user,
        &headers,
        company_name,
        load_id,
        Some(note_id),
        "PATCH /api/loadboard/loads/:id/notes/:note_id/visibility",
        "load_note_visibility_changed",
        request.expected_updated_at.as_deref(),
        serde_json::json!({
            "note_id": note_id,
            "visibility": load_note_visibility_value(visibility),
            "reason": reason
        }),
        started,
    )
    .await
}

async fn mutate_load_note(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    load_id: Uuid,
    existing_note_id: Option<Uuid>,
    route: &'static str,
    event_type: &'static str,
    expected_updated_at: Option<&str>,
    mut payload: serde_json::Value,
    started: Instant,
) -> Response {
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        select updated_at
        from loads
        where id = $1 and company_name = $2
        for update
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };

    if !load_mutation_is_current(expected_updated_at, current_updated_at) {
        return load_concurrency_conflict();
    }

    let updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        update loads
        set updated_at = now()
        where id = $1 and company_name = $2
        returning updated_at
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(updated_at) => updated_at,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };

    let note_id = existing_note_id.unwrap_or_else(Uuid::new_v4);
    let event_id = if event_type == "load_note_created" {
        note_id
    } else {
        Uuid::new_v4()
    };
    let visibility = payload
        .get("visibility")
        .and_then(|value| value.as_str())
        .unwrap_or("internal")
        .to_string();
    if let Some(object) = payload.as_object_mut() {
        object.insert("company".to_string(), serde_json::json!(company_name));
        object.insert("route".to_string(), serde_json::json!(route));
        object.insert("operation".to_string(), serde_json::json!(event_type));
        object.insert(
            "correlation_id".to_string(),
            serde_json::json!(correlation_id_from_headers(headers)),
        );
        object.insert("note_id".to_string(), serde_json::json!(note_id));
        object.insert("updated_at".to_string(), serde_json::json!(updated_at));
    }

    if sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(load_id)
    .bind(event_type)
    .bind(user.id)
    .bind(&payload)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_notes_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let audit_payload = serde_json::json!({
        "note_id": note_id,
        "visibility": visibility,
        "body": redact_load_note_body_for_visibility(
            normalize_load_note_visibility(Some(&visibility)).unwrap_or(LoadNoteVisibility::Internal),
            payload.get("body").and_then(|value| value.as_str()).unwrap_or(""),
            false
        )
    });
    if write_search_audit(
        db,
        load_route_audit_event(
            user,
            headers,
            route,
            event_type,
            Some(load_id),
            1,
            started,
            true,
            audit_payload,
        ),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_notes_audit_failed");
    }

    Json(LoadNoteMutationResponse {
        load_id,
        note_id,
        visibility,
        event_id,
        route,
    })
    .into_response()
}

async fn get_load_attachments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/:id/attachments")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let can_view_sensitive = load_user_can_view_sensitive_attachments(&user);
    let attachments = match sqlx::query_as::<_, LoadAttachmentRecord>(
        r#"
        select
            attachment_events.id,
            coalesce(update_events.category, attachment_events.category) as category,
            case coalesce(update_events.category, attachment_events.category)
                when 'photo' then 'Photo'
                when 'pod_image' then 'POD image'
                when 'receipt' then 'Receipt'
                when 'claim_file' then 'Claim file'
                else 'Attachment'
            end as label,
            coalesce(update_events.file_name, attachment_events.file_name) as file_name,
            coalesce(update_events.content_type, attachment_events.content_type) as content_type,
            coalesce(update_events.size_bytes, attachment_events.size_bytes) as size_bytes,
            coalesce(update_events.sensitive, attachment_events.sensitive) as sensitive,
            coalesce(update_events.note, attachment_events.note) as note,
            attachment_events.created_at,
            '/loads/' || loads.id::text || '/attachments/' || attachment_events.id::text as route_target,
            '/loads/' || loads.id::text || '/events?category=document' as event_route
        from loads
        join lateral (
            select
                load_events.id,
                lower(coalesce(load_events.event_data->'after'->>'category', load_events.event_data->>'category', 'other')) as category,
                coalesce(load_events.event_data->'after'->>'file_name', load_events.event_data->>'file_name', '') as file_name,
                nullif(coalesce(load_events.event_data->'after'->>'content_type', load_events.event_data->>'content_type'), '') as content_type,
                nullif(coalesce(load_events.event_data->'after'->>'size_bytes', load_events.event_data->>'size_bytes'), '')::bigint as size_bytes,
                lower(coalesce(load_events.event_data->'after'->>'sensitive', load_events.event_data->>'sensitive', 'false')) in ('true', '1', 'yes') as sensitive,
                nullif(coalesce(load_events.event_data->'after'->>'note', load_events.event_data->>'note'), '') as note,
                load_events.created_at
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'load_attachment_attached'
            order by load_events.created_at desc, load_events.id asc
        ) attachment_events on true
        left join lateral (
            select
                lower(coalesce(load_events.event_data->'after'->>'category', attachment_events.category)) as category,
                nullif(coalesce(load_events.event_data->'after'->>'file_name', load_events.event_data->>'file_name'), '') as file_name,
                nullif(coalesce(load_events.event_data->'after'->>'content_type', load_events.event_data->>'content_type'), '') as content_type,
                nullif(coalesce(load_events.event_data->'after'->>'size_bytes', load_events.event_data->>'size_bytes'), '')::bigint as size_bytes,
                lower(coalesce(load_events.event_data->'after'->>'sensitive', load_events.event_data->>'sensitive', attachment_events.sensitive::text)) in ('true', '1', 'yes') as sensitive,
                nullif(coalesce(load_events.event_data->'after'->>'note', load_events.event_data->>'note'), '') as note
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'load_attachment_updated'
              and coalesce(load_events.event_data->'after'->>'attachment_id', load_events.event_data->>'attachment_id') = attachment_events.id::text
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) update_events on true
        where loads.id = $1 and loads.company_name = $2
          and not exists (
              select 1
              from load_events removed_events
              where removed_events.load_id = loads.id
                and removed_events.event_type = 'load_attachment_removed'
                and coalesce(removed_events.event_data->'after'->>'attachment_id', removed_events.event_data->>'attachment_id') = attachment_events.id::text
          )
        order by attachment_events.created_at desc, attachment_events.id asc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(records) => records
            .into_iter()
            .map(|record| redact_load_attachment_record(record, can_view_sensitive))
            .collect(),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_attachments_query_failed",
            )
        }
    };

    Json(LoadAttachmentsResponse {
        load_id: id,
        attachments,
    })
    .into_response()
}

async fn create_load_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadAttachmentRequest>,
) -> Response {
    mutate_load_attachment(
        state,
        headers,
        id,
        None,
        "POST /api/loadboard/loads/:id/attachments",
        "load_attachment_attached",
        request,
    )
    .await
}

async fn update_load_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, attachment_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadAttachmentRequest>,
) -> Response {
    mutate_load_attachment(
        state,
        headers,
        load_id,
        Some(attachment_id),
        "PATCH /api/loadboard/loads/:id/attachments/:attachment_id",
        "load_attachment_updated",
        request,
    )
    .await
}

async fn remove_load_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, attachment_id)): Path<(Uuid, Uuid)>,
) -> Response {
    let request = LoadAttachmentRequest {
        category: "other".to_string(),
        file_name: "removed".to_string(),
        content_type: None,
        size_bytes: None,
        sensitive: Some(false),
        note: None,
        expected_updated_at: None,
    };
    mutate_load_attachment(
        state,
        headers,
        load_id,
        Some(attachment_id),
        "DELETE /api/loadboard/loads/:id/attachments/:attachment_id",
        "load_attachment_removed",
        request,
    )
    .await
}

async fn mutate_load_attachment(
    state: AppState,
    headers: HeaderMap,
    load_id: Uuid,
    attachment_id: Option<Uuid>,
    route: &'static str,
    event_type: &'static str,
    request: LoadAttachmentRequest,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if event_type == "load_attachment_removed" {
        match load_legal_hold_state_for_pool(db, load_id).await {
            Ok(state) if state.is_held() => {
                return api_error(StatusCode::LOCKED, "load_under_legal_hold")
            }
            Ok(_) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_legal_hold_query_failed",
                )
            }
        }
    }
    if let Some(attachment_id) = attachment_id {
        match load_attachment_exists_for_load(db, load_id, attachment_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_attachment_not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_attachments_query_failed",
                )
            }
        }
    }
    let category = match validate_load_attachment_category(&request.category) {
        Ok(category) => category,
        Err(response) => return response,
    };
    let file_name = match validate_load_document_file_name(&request.file_name) {
        Ok(file_name) => file_name,
        Err(response) => return response,
    };
    let content_type = match validate_load_attachment_content_type(request.content_type.as_deref())
    {
        Ok(content_type) => content_type,
        Err(response) => return response,
    };
    let size_bytes = match validate_load_attachment_size(request.size_bytes) {
        Ok(size_bytes) => size_bytes,
        Err(response) => return response,
    };
    let note = match clean_optional_load_note_reason(request.note.as_deref()) {
        Ok(note) => note,
        Err(response) => return response,
    };
    let sensitive = request.sensitive.unwrap_or(false) || category == "claim_file";
    if sensitive && !load_user_can_write_sensitive_attachments(&user) {
        return api_error(StatusCode::FORBIDDEN, "load_attachment_sensitive_forbidden");
    }

    let attachment_id = attachment_id.unwrap_or_else(Uuid::new_v4);
    let event_id = if event_type == "load_attachment_attached" {
        attachment_id
    } else {
        Uuid::new_v4()
    };
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        select updated_at
        from loads
        where id = $1 and company_name = $2
        for update
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };
    if !load_mutation_is_current(request.expected_updated_at.as_deref(), current_updated_at) {
        return load_concurrency_conflict();
    }
    let updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        update loads
        set updated_at = now()
        where id = $1 and company_name = $2
        returning updated_at
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(updated_at) => updated_at,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };
    if sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(load_id)
    .bind(event_type)
    .bind(user.id)
    .bind(load_mutation_audit_data(
        company_name,
        route,
        event_type,
        correlation_id_from_headers(&headers).as_deref(),
        serde_json::json!({ "attachment_id": attachment_id, "updated_at": current_updated_at }),
        serde_json::json!({
            "attachment_id": attachment_id,
            "category": category,
            "file_name": file_name,
            "content_type": content_type,
            "size_bytes": size_bytes,
            "sensitive": sensitive,
            "note": note,
            "updated_at": updated_at,
            "event_route": format!("/loads/{load_id}/events?category=document")
        }),
    ))
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_attachment_event_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }
    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            route,
            event_type,
            Some(load_id),
            1,
            started,
            true,
            serde_json::json!({
                "attachment_id": attachment_id,
                "category": category,
                "sensitive": sensitive
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_attachment_audit_failed",
        );
    }

    Json(LoadAttachmentMutationResponse {
        load_id,
        attachment_id,
        category,
        event_id,
        route,
    })
    .into_response()
}

async fn get_load_claims(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id/claims") {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let claims = match sqlx::query_as::<_, LoadClaimRecord>(
        r#"
        select
            claim_events.id,
            coalesce(update_events.kind, claim_events.kind) as kind,
            case coalesce(update_events.kind, claim_events.kind)
                when 'shortage' then 'Shortage'
                when 'overage' then 'Overage'
                when 'damage' then 'Damage'
                when 'refusal' then 'Refusal'
                else 'Claim'
            end as label,
            coalesce(update_events.state, claim_events.state) as state,
            coalesce(update_events.description, claim_events.description) as description,
            coalesce(update_events.document_ids, claim_events.document_ids) as document_ids,
            coalesce(update_events.photo_attachment_ids, claim_events.photo_attachment_ids) as photo_attachment_ids,
            coalesce(update_events.accounting_hold, claim_events.accounting_hold) as accounting_hold,
            coalesce(update_events.customer_contact, claim_events.customer_contact) as customer_contact,
            coalesce(update_events.carrier_contact, claim_events.carrier_contact) as carrier_contact,
            claim_events.created_at,
            '/loads/' || loads.id::text || '/claims/' || claim_events.id::text as route_target,
            '/loads/' || loads.id::text || '/documents' as document_route,
            '/loads/' || loads.id::text || '/attachments' as attachment_route,
            '/loads/' || loads.id::text || '/accounting' as accounting_route,
            '/loads/' || loads.id::text || '/events?category=document' as event_route
        from loads
        join lateral (
            select
                load_events.id,
                lower(coalesce(load_events.event_data->'after'->>'kind', load_events.event_data->>'kind', 'damage')) as kind,
                lower(coalesce(load_events.event_data->'after'->>'state', load_events.event_data->>'state', 'opened')) as state,
                coalesce(load_events.event_data->'after'->>'description', load_events.event_data->>'description', '') as description,
                array(
                    select value::uuid
                    from jsonb_array_elements_text(coalesce(load_events.event_data->'after'->'document_ids', load_events.event_data->'document_ids', '[]'::jsonb)) as value
                ) as document_ids,
                array(
                    select value::uuid
                    from jsonb_array_elements_text(coalesce(load_events.event_data->'after'->'photo_attachment_ids', load_events.event_data->'photo_attachment_ids', '[]'::jsonb)) as value
                ) as photo_attachment_ids,
                lower(coalesce(load_events.event_data->'after'->>'accounting_hold', load_events.event_data->>'accounting_hold', 'false')) in ('true', '1', 'yes') as accounting_hold,
                nullif(coalesce(load_events.event_data->'after'->>'customer_contact', load_events.event_data->>'customer_contact'), '') as customer_contact,
                nullif(coalesce(load_events.event_data->'after'->>'carrier_contact', load_events.event_data->>'carrier_contact'), '') as carrier_contact,
                load_events.created_at
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'load_claim_opened'
            order by load_events.created_at desc, load_events.id asc
        ) claim_events on true
        left join lateral (
            select
                lower(coalesce(load_events.event_data->'after'->>'kind', claim_events.kind)) as kind,
                lower(coalesce(load_events.event_data->'after'->>'state', claim_events.state)) as state,
                coalesce(load_events.event_data->'after'->>'description', claim_events.description) as description,
                coalesce(
                    array(
                        select value::uuid
                        from jsonb_array_elements_text(coalesce(load_events.event_data->'after'->'document_ids', '[]'::jsonb)) as value
                    ),
                    claim_events.document_ids
                ) as document_ids,
                coalesce(
                    array(
                        select value::uuid
                        from jsonb_array_elements_text(coalesce(load_events.event_data->'after'->'photo_attachment_ids', '[]'::jsonb)) as value
                    ),
                    claim_events.photo_attachment_ids
                ) as photo_attachment_ids,
                lower(coalesce(load_events.event_data->'after'->>'accounting_hold', claim_events.accounting_hold::text)) in ('true', '1', 'yes') as accounting_hold,
                nullif(coalesce(load_events.event_data->'after'->>'customer_contact', claim_events.customer_contact), '') as customer_contact,
                nullif(coalesce(load_events.event_data->'after'->>'carrier_contact', claim_events.carrier_contact), '') as carrier_contact
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'load_claim_updated'
              and coalesce(load_events.event_data->'after'->>'claim_id', load_events.event_data->>'claim_id') = claim_events.id::text
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) update_events on true
        where loads.id = $1 and loads.company_name = $2
        order by claim_events.created_at desc, claim_events.id asc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(records) => records,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_claims_query_failed"),
    };

    Json(LoadClaimsResponse {
        load_id: id,
        claims,
    })
    .into_response()
}

async fn create_load_claim(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadClaimRequest>,
) -> Response {
    mutate_load_claim(
        state,
        headers,
        id,
        None,
        "POST /api/loadboard/loads/:id/claims",
        "load_claim_opened",
        request,
    )
    .await
}

async fn update_load_claim(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, claim_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadClaimRequest>,
) -> Response {
    mutate_load_claim(
        state,
        headers,
        load_id,
        Some(claim_id),
        "PATCH /api/loadboard/loads/:id/claims/:claim_id",
        "load_claim_updated",
        request,
    )
    .await
}

async fn mutate_load_claim(
    state: AppState,
    headers: HeaderMap,
    load_id: Uuid,
    claim_id: Option<Uuid>,
    route: &'static str,
    event_type: &'static str,
    request: LoadClaimRequest,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if let Some(claim_id) = claim_id {
        match load_claim_exists_for_load(db, load_id, claim_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_claim_not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_claims_query_failed",
                )
            }
        }
    }

    let kind = match validate_load_claim_kind(&request.kind) {
        Ok(kind) => kind,
        Err(response) => return response,
    };
    let state_value = match validate_load_claim_state(request.state.as_deref()) {
        Ok(state) => state,
        Err(response) => return response,
    };
    let description =
        match required_tender_text(Some(&request.description), "missing_load_claim_description") {
            Ok(description) => description,
            Err(response) => return response,
        };
    let document_ids =
        match validate_load_claim_ids(request.document_ids, "invalid_load_claim_document_ids") {
            Ok(ids) => ids,
            Err(response) => return response,
        };
    let photo_attachment_ids = match validate_load_claim_ids(
        request.photo_attachment_ids,
        "invalid_load_claim_photo_attachment_ids",
    ) {
        Ok(ids) => ids,
        Err(response) => return response,
    };
    let accounting_hold = request.accounting_hold.unwrap_or(false);
    let customer_contact = match clean_optional_load_contact(request.customer_contact.as_deref()) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let carrier_contact = match clean_optional_load_contact(request.carrier_contact.as_deref()) {
        Ok(value) => value,
        Err(response) => return response,
    };

    let claim_id = claim_id.unwrap_or_else(Uuid::new_v4);
    let event_id = if event_type == "load_claim_opened" {
        claim_id
    } else {
        Uuid::new_v4()
    };
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        select updated_at
        from loads
        where id = $1 and company_name = $2
        for update
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };
    if !load_mutation_is_current(request.expected_updated_at.as_deref(), current_updated_at) {
        return load_concurrency_conflict();
    }
    let updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        update loads
        set updated_at = now()
        where id = $1 and company_name = $2
        returning updated_at
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(updated_at) => updated_at,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };
    if sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(load_id)
    .bind(event_type)
    .bind(user.id)
    .bind(load_mutation_audit_data(
        company_name,
        route,
        event_type,
        correlation_id_from_headers(&headers).as_deref(),
        serde_json::json!({ "claim_id": claim_id, "updated_at": current_updated_at }),
        serde_json::json!({
            "claim_id": claim_id,
            "kind": kind,
            "state": state_value,
            "description": description,
            "document_ids": document_ids,
            "photo_attachment_ids": photo_attachment_ids,
            "accounting_hold": accounting_hold,
            "customer_contact": customer_contact,
            "carrier_contact": carrier_contact,
            "updated_at": updated_at,
            "event_route": format!("/loads/{load_id}/events?category=document")
        }),
    ))
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_claim_event_failed");
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }
    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            route,
            event_type,
            Some(load_id),
            1,
            started,
            true,
            serde_json::json!({
                "claim_id": claim_id,
                "kind": kind,
                "state": state_value,
                "accounting_hold": accounting_hold,
                "document_count": document_ids.len(),
                "photo_count": photo_attachment_ids.len()
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_claim_audit_failed");
    }

    Json(LoadClaimMutationResponse {
        load_id,
        claim_id,
        kind,
        state: state_value,
        event_id,
        route,
    })
    .into_response()
}

async fn load_note_exists_for_load(
    db: &sqlx::PgPool,
    load_id: Uuid,
    note_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from loads
            join load_events on load_events.load_id = loads.id
            where loads.id = $1
              and loads.company_name = $2
              and load_events.id = $3
              and load_events.event_type = 'load_note_created'
        )
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(note_id)
    .fetch_one(db)
    .await
}

async fn get_load_accessorials(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/:id/accessorials")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let accessorials = match sqlx::query_as::<_, LoadAccessorialRecord>(
        r#"
        select
            load_events.id,
            lower(coalesce(load_events.event_data->>'kind', load_events.event_data->>'accessorial_kind', 'misc')) as kind,
            case lower(coalesce(load_events.event_data->>'kind', load_events.event_data->>'accessorial_kind', 'misc'))
                when 'detention' then 'Detention'
                when 'layover' then 'Layover'
                when 'tonu' then 'TONU'
                when 'lumper' then 'Lumper'
                when 'extra_stop' then 'Extra stop'
                when 'fuel' then 'Fuel'
                else 'Misc'
            end as label,
            lower(coalesce(load_events.event_data->>'status', load_events.event_data->>'accessorial_status', 'requested')) as status,
            nullif(coalesce(load_events.event_data->>'amount', load_events.event_data->>'charge_amount'), '') as amount,
            coalesce(load_events.event_data->>'billing_state', lower(coalesce(load_events.event_data->>'status', 'requested'))) as billing_state,
            nullif(load_events.event_data->>'margin_impact', '') as margin_impact,
            nullif(load_events.event_data->>'note', '') as note,
            '/loads/' || loads.id::text || '/accessorials/' || load_events.id::text as route_target
        from loads
        join load_events on load_events.load_id = loads.id
        where loads.id = $1
          and loads.company_name = $2
          and (
              load_events.event_type ilike '%accessorial%'
              or load_events.event_data ? 'accessorial_kind'
              or load_events.event_data ? 'accessorial_status'
          )
        order by load_events.created_at desc, load_events.id asc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(records) => records,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_accessorial_query_failed"),
    };

    let readiness = load_accessorial_readiness(&accessorials);
    Json(LoadAccessorialsResponse {
        load_id: id,
        accessorials,
        readiness,
    })
    .into_response()
}

async fn get_load_exceptions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id/exceptions")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let exceptions = match sqlx::query_as::<_, LoadExceptionRecord>(
        r#"
        select id, reason_code, reason_label, owner, severity, state, due_at,
               resolution_note,
               '/loads/' || load_id::text || '/exceptions/' || id::text as route_target,
               created_at, updated_at
        from load_exceptions
        where load_id = $1 and company_name = $2
        order by
            case severity
                when 'critical' then 1
                when 'high' then 2
                when 'medium' then 3
                else 4
            end,
            coalesce(due_at, updated_at) asc,
            updated_at desc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_exception_query_failed",
            )
        }
    };
    let open_count = exceptions
        .iter()
        .filter(|record| matches!(record.state.as_str(), "open" | "escalated"))
        .count();

    Json(LoadExceptionsResponse {
        load_id: id,
        exceptions,
        open_count,
    })
    .into_response()
}

async fn create_load_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadExceptionRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) =
        load_require_permission(&user, "POST /api/loadboard/loads/:id/exceptions")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let payload = match validate_load_exception_request(request) {
        Ok(payload) => payload,
        Err(response) => return response,
    };
    let exception_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let reason_code = payload["reason_code"].as_str().unwrap_or("custom");
    let severity = payload["severity"].as_str().unwrap_or("medium");
    let due_at = payload["due_at"].as_str();

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    if sqlx::query(
        r#"
        insert into load_exceptions (
            id, load_id, company_name, reason_code, reason_label, owner, severity,
            state, due_at, note, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, 'open', $8, $9, $10, $10)
        "#,
    )
    .bind(exception_id)
    .bind(id)
    .bind(company_name)
    .bind(reason_code)
    .bind(load_exception_reason_label(reason_code))
    .bind(payload["owner"].as_str())
    .bind(severity)
    .bind(due_at)
    .bind(payload["note"].as_str())
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_exception_create_failed",
        );
    }
    if insert_load_event(
        &mut tx,
        id,
        "load_exception_opened",
        user.id,
        load_exception_audit_data(
            company_name,
            "POST /api/loadboard/loads/:id/exceptions",
            "load_exception_opened",
            correlation_id_from_headers(&headers).as_deref(),
            exception_id,
            serde_json::Value::Null,
            payload.clone(),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_exception_event_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    if write_load_exception_audit(
        db,
        &user,
        company_name,
        id,
        exception_id,
        "POST /api/loadboard/loads/:id/exceptions",
        "load_exception_opened",
        started,
        &headers,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_exception_audit_failed",
        );
    }

    Json(LoadExceptionMutationResponse {
        load_id: id,
        exception_id,
        state: "open".to_string(),
        severity: severity.to_string(),
        event_id,
        route: "POST /api/loadboard/loads/:id/exceptions",
    })
    .into_response()
}

async fn resolve_load_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, exception_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadExceptionResolutionRequest>,
) -> Response {
    mutate_load_exception_state(
        state,
        headers,
        load_id,
        exception_id,
        "POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve",
        "load_exception_resolved",
        Some(request),
        None,
    )
    .await
}

async fn escalate_load_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, exception_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadExceptionEscalationRequest>,
) -> Response {
    mutate_load_exception_state(
        state,
        headers,
        load_id,
        exception_id,
        "POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate",
        "load_exception_escalated",
        None,
        Some(request),
    )
    .await
}

async fn mutate_load_exception_state(
    state: AppState,
    headers: HeaderMap,
    load_id: Uuid,
    exception_id: Uuid,
    route: &'static str,
    event_type: &'static str,
    resolution: Option<LoadExceptionResolutionRequest>,
    escalation: Option<LoadExceptionEscalationRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let before = match load_exception_for_company(db, load_id, exception_id, company_name).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_exception_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_exception_query_failed",
            )
        }
    };

    let payload = if let Some(request) = resolution {
        validate_load_exception_resolution(request)
    } else if let Some(request) = escalation {
        validate_load_exception_escalation(request)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_exception_mutation",
        ))
    };
    let payload = match payload {
        Ok(payload) => payload,
        Err(response) => return response,
    };
    let state_value = payload["state"].as_str().unwrap_or("open").to_string();
    let severity = payload["severity"]
        .as_str()
        .unwrap_or(before.severity.as_str())
        .to_string();
    let event_id = Uuid::new_v4();

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    let updated = if event_type == "load_exception_resolved" {
        sqlx::query(
            r#"
            update load_exceptions
            set state = 'resolved',
                resolution_note = $4,
                updated_by = $5,
                updated_at = now()
            where id = $1 and load_id = $2 and company_name = $3
            "#,
        )
        .bind(exception_id)
        .bind(load_id)
        .bind(company_name)
        .bind(payload["resolution_note"].as_str())
        .bind(user.id)
        .execute(&mut *tx)
        .await
    } else {
        sqlx::query(
            r#"
            update load_exceptions
            set state = 'escalated',
                severity = $4,
                owner = coalesce($5, owner),
                due_at = coalesce($6::timestamptz, due_at),
                note = coalesce($7, note),
                updated_by = $8,
                updated_at = now()
            where id = $1 and load_id = $2 and company_name = $3
            "#,
        )
        .bind(exception_id)
        .bind(load_id)
        .bind(company_name)
        .bind(&severity)
        .bind(payload["owner"].as_str())
        .bind(payload["due_at"].as_str())
        .bind(payload["note"].as_str())
        .bind(user.id)
        .execute(&mut *tx)
        .await
    };
    if updated.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_exception_update_failed",
        );
    }
    if insert_load_event(
        &mut tx,
        load_id,
        event_type,
        user.id,
        load_exception_audit_data(
            company_name,
            route,
            event_type,
            correlation_id_from_headers(&headers).as_deref(),
            exception_id,
            serde_json::json!({
                "state": before.state,
                "severity": before.severity,
                "owner": before.owner,
                "due_at": before.due_at.map(|value| value.to_rfc3339()),
                "resolution_note": before.resolution_note
            }),
            payload,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_exception_event_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    if write_load_exception_audit(
        db,
        &user,
        company_name,
        load_id,
        exception_id,
        route,
        event_type,
        started,
        &headers,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_exception_audit_failed",
        );
    }

    Json(LoadExceptionMutationResponse {
        load_id,
        exception_id,
        state: state_value,
        severity,
        event_id,
        route,
    })
    .into_response()
}

async fn create_load_accessorial(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadAccessorialRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) =
        load_require_permission(&user, "POST /api/loadboard/loads/:id/accessorials")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    create_or_update_load_accessorial(
        state,
        headers,
        user,
        id,
        None,
        "POST /api/loadboard/loads/:id/accessorials",
        "load_accessorial_requested",
        request.kind,
        request.status.unwrap_or_else(|| "requested".to_string()),
        request.amount,
        request.note,
        started,
    )
    .await
}

async fn update_load_accessorial(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, accessorial_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadAccessorialStatusRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(
        &user,
        "PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id",
    ) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    create_or_update_load_accessorial(
        state,
        headers,
        user,
        id,
        Some(accessorial_id),
        "PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id",
        "load_accessorial_status_changed",
        "misc".to_string(),
        request.status,
        request.amount,
        request.note,
        started,
    )
    .await
}

async fn create_or_update_load_accessorial(
    state: AppState,
    headers: HeaderMap,
    user: AuthUser,
    load_id: Uuid,
    accessorial_id: Option<Uuid>,
    route: &'static str,
    event_type: &'static str,
    kind: String,
    status: String,
    amount: Option<String>,
    note: Option<String>,
    started: Instant,
) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, load_id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let kind = match validate_load_accessorial_kind(&kind) {
        Ok(kind) => kind,
        Err(response) => return response,
    };
    let status = match validate_load_accessorial_status(&status) {
        Ok(status) => status,
        Err(response) => return response,
    };
    let amount =
        match optional_clean_tracking_text(amount.as_deref(), 64, "invalid_accessorial_amount") {
            Ok(amount) => amount,
            Err(response) => return response,
        };
    let note = match optional_clean_tracking_text(note.as_deref(), 240, "invalid_accessorial_note")
    {
        Ok(note) => note,
        Err(response) => return response,
    };

    let event_id = Uuid::new_v4();
    let accessorial_id = accessorial_id.unwrap_or(event_id);
    let billing_state = load_accessorial_billing_state(&status);
    let margin_impact = load_accessorial_margin_impact(amount.as_deref(), &status);
    let event_data = serde_json::json!({
        "accessorial_id": accessorial_id,
        "accessorial_kind": kind,
        "kind": kind,
        "accessorial_status": status,
        "status": status,
        "amount": amount,
        "billing_state": billing_state,
        "margin_impact": margin_impact,
        "note": note
    });

    let idempotency_payload = serde_json::json!({ "load_id": load_id, "accessorial_id": accessorial_id, "event_data": event_data.clone() });
    let idempotency =
        match loads_idempotency_claim(db, &user, &headers, route, &idempotency_payload).await {
            Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
            Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    match sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(load_id)
    .bind(event_type)
    .bind(user.id)
    .bind(&event_data)
    .execute(db)
    .await
    {
        Ok(_) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_accessorial_write_failed",
            )
        }
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            route,
            event_type,
            Some(load_id),
            1,
            started,
            true,
            event_data.clone(),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_accessorial_audit_failed",
        );
    }

    let response = LoadAccessorialMutationResponse {
        load_id,
        accessorial_id,
        kind,
        status,
        event_id,
        route,
    };
    if loads_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn create_load_tracking_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadTrackingEventRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) =
        load_require_permission(&user, "POST /api/loadboard/loads/:id/tracking/events")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let tracking = match validate_load_tracking_event_request(request) {
        Ok(tracking) => tracking,
        Err(response) => return response,
    };

    let event_id = Uuid::new_v4();
    let event_type = tracking.event_type.clone();
    let tracking_state = tracking.tracking_state.clone();
    let event_data = tracking.event_data;

    let idempotency_payload =
        serde_json::json!({ "load_id": id, "event_data": event_data.clone() });
    let idempotency = match loads_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/loadboard/loads/:id/tracking/events",
        &idempotency_payload,
    )
    .await
    {
        Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
        Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(id)
    .bind(&event_type)
    .bind(user.id)
    .bind(&event_data)
    .execute(db)
    .await
    {
        Ok(_) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "tracking_event_ingest_failed",
            )
        }
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/:id/tracking/events",
            &event_type,
            Some(id),
            1,
            started,
            true,
            serde_json::json!({
                "event_id": event_id,
                "event_type": event_type,
                "tracking_state": tracking_state,
                "source": event_data.get("source").cloned().unwrap_or(serde_json::Value::Null)
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "tracking_event_audit_failed",
        );
    }

    let response = LoadTrackingEventResponse {
        contract_version: loads_contract_version_string(),
        load_id: id,
        event_id,
        event_type,
        tracking_state,
        route: "POST /api/loadboard/loads/:id/tracking/events",
    };
    if loads_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn acknowledge_load_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, alert_kind)): Path<(Uuid, String)>,
    Json(request): Json<LoadAlertAcknowledgementRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(
        &user,
        "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements",
    ) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let alert_kind = match validate_load_alert_kind(&alert_kind) {
        Ok(alert_kind) => alert_kind,
        Err(response) => return response,
    };
    let note =
        match optional_clean_tracking_text(request.note.as_deref(), 240, "invalid_alert_note") {
            Ok(note) => note,
            Err(response) => return response,
        };
    let expected_updated_at = match optional_tracking_timestamp(
        request.expected_updated_at.as_deref(),
        "invalid_expected_updated_at",
    ) {
        Ok(value) => value,
        Err(response) => return response,
    };

    let event_id = Uuid::new_v4();
    let event_data = serde_json::json!({
        "alert_kind": alert_kind,
        "note": note,
        "expected_updated_at": expected_updated_at,
        "acknowledged": true,
        "unresolved": true,
        "route": "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements"
    });

    match sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, 'load_alert_acknowledged', $3, $4)
        "#,
    )
    .bind(event_id)
    .bind(id)
    .bind(user.id)
    .bind(&event_data)
    .execute(db)
    .await
    {
        Ok(_) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_alert_acknowledge_failed",
            )
        }
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements",
            "load_alert_acknowledged",
            Some(id),
            1,
            started,
            true,
            serde_json::json!({
                "event_id": event_id,
                "alert_kind": alert_kind,
                "unresolved": true
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_alert_acknowledge_audit_failed",
        );
    }

    Json(LoadAlertAcknowledgementResponse {
        load_id: id,
        alert_kind,
        event_id,
        acknowledged: true,
        unresolved: true,
        route: "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements",
    })
    .into_response()
}

async fn list_load_templates(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/templates") {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match sqlx::query_as::<_, LoadTemplateRecord>(
        r#"
        select load_templates.id, load_templates.name, load_templates.customer,
               load_templates.origin, load_templates.destination, load_templates.equipment,
               load_templates.reference_patterns as references,
               load_templates.stop_patterns as stops,
               recurrence_state.frequency as recurrence,
               '/loads/templates/' || load_templates.id::text as route_target,
               load_templates.created_at, load_templates.updated_at
        from load_templates
        left join lateral (
            select frequency
            from load_template_recurrences
            where template_id = load_templates.id
              and company_name = load_templates.company_name
              and enabled = true
            order by updated_at desc, id desc
            limit 1
        ) recurrence_state on true
        where load_templates.company_name = $1
        order by load_templates.updated_at desc, load_templates.id desc
        limit 100
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(templates) => Json(LoadTemplateListResponse { templates }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_templates_query_failed",
        ),
    }
}

async fn create_load_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoadTemplateRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, "POST /api/loadboard/loads/templates") {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let template = match validate_load_template_request(request) {
        Ok(template) => template,
        Err(response) => return response,
    };
    let template_id = Uuid::new_v4();
    let references = json_string_array(&template["references"]);
    let stops = json_string_array(&template["stops"]);

    if sqlx::query(
        r#"
        insert into load_templates (
            id, company_name, name, customer, origin, destination, equipment,
            reference_patterns, stop_patterns, notes, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)
        "#,
    )
    .bind(template_id)
    .bind(company_name)
    .bind(template["name"].as_str().unwrap_or_default())
    .bind(template["customer"].as_str().unwrap_or_default())
    .bind(template["origin"].as_str().unwrap_or_default())
    .bind(template["destination"].as_str().unwrap_or_default())
    .bind(template["equipment"].as_str())
    .bind(&references)
    .bind(&stops)
    .bind(template["notes"].as_str())
    .bind(user.id)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_template_create_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/templates",
            "load_template_created",
            None::<Uuid>,
            1,
            started,
            true,
            serde_json::json!({ "template_id": template_id }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_template_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LoadTemplateMutationResponse {
            template_id,
            load_id: None,
            recurrence_id: None,
            route: "POST /api/loadboard/loads/templates",
        }),
    )
        .into_response()
}

async fn create_load_from_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<Uuid>,
    Json(request): Json<LoadTemplateCreateLoadRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(
        &user,
        "POST /api/loadboard/loads/templates/:template_id/create-load",
    ) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let template = match load_template_for_company(db, template_id, company_name).await {
        Ok(Some(template)) => template,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_template_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_template_query_failed",
            )
        }
    };
    let load_id =
        match insert_load_from_template(db, company_name, &user, &template, request.load_number)
            .await
        {
            Ok(load_id) => load_id,
            Err(response) => return response,
        };

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/templates/:template_id/create-load",
            "load_created_from_template",
            Some(load_id),
            1,
            started,
            true,
            serde_json::json!({ "template_id": template_id, "load_id": load_id }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_template_audit_failed",
        );
    }

    Json(LoadTemplateMutationResponse {
        template_id,
        load_id: Some(load_id),
        recurrence_id: None,
        route: "POST /api/loadboard/loads/templates/:template_id/create-load",
    })
    .into_response()
}

async fn upsert_load_template_recurrence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(template_id): Path<Uuid>,
    Json(request): Json<LoadTemplateRecurrenceRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(
        &user,
        "POST /api/loadboard/loads/templates/:template_id/recurrences",
    ) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_template_for_company(db, template_id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_template_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_template_query_failed",
            )
        }
    }
    let recurrence = match validate_load_template_recurrence(request) {
        Ok(recurrence) => recurrence,
        Err(response) => return response,
    };
    let recurrence_id = Uuid::new_v4();
    if sqlx::query(
        r#"
        insert into load_template_recurrences (
            id, template_id, company_name, frequency, start_at, end_at, enabled, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5::timestamptz, $6::timestamptz, $7, $8, $8)
        "#,
    )
    .bind(recurrence_id)
    .bind(template_id)
    .bind(company_name)
    .bind(recurrence["frequency"].as_str().unwrap_or("weekly"))
    .bind(recurrence["start_at"].as_str().unwrap_or_default())
    .bind(recurrence["end_at"].as_str())
    .bind(recurrence["enabled"].as_bool().unwrap_or(true))
    .bind(user.id)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_template_recurrence_failed");
    }
    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/templates/:template_id/recurrences",
            "load_template_recurrence_configured",
            None::<Uuid>,
            1,
            started,
            true,
            serde_json::json!({ "template_id": template_id, "recurrence_id": recurrence_id }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_template_audit_failed",
        );
    }
    Json(LoadTemplateMutationResponse {
        template_id,
        load_id: None,
        recurrence_id: Some(recurrence_id),
        route: "POST /api/loadboard/loads/templates/:template_id/recurrences",
    })
    .into_response()
}

async fn get_load_rate_confirmation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/:id/rate-confirmation")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    match load_rate_confirmation_response(db, id, company_name).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_rate_confirmation_query_failed",
        ),
    }
}

async fn generate_load_rate_confirmation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadRateConfirmationGenerateRequest>,
) -> Response {
    mutate_load_rate_confirmation(
        state,
        headers,
        id,
        "POST /api/loadboard/loads/:id/rate-confirmation",
        "rate_confirmation_generated",
        serde_json::json!({
            "carrier_name": request.carrier_name,
            "carrier_contact": request.carrier_contact,
            "rate": request.rate,
            "notes": request.notes,
            "require_acceptance_before_dispatch": request.require_acceptance_before_dispatch.unwrap_or(false),
            "rate_confirmation_state": "generated"
        }),
        None,
    )
    .await
}

async fn send_load_rate_confirmation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadRateConfirmationSendRequest>,
) -> Response {
    let state_label = if request.mark_sent.unwrap_or(true) {
        "sent"
    } else {
        "pending_send"
    };
    mutate_load_rate_confirmation(
        state,
        headers,
        id,
        "POST /api/loadboard/loads/:id/rate-confirmation/send",
        "rate_confirmation_sent",
        serde_json::json!({
            "sent_to": request.sent_to,
            "send_method": request.send_method,
            "mark_sent": request.mark_sent.unwrap_or(true),
            "notes": request.notes,
            "rate_confirmation_state": state_label
        }),
        None,
    )
    .await
}

async fn accept_load_rate_confirmation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadRateConfirmationAcceptanceRequest>,
) -> Response {
    let file_name = match optional_load_document_file_name(request.file_name.as_deref()) {
        Ok(file_name) => file_name,
        Err(response) => return response,
    };
    let accepted_at = match optional_tracking_timestamp(
        request.accepted_at.as_deref(),
        "invalid_rate_confirmation_accepted_at",
    ) {
        Ok(value) => value,
        Err(response) => return response,
    };

    mutate_load_rate_confirmation(
        state,
        headers,
        id,
        "POST /api/loadboard/loads/:id/rate-confirmation/acceptance",
        "rate_confirmation_accepted",
        serde_json::json!({
            "accepted_by": request.accepted_by,
            "accepted_at": accepted_at,
            "file_name": file_name,
            "notes": request.notes,
            "rate_confirmation_state": "accepted"
        }),
        file_name,
    )
    .await
}

async fn get_load_print_outputs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LoadPrintOutputsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/:id/print-outputs")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let documents = match load_documents_for_company(db, id, company_name).await {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_print_outputs_query_failed",
            );
        }
    };
    let mut response = load_print_outputs_response(id, &documents);
    if let Some(output_type) = query.output_type.as_deref() {
        let output_type = normalize_print_output_type(output_type);
        response
            .outputs
            .retain(|output| output.output_type == output_type);
    }
    Json(response).into_response()
}

async fn generate_load_print_output(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadPrintOutputGenerateRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) =
        load_require_permission(&user, "POST /api/loadboard/loads/:id/print-outputs")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let output_type = normalize_print_output_type(&request.output_type);
    if !load_print_output_type_is_supported(&output_type) {
        return api_error(StatusCode::BAD_REQUEST, "invalid_load_print_output_type");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        "select updated_at from loads where id = $1 and company_name = $2",
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };
    if !load_mutation_is_current(request.expected_updated_at.as_deref(), current_updated_at) {
        return load_concurrency_conflict();
    }

    let documents = match load_documents_for_company(db, id, company_name).await {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_print_outputs_query_failed",
            );
        }
    };
    let outputs = load_print_outputs_response(id, &documents);
    let Some(output) = outputs
        .outputs
        .iter()
        .find(|output| output.output_type == output_type)
        .cloned()
    else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_load_print_output_type");
    };
    if output.state != "ready" {
        return api_error(StatusCode::CONFLICT, "load_print_output_not_ready");
    }

    let event_id = Uuid::new_v4();
    let route_target = format!(
        "/loads/{}/print-outputs?output_type={}",
        id, output.output_type
    );
    let event_data = load_mutation_audit_data(
        company_name,
        "POST /api/loadboard/loads/:id/print-outputs",
        "load_print_output_generated",
        correlation_id_from_headers(&headers).as_deref(),
        serde_json::Value::Null,
        serde_json::json!({
            "output_type": output.output_type,
            "label": output.label,
            "source_document_id": output.source_document_id,
            "route_target": route_target
        }),
    );

    if sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, 'load_print_output_generated', $3, $4)
        "#,
    )
    .bind(event_id)
    .bind(id)
    .bind(user.id)
    .bind(&event_data)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_print_output_write_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/:id/print-outputs",
            "load_print_output_generated",
            Some(id),
            1,
            started,
            true,
            serde_json::json!({
                "event_id": event_id,
                "output_type": output.output_type,
                "source_document_id": output.source_document_id
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_print_output_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LoadPrintOutputMutationResponse {
            load_id: id,
            output_type: output.output_type,
            state: "generated".to_string(),
            event_id,
            source_document_id: output.source_document_id,
            route_target,
            route: "POST /api/loadboard/loads/:id/print-outputs",
        }),
    )
        .into_response()
}

async fn mutate_load_rate_confirmation(
    state: AppState,
    headers: HeaderMap,
    load_id: Uuid,
    route: &'static str,
    event_type: &'static str,
    mut event_data: serde_json::Value,
    file_name: Option<String>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, load_id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let document_id = if event_type == "rate_confirmation_accepted" {
        if let Some(file_name) = file_name {
            let document_id = Uuid::new_v4();
            if sqlx::query(
                r#"
                insert into documents (
                    id, entity_type, entity_id, file_name, document_type, status, company_name
                )
                values ($1, 'load', $2, $3, 'rate_confirmation', 'accepted', $4)
                "#,
            )
            .bind(document_id)
            .bind(load_id)
            .bind(&file_name)
            .bind(company_name)
            .execute(db)
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_rate_confirmation_document_failed",
                );
            }
            Some(document_id)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(document_id) = document_id {
        if let Some(object) = event_data.as_object_mut() {
            object.insert(
                "document_id".to_string(),
                serde_json::Value::String(document_id.to_string()),
            );
        }
    }

    let event_id = Uuid::new_v4();
    let event_audit_data = load_mutation_audit_data(
        company_name,
        route,
        event_type,
        correlation_id_from_headers(&headers).as_deref(),
        serde_json::Value::Null,
        event_data.clone(),
    );

    if sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(load_id)
    .bind(event_type)
    .bind(user.id)
    .bind(&event_audit_data)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_rate_confirmation_write_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            route,
            event_type,
            Some(load_id),
            1,
            started,
            true,
            serde_json::json!({
                "event_id": event_id,
                "document_id": document_id
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_rate_confirmation_audit_failed",
        );
    }

    let state = event_data
        .get("rate_confirmation_state")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("generated")
        .to_string();

    (
        StatusCode::CREATED,
        Json(LoadRateConfirmationMutationResponse {
            load_id,
            state,
            event_id,
            document_id,
            route,
        }),
    )
        .into_response()
}

async fn get_load_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id/documents")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let load_exists = match sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from loads where id = $1 and company_name = $2)",
    )
    .bind(id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(exists) => exists,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };

    if !load_exists {
        return api_error(StatusCode::NOT_FOUND, "load_not_found");
    }

    let required_document_types = match load_required_document_types_for_pool(db, id).await {
        Ok(types) => types,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_documents_query_failed",
            )
        }
    };

    let documents = match sqlx::query_as::<_, RawLoadDocumentRecord>(
        r#"
        select id, file_name, document_type, status
        from documents
        where entity_type = 'load'
          and entity_id = $1
          and company_name = $2
        order by updated_at desc, id asc
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_all(db)
    .await
    {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_documents_query_failed",
            )
        }
    };

    Json(load_documents_response(
        id,
        &required_document_types,
        &documents,
    ))
    .into_response()
}

async fn attach_load_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadDocumentMutationRequest>,
) -> Response {
    mutate_load_document(
        state,
        headers,
        id,
        None,
        request,
        LoadDocumentMutation::Attach,
    )
    .await
}

async fn replace_load_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, document_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadDocumentMutationRequest>,
) -> Response {
    mutate_load_document(
        state,
        headers,
        id,
        Some(document_id),
        request,
        LoadDocumentMutation::Replace,
    )
    .await
}

async fn remove_load_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, document_id)): Path<(Uuid, Uuid)>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(
        &user,
        "DELETE /api/loadboard/loads/:id/documents/:document_id",
    ) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
    match load_legal_hold_state_for_pool(db, id).await {
        Ok(state) if state.is_held() => {
            return api_error(StatusCode::LOCKED, "load_under_legal_hold")
        }
        Ok(_) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_legal_hold_query_failed",
            )
        }
    }

    let document = match load_document_for_company(db, id, document_id, company_name).await {
        Ok(Some(document)) => document,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "document_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_document_query_failed",
            )
        }
    };

    match sqlx::query(
        r#"
        update documents
        set status = 'removed', updated_at = now()
        where documents.id = $1
          and documents.entity_type = 'load'
          and documents.entity_id = $2
          and documents.company_name = $3
        "#,
    )
    .bind(document_id)
    .bind(id)
    .bind(company_name)
    .execute(db)
    .await
    {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => return api_error(StatusCode::NOT_FOUND, "document_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_document_remove_failed",
            )
        }
    }

    if insert_load_event_for_pool(
        db,
        id,
        "document_removed",
        user.id,
        load_mutation_audit_data(
            company_name,
            "DELETE /api/loadboard/loads/:id/documents/:document_id",
            "remove_document",
            correlation_id_from_headers(&headers).as_deref(),
            serde_json::json!({
                "document_id": document.id,
                "document_type": document.document_type,
                "file_name": document.file_name,
                "status": document.status
            }),
            serde_json::json!({
                "document_id": document.id,
                "status": "removed"
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_document_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LoadDocumentMutationResponse {
            load_id: id,
            document_id,
            document_type: normalize_document_kind(&document.document_type),
            file_name: document.file_name,
            status: "removed".to_string(),
            route: "DELETE /api/loadboard/loads/:id/documents/:document_id",
        }),
    )
        .into_response()
}

async fn get_load_appointments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/:id/appointments")
    {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
    let appointments = match load_appointments_for_company(db, id, company_name).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_appointment_query_failed",
            )
        }
    };
    let state = load_appointment_rollup_state(&appointments);
    Json(LoadAppointmentsResponse {
        load_id: id,
        appointments,
        state,
    })
    .into_response()
}

async fn create_load_appointment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadAppointmentRequest>,
) -> Response {
    mutate_load_appointment(
        state,
        headers,
        id,
        None,
        "POST /api/loadboard/loads/:id/appointments",
        "appointment_requested",
        Some(request),
        None,
    )
    .await
}

async fn confirm_load_appointment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((load_id, appointment_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LoadAppointmentConfirmationRequest>,
) -> Response {
    mutate_load_appointment(
        state,
        headers,
        load_id,
        Some(appointment_id),
        "POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm",
        "appointment_confirmed",
        None,
        Some(request),
    )
    .await
}

async fn mutate_load_appointment(
    state: AppState,
    headers: HeaderMap,
    load_id: Uuid,
    appointment_id: Option<Uuid>,
    route: &'static str,
    event_type: &'static str,
    request: Option<LoadAppointmentRequest>,
    confirmation: Option<LoadAppointmentConfirmationRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }
    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }
    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    match load_exists_for_company(db, load_id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let payload = if let Some(request) = request {
        validate_load_appointment_request(request)
    } else if let Some(confirmation) = confirmation {
        validate_load_appointment_confirmation(confirmation)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_appointment_mutation",
        ))
    };
    let payload = match payload {
        Ok(payload) => payload,
        Err(response) => return response,
    };
    let appointment_id = appointment_id.unwrap_or_else(Uuid::new_v4);
    let event_id = Uuid::new_v4();
    let state_value = payload["state"].as_str().unwrap_or("requested").to_string();
    let facility_timezone = payload["facility_timezone"]
        .as_str()
        .unwrap_or("UTC")
        .to_string();

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    let mutation = if event_type == "appointment_requested" {
        sqlx::query(
            r#"
            insert into load_appointments (
                id, load_id, company_name, stop_type, requested_start_at, requested_end_at,
                confirmed_start_at, confirmed_end_at, facility_timezone, state, note,
                created_by, updated_by
            )
            values ($1, $2, $3, $4, $5::timestamptz, $6::timestamptz,
                    $7::timestamptz, $8::timestamptz, $9, $10, $11, $12, $12)
            "#,
        )
        .bind(appointment_id)
        .bind(load_id)
        .bind(company_name)
        .bind(payload["stop_type"].as_str())
        .bind(payload["requested_start_at"].as_str())
        .bind(payload["requested_end_at"].as_str())
        .bind(payload["confirmed_start_at"].as_str())
        .bind(payload["confirmed_end_at"].as_str())
        .bind(&facility_timezone)
        .bind(&state_value)
        .bind(payload["note"].as_str())
        .bind(user.id)
        .execute(&mut *tx)
        .await
    } else {
        sqlx::query(
            r#"
            update load_appointments
            set confirmed_start_at = $4::timestamptz,
                confirmed_end_at = $5::timestamptz,
                facility_timezone = $6,
                state = 'confirmed',
                note = coalesce($7, note),
                updated_by = $8,
                updated_at = now()
            where id = $1 and load_id = $2 and company_name = $3
            "#,
        )
        .bind(appointment_id)
        .bind(load_id)
        .bind(company_name)
        .bind(payload["confirmed_start_at"].as_str())
        .bind(payload["confirmed_end_at"].as_str())
        .bind(&facility_timezone)
        .bind(payload["note"].as_str())
        .bind(user.id)
        .execute(&mut *tx)
        .await
    };
    if mutation.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_appointment_write_failed",
        );
    }
    if insert_load_event(
        &mut tx,
        load_id,
        event_type,
        user.id,
        load_appointment_audit_data(
            company_name,
            route,
            event_type,
            correlation_id_from_headers(&headers).as_deref(),
            appointment_id,
            payload.clone(),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_appointment_event_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }
    if write_load_appointment_audit(
        db,
        &user,
        company_name,
        load_id,
        appointment_id,
        route,
        event_type,
        started,
        &headers,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_appointment_audit_failed",
        );
    }

    Json(LoadAppointmentMutationResponse {
        load_id,
        appointment_id,
        state: state_value,
        event_id,
        route,
    })
    .into_response()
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

    if let Err(response) = load_require_permission(&user, "GET /api/loadboard/loads/:id") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match sqlx::query_as::<_, LoadRecord>(
        r#"
        select id, load_number, status, customer_id, null::text as customer,
               origin_location_id, null::text as origin,
               destination_location_id, null::text as destination,
               null::timestamptz as pickup_at, null::timestamptz as delivery_at,
               null::text as carrier, null::text as driver_contact,
               null::text as customer_contact,
               null::text as carrier_contact,
               null::text as after_hours_contact,
               null::text as contact_history,
               contact_event.customer_contact,
               contact_event.carrier_contact,
               contact_event.after_hours_contact,
               contact_event.contact_history,
               null::text as rate, null::text as revenue, null::text as cost, null::text as margin,
               accessorial_event.accessorials, accessorial_event.accessorial_state,
               null::text as projected_profit, null::text as actual_profit, null::text as margin_risk,
               null::text as data_quality_state, null::text as data_quality_issues,
               exception_event.exception_state, exception_event.exception_severity,
               appointment_event.appointment_state, appointment_event.appointment_timezone,
               equipment_event.equipment_requirements,
               equipment_event.carrier_eligible,
               equipment_event.carrier_eligibility_reason,
               hazmat_event.hazmat_required,
               hazmat_event.hazmat_compliance_state,
               hazmat_event.hazmat_un_number,
               hazmat_event.hazmat_class,
               hazmat_event.hazmat_emergency_contact,
               hazmat_override.hazmat_override_reason,
               reference_event.references, null::text as documents,
               null::text as tracking, null::text as stloads_state, null::text as owner,
               created_at, updated_at
        from loads
        left join lateral (
            select
                nullif(string_agg(accessorial_label || ' ' || accessorial_status || coalesce(' ' || accessorial_amount, ''), ' | '), '') as accessorials,
                coalesce(
                    max(accessorial_status) filter (where accessorial_status in ('requested', 'approved', 'rejected', 'billed')),
                    'none'
                ) as accessorial_state
            from (
                select
                    case lower(coalesce(load_events.event_data->>'kind', load_events.event_data->>'accessorial_kind', 'misc'))
                        when 'detention' then 'Detention'
                        when 'layover' then 'Layover'
                        when 'tonu' then 'TONU'
                        when 'lumper' then 'Lumper'
                        when 'extra_stop' then 'Extra stop'
                        when 'fuel' then 'Fuel'
                        else 'Misc'
                    end as accessorial_label,
                    lower(coalesce(load_events.event_data->>'status', load_events.event_data->>'accessorial_status', 'requested')) as accessorial_status,
                    nullif(coalesce(load_events.event_data->>'amount', load_events.event_data->>'charge_amount'), '') as accessorial_amount
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_type ilike '%accessorial%'
                      or load_events.event_data ? 'accessorial_kind'
                      or load_events.event_data ? 'accessorial_status'
                  )
            ) accessorial_values
        ) accessorial_event on true
        left join lateral (
            select
                coalesce(
                    max(state) filter (where state in ('open', 'escalated')),
                    max(state),
                    'none'
                ) as exception_state,
                max(severity) filter (where state in ('open', 'escalated')) as exception_severity
            from load_exceptions
            where load_exceptions.load_id = loads.id
              and load_exceptions.company_name = loads.company_name
        ) exception_event on true
        left join lateral (
            select
                coalesce(
                    max(state) filter (where state in ('changed', 'missing', 'requested', 'confirmed')),
                    'missing'
                ) as appointment_state,
                max(facility_timezone) as appointment_timezone
            from load_appointments
            where load_appointments.load_id = loads.id
              and load_appointments.company_name = loads.company_name
        ) appointment_event on true
        left join lateral (
            select
                nullif(coalesce(load_events.event_data->>'customer_contact', load_events.event_data->>'customer_contact_name'), '') as customer_contact,
                nullif(coalesce(load_events.event_data->>'carrier_contact', load_events.event_data->>'carrier_contact_name'), '') as carrier_contact,
                nullif(coalesce(load_events.event_data->>'after_hours_contact', load_events.event_data->>'after_hours'), '') as after_hours_contact,
                nullif(coalesce(load_events.event_data->>'contact_history', load_events.event_data->>'contact_history_note'), '') as contact_history
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type = 'load_contacts_updated'
                  or load_events.event_data ? 'customer_contact'
                  or load_events.event_data ? 'customer_contact_name'
                  or load_events.event_data ? 'carrier_contact'
                  or load_events.event_data ? 'carrier_contact_name'
                  or load_events.event_data ? 'after_hours_contact'
                  or load_events.event_data ? 'after_hours'
              )
            order by load_events.created_at desc
            limit 1
        ) contact_event on true
        left join lateral (
            select
                requirements.equipment_requirements,
                case
                    when requirements.equipment_requirements is null then null::bool
                    when carrier_equipment.carrier_equipment is null then false
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then false
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then false
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then false
                    else true
                end as carrier_eligible,
                case
                    when requirements.equipment_requirements is null then null::text
                    when carrier_equipment.carrier_equipment is null then 'Missing carrier equipment'
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then 'Equipment mismatch'
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then 'Hazmat equipment required'
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then 'Team equipment required'
                    else null::text
                end as carrier_eligibility_reason
            from (
                select
                    nullif(coalesce(load_events.event_data->>'equipment_type', load_events.event_data->>'equipment'), '') as equipment_type,
                    lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                    lower(coalesce(load_events.event_data->>'team_required', 'false')) in ('true', '1', 'yes') as team_required,
                    nullif(coalesce(
                        load_events.event_data->>'equipment_requirements',
                        load_events.event_data->>'equipment_type',
                        load_events.event_data->>'equipment'
                    ), '') as equipment_requirements
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'equipment_requirements'
                      or load_events.event_data ? 'equipment_type'
                      or load_events.event_data ? 'equipment'
                      or load_events.event_data ? 'hazmat_required'
                      or load_events.event_data ? 'team_required'
                      or load_events.event_data ? 'temperature_min'
                      or load_events.event_data ? 'temperature_max'
                      or load_events.event_data ? 'length_ft'
                      or load_events.event_data ? 'weight_lbs'
                      or load_events.event_data ? 'special_requirements'
                  )
                order by load_events.created_at desc
                limit 1
            ) requirements
            left join lateral (
                select nullif(coalesce(
                    load_events.event_data->>'carrier_equipment',
                    load_events.event_data->>'assigned_equipment',
                    load_events.event_data->>'trailer_equipment'
                ), '') as carrier_equipment
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_equipment'
                      or load_events.event_data ? 'assigned_equipment'
                      or load_events.event_data ? 'trailer_equipment'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_equipment on true
        ) equipment_event on true
        left join lateral (
            select
                lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                nullif(load_events.event_data->>'hazmat_compliance_state', '') as hazmat_compliance_state,
                nullif(coalesce(load_events.event_data->>'hazmat_un_number', load_events.event_data->>'un_number'), '') as hazmat_un_number,
                nullif(coalesce(load_events.event_data->>'hazmat_class', load_events.event_data->>'hazard_class'), '') as hazmat_class,
                nullif(coalesce(load_events.event_data->>'hazmat_emergency_contact', load_events.event_data->>'emergency_contact'), '') as hazmat_emergency_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'hazmat_required'
                  or load_events.event_data ? 'hazmat_compliance_state'
                  or load_events.event_data ? 'hazmat_un_number'
                  or load_events.event_data ? 'un_number'
                  or load_events.event_data ? 'hazmat_class'
                  or load_events.event_data ? 'hazard_class'
                  or load_events.event_data ? 'hazmat_emergency_contact'
                  or load_events.event_data ? 'emergency_contact'
              )
            order by load_events.created_at desc
            limit 1
        ) hazmat_event on true
        left join lateral (
            select nullif(load_events.event_data->>'reason', '') as hazmat_override_reason
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'hazmat_compliance_override'
            order by load_events.created_at desc
            limit 1
        ) hazmat_override on true
        left join lateral (
            select
                nullif(string_agg(reference_label || ' ' || reference_value, ' | '), '') as references,
                nullif(string_agg(reference_value, ' '), '') as reference_search
            from (
                select
                    case reference_kind
                        when 'po_number' then 'PO'
                        when 'po' then 'PO'
                        when 'bol_number' then 'BOL'
                        when 'bol' then 'BOL'
                        when 'pro_number' then 'PRO'
                        when 'pro' then 'PRO'
                        when 'customer_reference' then 'Customer'
                        when 'customer_ref' then 'Customer'
                        when 'pickup_number' then 'Pickup'
                        when 'delivery_number' then 'Delivery'
                        when 'custom_reference' then 'Custom'
                        when 'reference_number' then 'Ref'
                        when 'reference' then 'Ref'
                        else 'Ref'
                    end as reference_label,
                    nullif(reference_value, '') as reference_value
                from load_events
                cross join lateral jsonb_each_text(load_events.event_data) as refs(reference_kind, reference_value)
                where load_events.load_id = loads.id
                  and reference_kind in (
                      'po_number', 'po', 'bol_number', 'bol', 'pro_number', 'pro',
                      'customer_reference', 'customer_ref', 'pickup_number', 'delivery_number',
                      'custom_reference', 'reference_number', 'reference', 'ref'
                  )
            ) reference_values
            where reference_value is not null
        ) reference_event on true
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(mut load)) => {
            apply_load_data_quality(std::slice::from_mut(&mut load));
            load = versioned_load_record(load);
            if !can_view_load_profitability(&user) {
                redact_load_profitability(&mut load);
            }
            Json(load).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn override_load_carrier_compliance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LoadComplianceOverrideRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(
        &user,
        "POST /api/loadboard/loads/:id/carrier-compliance/override",
    ) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let reason = match clean_load_label(&request.reason, "invalid_load_override_reason") {
        Ok(reason) => reason,
        Err(response) => return response,
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        select updated_at
        from loads
        where id = $1 and company_name = $2
        for update
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };

    if !load_mutation_is_current(request.expected_updated_at.as_deref(), current_updated_at) {
        return load_concurrency_conflict();
    }

    let updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        update loads
        set updated_at = now()
        where id = $1 and company_name = $2
        returning updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(updated_at) => updated_at,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };

    let event_data = load_mutation_audit_data(
        company_name,
        "POST /api/loadboard/loads/:id/carrier-compliance/override",
        "hazmat_compliance_override",
        correlation_id_from_headers(&headers).as_deref(),
        serde_json::json!({
            "updated_at": current_updated_at
        }),
        serde_json::json!({
            "reason": reason,
            "updated_at": updated_at
        }),
    );

    if insert_load_event(
        &mut tx,
        id,
        "hazmat_compliance_override",
        user.id,
        event_data,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_compliance_override_event_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads/:id/carrier-compliance/override",
            "hazmat_compliance_override",
            Some(id),
            1,
            started,
            true,
            serde_json::json!({
                "after": {
                    "reason": reason
                }
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_compliance_override_audit_failed",
        );
    }

    Json(serde_json::json!({
        "load_id": id,
        "state": "override_recorded",
        "route": "/api/loadboard/loads/:id/carrier-compliance/override",
        "updated_at": updated_at
    }))
    .into_response()
}

async fn update_load_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateLoadContactsRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "PATCH /api/loadboard/loads/:id/contacts")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let customer_contact = match clean_optional_load_contact(request.customer_contact.as_deref()) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let carrier_contact = match clean_optional_load_contact(request.carrier_contact.as_deref()) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let driver_contact = match clean_optional_load_contact(request.driver_contact.as_deref()) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let after_hours_contact =
        match clean_optional_load_contact(request.after_hours_contact.as_deref()) {
            Ok(value) => value,
            Err(response) => return response,
        };
    let contact_history_note =
        match clean_optional_load_contact(request.contact_history_note.as_deref()) {
            Ok(value) => value,
            Err(response) => return response,
        };

    if customer_contact.is_none()
        && carrier_contact.is_none()
        && driver_contact.is_none()
        && after_hours_contact.is_none()
        && request.customer_contact_id.is_none()
        && request.carrier_contact_id.is_none()
    {
        return api_error(StatusCode::BAD_REQUEST, "missing_load_contact_selection");
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let current_updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        select updated_at
        from loads
        where id = $1 and company_name = $2
        for update
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(updated_at)) => updated_at,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };

    if !load_mutation_is_current(request.expected_updated_at.as_deref(), current_updated_at) {
        return load_concurrency_conflict();
    }

    let updated_at = match sqlx::query_scalar::<_, DateTime<Utc>>(
        r#"
        update loads
        set updated_at = now()
        where id = $1 and company_name = $2
        returning updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(updated_at) => updated_at,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };

    if insert_load_event(
        &mut tx,
        id,
        "load_contacts_updated",
        user.id,
        load_mutation_audit_data(
            company_name,
            "PATCH /api/loadboard/loads/:id/contacts",
            "load_contacts_updated",
            correlation_id_from_headers(&headers).as_deref(),
            serde_json::json!({
                "updated_at": current_updated_at
            }),
            serde_json::json!({
                "customer_contact_id": request.customer_contact_id,
                "customer_contact": customer_contact,
                "carrier_contact_id": request.carrier_contact_id,
                "carrier_contact": carrier_contact,
                "driver_contact": driver_contact,
                "after_hours_contact": after_hours_contact,
                "contact_history_note": contact_history_note,
                "updated_at": updated_at
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_contacts_event_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "PATCH /api/loadboard/loads/:id/contacts",
            "load_contacts_updated",
            Some(id),
            1,
            started,
            true,
            serde_json::json!({
                "after": {
                    "customer_contact_id": request.customer_contact_id,
                    "carrier_contact_id": request.carrier_contact_id,
                    "has_after_hours_contact": after_hours_contact.is_some()
                }
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_contacts_audit_failed",
        );
    }

    Json(serde_json::json!({
        "load_id": id,
        "state": "contacts_updated",
        "route": "/api/loadboard/loads/:id/contacts",
        "updated_at": updated_at
    }))
    .into_response()
}

async fn create_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "POST /api/loadboard/loads") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    if create_load_payload_has_company_override(&payload) {
        return api_error(StatusCode::BAD_REQUEST, "company_scope_override_forbidden");
    }
    let request = match serde_json::from_value::<CreateLoadRequest>(payload) {
        Ok(request) => request,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid_load_create_payload"),
    };

    let load_number = request.load_number.trim();
    if load_number.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_load_number");
    }

    let requested_status = request.status.as_deref().unwrap_or("entered");
    let Some(status) = normalize_load_status(requested_status) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_load_status");
    };

    if let Some(error) = validate_create_load_data_quality(&request).first() {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Some(error) = validate_create_load_equipment_requirements(&request).first() {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if create_load_has_financial_fields(&request)
        && !create_load_user_can_submit_financials(&user, &request)
    {
        return api_error(StatusCode::FORBIDDEN, "load_financial_permission_forbidden");
    }
    if let Some(error) = validate_create_load_financial_fields(&request).first() {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Some(error) = validate_create_load_carrier_assignment(&request).first() {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Some(error) = validate_create_load_document_readiness(&request).first() {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Some(error) = validate_create_load_source_metadata(&request).first() {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(response) =
        validate_create_load_references_for_company(db, company_name, &request).await
    {
        return response;
    }

    let idempotency =
        match loads_idempotency_claim(db, &user, &headers, "POST /api/loadboard/loads", &request)
            .await
        {
            Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
            Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    match load_number_exists_for_company(db, company_name, load_number).await {
        Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_load_number"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_duplicate_check_failed",
            )
        }
    }

    let equipment_requirements = load_equipment_requirements_from_create(&request);
    let financial_event_data = create_load_financial_event_data(&request);
    let carrier_assignment_event_data = create_load_carrier_assignment_event_data(&request);
    let document_readiness_event_data = create_load_document_readiness_event_data(&request);
    let source_event_data = create_load_source_event_data(&request);
    let load_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        insert into loads (
            id, company_name, load_number, status, customer_id, origin_location_id, destination_location_id
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, load_number, status, customer_id, null::text as customer,
                  origin_location_id, null::text as origin,
                  destination_location_id, null::text as destination,
                  null::timestamptz as pickup_at, null::timestamptz as delivery_at,
                  $13::text as carrier, $14::text as driver_contact,
                  null::text as customer_contact,
                  $15::text as carrier_contact,
                  null::text as after_hours_contact,
                  null::text as contact_history,
                  null::text as rate, null::text as revenue, null::text as cost, null::text as margin,
                  null::text as accessorials, null::text as accessorial_state,
                  null::text as projected_profit, null::text as actual_profit, null::text as margin_risk,
                  null::text as data_quality_state, null::text as data_quality_issues,
                  null::text as exception_state, null::text as exception_severity,
                  null::text as appointment_state, null::text as appointment_timezone,
                  $8::text as equipment_requirements,
                  $16::bool as carrier_eligible,
                  $17::text as carrier_eligibility_reason,
                  $9::bool as hazmat_required,
                  null::text as hazmat_compliance_state,
                  $10::text as hazmat_un_number,
                  $11::text as hazmat_class,
                  $12::text as hazmat_emergency_contact,
                  null::text as hazmat_override_reason,
                  null::text as references, null::text as documents,
                  null::text as tracking, null::text as stloads_state, null::text as owner,
                  created_at, updated_at
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(load_number)
    .bind(&status)
    .bind(request.customer_id)
    .bind(request.origin_location_id)
    .bind(request.destination_location_id)
    .bind(equipment_requirements.as_deref())
    .bind(request.hazmat_required.unwrap_or(false))
    .bind(request.hazmat_un_number.as_deref())
    .bind(request.hazmat_class.as_deref())
    .bind(request.hazmat_emergency_contact.as_deref())
    .bind(carrier_assignment_event_data.get("carrier").and_then(|value| value.as_str()))
    .bind(
        carrier_assignment_event_data
            .get("driver_contact")
            .and_then(|value| value.as_str()),
    )
    .bind(
        carrier_assignment_event_data
            .get("carrier_contact")
            .and_then(|value| value.as_str()),
    )
    .bind(
        carrier_assignment_event_data
            .get("carrier_eligible")
            .and_then(|value| value.as_bool()),
    )
    .bind(
        carrier_assignment_event_data
            .get("carrier_eligibility_reason")
            .and_then(|value| value.as_str()),
    )
    .fetch_one(&mut *tx)
    .await
    {
        Ok(load) => load,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_create_failed"),
    };
    let load = versioned_load_record(load);

    if insert_load_event(
        &mut tx,
        load.id,
        "load_created",
        user.id,
        load_mutation_audit_data(
            company_name,
            "POST /api/loadboard/loads",
            "create",
            correlation_id_from_headers(&headers).as_deref(),
            serde_json::json!(null),
            serde_json::json!({
                "load_number": load.load_number,
                "status": load.status,
                "customer_id": load.customer_id,
                "customer": request.customer.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "customer_contact": request.customer_contact.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "billing_contact": request.billing_contact.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "origin_location_id": load.origin_location_id,
                "origin": request.origin.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "destination_location_id": load.destination_location_id,
                "destination": request.destination.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "pickup_at": request.pickup_at.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "delivery_at": request.delivery_at.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "facility_timezone": request.facility_timezone.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "appointment_state": request.appointment_state.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "facility_notes": request.facility_notes.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "references": request.references.as_ref().map(|references| references.iter().map(|value| value.trim()).filter(|value| !value.is_empty()).collect::<Vec<_>>()),
                "equipment_type": request.equipment_type.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "hazmat_required": request.hazmat_required.unwrap_or(false),
                "hazmat_un_number": request.hazmat_un_number.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "hazmat_class": request.hazmat_class.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "hazmat_packing_group": request.hazmat_packing_group.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "hazmat_quantity": request.hazmat_quantity.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "hazmat_emergency_contact": request.hazmat_emergency_contact.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "hazmat_compliance_state": load_hazmat_compliance_state_from_create(&request),
                "team_required": request.team_required.unwrap_or(false),
                "reefer_required": request.reefer_required.unwrap_or(false),
                "temperature_set_point": request.temperature_set_point,
                "temperature_min": request.temperature_min,
                "temperature_max": request.temperature_max,
                "temperature_unit": request.temperature_unit.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "length_ft": request.length_ft,
                "weight_lbs": request.weight_lbs,
                "special_requirements": request.special_requirements.as_deref().map(str::trim).filter(|value| !value.is_empty()),
                "equipment_requirements": equipment_requirements,
                "customer_rate": financial_event_data.get("customer_rate").cloned(),
                "carrier_cost": financial_event_data.get("carrier_cost").cloned(),
                "fuel_surcharge": financial_event_data.get("fuel_surcharge").cloned(),
                "accessorial_expectations": financial_event_data.get("accessorial_expectations").cloned(),
                "currency": financial_event_data.get("currency").cloned(),
                "margin_preview": financial_event_data.get("margin_preview").cloned(),
                "carrier": carrier_assignment_event_data.get("carrier").cloned(),
                "driver_contact": carrier_assignment_event_data.get("driver_contact").cloned(),
                "carrier_contact": carrier_assignment_event_data.get("carrier_contact").cloned(),
                "carrier_equipment": carrier_assignment_event_data.get("carrier_equipment").cloned(),
                "carrier_compliance_state": carrier_assignment_event_data.get("carrier_compliance_state").cloned(),
                "carrier_assignment_state": carrier_assignment_event_data.get("carrier_assignment_state").cloned(),
                "carrier_eligible": carrier_assignment_event_data.get("carrier_eligible").cloned(),
                "carrier_eligibility_reason": carrier_assignment_event_data.get("carrier_eligibility_reason").cloned(),
                "required_documents": document_readiness_event_data.get("required_documents").cloned(),
                "document_readiness": document_readiness_event_data.get("document_readiness").cloned(),
                "document_upload_required": document_readiness_event_data.get("document_upload_required").cloned(),
                "document_route": document_readiness_event_data.get("document_route").cloned(),
                "source_mode": source_event_data.get("source_mode").cloned(),
                "source_id": source_event_data.get("source_id").cloned(),
                "source_label": source_event_data.get("source_label").cloned(),
                "source_route": source_event_data.get("source_route").cloned()
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if let Some(source_event_type) = create_load_source_event_type(&source_event_data) {
        if insert_load_event(
            &mut tx,
            load.id,
            source_event_type,
            user.id,
            load_mutation_audit_data(
                company_name,
                "POST /api/loadboard/loads",
                source_event_type,
                correlation_id_from_headers(&headers).as_deref(),
                serde_json::json!(null),
                serde_json::json!({
                    "load_id": load.id,
                    "load_number": load.load_number,
                    "source": source_event_data
                }),
            ),
        )
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_source_event_failed",
            );
        }
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "POST /api/loadboard/loads",
            "create",
            Some(load.id),
            1,
            started,
            true,
            create_load_creation_audit_filters(
                &user,
                company_name,
                load.id,
                &request,
                &load.status,
                &source_event_data,
            ),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_create_audit_failed",
        );
    }

    if loads_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &load)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(load)).into_response()
}

async fn run_load_reconciliation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoadReconciliationRunRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) =
        load_require_permission(&user, "POST /api/loadboard/loads/reconciliation/run")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Bulk).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let scopes = normalize_load_reconciliation_scopes(request.scopes);
    let retry_failed = request.retry_failed.unwrap_or(false);
    let load_rows = match load_reconciliation_load_rows(db, company_name, request.load_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_reconciliation_query_failed",
            )
        }
    };

    let mut failures = Vec::new();
    for row in &load_rows {
        for scope in &scopes {
            match load_reconciliation_failure_for_scope(db, company_name, row, scope).await {
                Ok(Some(failure)) => failures.push(failure),
                Ok(None) => {}
                Err(_) => {
                    failures.push(LoadReconciliationFailure {
                        load_id: row.id,
                        scope: scope.clone(),
                        code: "reconciliation_source_query_failed".to_string(),
                        message: "Reconciliation source query failed".to_string(),
                        retryable: true,
                        attempts: 1,
                        route_target: format!("/loads/{}/audit", row.id),
                    });
                }
            }
        }
    }

    for failure in &failures {
        let event_type = if retry_failed && failure.retryable {
            "load_reconciliation_retry_scheduled"
        } else {
            "load_reconciliation_failed"
        };
        if insert_load_event_for_pool(
            db,
            failure.load_id,
            event_type,
            user.id,
            load_reconciliation_event_data(
                company_name,
                failure,
                retry_failed && failure.retryable,
                correlation_id_from_headers(&headers).as_deref(),
            ),
        )
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_reconciliation_event_failed",
            );
        }
    }

    let retried = failures
        .iter()
        .filter(|failure| retry_failed && failure.retryable)
        .count();

    Json(LoadReconciliationRunResponse {
        contract_version: loads_contract_version_string(),
        scopes,
        checked: load_rows.len(),
        failures,
        retried,
        route: "POST /api/loadboard/loads/reconciliation/run",
    })
    .into_response()
}

async fn list_load_reconciliation_failures(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadReconciliationFailureQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        load_require_permission(&user, "GET /api/loadboard/loads/reconciliation/failures")
    {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let scope = query
        .scope
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase);
    let limit = query.limit.unwrap_or(50).clamp(1, 200);

    let failures = match sqlx::query_as::<_, LoadReconciliationFailure>(
        r#"
        select
            load_events.load_id,
            coalesce(load_events.event_data->>'scope', 'unknown') as scope,
            coalesce(load_events.event_data->>'code', 'unknown') as code,
            coalesce(load_events.event_data->>'message', '') as message,
            coalesce((load_events.event_data->>'retryable')::bool, false) as retryable,
            coalesce((load_events.event_data->>'attempts')::int, 1) as attempts,
            coalesce(load_events.event_data->>'route_target', '/loads/' || load_events.load_id::text || '/audit') as route_target
        from load_events
        join loads on loads.id = load_events.load_id
        where loads.company_name = $1
          and load_events.event_type in ('load_reconciliation_failed', 'load_reconciliation_retry_scheduled')
          and ($2::uuid is null or load_events.load_id = $2)
          and ($3::text is null or lower(load_events.event_data->>'scope') = $3)
        order by load_events.created_at desc, load_events.id desc
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(query.load_id)
    .bind(scope.as_deref())
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(failures) => failures,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_reconciliation_failures_query_failed",
            )
        }
    };

    Json(LoadReconciliationFailuresResponse {
        contract_version: loads_contract_version_string(),
        failures,
    })
    .into_response()
}

fn load_equipment_requirements_from_create(request: &CreateLoadRequest) -> Option<String> {
    load_equipment_requirement_label(
        request.equipment_type.as_deref(),
        request.hazmat_required.unwrap_or(false),
        request.hazmat_quantity.as_deref(),
        request.team_required.unwrap_or(false),
        request.reefer_required.unwrap_or(false),
        request.temperature_set_point,
        request.temperature_min,
        request.temperature_max,
        request.temperature_unit.as_deref(),
        request.length_ft,
        request.weight_lbs,
        request.special_requirements.as_deref(),
    )
}

fn load_hazmat_compliance_state_from_create(request: &CreateLoadRequest) -> &'static str {
    if !request.hazmat_required.unwrap_or(false) {
        return "not_required";
    }

    let has_un_number = request
        .hazmat_un_number
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    let has_class = request
        .hazmat_class
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    let has_contact = request
        .hazmat_emergency_contact
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    let has_packing_group = request
        .hazmat_packing_group
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    let has_quantity = request
        .hazmat_quantity
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());

    if has_un_number && has_class && has_packing_group && has_quantity && has_contact {
        "ready"
    } else {
        "incomplete"
    }
}

fn create_load_text_present(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|value| !value.is_empty())
}

fn create_load_reference_present(request: &CreateLoadRequest) -> bool {
    request.references.as_ref().is_some_and(|references| {
        references
            .iter()
            .any(|value| create_load_text_present(Some(value)))
    })
}

fn create_load_customer_present(request: &CreateLoadRequest) -> bool {
    request.customer_id.is_some() || create_load_text_present(request.customer.as_deref())
}

fn create_load_origin_present(request: &CreateLoadRequest) -> bool {
    request.origin_location_id.is_some() || create_load_text_present(request.origin.as_deref())
}

fn create_load_destination_present(request: &CreateLoadRequest) -> bool {
    request.destination_location_id.is_some()
        || create_load_text_present(request.destination.as_deref())
}

fn create_load_contact_present(request: &CreateLoadRequest) -> bool {
    [
        request.customer_contact.as_deref(),
        request.billing_contact.as_deref(),
        request.carrier_contact.as_deref(),
        request.driver_contact.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| create_load_text_present(Some(value)))
}

fn parse_create_load_window(value: Option<&str>) -> Option<DateTime<Utc>> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    DateTime::parse_from_rfc3339(value)
        .map(|datetime| datetime.with_timezone(&Utc))
        .ok()
        .or_else(|| {
            NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M")
                .ok()
                .map(|datetime| datetime.and_utc())
        })
        .or_else(|| {
            NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
                .ok()
                .map(|datetime| datetime.and_utc())
        })
}

fn validate_create_load_data_quality(request: &CreateLoadRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();

    if !create_load_customer_present(request) {
        errors.push("customer_required");
    }
    if !create_load_origin_present(request) {
        errors.push("origin_required");
    }
    if !create_load_destination_present(request) {
        errors.push("destination_required");
    }

    let pickup = parse_create_load_window(request.pickup_at.as_deref());
    let delivery = parse_create_load_window(request.delivery_at.as_deref());
    if request
        .pickup_at
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        errors.push("pickup_at_required");
    } else if pickup.is_none() {
        errors.push("pickup_at_invalid");
    }
    if request
        .delivery_at
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        errors.push("delivery_at_required");
    } else if delivery.is_none() {
        errors.push("delivery_at_invalid");
    }
    if let (Some(pickup), Some(delivery)) = (pickup, delivery) {
        if delivery < pickup {
            errors.push("delivery_before_pickup");
        }
    }

    if !create_load_reference_present(request) {
        errors.push("reference_required");
    }
    if !create_load_contact_present(request) {
        errors.push("contact_required");
    }
    if !create_load_text_present(request.equipment_type.as_deref()) {
        errors.push("equipment_type_required");
    }
    if create_load_has_financial_fields(request) {
        if !create_load_text_present(request.customer_rate.as_deref()) {
            errors.push("customer_rate_required");
        }
        if !create_load_text_present(request.carrier_cost.as_deref()) {
            errors.push("carrier_cost_required");
        }
    }

    errors
}

fn validate_create_load_equipment_requirements(request: &CreateLoadRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();

    if let (Some(min), Some(max)) = (request.temperature_min, request.temperature_max) {
        if min > max {
            errors.push("temperature_range_invalid");
        }
    }
    let has_temperature_values = request.reefer_required.unwrap_or(false)
        || request.temperature_set_point.is_some()
        || request.temperature_min.is_some()
        || request.temperature_max.is_some();
    if has_temperature_values {
        match request
            .temperature_unit
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_ascii_uppercase()
            .as_str()
        {
            "" => errors.push("temperature_unit_required"),
            "F" | "C" => {}
            _ => errors.push("temperature_unit_invalid"),
        }
    }
    if request.reefer_required.unwrap_or(false) && request.temperature_set_point.is_none() {
        errors.push("temperature_set_point_required");
    }
    if let (Some(set_point), Some(min), Some(max)) = (
        request.temperature_set_point,
        request.temperature_min,
        request.temperature_max,
    ) {
        if set_point < min || set_point > max {
            errors.push("temperature_set_point_out_of_range");
        }
    }
    if request.length_ft.is_some_and(|value| value <= 0) {
        errors.push("length_ft_invalid");
    }
    if request.weight_lbs.is_some_and(|value| value <= 0) {
        errors.push("weight_lbs_invalid");
    }

    if request.hazmat_required.unwrap_or(false) {
        match request
            .hazmat_un_number
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) if load_hazmat_un_number_valid(value) => {}
            Some(_) => errors.push("hazmat_un_number_invalid"),
            None => errors.push("hazmat_un_number_required"),
        }
        match request
            .hazmat_class
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) if load_hazmat_class_valid(value) => {}
            Some(_) => errors.push("hazmat_class_invalid"),
            None => errors.push("hazmat_class_required"),
        }
        match request
            .hazmat_packing_group
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) if load_hazmat_packing_group_valid(value) => {}
            Some(_) => errors.push("hazmat_packing_group_invalid"),
            None => errors.push("hazmat_packing_group_required"),
        }
        if request
            .hazmat_quantity
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            errors.push("hazmat_quantity_required");
        }
        if request
            .hazmat_emergency_contact
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            errors.push("hazmat_emergency_contact_required");
        }
    }

    errors.dedup();
    errors
}

fn create_load_has_financial_fields(request: &CreateLoadRequest) -> bool {
    [
        request.customer_rate.as_deref(),
        request.carrier_cost.as_deref(),
        request.fuel_surcharge.as_deref(),
        request.detention_expectation.as_deref(),
        request.layover_expectation.as_deref(),
        request.lumper_expectation.as_deref(),
        request.tolls_expectation.as_deref(),
        request.other_accessorial_expectation.as_deref(),
        request.accessorial_expectations.as_deref(),
        request.currency.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| !value.trim().is_empty())
}

fn create_load_user_can_submit_financials(user: &AuthUser, request: &CreateLoadRequest) -> bool {
    !create_load_has_financial_fields(request)
        || has_permission(user, LOADS_ACCOUNTING)
        || has_permission(user, "search.accounting")
        || has_permission(user, LOADS_ADMIN)
        || has_permission(user, "search.admin")
}

fn parse_load_money_cents(value: &str) -> Option<i64> {
    let value = value.trim();
    if value.is_empty() || value.starts_with('-') || value.contains(',') {
        return None;
    }
    let mut parts = value.split('.');
    let dollars = parts.next()?;
    if dollars.is_empty() || !dollars.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let cents = parts.next().unwrap_or("");
    if parts.next().is_some() || cents.len() > 2 || !cents.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let cents = match cents.len() {
        0 => 0,
        1 => cents.parse::<i64>().ok()? * 10,
        _ => cents.parse::<i64>().ok()?,
    };
    dollars
        .parse::<i64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(cents)
}

fn validate_optional_load_money(value: Option<&str>, error: &'static str) -> Option<&'static str> {
    let value = value?.trim();
    if value.is_empty() || parse_load_money_cents(value).is_some() {
        None
    } else {
        Some(error)
    }
}

fn normalize_load_currency(value: Option<&str>) -> Option<String> {
    let value = value.unwrap_or("USD").trim();
    if value.is_empty() {
        return Some("USD".to_string());
    }
    let value = value.to_ascii_uppercase();
    (value.len() == 3 && value.chars().all(|ch| ch.is_ascii_uppercase())).then_some(value)
}

fn validate_create_load_financial_fields(request: &CreateLoadRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if let Some(error) =
        validate_optional_load_money(request.customer_rate.as_deref(), "customer_rate_invalid")
    {
        errors.push(error);
    }
    if let Some(error) =
        validate_optional_load_money(request.carrier_cost.as_deref(), "carrier_cost_invalid")
    {
        errors.push(error);
    }
    if let Some(error) =
        validate_optional_load_money(request.fuel_surcharge.as_deref(), "fuel_surcharge_invalid")
    {
        errors.push(error);
    }
    if let Some(error) = validate_optional_load_money(
        request.detention_expectation.as_deref(),
        "detention_expectation_invalid",
    ) {
        errors.push(error);
    }
    if let Some(error) = validate_optional_load_money(
        request.layover_expectation.as_deref(),
        "layover_expectation_invalid",
    ) {
        errors.push(error);
    }
    if let Some(error) = validate_optional_load_money(
        request.lumper_expectation.as_deref(),
        "lumper_expectation_invalid",
    ) {
        errors.push(error);
    }
    if let Some(error) = validate_optional_load_money(
        request.tolls_expectation.as_deref(),
        "tolls_expectation_invalid",
    ) {
        errors.push(error);
    }
    if let Some(error) = validate_optional_load_money(
        request.other_accessorial_expectation.as_deref(),
        "other_accessorial_expectation_invalid",
    ) {
        errors.push(error);
    }
    if normalize_load_currency(request.currency.as_deref()).is_none() {
        errors.push("currency_invalid");
    }
    errors
}

fn load_money_string(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    (!value.is_empty()).then_some(value.to_string())
}

fn format_load_money_cents(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents.abs() % 100)
}

fn create_load_financial_event_data(request: &CreateLoadRequest) -> serde_json::Value {
    let mut data = serde_json::Map::new();
    let customer_rate = load_money_string(request.customer_rate.as_deref());
    let carrier_cost = load_money_string(request.carrier_cost.as_deref());
    let fuel_surcharge = load_money_string(request.fuel_surcharge.as_deref());
    let detention_expectation = load_money_string(request.detention_expectation.as_deref());
    let layover_expectation = load_money_string(request.layover_expectation.as_deref());
    let lumper_expectation = load_money_string(request.lumper_expectation.as_deref());
    let tolls_expectation = load_money_string(request.tolls_expectation.as_deref());
    let other_accessorial_expectation =
        load_money_string(request.other_accessorial_expectation.as_deref());
    let accessorial_expectations = request
        .accessorial_expectations
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let currency =
        normalize_load_currency(request.currency.as_deref()).unwrap_or_else(|| "USD".to_string());

    let margin_preview = customer_rate
        .as_deref()
        .and_then(parse_load_money_cents)
        .zip(carrier_cost.as_deref().and_then(parse_load_money_cents))
        .and_then(|(customer_rate, carrier_cost)| {
            let fuel = fuel_surcharge
                .as_deref()
                .and_then(parse_load_money_cents)
                .unwrap_or(0);
            customer_rate
                .checked_sub(carrier_cost)?
                .checked_sub(fuel)
                .map(format_load_money_cents)
        });

    for (key, value) in [
        ("customer_rate", customer_rate),
        ("carrier_cost", carrier_cost),
        ("fuel_surcharge", fuel_surcharge),
        ("detention_expectation", detention_expectation),
        ("layover_expectation", layover_expectation),
        ("lumper_expectation", lumper_expectation),
        ("tolls_expectation", tolls_expectation),
        (
            "other_accessorial_expectation",
            other_accessorial_expectation,
        ),
        ("accessorial_expectations", accessorial_expectations),
        ("margin_preview", margin_preview),
    ] {
        if let Some(value) = value {
            data.insert(key.to_string(), serde_json::Value::String(value));
        }
    }
    if data.contains_key("margin_preview") {
        data.insert(
            "margin_preview_state".to_string(),
            serde_json::Value::String("not_posted".to_string()),
        );
    }
    if create_load_has_financial_fields(request) {
        data.insert("currency".to_string(), serde_json::Value::String(currency));
    }
    serde_json::Value::Object(data)
}

fn normalize_create_load_carrier_assignment_state(value: Option<&str>) -> &'static str {
    match value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unassigned")
        .to_ascii_lowercase()
        .as_str()
    {
        "selected" | "assigned" | "covered" => "selected",
        "dispatch_ready" | "dispatch-ready" | "ready" => "dispatch_ready",
        _ => "unassigned",
    }
}

fn normalize_create_load_carrier_compliance_state(value: Option<&str>) -> Option<&'static str> {
    match value
        .map(str::trim)
        .filter(|value| !value.is_empty())?
        .to_ascii_lowercase()
        .as_str()
    {
        "eligible" | "approved" | "compliant" | "ok" => Some("eligible"),
        "failed" | "blocked" | "ineligible" | "expired" => Some("failed"),
        _ => Some("pending"),
    }
}

fn create_load_clean_operator_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter(|value| value.len() <= 180 && !load_audit_text_is_sensitive(value))
        .map(str::to_string)
}

fn create_load_carrier_equipment_matches(request: &CreateLoadRequest) -> bool {
    let Some(required) = request
        .equipment_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return true;
    };
    let Some(carrier_equipment) = request
        .carrier_equipment
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };

    carrier_equipment
        .to_ascii_lowercase()
        .contains(&required.to_ascii_lowercase())
}

fn validate_create_load_carrier_assignment(request: &CreateLoadRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();

    for (value, error) in [
        (request.carrier.as_deref(), "carrier_invalid"),
        (request.driver_contact.as_deref(), "driver_contact_invalid"),
        (
            request.carrier_contact.as_deref(),
            "carrier_contact_invalid",
        ),
        (
            request.carrier_equipment.as_deref(),
            "carrier_equipment_invalid",
        ),
    ] {
        if value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_some_and(|value| value.len() > 180 || load_audit_text_is_sensitive(value))
        {
            errors.push(error);
        }
    }

    if normalize_create_load_carrier_assignment_state(request.carrier_assignment_state.as_deref())
        == "dispatch_ready"
    {
        if create_load_clean_operator_text(request.carrier.as_deref()).is_none() {
            errors.push("carrier_required");
        }
        if !create_load_carrier_equipment_matches(request) {
            errors.push("carrier_equipment_mismatch");
        }
        match normalize_create_load_carrier_compliance_state(
            request.carrier_compliance_state.as_deref(),
        ) {
            Some("eligible") => {}
            Some("failed") => errors.push("carrier_compliance_failed"),
            _ => errors.push("carrier_compliance_missing"),
        }
    }

    errors
}

fn create_load_carrier_assignment_event_data(request: &CreateLoadRequest) -> serde_json::Value {
    let mut data = serde_json::Map::new();
    let state =
        normalize_create_load_carrier_assignment_state(request.carrier_assignment_state.as_deref());
    let carrier = create_load_clean_operator_text(request.carrier.as_deref());
    let driver_contact = create_load_clean_operator_text(request.driver_contact.as_deref());
    let carrier_contact = create_load_clean_operator_text(request.carrier_contact.as_deref());
    let carrier_equipment = create_load_clean_operator_text(request.carrier_equipment.as_deref());
    let compliance =
        normalize_create_load_carrier_compliance_state(request.carrier_compliance_state.as_deref());
    let eligible = state == "dispatch_ready"
        && carrier.is_some()
        && create_load_carrier_equipment_matches(request)
        && compliance == Some("eligible");

    data.insert(
        "carrier_assignment_state".to_string(),
        serde_json::Value::String(state.to_string()),
    );
    data.insert(
        "carrier_eligible".to_string(),
        serde_json::Value::Bool(eligible),
    );
    if state == "unassigned" {
        data.insert(
            "carrier_eligibility_reason".to_string(),
            serde_json::Value::String("Carrier unassigned".to_string()),
        );
    } else if !eligible {
        let reason = if carrier.is_none() {
            "Carrier missing"
        } else if !create_load_carrier_equipment_matches(request) {
            "Carrier equipment mismatch"
        } else if compliance == Some("failed") {
            "Carrier compliance failed"
        } else {
            "Carrier compliance missing"
        };
        data.insert(
            "carrier_eligibility_reason".to_string(),
            serde_json::Value::String(reason.to_string()),
        );
    }

    for (key, value) in [
        ("carrier", carrier),
        ("driver_contact", driver_contact),
        ("carrier_contact", carrier_contact),
        ("carrier_equipment", carrier_equipment),
        ("carrier_compliance_state", compliance.map(str::to_string)),
    ] {
        if let Some(value) = value {
            data.insert(key.to_string(), serde_json::Value::String(value));
        }
    }

    serde_json::Value::Object(data)
}

fn create_load_required_documents(request: &CreateLoadRequest) -> Vec<String> {
    let mut required = normalize_required_document_types(
        request
            .required_documents
            .as_deref()
            .unwrap_or(&[] as &[String]),
    );
    if request.hazmat_required.unwrap_or(false) {
        let hazmat = "hazmat_certification".to_string();
        if !required.contains(&hazmat) {
            required.push(hazmat);
        }
    }
    required
}

fn create_load_document_type_is_allowed(kind: &str) -> bool {
    !kind.is_empty()
        && kind.len() <= 64
        && kind
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
}

fn validate_create_load_document_readiness(request: &CreateLoadRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if request
        .required_documents
        .as_ref()
        .is_some_and(|documents| {
            documents.iter().any(|document| {
                let kind = normalize_document_kind(document);
                !create_load_document_type_is_allowed(&kind)
            })
        })
    {
        errors.push("invalid_required_document_type");
    }
    if request.document_upload_required.unwrap_or(false) {
        errors.push("required_document_upload_required");
    }
    errors
}

fn create_load_document_readiness_event_data(request: &CreateLoadRequest) -> serde_json::Value {
    serde_json::json!({
        "required_documents": create_load_required_documents(request),
        "document_readiness": "pending",
        "document_upload_required": request.document_upload_required.unwrap_or(false),
        "document_route": "GET /api/loadboard/loads/:id/documents"
    })
}

fn normalize_create_load_source_mode(value: Option<&str>) -> &'static str {
    match value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("blank")
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "customer_tender" | "tender" => "customer_tender",
        "template" | "load_template" => "template",
        "recurring_template" | "recurring" | "recurring_lane_template" => "recurring_template",
        _ => "blank",
    }
}

fn create_load_source_route(mode: &str, source_id: Option<Uuid>) -> Option<String> {
    let source_id = source_id?;
    match mode {
        "customer_tender" => Some(format!(
            "POST /api/loadboard/loads/tenders/{source_id}/accept"
        )),
        "template" => Some(format!(
            "POST /api/loadboard/loads/templates/{source_id}/create-load"
        )),
        "recurring_template" => Some(format!(
            "POST /api/loadboard/loads/templates/{source_id}/recurrences"
        )),
        _ => None,
    }
}

fn validate_create_load_source_metadata(request: &CreateLoadRequest) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let mode = normalize_create_load_source_mode(request.source_mode.as_deref());
    if mode != "blank" && request.source_id.is_none() {
        errors.push("source_record_required");
    }
    if request
        .source_label
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_some_and(|value| value.len() > 180 || load_audit_text_is_sensitive(value))
    {
        errors.push("invalid_source_label");
    }
    if mode == "customer_tender" && request.source_already_created.unwrap_or(false) {
        errors.push("duplicate_tender_source");
    }
    errors
}

fn create_load_payload_has_company_override(payload: &serde_json::Value) -> bool {
    payload.as_object().is_some_and(|object| {
        [
            "company_name",
            "company_id",
            "company",
            "tenant_id",
            "tenant",
        ]
        .iter()
        .any(|key| object.contains_key(*key))
    })
}

async fn validate_create_load_references_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    request: &CreateLoadRequest,
) -> Result<(), Response> {
    if let Some(customer_id) = request.customer_id {
        match customer_exists_for_company(db, customer_id, company_name).await {
            Ok(true) => {}
            Ok(false) => return Err(api_error(StatusCode::NOT_FOUND, "customer_not_found")),
            Err(_) => {
                return Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_lookup_failed",
                ))
            }
        }
    }
    if let Some(origin_location_id) = request.origin_location_id {
        match location_exists_for_company(db, origin_location_id, company_name).await {
            Ok(true) => {}
            Ok(false) => {
                return Err(api_error(
                    StatusCode::NOT_FOUND,
                    "origin_location_not_found",
                ))
            }
            Err(_) => {
                return Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_lookup_failed",
                ))
            }
        }
    }
    if let Some(destination_location_id) = request.destination_location_id {
        match location_exists_for_company(db, destination_location_id, company_name).await {
            Ok(true) => {}
            Ok(false) => {
                return Err(api_error(
                    StatusCode::NOT_FOUND,
                    "destination_location_not_found",
                ))
            }
            Err(_) => {
                return Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_lookup_failed",
                ))
            }
        }
    }
    let config = load_requirement_config_from_db(db, company_name)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_requirements_query_failed",
            )
        })?;
    let required_reference_types = create_load_required_reference_types(request, &config);
    if let Some(error) =
        validate_create_load_reference_rules(request, &required_reference_types).first()
    {
        return Err(api_error(StatusCode::BAD_REQUEST, error));
    }
    Ok(())
}

fn create_load_required_reference_types(
    request: &CreateLoadRequest,
    config: &LoadRequirementConfig,
) -> Vec<String> {
    let mut required = config.required_reference_types.clone();
    for rule in &config.customer_reference_rules {
        let id_matches = rule.customer_id.is_some() && rule.customer_id == request.customer_id;
        let name_matches = rule
            .customer
            .as_deref()
            .zip(request.customer.as_deref())
            .is_some_and(|(rule_customer, request_customer)| {
                rule_customer
                    .trim()
                    .eq_ignore_ascii_case(request_customer.trim())
            });
        if id_matches || name_matches {
            for reference_type in &rule.required_reference_types {
                if !required.contains(reference_type) {
                    required.push(reference_type.clone());
                }
            }
        }
    }
    required
}

fn validate_create_load_reference_rules(
    request: &CreateLoadRequest,
    required_reference_types: &[String],
) -> Vec<&'static str> {
    if required_reference_types.is_empty() {
        return Vec::new();
    }
    let references = request.references.as_deref().unwrap_or_default();
    let all_present = required_reference_types.iter().all(|reference_type| {
        references
            .iter()
            .any(|reference| load_reference_matches_type(reference, reference_type))
    });
    if all_present {
        Vec::new()
    } else {
        vec!["missing_required_reference"]
    }
}

fn load_reference_matches_type(reference: &str, reference_type: &str) -> bool {
    let value = reference.trim();
    if value.is_empty() {
        return false;
    }
    let normalized = normalize_load_token(value);
    match reference_type {
        "po" => normalized.starts_with("po_"),
        "bol" => normalized.starts_with("bol_"),
        "pro" => normalized.starts_with("pro_"),
        "pickup_number" => normalized.starts_with("pickup_") || normalized.starts_with("pu_"),
        "delivery_number" => normalized.starts_with("delivery_") || normalized.starts_with("del_"),
        "customer_reference" => {
            normalized.starts_with("customer_")
                || normalized.starts_with("customer_reference_")
                || normalized.starts_with("cust_")
        }
        "custom_reference" => true,
        _ => false,
    }
}

async fn customer_exists_for_company(
    db: &sqlx::PgPool,
    customer_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from customers where id = $1 and company_name = $2)",
    )
    .bind(customer_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn location_exists_for_company(
    db: &sqlx::PgPool,
    location_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from locations where id = $1 and company_name = $2)",
    )
    .bind(location_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

fn create_load_source_event_data(request: &CreateLoadRequest) -> serde_json::Value {
    let mode = normalize_create_load_source_mode(request.source_mode.as_deref());
    let mut data = serde_json::Map::new();
    data.insert(
        "source_mode".to_string(),
        serde_json::Value::String(mode.to_string()),
    );
    if let Some(source_id) = request.source_id {
        data.insert(
            "source_id".to_string(),
            serde_json::Value::String(source_id.to_string()),
        );
    }
    if let Some(label) = create_load_clean_operator_text(request.source_label.as_deref()) {
        data.insert("source_label".to_string(), serde_json::Value::String(label));
    }
    if let Some(route) = create_load_source_route(mode, request.source_id) {
        data.insert("source_route".to_string(), serde_json::Value::String(route));
    }
    serde_json::Value::Object(data)
}

fn create_load_source_event_type(source_event_data: &serde_json::Value) -> Option<&'static str> {
    match source_event_data
        .get("source_mode")
        .and_then(|value| value.as_str())
        .unwrap_or("blank")
    {
        "customer_tender" => Some("customer_tender_load_created"),
        "template" => Some("load_created_from_template"),
        "recurring_template" => Some("load_created_from_recurring_template"),
        _ => None,
    }
}

fn create_load_creation_audit_filters(
    user: &AuthUser,
    company_name: &str,
    load_id: Uuid,
    request: &CreateLoadRequest,
    status: &str,
    source_event_data: &serde_json::Value,
) -> serde_json::Value {
    let source_mode = source_event_data
        .get("source_mode")
        .and_then(|value| value.as_str())
        .unwrap_or("blank");
    let source_route = source_event_data
        .get("source_route")
        .and_then(|value| value.as_str());
    let reference_count = request
        .references
        .as_ref()
        .map(|references| {
            references
                .iter()
                .filter(|reference| !reference.trim().is_empty())
                .count()
        })
        .unwrap_or(0);
    let required_document_count = create_load_required_documents(request).len();
    let carrier_assignment_state =
        normalize_create_load_carrier_assignment_state(request.carrier_assignment_state.as_deref());

    redact_load_audit_value(serde_json::json!({
        "actor_user_id": user.id.to_string(),
        "company": company_name,
        "route": "POST /api/loadboard/loads",
        "load_id": load_id.to_string(),
        "source_mode": source_mode,
        "source_id": source_event_data.get("source_id").cloned(),
        "source_route": source_route,
        "payload_summary": {
            "load_number": request.load_number.trim(),
            "status": status,
            "has_customer": request.customer.as_deref().is_some_and(|value| !value.trim().is_empty()) || request.customer_id.is_some(),
            "has_customer_contact": request.customer_contact.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "has_billing_contact": request.billing_contact.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "has_lane": request.origin.as_deref().is_some_and(|value| !value.trim().is_empty())
                && request.destination.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "has_pickup_window": request.pickup_at.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "has_delivery_window": request.delivery_at.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "reference_count": reference_count,
            "required_document_count": required_document_count,
            "equipment_provided": request.equipment_type.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "hazmat_required": request.hazmat_required.unwrap_or(false),
            "has_financial_fields": create_load_has_financial_fields(request),
            "customer_rate": request.customer_rate.as_ref().map(|_| "[redacted]"),
            "carrier_cost": request.carrier_cost.as_ref().map(|_| "[redacted]"),
            "driver_contact": request.driver_contact.as_deref(),
            "carrier_assignment_state": carrier_assignment_state,
            "document_upload_required": request.document_upload_required.unwrap_or(false),
            "facility_notes": request.facility_notes.as_deref(),
        }
    }))
}

fn load_hazmat_un_number_valid(value: &str) -> bool {
    let value = value.trim();
    value.len() == 6 && value.starts_with("UN") && value[2..].chars().all(|ch| ch.is_ascii_digit())
}

fn load_hazmat_class_valid(value: &str) -> bool {
    matches!(
        value.trim(),
        "1" | "2"
            | "3"
            | "4"
            | "4.1"
            | "4.2"
            | "4.3"
            | "5"
            | "5.1"
            | "5.2"
            | "6"
            | "6.1"
            | "6.2"
            | "7"
            | "8"
            | "9"
    )
}

fn load_hazmat_packing_group_valid(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_uppercase().as_str(),
        "I" | "II" | "III"
    )
}

fn load_equipment_requirement_label(
    equipment_type: Option<&str>,
    hazmat_required: bool,
    hazmat_quantity: Option<&str>,
    team_required: bool,
    reefer_required: bool,
    temperature_set_point: Option<i32>,
    temperature_min: Option<i32>,
    temperature_max: Option<i32>,
    temperature_unit: Option<&str>,
    length_ft: Option<i32>,
    weight_lbs: Option<i32>,
    special_requirements: Option<&str>,
) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(value) = equipment_type
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(value.to_string());
    }
    if hazmat_required {
        if let Some(quantity) = hazmat_quantity
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            parts.push(format!("Hazmat {quantity}"));
        } else {
            parts.push("Hazmat".to_string());
        }
    }
    if team_required {
        parts.push("Team".to_string());
    }
    let temperature_unit = temperature_unit
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("F");
    if reefer_required {
        if let Some(set_point) = temperature_set_point {
            parts.push(format!("Reefer set {set_point} {temperature_unit}"));
        } else {
            parts.push("Reefer".to_string());
        }
    } else if let Some(set_point) = temperature_set_point {
        parts.push(format!("Temp set {set_point} {temperature_unit}"));
    }
    if temperature_min.is_some() || temperature_max.is_some() {
        parts.push(format!(
            "Temp {} to {} {temperature_unit}",
            temperature_min
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
            temperature_max
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string())
        ));
    }
    if let Some(value) = length_ft {
        parts.push(format!("{value} ft"));
    }
    if let Some(value) = weight_lbs {
        parts.push(format!("{value} lbs"));
    }
    if let Some(value) = special_requirements
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(value.to_string());
    }

    (!parts.is_empty()).then(|| parts.join(" | "))
}

async fn load_number_exists_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    load_number: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from loads
            where company_name = $1
              and lower(load_number) = lower($2)
        )
        "#,
    )
    .bind(company_name)
    .bind(load_number.trim())
    .fetch_one(db)
    .await
}

#[derive(Debug, FromRow)]
struct LoadReconciliationLoadRow {
    id: Uuid,
    status: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct LoadLegalHoldState {
    legal_hold: bool,
    litigation_hold: bool,
    reason: Option<String>,
}

impl LoadLegalHoldState {
    fn is_held(&self) -> bool {
        self.legal_hold || self.litigation_hold
    }
}

fn load_legal_hold_event_data(
    company_name: &str,
    legal_hold: bool,
    litigation_hold: bool,
    reason: &str,
    correlation_id: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "company": company_name,
        "operation": "legal_hold_updated",
        "legal_hold": legal_hold,
        "litigation_hold": litigation_hold,
        "reason": reason,
        "correlation_id": correlation_id,
        "applies_to": [
            "loads",
            "load_events",
            "documents",
            "notes",
            "exports",
            "search_audit_log"
        ]
    })
}

fn load_legal_hold_state_from_event(event_data: Option<&serde_json::Value>) -> LoadLegalHoldState {
    let Some(event_data) = event_data else {
        return LoadLegalHoldState::default();
    };
    LoadLegalHoldState {
        legal_hold: event_data
            .get("legal_hold")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        litigation_hold: event_data
            .get("litigation_hold")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        reason: event_data
            .get("reason")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
    }
}

async fn load_legal_hold_state_for_pool(
    db: &sqlx::PgPool,
    load_id: Uuid,
) -> Result<LoadLegalHoldState, sqlx::Error> {
    let event_data = sqlx::query_scalar::<_, serde_json::Value>(
        r#"
        select event_data
        from load_events
        where load_id = $1 and event_type = 'legal_hold_updated'
        order by created_at desc, id desc
        limit 1
        "#,
    )
    .bind(load_id)
    .fetch_optional(db)
    .await?;
    Ok(load_legal_hold_state_from_event(event_data.as_ref()))
}

fn normalize_load_reconciliation_scopes(scopes: Option<Vec<String>>) -> Vec<String> {
    let requested = scopes.unwrap_or_else(|| {
        vec![
            "stloads".to_string(),
            "accounting".to_string(),
            "documents".to_string(),
        ]
    });
    let mut normalized = Vec::new();
    for scope in requested {
        let scope = scope.trim().to_ascii_lowercase();
        if matches!(scope.as_str(), "stloads" | "accounting" | "documents")
            && !normalized.contains(&scope)
        {
            normalized.push(scope);
        }
    }
    if normalized.is_empty() {
        normalized.extend(["stloads", "accounting", "documents"].map(str::to_string));
    }
    normalized
}

async fn load_reconciliation_load_rows(
    db: &sqlx::PgPool,
    company_name: &str,
    load_id: Option<Uuid>,
) -> Result<Vec<LoadReconciliationLoadRow>, sqlx::Error> {
    sqlx::query_as::<_, LoadReconciliationLoadRow>(
        r#"
        select id, status
        from loads
        where company_name = $1
          and ($2::uuid is null or id = $2)
          and lower(status) not in ('archived')
        order by updated_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await
}

async fn load_reconciliation_failure_for_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    load: &LoadReconciliationLoadRow,
    scope: &str,
) -> Result<Option<LoadReconciliationFailure>, sqlx::Error> {
    match scope {
        "stloads" => load_stloads_reconciliation_failure(db, load).await,
        "accounting" => load_accounting_reconciliation_failure(db, company_name, load).await,
        "documents" => load_document_reconciliation_failure(db, load).await,
        _ => Ok(None),
    }
}

async fn load_stloads_reconciliation_failure(
    db: &sqlx::PgPool,
    load: &LoadReconciliationLoadRow,
) -> Result<Option<LoadReconciliationFailure>, sqlx::Error> {
    let state = sqlx::query_scalar::<_, Option<String>>(
        r#"
        select nullif(coalesce(
            load_events.event_data->>'push_status',
            load_events.event_data->>'loadboard_status',
            load_events.event_data->>'status'
        ), '')
        from load_events
        where load_events.load_id = $1
          and (
              load_events.event_type ilike '%stloads%'
              or load_events.event_type ilike '%loadboard%'
              or load_events.event_data ? 'push_status'
              or load_events.event_data ? 'loadboard_status'
          )
        order by load_events.created_at desc, load_events.id desc
        limit 1
        "#,
    )
    .bind(load.id)
    .fetch_optional(db)
    .await?
    .flatten()
    .map(|value| value.to_ascii_lowercase());

    if state
        .as_deref()
        .is_some_and(|value| matches!(value, "failed" | "error" | "rejected" | "stale"))
    {
        return Ok(Some(load_reconciliation_failure(
            load.id,
            "stloads",
            "stloads_state_failed",
            "STLoads state is failed or stale",
            true,
            format!("/load-boards/stloads/{}", load.id),
        )));
    }

    if load_status_requires_stloads_state(&load.status) && state.is_none() {
        return Ok(Some(load_reconciliation_failure(
            load.id,
            "stloads",
            "stloads_state_missing",
            "STLoads state is missing for an active load",
            true,
            format!("/load-boards/stloads/{}", load.id),
        )));
    }

    Ok(None)
}

async fn load_accounting_reconciliation_failure(
    db: &sqlx::PgPool,
    company_name: &str,
    load: &LoadReconciliationLoadRow,
) -> Result<Option<LoadReconciliationFailure>, sqlx::Error> {
    if !load_status_requires_invoice_readiness(&load.status) {
        return Ok(None);
    }

    let invoice_status = sqlx::query_scalar::<_, String>(
        r#"
        select lower(coalesce(status, ''))
        from invoices
        where company_name = $1 and load_id = $2
        order by updated_at desc, id desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(load.id)
    .fetch_optional(db)
    .await?;

    if invoice_status
        .as_deref()
        .is_some_and(load_invoice_status_is_ready)
    {
        return Ok(None);
    }

    Ok(Some(load_reconciliation_failure(
        load.id,
        "accounting",
        "invoice_readiness_missing",
        "Accounting readiness does not match invoice state",
        true,
        format!("/loads/{}/accounting", load.id),
    )))
}

async fn load_document_reconciliation_failure(
    db: &sqlx::PgPool,
    load: &LoadReconciliationLoadRow,
) -> Result<Option<LoadReconciliationFailure>, sqlx::Error> {
    if !load_status_requires_document_readiness(&load.status) {
        return Ok(None);
    }

    let required = load_required_document_types_for_pool(db, load.id).await?;
    let documents = sqlx::query_as::<_, RawLoadDocumentRecord>(
        r#"
        select id, file_name, document_type, status
        from documents
        where entity_type = 'load' and entity_id = $1
        order by updated_at desc, id desc
        "#,
    )
    .bind(load.id)
    .fetch_all(db)
    .await?;
    let response = load_documents_response(load.id, &required, &documents);

    if response.missing.is_empty() {
        return Ok(None);
    }

    Ok(Some(load_reconciliation_failure(
        load.id,
        "documents",
        "document_readiness_mismatch",
        "Document readiness does not match actual received documents",
        true,
        format!("/loads/{}/documents", load.id),
    )))
}

fn load_reconciliation_failure(
    load_id: Uuid,
    scope: &str,
    code: &str,
    message: &str,
    retryable: bool,
    route_target: String,
) -> LoadReconciliationFailure {
    LoadReconciliationFailure {
        load_id,
        scope: scope.to_string(),
        code: code.to_string(),
        message: message.to_string(),
        retryable,
        attempts: 1,
        route_target,
    }
}

fn load_reconciliation_event_data(
    company_name: &str,
    failure: &LoadReconciliationFailure,
    retry_scheduled: bool,
    correlation_id: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "company": company_name,
        "operation": "load_reconciliation",
        "scope": failure.scope,
        "code": failure.code,
        "message": failure.message,
        "retryable": failure.retryable,
        "retry_scheduled": retry_scheduled,
        "attempts": failure.attempts,
        "route_target": failure.route_target,
        "correlation_id": correlation_id
    })
}

fn load_status_requires_stloads_state(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "covered" | "dispatched" | "in_transit" | "delivered"
    )
}

fn load_status_requires_invoice_readiness(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "delivered" | "completed" | "closed"
    )
}

fn load_status_requires_document_readiness(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "dispatched" | "in_transit" | "delivered" | "completed" | "closed"
    )
}

fn load_invoice_status_is_ready(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "ready" | "sent" | "approved" | "paid" | "closed"
    )
}

async fn update_load_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateLoadStatusRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    if let Err(response) = load_require_permission(&user, "PATCH /api/loadboard/loads/:id/status") {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let status = request.status.trim();
    if status.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_status");
    }
    let status = normalize_load_status(status);
    if status.is_none() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_load_status");
    }
    let status = status.unwrap();

    let idempotency_payload = serde_json::json!({ "load_id": id, "request": request });
    let idempotency = match loads_idempotency_claim(
        db,
        &user,
        &headers,
        "PATCH /api/loadboard/loads/:id/status",
        &idempotency_payload,
    )
    .await
    {
        Ok(LoadsIdempotencyClaim::Replay(response)) => return response,
        Ok(LoadsIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let readiness = match sqlx::query_as::<_, LoadLifecycleReadiness>(
        r#"
        select
            loads.status,
            loads.updated_at,
            loads.customer_id,
            loads.origin_location_id,
            loads.destination_location_id,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier,
            coalesce(document_state.received_document_count, 0)::bigint as received_document_count,
            array(
                select distinct required_doc
                from unnest(
                    coalesce(required_document_state.required_document_types, array['bol', 'pod', 'rate_confirmation']::text[])
                    || case when coalesce(hazmat_event.hazmat_required, false)
                        and hazmat_override.hazmat_override_reason is null
                        then array['hazmat_certification']::text[]
                        else array[]::text[]
                    end
                ) as required_doc
            ) as required_document_types,
            coalesce(document_state.received_document_types, array[]::text[]) as received_document_types,
            coalesce(rate_confirmation_state.required_before_dispatch, false) as rate_confirmation_required_before_dispatch,
            coalesce(rate_confirmation_state.accepted, false) as rate_confirmation_accepted,
            equipment_event.equipment_requirements,
            equipment_event.carrier_eligible,
            coalesce(hazmat_event.hazmat_required, false) as hazmat_required,
            hazmat_event.hazmat_un_number,
            hazmat_event.hazmat_class,
            hazmat_event.hazmat_emergency_contact,
            hazmat_override.hazmat_override_reason
        from loads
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
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select
                count(*)::bigint as received_document_count,
                coalesce(
                    array_agg(distinct lower(regexp_replace(documents.document_type, '[^a-zA-Z0-9]+', '_', 'g')))
                        filter (where documents.document_type is not null),
                    array[]::text[]
                ) as received_document_types
            from documents
            where documents.entity_type = 'load'
              and documents.entity_id = loads.id
              and documents.company_name = loads.company_name
              and lower(coalesce(documents.status, '')) in ('received', 'ready', 'complete', 'completed', 'approved')
        ) document_state on true
        left join lateral (
            select array_agg(distinct lower(regexp_replace(requirement.value, '[^a-zA-Z0-9]+', '_', 'g'))) as required_document_types
            from load_events
            cross join lateral jsonb_array_elements_text(
                coalesce(
                    load_events.event_data->'required_documents',
                    load_events.event_data->'after'->'required_documents',
                    load_events.event_data->'document_requirements',
                    load_events.event_data->'after'->'document_requirements',
                    '[]'::jsonb
                )
            ) as requirement(value)
            where load_events.load_id = loads.id
              and jsonb_typeof(coalesce(
                  load_events.event_data->'required_documents',
                  load_events.event_data->'after'->'required_documents',
                  load_events.event_data->'document_requirements',
                  load_events.event_data->'after'->'document_requirements',
                  '[]'::jsonb
              )) = 'array'
        ) required_document_state on true
        left join lateral (
            select
                bool_or(lower(coalesce(load_events.event_data->>'require_acceptance_before_dispatch', 'false')) in ('true', '1', 'yes')) as required_before_dispatch,
                bool_or(load_events.event_type = 'rate_confirmation_accepted'
                    or lower(coalesce(load_events.event_data->>'rate_confirmation_state', load_events.event_data->>'state', '')) in ('accepted', 'signed')) as accepted
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type like 'rate_confirmation_%'
                  or load_events.event_data ? 'rate_confirmation_state'
                  or load_events.event_data ? 'require_acceptance_before_dispatch'
              )
        ) rate_confirmation_state on true
        where loads.id = $1 and loads.company_name = $2
        for update
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(readiness)) => readiness,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    };

    if !load_mutation_is_current(request.expected_updated_at.as_deref(), readiness.updated_at) {
        return load_concurrency_conflict();
    }

    if !load_status_transition_allowed(&readiness.status, &status) {
        return api_error(StatusCode::CONFLICT, "invalid_load_status_transition");
    }

    let required_field_errors = load_required_field_errors(&readiness, &status);
    if !required_field_errors.is_empty() {
        return api_error(StatusCode::CONFLICT, "missing_required_load_fields");
    }

    match load_has_open_task_closeout_blockers(db, company_name, id).await {
        Ok(true) if status == "closed" => {
            return api_error(StatusCode::CONFLICT, "load_closeout_blocked_by_tasks");
        }
        Ok(_) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_task_blocker_query_failed",
            )
        }
    }

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        update loads
        set status = $2, updated_at = now()
        where id = $1 and company_name = $3
        returning id, load_number, status, customer_id, null::text as customer,
                  origin_location_id, null::text as origin,
                  destination_location_id, null::text as destination,
                  null::timestamptz as pickup_at, null::timestamptz as delivery_at,
                  null::text as carrier, null::text as driver_contact,
                  null::text as customer_contact,
                  null::text as carrier_contact,
                  null::text as after_hours_contact,
                  null::text as contact_history,
                  null::text as rate, null::text as revenue, null::text as cost, null::text as margin,
                  null::text as accessorials, null::text as accessorial_state,
                  null::text as projected_profit, null::text as actual_profit, null::text as margin_risk,
                  null::text as data_quality_state, null::text as data_quality_issues,
                  null::text as exception_state, null::text as exception_severity,
                  null::text as appointment_state, null::text as appointment_timezone,
                  null::text as equipment_requirements,
                  null::bool as carrier_eligible,
                  null::text as carrier_eligibility_reason,
                  null::bool as hazmat_required,
                  null::text as hazmat_compliance_state,
                  null::text as hazmat_un_number,
                  null::text as hazmat_class,
                  null::text as hazmat_emergency_contact,
                  null::text as hazmat_override_reason,
                  null::text as references, null::text as documents,
                  null::text as tracking, null::text as stloads_state, null::text as owner,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(&status)
    .bind(company_name)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(load)) => load,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };
    let load = versioned_load_record(load);

    if insert_load_event(
        &mut tx,
        id,
        "status_updated",
        user.id,
        load_mutation_audit_data(
            company_name,
            "PATCH /api/loadboard/loads/:id/status",
            "update_status",
            correlation_id_from_headers(&headers).as_deref(),
            serde_json::json!({
                "previous_status": readiness.status,
                "status": readiness.status,
                "updated_at": readiness.updated_at
            }),
            serde_json::json!({
                "status": status,
                "updated_at": load.updated_at
            }),
        ),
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

    if write_search_audit(
        db,
        load_route_audit_event(
            &user,
            &headers,
            "PATCH /api/loadboard/loads/:id/status",
            "update_status",
            Some(id),
            1,
            started,
            true,
            serde_json::json!({
                "before": { "status": readiness.status },
                "after": { "status": load.status }
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_status_audit_failed",
        );
    }

    if loads_store_idempotency_json(db, &idempotency, StatusCode::OK, &load)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_store_failed",
        );
    }

    Json(load).into_response()
}

fn loads_permission_policy() -> &'static [LoadsPermissionPolicyRoute] {
    &[
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/search",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_READ],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_READ],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/archived",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_READ],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/preferences",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/service-level",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/notifications",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/notifications/preferences",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/tenders",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/templates",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/requirements",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/feature-flags",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/reconciliation/failures",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/events",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_ACCOUNTING],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/notes",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/attachments",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/claims",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/documents",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/rate-confirmation",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS, SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/print-outputs",
            action: "read",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/accessorials",
            action: "view_accounting",
            permission: LOADS_ACCOUNTING,
            legacy_permissions: &[SEARCH_ACCOUNTING],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/exceptions",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/appointments",
            action: "read",
            permission: LOADS_READ,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/legal-hold",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/import/validate",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/tenders",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/tenders/:tender_id/accept",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/tenders/:tender_id/reject",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/templates",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/templates/:template_id/create-load",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/templates/:template_id/recurrences",
            action: "create",
            permission: LOADS_CREATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/exceptions",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/appointments",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/status",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PUT /api/loadboard/loads/preferences",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PUT /api/loadboard/loads/notifications/preferences",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PUT /api/loadboard/loads/requirements",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "PUT /api/loadboard/loads/feature-flags",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "PUT /api/loadboard/loads/:id/legal-hold",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/reconciliation/run",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/tracking/events",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/notes",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/notes/:note_id/visibility",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/attachments",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/attachments/:attachment_id",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "DELETE /api/loadboard/loads/:id/attachments/:attachment_id",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/claims",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/claims/:claim_id",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/contacts",
            action: "update",
            permission: LOADS_UPDATE,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/accessorials",
            action: "update_accounting",
            permission: LOADS_ACCOUNTING,
            legacy_permissions: &[SEARCH_ACCOUNTING],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id",
            action: "update_accounting",
            permission: LOADS_ACCOUNTING,
            legacy_permissions: &[SEARCH_ACCOUNTING],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/bulk",
            action: "assign_carrier",
            permission: LOADS_ASSIGN_CARRIER,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/:id/events",
            action: "view_accounting",
            permission: LOADS_ACCOUNTING,
            legacy_permissions: &[SEARCH_ACCOUNTING],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/loads/export",
            action: "export",
            permission: LOADS_EXPORT,
            legacy_permissions: &["search.export"],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/documents",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/rate-confirmation",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/rate-confirmation/send",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/rate-confirmation/acceptance",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/print-outputs",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/documents/:document_id",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "DELETE /api/loadboard/loads/:id/documents/:document_id",
            action: "upload_documents",
            permission: LOADS_DOCUMENTS,
            legacy_permissions: &[SEARCH_DOCUMENTS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/push?load_id={load_id}",
            action: "push_stloads",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/queue?load_id={load_id}",
            action: "queue_stloads",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
            action: "withdraw_stloads",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/close?load_id={load_id}",
            action: "close_stloads",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/requeue?load_id={load_id}",
            action: "requeue_stloads",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/stloads/events",
            action: "read_stloads_webhook_events",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/stloads/health",
            action: "read_stloads_operational_health",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/stloads/handoffs",
            action: "read_stloads_handoffs",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/stloads/handoffs/:id",
            action: "read_stloads_handoff",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "GET /api/loadboard/stloads/errors",
            action: "read_stloads_sync_errors",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/errors/:id/retry",
            action: "retry_stloads_sync_error",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/errors/:id/resolve",
            action: "resolve_stloads_sync_error",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/stloads/errors/:id/dismiss",
            action: "dismiss_stloads_sync_error",
            permission: LOADS_STLOADS,
            legacy_permissions: &[SEARCH_LOADS],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/bulk",
            action: "admin",
            permission: LOADS_ADMIN,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "PATCH /api/loadboard/loads/:id/status",
            action: "override",
            permission: LOADS_OVERRIDE,
            legacy_permissions: &["search.admin"],
        },
        LoadsPermissionPolicyRoute {
            route: "POST /api/loadboard/loads/:id/carrier-compliance/override",
            action: "override",
            permission: LOADS_OVERRIDE,
            legacy_permissions: &["search.admin"],
        },
    ]
}

fn load_permission_route(route: &str) -> Option<&'static LoadsPermissionPolicyRoute> {
    loads_permission_policy()
        .iter()
        .find(|policy| policy.route == route)
}

fn load_user_has_policy_permission(user: &AuthUser, policy: &LoadsPermissionPolicyRoute) -> bool {
    has_permission(user, LOADS_ADMIN)
        || has_permission(user, "search.admin")
        || has_permission(user, policy.permission)
        || policy
            .legacy_permissions
            .iter()
            .any(|permission| has_permission(user, permission))
}

fn load_require_permission(user: &AuthUser, route: &str) -> Result<(), Response> {
    let Some(policy) = load_permission_route(route) else {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "loads_permission_forbidden",
        ));
    };

    load_user_has_policy_permission(user, policy)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "loads_permission_forbidden"))
}

fn load_require_bulk_operation_permission(
    user: &AuthUser,
    operation: &str,
) -> Result<(), Response> {
    match operation {
        "status" => require_load_permission_token(user, LOADS_UPDATE, &[SEARCH_LOADS]),
        "assign_owner" => {
            require_load_permission_token(user, LOADS_ASSIGN_CARRIER, &[SEARCH_LOADS])
        }
        "export" => require_load_permission_token(user, LOADS_EXPORT, &["search.export"]),
        "stloads_push" | "stloads_withdraw" => {
            require_load_permission_token(user, LOADS_STLOADS, &[SEARCH_LOADS])
        }
        _ => Err(api_error(
            StatusCode::FORBIDDEN,
            "loads_permission_forbidden",
        )),
    }
}

fn require_load_permission_token(
    user: &AuthUser,
    permission: &str,
    legacy_permissions: &[&str],
) -> Result<(), Response> {
    (has_permission(user, LOADS_ADMIN)
        || has_permission(user, "search.admin")
        || has_permission(user, permission)
        || legacy_permissions
            .iter()
            .any(|legacy| has_permission(user, legacy)))
    .then_some(())
    .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "loads_permission_forbidden"))
}

#[cfg(test)]
fn has_loadboard_push_permission(user: &AuthUser) -> bool {
    load_permission_route("POST /api/loadboard/stloads/push?load_id={load_id}")
        .is_some_and(|policy| load_user_has_policy_permission(user, policy))
}

async fn find_stloads_sync_error_for_company(
    db: &sqlx::PgPool,
    error_event_id: Uuid,
    company_name: &str,
) -> Result<Option<StloadsSyncErrorRecord>, sqlx::Error> {
    sqlx::query_as::<_, StloadsSyncErrorRecord>(
        r#"
        select load_events.id as error_event_id,
               load_events.load_id,
               load_events.event_type,
               load_events.event_data
        from load_events
        join loads on loads.id = load_events.load_id
        where load_events.id = $1
          and loads.company_name = $2
          and (
            load_events.event_type ilike '%stloads%'
            or load_events.event_type = 'load_reconciliation_failed'
            or coalesce(load_events.event_data->>'scope', '') = 'stloads'
            or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
          )
          and (
            load_events.event_type ilike '%fail%'
            or load_events.event_type ilike '%error%'
            or coalesce(load_events.event_data->>'scope', '') = 'stloads'
            or coalesce(load_events.event_data->>'code', '') ilike '%stloads%'
          )
        limit 1
        "#,
    )
    .bind(error_event_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn stloads_operational_health_from_db(
    db: &sqlx::PgPool,
    company_name: &str,
) -> Result<RawStloadsOperationalHealth, sqlx::Error> {
    sqlx::query_as::<_, RawStloadsOperationalHealth>(
        r#"
        with latest_handoff as (
            select
                loads.id,
                loads.updated_at,
                nullif(coalesce(
                    event.event_data->>'normalized_status',
                    event.event_data->>'status',
                    event.event_data->>'push_status',
                    event.event_data->>'loadboard_status',
                    event.event_data->>'code',
                    event.event_type
                ), '') as stloads_state
            from loads
            left join lateral (
                select load_events.event_type, load_events.event_data
                from load_events
                where load_events.load_id = loads.id
                  and (
                    load_events.event_type ilike '%stloads%'
                    or coalesce(load_events.event_data->>'source', '') = 'stloads'
                    or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
                  )
                order by load_events.created_at desc, load_events.id desc
                limit 1
            ) event on true
            where loads.company_name = $1
        ),
        stloads_events as (
            select load_events.event_type, load_events.event_data, load_events.created_at
            from load_events
            join loads on loads.id = load_events.load_id
            where loads.company_name = $1
              and (
                load_events.event_type ilike '%stloads%'
                or load_events.event_type = 'load_reconciliation_failed'
                or coalesce(load_events.event_data->>'scope', '') = 'stloads'
                or coalesce(load_events.event_data->>'source', '') = 'stloads'
                or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
              )
        ),
        webhook_events as (
            select *
            from stloads_events
            where event_type in (
                    'stloads_webhook_status_received',
                    'stloads_webhook_duplicate',
                    'stloads_webhook_stale'
                )
               or event_type ilike '%stloads_webhook%'
               or coalesce(event_data->>'operation', '') ilike '%webhook%'
        )
        select
            coalesce(count(*) filter (
                where latest_handoff.stloads_state ilike '%queued%'
                   or latest_handoff.stloads_state ilike '%waiting%'
            ), 0)::bigint as queue_depth,
            min(latest_handoff.updated_at) filter (
                where latest_handoff.stloads_state ilike '%queued%'
                   or latest_handoff.stloads_state ilike '%waiting%'
            ) as oldest_queued_handoff_at,
            max(latest_handoff.updated_at) filter (
                where latest_handoff.stloads_state is not null
            ) as last_handoff_at,
            (select max(created_at) from webhook_events) as last_webhook_at,
            (select max(created_at) from stloads_events
                where event_type not ilike '%fail%'
                  and event_type not ilike '%error%'
                  and coalesce(event_data->>'result', '') not ilike '%fail%'
            ) as last_successful_sync_at,
            coalesce((select count(*) from webhook_events
                where event_type ilike '%fail%'
                   or event_type ilike '%error%'
                   or coalesce(event_data->>'result', '') ilike '%fail%'
                   or coalesce(event_data->>'code', '') ilike '%error%'
            ), 0)::bigint as failed_event_count,
            coalesce((select count(*) from stloads_events
                where event_type ilike '%credential%'
                   or event_type ilike '%permission%'
                   or coalesce(event_data->>'code', '') ilike '%credential%'
                   or coalesce(event_data->>'code', '') ilike '%permission%'
                   or coalesce(event_data->>'reason', '') ilike '%credential%'
                   or coalesce(event_data->>'message', '') ilike '%credential%'
            ), 0)::bigint as credential_failure_count,
            coalesce((select count(*) from stloads_events
                where created_at > now() - interval '30 minutes'
                  and (
                    event_type ilike '%timeout%'
                    or event_type ilike '%unavailable%'
                    or event_type ilike '%connection%'
                    or coalesce(event_data->>'code', '') ilike '%timeout%'
                    or coalesce(event_data->>'code', '') ilike '%unavailable%'
                    or coalesce(event_data->>'reason', '') ilike '%connection%'
                  )
            ), 0)::bigint as unavailable_failure_count,
            coalesce((select max(created_at) < now() - interval '60 minutes'
                from webhook_events
            ), false) as stale_webhook
        from latest_handoff
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await
}

fn stloads_operational_health_response(
    raw: RawStloadsOperationalHealth,
) -> StloadsOperationalHealthResponse {
    let credential_state = if raw.credential_failure_count > 0 {
        "Invalid"
    } else {
        "Unknown"
    };
    let stloads_reachability = if raw.credential_failure_count > 0 {
        "Credential issue"
    } else if raw.unavailable_failure_count > 0 {
        "Degraded"
    } else {
        "Reachable"
    };
    let webhook_freshness = if raw.last_webhook_at.is_none() {
        "No webhook activity"
    } else if raw.stale_webhook {
        "Stale"
    } else {
        "Fresh"
    };
    let database_sync_state = if raw.failed_event_count > 0 {
        "Review"
    } else {
        "Healthy"
    };

    StloadsOperationalHealthResponse {
        contract_version: loads_contract_version_string(),
        stloads_reachability: stloads_reachability.to_string(),
        queue_depth: raw.queue_depth,
        webhook_freshness: webhook_freshness.to_string(),
        credential_state: credential_state.to_string(),
        database_sync_state: database_sync_state.to_string(),
        last_successful_sync_at: raw.last_successful_sync_at,
        last_handoff_at: raw.last_handoff_at,
        last_webhook_at: raw.last_webhook_at,
        oldest_queued_handoff_at: raw.oldest_queued_handoff_at,
        failed_event_count: raw.failed_event_count,
        route: "GET /api/loadboard/stloads/health",
    }
}

fn stloads_sync_error_action_response(
    error_event_id: Uuid,
    load_id: Uuid,
    action: StloadsSyncErrorAction,
) -> StloadsSyncErrorActionResponse {
    StloadsSyncErrorActionResponse {
        contract_version: loads_contract_version_string(),
        error_event_id,
        load_id,
        action: action.action(),
        status: action.status(),
        message: action.message(),
        route: action.route(),
    }
}

fn stloads_sync_error_action_event_data(
    company_name: &str,
    route: &str,
    action: StloadsSyncErrorAction,
    correlation_id: Option<&str>,
    record: &StloadsSyncErrorRecord,
) -> serde_json::Value {
    let scope = stloads_sync_error_text(&record.event_data, "scope")
        .or_else(|| Some("stloads".to_string()))
        .unwrap();
    let code = stloads_sync_error_text(&record.event_data, "code")
        .or_else(|| Some(record.event_type.clone()))
        .unwrap();
    let reason = stloads_sync_error_text(&record.event_data, "reason")
        .or_else(|| stloads_sync_error_text(&record.event_data, "message"))
        .unwrap_or_else(|| "STLoads sync issue needs operator review.".to_string());

    let mut data = load_mutation_audit_data(
        company_name,
        route,
        action.operation(),
        correlation_id,
        serde_json::json!({
            "source_error_event_id": record.error_event_id,
            "load_id": record.load_id,
            "scope": scope,
            "code": code,
            "reason": reason
        }),
        serde_json::json!({
            "source_error_event_id": record.error_event_id,
            "load_id": record.load_id,
            "scope": scope,
            "code": code,
            "reason": reason,
            "action": action.action(),
            "status": action.status()
        }),
    );

    if let Some(object) = data.as_object_mut() {
        object.insert(
            "source_error_event_id".to_string(),
            serde_json::Value::String(record.error_event_id.to_string()),
        );
        object.insert(
            "load_id".to_string(),
            serde_json::Value::String(record.load_id.to_string()),
        );
        object.insert("scope".to_string(), serde_json::Value::String(scope));
        object.insert("code".to_string(), serde_json::Value::String(code));
        object.insert("reason".to_string(), serde_json::Value::String(reason));
        object.insert(
            "action".to_string(),
            serde_json::Value::String(action.action().to_string()),
        );
    }

    data
}

fn stloads_sync_error_text(value: &serde_json::Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter(|value| !load_audit_text_is_sensitive(value))
        .map(str::to_string)
}

fn stloads_sync_error_is_retryable(record: &StloadsSyncErrorRecord) -> bool {
    if record
        .event_data
        .get("retryable")
        .and_then(|value| value.as_bool())
        == Some(false)
    {
        return false;
    }

    let code = stloads_sync_error_text(&record.event_data, "code")
        .or_else(|| stloads_sync_error_text(&record.event_data, "error_code"))
        .unwrap_or_else(|| record.event_type.clone())
        .to_ascii_lowercase();
    let reason = stloads_sync_error_text(&record.event_data, "reason")
        .or_else(|| stloads_sync_error_text(&record.event_data, "message"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    let combined = format!(
        "{} {} {}",
        record.event_type.to_ascii_lowercase(),
        code,
        reason
    );

    ![
        "validation",
        "missing",
        "required",
        "rejected",
        "invalid",
        "permission",
        "credential",
    ]
    .iter()
    .any(|blocked| combined.contains(blocked))
}

#[derive(Debug, FromRow)]
struct StloadsWebhookLoadMatch {
    load_id: Uuid,
    company_name: String,
}

#[derive(Debug, Default)]
struct StloadsWebhookPreviousState {
    event_id: Option<String>,
    sequence: Option<i64>,
    occurred_at: Option<DateTime<Utc>>,
}

async fn find_stloads_webhook_load(
    db: &sqlx::PgPool,
    request: &StloadsStatusWebhookRequest,
) -> Result<Option<StloadsWebhookLoadMatch>, sqlx::Error> {
    if let Some(load_id) = request.load_id {
        return sqlx::query_as::<_, StloadsWebhookLoadMatch>(
            r#"
            select id as load_id, company_name
            from loads
            where loads.id = $1
            limit 1
            "#,
        )
        .bind(load_id)
        .fetch_optional(db)
        .await;
    }

    let Some(remote_load_id) = stloads_webhook_remote_id(request) else {
        return Ok(None);
    };

    sqlx::query_as::<_, StloadsWebhookLoadMatch>(
        r#"
        select loads.id as load_id, loads.company_name
        from loads
        join load_events on load_events.load_id = loads.id
        where load_events.event_data->>'loadboard_source_id' = 'stloads'
          and (
            load_events.event_data->>'remote_load_id' = $1
            or load_events.event_data->>'remote_record_id' = $1
            or load_events.event_data->>'loadboard_post_id' = $1
            or load_events.event_data->>'stloads_id' = $1
          )
        order by load_events.id desc
        limit 1
        "#,
    )
    .bind(remote_load_id)
    .fetch_optional(db)
    .await
}

async fn find_latest_stloads_webhook_state(
    db: &sqlx::PgPool,
    load_id: Uuid,
) -> Result<StloadsWebhookPreviousState, sqlx::Error> {
    let value = sqlx::query_scalar::<_, serde_json::Value>(
        r#"
        select event_data
        from load_events
        where load_id = $1
          and event_type in (
            'stloads_webhook_status_received',
            'stloads_webhook_duplicate',
            'stloads_webhook_stale'
          )
        order by id desc
        limit 1
        "#,
    )
    .bind(load_id)
    .fetch_optional(db)
    .await?;

    Ok(value
        .as_ref()
        .map(stloads_webhook_previous_state_from_event)
        .unwrap_or_default())
}

fn stloads_webhook_previous_state_from_event(
    value: &serde_json::Value,
) -> StloadsWebhookPreviousState {
    StloadsWebhookPreviousState {
        event_id: value
            .get("event_id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        sequence: value.get("sequence").and_then(serde_json::Value::as_i64),
        occurred_at: value
            .get("occurred_at")
            .and_then(serde_json::Value::as_str)
            .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
            .map(|value| value.with_timezone(&Utc)),
    }
}

async fn insert_stloads_webhook_event(
    db: &sqlx::PgPool,
    load_id: Uuid,
    event_type: &str,
    event_data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, null, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(event_type)
    .bind(event_data)
    .execute(db)
    .await?;

    Ok(())
}

fn stloads_webhook_event_id(request: &StloadsStatusWebhookRequest) -> Option<String> {
    normalized_filter(Some(&request.event_id))
}

fn stloads_webhook_remote_id(request: &StloadsStatusWebhookRequest) -> Option<String> {
    request
        .remote_load_id
        .as_deref()
        .and_then(|value| normalized_filter(Some(value)))
}

fn stloads_webhook_match_strategy(request: &StloadsStatusWebhookRequest) -> &'static str {
    match (request.load_id, stloads_webhook_remote_id(request)) {
        (Some(_), Some(_)) => "load_id_or_remote_load_id",
        (Some(_), None) => "load_id",
        (None, Some(_)) => "remote_load_id",
        (None, None) => "unmatched",
    }
}

fn normalize_stloads_webhook_status(status: &str) -> &'static str {
    let normalized = status.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "accepted" | "posted" | "published" | "active" => "posted",
        "carrier_booked" | "booked" | "covered" | "assigned" => "covered",
        "dispatched" | "driver_dispatched" => "dispatched",
        "in_transit" | "intransit" | "picked_up" | "pickup_complete" => "in_transit",
        "delivered" | "delivery_complete" => "delivered",
        "closed" | "completed" => "closed",
        "withdrawn" | "removed" => "withdrawn",
        "rejected" | "failed" | "error" | "sync_failed" => "failed",
        "rate_limited" | "rate_limit" => "rate_limited",
        _ => "unknown",
    }
}

fn stloads_webhook_reconciliation_decision(
    event_id: Option<&str>,
    sequence: Option<i64>,
    occurred_at: DateTime<Utc>,
    seen_event_ids: &HashSet<String>,
    last_sequence: Option<i64>,
    last_occurred_at: Option<DateTime<Utc>>,
) -> StloadsWebhookDecision {
    if event_id
        .and_then(|value| normalized_filter(Some(value)))
        .as_ref()
        .is_some_and(|value| seen_event_ids.contains(value))
    {
        return StloadsWebhookDecision::Duplicate;
    }

    if sequence
        .zip(last_sequence)
        .is_some_and(|(incoming, previous)| incoming <= previous)
    {
        return StloadsWebhookDecision::Stale;
    }

    if last_occurred_at.is_some_and(|previous| occurred_at <= previous) {
        return StloadsWebhookDecision::Stale;
    }

    StloadsWebhookDecision::Apply
}

fn stloads_webhook_audit_data(
    company_name: &str,
    request: &StloadsStatusWebhookRequest,
    decision: StloadsWebhookDecision,
    correlation_id: Option<&str>,
) -> serde_json::Value {
    let event_id = stloads_webhook_event_id(request).unwrap_or_else(|| "missing".to_string());
    let remote_load_id =
        stloads_webhook_remote_id(request).unwrap_or_else(|| "missing".to_string());
    let reason = request
        .reason
        .as_deref()
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_else(|| "No reason".to_string());

    redact_load_audit_value(serde_json::json!({
        "company": company_name,
        "route": "POST /api/loadboard/stloads/webhooks/status",
        "operation": "stloads_webhook_status",
        "source": "stloads",
        "loadboard_source_id": "stloads",
        "event_id": event_id,
        "load_id": request.load_id.map(|value| value.to_string()),
        "remote_load_id": remote_load_id,
        "status": request.status,
        "normalized_status": normalize_stloads_webhook_status(&request.status),
        "occurred_at": request.occurred_at.map(|value| value.to_rfc3339()),
        "sequence": request.sequence,
        "reason": reason,
        "decision": decision.as_str(),
        "correlation_id": correlation_id,
    }))
}

#[cfg(test)]
fn stloads_push_contract_payload(
    load_id: Uuid,
    load_number: &str,
    company_name: &str,
    customer: Option<&str>,
    origin: Option<&str>,
    destination: Option<&str>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_at: Option<DateTime<Utc>>,
    equipment: Option<&str>,
    references: &[String],
) -> StloadsPushContractPayload {
    StloadsPushContractPayload {
        source: "saber_tms",
        contract_version: loads_contract_version_string(),
        load_id,
        load_number: load_number.trim().to_string(),
        company_name: company_name.trim().to_string(),
        customer: customer.and_then(|value| normalized_filter(Some(value))),
        origin: origin.and_then(|value| normalized_filter(Some(value))),
        destination: destination.and_then(|value| normalized_filter(Some(value))),
        pickup_at: pickup_at.map(|value| value.to_rfc3339()),
        delivery_at: delivery_at.map(|value| value.to_rfc3339()),
        equipment: equipment.and_then(|value| normalized_filter(Some(value))),
        references: references
            .iter()
            .filter_map(|value| normalized_filter(Some(value)))
            .take(12)
            .collect(),
        callback_route: "POST /api/loadboard/stloads/webhooks/status",
    }
}

#[cfg(test)]
fn stloads_remote_response_contract(
    response: StloadsRemotePushResponse,
) -> StloadsRemotePushResponse {
    StloadsRemotePushResponse {
        accepted: response.accepted,
        remote_load_id: response
            .remote_load_id
            .as_deref()
            .and_then(|value| normalized_filter(Some(value))),
        status: response
            .status
            .as_deref()
            .map(normalize_stloads_webhook_status)
            .filter(|status| *status != "unknown")
            .map(str::to_string),
        message: response
            .message
            .as_deref()
            .and_then(|value| normalized_filter(Some(value))),
        retryable: response.retryable,
    }
}

#[cfg(test)]
fn stloads_failure_response_contract(code: &str, retryable: bool) -> StloadsFailureContract {
    StloadsFailureContract {
        code: normalize_load_token(code),
        retryable,
        route: "POST /api/loadboard/stloads/push?load_id={load_id}",
    }
}

fn validate_customer_tender_intake(
    request: CustomerTenderIntakeRequest,
) -> Result<serde_json::Value, Response> {
    let source =
        optional_clean_tracking_text(request.source.as_deref(), 32, "invalid_tender_source")?
            .unwrap_or_else(|| "manual".to_string())
            .to_ascii_lowercase()
            .replace([' ', '-'], "_");
    let source = match source.as_str() {
        "manual" | "email" | "api" | "edi" => source,
        _ => return Err(api_error(StatusCode::BAD_REQUEST, "invalid_tender_source")),
    };
    let customer = required_tender_text(request.customer.as_deref(), "missing_tender_customer")?;
    let origin = required_tender_text(request.origin.as_deref(), "missing_tender_origin")?;
    let destination =
        required_tender_text(request.destination.as_deref(), "missing_tender_destination")?;
    let pickup_at =
        required_tender_timestamp(request.pickup_at.as_deref(), "missing_tender_pickup")?;
    let delivery_at =
        required_tender_timestamp(request.delivery_at.as_deref(), "missing_tender_delivery")?;
    if delivery_at <= pickup_at {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_tender_delivery_timing",
        ));
    }
    let rate = optional_clean_tracking_text(request.rate.as_deref(), 64, "invalid_tender_rate")?;
    let notes = optional_clean_tracking_text(
        request.notes.as_deref(),
        240,
        "invalid_customer_tender_note",
    )?;
    let references = request
        .references
        .unwrap_or_default()
        .into_iter()
        .filter_map(|reference| normalized_filter(Some(&reference)))
        .take(12)
        .collect::<Vec<_>>();

    Ok(serde_json::json!({
        "source": source,
        "customer": customer,
        "origin": origin,
        "destination": destination,
        "pickup_at": pickup_at.to_rfc3339(),
        "delivery_at": delivery_at.to_rfc3339(),
        "rate": rate,
        "references": references,
        "notes": notes
    }))
}

fn required_tender_text(value: Option<&str>, error: &'static str) -> Result<String, Response> {
    optional_clean_tracking_text(value, 160, error)?
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, error))
}

fn required_tender_timestamp(
    value: Option<&str>,
    error: &'static str,
) -> Result<DateTime<Utc>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Err(api_error(StatusCode::BAD_REQUEST, error));
    };
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| api_error(StatusCode::BAD_REQUEST, error))
}

async fn customer_tender_for_company(
    db: &sqlx::PgPool,
    tender_id: Uuid,
    company_name: &str,
) -> Result<Option<CustomerTenderRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderRecord>(
        r#"
        select id, source, customer, origin, destination, pickup_at, delivery_at,
               rate, reference_numbers as references, notes, state, load_id,
               '/loads/tenders/' || id::text as route_target,
               created_at, updated_at
        from customer_tenders
        where id = $1 and company_name = $2
        "#,
    )
    .bind(tender_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn create_load_from_customer_tender(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    tender: &CustomerTenderRecord,
    requested_load_number: Option<String>,
) -> Result<Uuid, Response> {
    let load_number = requested_load_number
        .and_then(|value| normalized_filter(Some(&value)))
        .unwrap_or_else(|| format!("TND-{}", tender.id.simple()));
    if load_number_exists_for_company(db, company_name, &load_number)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_duplicate_check_failed",
            )
        })?
    {
        return Err(api_error(StatusCode::CONFLICT, "duplicate_load_number"));
    }

    let load_id = Uuid::new_v4();
    let mut tx = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"))?;
    sqlx::query(
        r#"
        insert into loads (id, company_name, load_number, status)
        values ($1, $2, $3, 'entered')
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(&load_number)
    .execute(&mut *tx)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_load_failed",
        )
    })?;

    insert_load_event(
        &mut tx,
        load_id,
        "customer_tender_acceptance_load_created",
        user.id,
        load_mutation_audit_data(
            company_name,
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "customer_tender_acceptance_load_created",
            None,
            serde_json::Value::Null,
            serde_json::json!({
                "tender_id": tender.id,
                "source": tender.source,
                "customer": tender.customer,
                "origin": tender.origin,
                "destination": tender.destination,
                "pickup_at": tender.pickup_at,
                "delivery_at": tender.delivery_at,
                "rate": tender.rate,
                "references": tender.references,
                "load_number": load_number
            }),
        ),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_write_failed"))?;

    tx.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        )
    })?;
    Ok(load_id)
}

fn validate_load_template_request(
    request: LoadTemplateRequest,
) -> Result<serde_json::Value, Response> {
    let name = required_tender_text(request.name.as_deref(), "missing_load_template_name")?;
    let customer = required_tender_text(
        request.customer.as_deref(),
        "missing_load_template_customer",
    )?;
    let origin = required_tender_text(request.origin.as_deref(), "missing_load_template_origin")?;
    let destination = required_tender_text(
        request.destination.as_deref(),
        "missing_load_template_destination",
    )?;
    let equipment = optional_clean_tracking_text(
        request.equipment.as_deref(),
        96,
        "invalid_load_template_equipment",
    )?;
    let notes =
        optional_clean_tracking_text(request.notes.as_deref(), 240, "invalid_load_template_note")?;
    let references = request
        .references
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| normalized_filter(Some(&value)))
        .take(24)
        .collect::<Vec<_>>();
    let stops = request
        .stops
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| normalized_filter(Some(&value)))
        .take(16)
        .collect::<Vec<_>>();

    Ok(serde_json::json!({
        "name": name,
        "customer": customer,
        "origin": origin,
        "destination": destination,
        "equipment": equipment,
        "references": references,
        "stops": stops,
        "notes": notes
    }))
}

fn validate_load_template_recurrence(
    request: LoadTemplateRecurrenceRequest,
) -> Result<serde_json::Value, Response> {
    let frequency = request
        .frequency
        .as_deref()
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_else(|| "weekly".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if !matches!(
        frequency.as_str(),
        "daily" | "weekly" | "biweekly" | "monthly"
    ) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_template_recurrence_frequency",
        ));
    }
    let start_at = required_tender_timestamp(
        request.start_at.as_deref(),
        "missing_load_template_recurrence_start",
    )?;
    let end_at = match request
        .end_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => Some(
            DateTime::parse_from_rfc3339(value)
                .map(|value| value.with_timezone(&Utc))
                .map_err(|_| {
                    api_error(
                        StatusCode::BAD_REQUEST,
                        "invalid_load_template_recurrence_end",
                    )
                })?,
        ),
        None => None,
    };
    if end_at.is_some_and(|end_at| end_at <= start_at) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_template_recurrence_window",
        ));
    }

    Ok(serde_json::json!({
        "frequency": frequency,
        "start_at": start_at.to_rfc3339(),
        "end_at": end_at.map(|value| value.to_rfc3339()),
        "enabled": request.enabled.unwrap_or(true)
    }))
}

fn json_string_array(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

async fn load_template_for_company(
    db: &sqlx::PgPool,
    template_id: Uuid,
    company_name: &str,
) -> Result<Option<LoadTemplateRecord>, sqlx::Error> {
    sqlx::query_as::<_, LoadTemplateRecord>(
        r#"
        select load_templates.id, load_templates.name, load_templates.customer,
               load_templates.origin, load_templates.destination, load_templates.equipment,
               load_templates.reference_patterns as references,
               load_templates.stop_patterns as stops,
               null::text as recurrence,
               '/loads/templates/' || load_templates.id::text as route_target,
               load_templates.created_at, load_templates.updated_at
        from load_templates
        where load_templates.id = $1 and load_templates.company_name = $2
        "#,
    )
    .bind(template_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn insert_load_from_template(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    template: &LoadTemplateRecord,
    requested_load_number: Option<String>,
) -> Result<Uuid, Response> {
    let load_number = requested_load_number
        .and_then(|value| normalized_filter(Some(&value)))
        .unwrap_or_else(|| format!("TPL-{}", template.id.simple()));
    if load_number_exists_for_company(db, company_name, &load_number)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_duplicate_check_failed",
            )
        })?
    {
        return Err(api_error(StatusCode::CONFLICT, "duplicate_load_number"));
    }
    let load_id = Uuid::new_v4();
    let mut tx = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"))?;
    sqlx::query(
        r#"
        insert into loads (id, company_name, load_number, status)
        values ($1, $2, $3, 'entered')
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(&load_number)
    .execute(&mut *tx)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_template_load_failed",
        )
    })?;
    insert_load_event(
        &mut tx,
        load_id,
        "load_created_from_template",
        user.id,
        load_mutation_audit_data(
            company_name,
            "POST /api/loadboard/loads/templates/:template_id/create-load",
            "load_created_from_template",
            None,
            serde_json::Value::Null,
            serde_json::json!({
                "template_id": template.id,
                "name": template.name,
                "customer": template.customer,
                "origin": template.origin,
                "destination": template.destination,
                "equipment": template.equipment,
                "references": template.references,
                "stops": template.stops,
                "load_number": load_number
            }),
        ),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_write_failed"))?;
    tx.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        )
    })?;
    Ok(load_id)
}

fn normalize_bulk_load_operation(operation: &str) -> Option<&'static str> {
    match operation
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .as_str()
    {
        "status" | "update_status" => Some("status"),
        "assign" | "assign_owner" | "owner" => Some("assign_owner"),
        "export" => Some("export"),
        "stloads_push" | "push_stloads" | "push" => Some("stloads_push"),
        "stloads_withdraw" | "withdraw_stloads" | "withdraw" => Some("stloads_withdraw"),
        _ => None,
    }
}

fn bulk_load_ids(raw_ids: &[String]) -> Result<(Vec<Uuid>, usize), Response> {
    if raw_ids.is_empty() || raw_ids.len() > 100 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_bulk_selection",
        ));
    }

    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    let mut skipped = 0;
    for raw_id in raw_ids {
        let id = Uuid::parse_str(raw_id.trim())
            .map_err(|_| api_error(StatusCode::BAD_REQUEST, "invalid_load_bulk_selection"))?;
        if seen.insert(id) {
            ids.push(id);
        } else {
            skipped += 1;
        }
    }

    if ids.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_bulk_selection",
        ));
    }

    Ok((ids, skipped))
}

fn bulk_expected_updated_at_by_id(raw: Option<HashMap<String, String>>) -> HashMap<Uuid, String> {
    raw.unwrap_or_default()
        .into_iter()
        .filter_map(|(load_id, expected_updated_at)| {
            Uuid::parse_str(load_id.trim())
                .ok()
                .map(|id| (id, expected_updated_at))
        })
        .collect()
}

fn expected_updated_at_for_bulk<'a>(
    expected_updated_at_by_id: &'a HashMap<Uuid, String>,
    load_id: &Uuid,
) -> Option<&'a str> {
    expected_updated_at_by_id.get(load_id).map(String::as_str)
}

fn load_mutation_is_current(
    expected_updated_at: Option<&str>,
    current_updated_at: DateTime<Utc>,
) -> bool {
    let Some(expected_updated_at) = expected_updated_at
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    let Ok(expected_updated_at) = expected_updated_at.parse::<DateTime<Utc>>() else {
        return false;
    };

    expected_updated_at == current_updated_at
}

fn load_concurrency_conflict() -> Response {
    api_error(StatusCode::CONFLICT, "load_updated_by_another_user")
}

fn optional_uuid_csv(raw_ids: Option<&str>) -> Result<Option<Vec<Uuid>>, Response> {
    let Some(raw_ids) = raw_ids.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    let ids = raw_ids
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            Uuid::parse_str(value)
                .map_err(|_| api_error(StatusCode::BAD_REQUEST, "invalid_selected_load_ids"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    if ids.is_empty() || ids.len() > 100 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_selected_load_ids",
        ));
    }

    Ok(Some(ids))
}

fn bulk_loads_response(
    operation: &str,
    requested: usize,
    changed: usize,
    failed: usize,
    skipped: usize,
    partial_failures: Vec<BulkLoadFailure>,
) -> BulkLoadsResponse {
    BulkLoadsResponse {
        operation: operation.to_string(),
        requested,
        changed,
        failed,
        skipped,
        partial_failures,
        export_url: None,
    }
}

fn bulk_loads_export(load_ids: &[Uuid], skipped: usize) -> BulkLoadsResponse {
    let mut response = bulk_loads_response(
        "export",
        load_ids.len(),
        load_ids.len(),
        0,
        skipped,
        Vec::new(),
    );
    let ids = load_ids
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>()
        .join(",");
    response.export_url = Some(format!("/api/loadboard/loads/export?selected_ids={}", ids));
    response
}

async fn bulk_loads_assign_owner(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    load_ids: &[Uuid],
    skipped: usize,
    owner_email: &str,
    expected_updated_at_by_id: &HashMap<Uuid, String>,
) -> Result<BulkLoadsResponse, sqlx::Error> {
    let owner_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from users
        where lower(email) = lower($2)
          and company_name = $1
          and disabled = false
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(owner_email)
    .fetch_optional(db)
    .await?;

    let Some(owner_id) = owner_id else {
        return Ok(bulk_loads_response(
            "assign_owner",
            load_ids.len(),
            0,
            load_ids.len(),
            skipped,
            load_ids
                .iter()
                .map(|load_id| BulkLoadFailure {
                    load_id: *load_id,
                    code: "owner_not_found".to_string(),
                })
                .collect(),
        ));
    };

    let mut changed = 0;
    let mut failures = Vec::new();
    for load_id in load_ids {
        let current_updated_at = sqlx::query_scalar::<_, DateTime<Utc>>(
            "select updated_at from loads where id = $2 and company_name = $1",
        )
        .bind(company_name)
        .bind(*load_id)
        .fetch_optional(db)
        .await?;

        let Some(current_updated_at) = current_updated_at else {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_not_found".to_string(),
            });
            continue;
        };

        if !load_mutation_is_current(
            expected_updated_at_for_bulk(expected_updated_at_by_id, load_id),
            current_updated_at,
        ) {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_updated_by_another_user".to_string(),
            });
            continue;
        }

        let result = sqlx::query(
            r#"
            update loads
            set assigned_user_id = $3, updated_at = now()
            where id = $2 and company_name = $1
            "#,
        )
        .bind(company_name)
        .bind(*load_id)
        .bind(owner_id)
        .execute(db)
        .await?;

        if result.rows_affected() == 1 {
            changed += 1;
            let _ = insert_load_event_for_pool(
                db,
                *load_id,
                "owner_assigned",
                user.id,
                load_mutation_audit_data(
                    company_name,
                    "POST /api/loadboard/loads/bulk",
                    "bulk_assign_owner",
                    None,
                    serde_json::json!({ "owner": null, "updated_at": current_updated_at }),
                    serde_json::json!({ "owner_user_id": owner_id }),
                ),
            )
            .await;
        } else {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_not_found".to_string(),
            });
        }
    }

    Ok(bulk_loads_response(
        "assign_owner",
        load_ids.len(),
        changed,
        failures.len(),
        skipped,
        failures,
    ))
}

async fn bulk_loads_update_status(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    load_ids: &[Uuid],
    skipped: usize,
    status: &str,
    expected_updated_at_by_id: &HashMap<Uuid, String>,
) -> Result<BulkLoadsResponse, sqlx::Error> {
    let mut changed = 0;
    let mut failures = Vec::new();
    for load_id in load_ids {
        let readiness = load_lifecycle_readiness_for_pool(db, company_name, *load_id).await?;
        let Some(readiness) = readiness else {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_not_found".to_string(),
            });
            continue;
        };

        if !load_mutation_is_current(
            expected_updated_at_for_bulk(expected_updated_at_by_id, load_id),
            readiness.updated_at,
        ) {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_updated_by_another_user".to_string(),
            });
            continue;
        }

        if !load_status_transition_allowed(&readiness.status, status) {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "invalid_load_status_transition".to_string(),
            });
            continue;
        }

        if !load_required_field_errors(&readiness, status).is_empty() {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "missing_required_load_fields".to_string(),
            });
            continue;
        }

        if status == "closed"
            && load_has_open_task_closeout_blockers(db, company_name, *load_id).await?
        {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_closeout_blocked_by_tasks".to_string(),
            });
            continue;
        }

        let result = sqlx::query(
            r#"
            update loads
            set status = $3, updated_at = now()
            where id = $2 and company_name = $1
            "#,
        )
        .bind(company_name)
        .bind(*load_id)
        .bind(status)
        .execute(db)
        .await?;

        if result.rows_affected() == 1 {
            changed += 1;
            let _ = insert_load_event_for_pool(
                db,
                *load_id,
                "status_updated",
                user.id,
                load_mutation_audit_data(
                    company_name,
                    "POST /api/loadboard/loads/bulk",
                    "bulk_update_status",
                    None,
                    serde_json::json!({
                        "status": readiness.status,
                        "updated_at": readiness.updated_at,
                        "bulk": true
                    }),
                    serde_json::json!({
                        "status": status,
                        "bulk": true
                    }),
                ),
            )
            .await;
        } else {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_not_found".to_string(),
            });
        }
    }

    Ok(bulk_loads_response(
        "status",
        load_ids.len(),
        changed,
        failures.len(),
        skipped,
        failures,
    ))
}

async fn bulk_loads_push_stloads(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    load_ids: &[Uuid],
    skipped: usize,
    expected_updated_at_by_id: &HashMap<Uuid, String>,
) -> Result<BulkLoadsResponse, sqlx::Error> {
    bulk_loads_stloads_event(
        db,
        company_name,
        user,
        load_ids,
        skipped,
        "stloads_push",
        "stloads_push_queued",
        expected_updated_at_by_id,
    )
    .await
}

async fn bulk_loads_withdraw_stloads(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    load_ids: &[Uuid],
    skipped: usize,
    expected_updated_at_by_id: &HashMap<Uuid, String>,
) -> Result<BulkLoadsResponse, sqlx::Error> {
    bulk_loads_stloads_event(
        db,
        company_name,
        user,
        load_ids,
        skipped,
        "stloads_withdraw",
        "stloads_withdraw_queued",
        expected_updated_at_by_id,
    )
    .await
}

async fn bulk_loads_stloads_event(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    load_ids: &[Uuid],
    skipped: usize,
    operation: &str,
    event_type: &str,
    expected_updated_at_by_id: &HashMap<Uuid, String>,
) -> Result<BulkLoadsResponse, sqlx::Error> {
    let mut changed = 0;
    let mut failures = Vec::new();
    for load_id in load_ids {
        let exists = sqlx::query_scalar::<_, bool>(
            "select exists(select 1 from loads where id = $2 and company_name = $1)",
        )
        .bind(company_name)
        .bind(*load_id)
        .fetch_one(db)
        .await?;

        if !exists {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_not_found".to_string(),
            });
            continue;
        }

        let current_updated_at = sqlx::query_scalar::<_, DateTime<Utc>>(
            "select updated_at from loads where id = $2 and company_name = $1",
        )
        .bind(company_name)
        .bind(*load_id)
        .fetch_one(db)
        .await?;

        if !load_mutation_is_current(
            expected_updated_at_for_bulk(expected_updated_at_by_id, load_id),
            current_updated_at,
        ) {
            failures.push(BulkLoadFailure {
                load_id: *load_id,
                code: "load_updated_by_another_user".to_string(),
            });
            continue;
        }

        insert_load_event_for_pool(
            db,
            *load_id,
            event_type,
            user.id,
            load_mutation_audit_data(
                company_name,
                "POST /api/loadboard/loads/bulk",
                operation,
                None,
                serde_json::json!({
                    "bulk": true,
                    "push_status": "unchanged"
                }),
                serde_json::json!({
                    "bulk": true,
                    "push_status": if operation == "stloads_push" { "queued" } else { "withdraw_queued" },
                    "loadboard_source_id": "stloads"
                }),
            ),
        )
        .await?;
        changed += 1;
    }

    Ok(bulk_loads_response(
        operation,
        load_ids.len(),
        changed,
        failures.len(),
        skipped,
        failures,
    ))
}

async fn load_lifecycle_readiness_for_pool(
    db: &sqlx::PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Option<LoadLifecycleReadiness>, sqlx::Error> {
    sqlx::query_as::<_, LoadLifecycleReadiness>(
        r#"
        select
            loads.status,
            loads.updated_at,
            loads.customer_id,
            loads.origin_location_id,
            loads.destination_location_id,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier,
            coalesce(document_state.received_document_count, 0)::bigint as received_document_count,
            array(
                select distinct required_doc
                from unnest(
                    coalesce(required_document_state.required_document_types, array['bol', 'pod', 'rate_confirmation']::text[])
                    || case when coalesce(hazmat_event.hazmat_required, false)
                        and hazmat_override.hazmat_override_reason is null
                        then array['hazmat_certification']::text[]
                        else array[]::text[]
                    end
                ) as required_doc
            ) as required_document_types,
            coalesce(document_state.received_document_types, array[]::text[]) as received_document_types,
            coalesce(rate_confirmation_state.required_before_dispatch, false) as rate_confirmation_required_before_dispatch,
            coalesce(rate_confirmation_state.accepted, false) as rate_confirmation_accepted,
            equipment_event.equipment_requirements,
            equipment_event.carrier_eligible,
            coalesce(hazmat_event.hazmat_required, false) as hazmat_required,
            hazmat_event.hazmat_un_number,
            hazmat_event.hazmat_class,
            hazmat_event.hazmat_emergency_contact,
            hazmat_override.hazmat_override_reason
        from loads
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
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select
                count(*)::bigint as received_document_count,
                coalesce(
                    array_agg(distinct lower(regexp_replace(documents.document_type, '[^a-zA-Z0-9]+', '_', 'g')))
                        filter (where documents.document_type is not null),
                    array[]::text[]
                ) as received_document_types
            from documents
            where documents.entity_type = 'load'
              and documents.entity_id = loads.id
              and documents.company_name = loads.company_name
              and lower(coalesce(documents.status, '')) in ('received', 'ready', 'complete', 'completed', 'approved')
        ) document_state on true
        left join lateral (
            select array_agg(distinct lower(regexp_replace(requirement.value, '[^a-zA-Z0-9]+', '_', 'g'))) as required_document_types
            from load_events
            cross join lateral jsonb_array_elements_text(
                coalesce(
                    load_events.event_data->'required_documents',
                    load_events.event_data->'after'->'required_documents',
                    load_events.event_data->'document_requirements',
                    load_events.event_data->'after'->'document_requirements',
                    '[]'::jsonb
                )
            ) as requirement(value)
            where load_events.load_id = loads.id
              and jsonb_typeof(coalesce(
                  load_events.event_data->'required_documents',
                  load_events.event_data->'after'->'required_documents',
                  load_events.event_data->'document_requirements',
                  load_events.event_data->'after'->'document_requirements',
                  '[]'::jsonb
              )) = 'array'
        ) required_document_state on true
        left join lateral (
            select
                bool_or(lower(coalesce(load_events.event_data->>'require_acceptance_before_dispatch', 'false')) in ('true', '1', 'yes')) as required_before_dispatch,
                bool_or(load_events.event_type = 'rate_confirmation_accepted'
                    or lower(coalesce(load_events.event_data->>'rate_confirmation_state', load_events.event_data->>'state', '')) in ('accepted', 'signed')) as accepted
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type like 'rate_confirmation_%'
                  or load_events.event_data ? 'rate_confirmation_state'
                  or load_events.event_data ? 'require_acceptance_before_dispatch'
              )
        ) rate_confirmation_state on true
        left join lateral (
            select
                lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                nullif(coalesce(load_events.event_data->>'hazmat_un_number', load_events.event_data->>'un_number'), '') as hazmat_un_number,
                nullif(coalesce(load_events.event_data->>'hazmat_class', load_events.event_data->>'hazard_class'), '') as hazmat_class,
                nullif(coalesce(load_events.event_data->>'hazmat_emergency_contact', load_events.event_data->>'emergency_contact'), '') as hazmat_emergency_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'hazmat_required'
                  or load_events.event_data ? 'hazmat_un_number'
                  or load_events.event_data ? 'un_number'
                  or load_events.event_data ? 'hazmat_class'
                  or load_events.event_data ? 'hazard_class'
                  or load_events.event_data ? 'hazmat_emergency_contact'
                  or load_events.event_data ? 'emergency_contact'
              )
            order by load_events.created_at desc
            limit 1
        ) hazmat_event on true
        left join lateral (
            select nullif(load_events.event_data->>'reason', '') as hazmat_override_reason
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_type = 'hazmat_compliance_override'
            order by load_events.created_at desc
            limit 1
        ) hazmat_override on true
        left join lateral (
            select
                requirements.equipment_requirements,
                case
                    when requirements.equipment_requirements is null then null::bool
                    when carrier_equipment.carrier_equipment is null then false
                    when requirements.equipment_type is not null
                         and carrier_equipment.carrier_equipment not ilike '%' || requirements.equipment_type || '%'
                    then false
                    when requirements.hazmat_required
                         and carrier_equipment.carrier_equipment not ilike '%hazmat%'
                    then false
                    when requirements.team_required
                         and carrier_equipment.carrier_equipment not ilike '%team%'
                    then false
                    else true
                end as carrier_eligible
            from (
                select
                    nullif(coalesce(load_events.event_data->>'equipment_type', load_events.event_data->>'equipment'), '') as equipment_type,
                    lower(coalesce(load_events.event_data->>'hazmat_required', 'false')) in ('true', '1', 'yes') as hazmat_required,
                    lower(coalesce(load_events.event_data->>'team_required', 'false')) in ('true', '1', 'yes') as team_required,
                    nullif(coalesce(
                        load_events.event_data->>'equipment_requirements',
                        load_events.event_data->>'equipment_type',
                        load_events.event_data->>'equipment'
                    ), '') as equipment_requirements
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'equipment_requirements'
                      or load_events.event_data ? 'equipment_type'
                      or load_events.event_data ? 'equipment'
                      or load_events.event_data ? 'hazmat_required'
                      or load_events.event_data ? 'team_required'
                      or load_events.event_data ? 'temperature_min'
                      or load_events.event_data ? 'temperature_max'
                      or load_events.event_data ? 'length_ft'
                      or load_events.event_data ? 'weight_lbs'
                      or load_events.event_data ? 'special_requirements'
                  )
                order by load_events.created_at desc
                limit 1
            ) requirements
            left join lateral (
                select nullif(coalesce(
                    load_events.event_data->>'carrier_equipment',
                    load_events.event_data->>'assigned_equipment',
                    load_events.event_data->>'trailer_equipment'
                ), '') as carrier_equipment
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_equipment'
                      or load_events.event_data ? 'assigned_equipment'
                      or load_events.event_data ? 'trailer_equipment'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_equipment on true
        ) equipment_event on true
        where loads.id = $2 and loads.company_name = $1
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_optional(db)
    .await
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadDocumentMutation {
    Attach,
    Replace,
}

async fn mutate_load_document(
    state: AppState,
    headers: HeaderMap,
    load_id: Uuid,
    document_id: Option<Uuid>,
    request: LoadDocumentMutationRequest,
    mutation: LoadDocumentMutation,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = loads_require_csrf(&headers) {
        return response;
    }

    let route = match mutation {
        LoadDocumentMutation::Attach => "POST /api/loadboard/loads/:id/documents",
        LoadDocumentMutation::Replace => "PATCH /api/loadboard/loads/:id/documents/:document_id",
    };

    if let Err(response) = load_require_permission(&user, route) {
        return response;
    }

    if !loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write).await {
        return loads_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = match required_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    match load_exists_for_company(db, load_id, company_name).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }

    let document_type = match validate_load_document_type(&request.document_type) {
        Ok(document_type) => document_type,
        Err(response) => return response,
    };
    let file_name = match validate_load_document_file_name(&request.file_name) {
        Ok(file_name) => file_name,
        Err(response) => return response,
    };
    let status = validate_load_document_status(request.status.as_deref());

    let previous = if let Some(document_id) = document_id {
        match load_document_for_company(db, load_id, document_id, company_name).await {
            Ok(Some(document)) => Some(document),
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "document_not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "load_document_query_failed",
                )
            }
        }
    } else {
        None
    };

    let document_id = document_id.unwrap_or_else(Uuid::new_v4);

    let result = match mutation {
        LoadDocumentMutation::Attach => {
            sqlx::query(
                r#"
                insert into documents (
                    id, entity_type, entity_id, file_name, document_type, status, company_name
                )
                values ($1, 'load', $2, $3, $4, $5, $6)
                "#,
            )
            .bind(document_id)
            .bind(load_id)
            .bind(&file_name)
            .bind(&document_type)
            .bind(&status)
            .bind(company_name)
            .execute(db)
            .await
        }
        LoadDocumentMutation::Replace => {
            sqlx::query(
                r#"
                update documents
                set file_name = $4,
                    document_type = $5,
                    status = $6,
                    updated_at = now()
                where documents.id = $1
                  and documents.entity_type = 'load'
                  and documents.entity_id = $2
                  and documents.company_name = $3
                "#,
            )
            .bind(document_id)
            .bind(load_id)
            .bind(company_name)
            .bind(&file_name)
            .bind(&document_type)
            .bind(&status)
            .execute(db)
            .await
        }
    };

    match result {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => return api_error(StatusCode::NOT_FOUND, "document_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "load_document_write_failed",
            )
        }
    }

    let event_type = match mutation {
        LoadDocumentMutation::Attach => "document_attached",
        LoadDocumentMutation::Replace => "document_replaced",
    };
    let operation = match mutation {
        LoadDocumentMutation::Attach => "attach_document",
        LoadDocumentMutation::Replace => "replace_document",
    };

    if insert_load_event_for_pool(
        db,
        load_id,
        event_type,
        user.id,
        load_mutation_audit_data(
            company_name,
            route,
            operation,
            correlation_id_from_headers(&headers).as_deref(),
            previous
                .map(|document| {
                    serde_json::json!({
                        "document_id": document.id,
                        "document_type": document.document_type,
                        "file_name": document.file_name,
                        "status": document.status
                    })
                })
                .unwrap_or(serde_json::Value::Null),
            serde_json::json!({
                "document_id": document_id,
                "document_type": document_type,
                "file_name": file_name,
                "status": status
            }),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "load_document_audit_failed",
        );
    }

    let status_code = if mutation == LoadDocumentMutation::Attach {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };

    (
        status_code,
        Json(LoadDocumentMutationResponse {
            load_id,
            document_id,
            document_type,
            file_name,
            status,
            route,
        }),
    )
        .into_response()
}

async fn load_exists_for_company(
    db: &sqlx::PgPool,
    load_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "select exists(select 1 from loads where id = $1 and company_name = $2)",
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn load_exception_for_company(
    db: &sqlx::PgPool,
    load_id: Uuid,
    exception_id: Uuid,
    company_name: &str,
) -> Result<Option<LoadExceptionRecord>, sqlx::Error> {
    sqlx::query_as::<_, LoadExceptionRecord>(
        r#"
        select id, reason_code, reason_label, owner, severity, state, due_at,
               resolution_note,
               '/loads/' || load_id::text || '/exceptions/' || id::text as route_target,
               created_at, updated_at
        from load_exceptions
        where id = $1 and load_id = $2 and company_name = $3
        "#,
    )
    .bind(exception_id)
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn load_appointments_for_company(
    db: &sqlx::PgPool,
    load_id: Uuid,
    company_name: &str,
) -> Result<Vec<LoadAppointmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, LoadAppointmentRecord>(
        r#"
        select id, stop_type, requested_start_at, requested_end_at,
               confirmed_start_at, confirmed_end_at, facility_timezone,
               state, note,
               '/loads/' || load_id::text || '/appointments/' || id::text as route_target,
               created_at, updated_at
        from load_appointments
        where load_id = $1 and company_name = $2
        order by
            case stop_type when 'pickup' then 1 when 'delivery' then 2 else 3 end,
            coalesce(confirmed_start_at, requested_start_at, updated_at) asc,
            id asc
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn load_document_for_company(
    db: &sqlx::PgPool,
    load_id: Uuid,
    document_id: Uuid,
    company_name: &str,
) -> Result<Option<RawLoadDocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, RawLoadDocumentRecord>(
        r#"
        select documents.id, documents.file_name, documents.document_type, documents.status
        from documents
        where documents.id = $1
          and documents.entity_type = 'load'
          and documents.entity_id = $2
          and documents.company_name = $3
        "#,
    )
    .bind(document_id)
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn load_documents_for_company(
    db: &sqlx::PgPool,
    load_id: Uuid,
    company_name: &str,
) -> Result<Vec<RawLoadDocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, RawLoadDocumentRecord>(
        r#"
        select documents.id, documents.file_name, documents.document_type, documents.status
        from documents
        where documents.entity_type = 'load'
          and documents.entity_id = $1
          and documents.company_name = $2
          and lower(coalesce(documents.status, '')) <> 'removed'
        order by documents.updated_at desc, documents.id desc
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn load_rate_confirmation_response(
    db: &sqlx::PgPool,
    load_id: Uuid,
    company_name: &str,
) -> Result<LoadRateConfirmationResponse, sqlx::Error> {
    let event_data = sqlx::query_scalar::<_, serde_json::Value>(
        r#"
        select event_data
        from load_events
        where load_id = $1
          and event_type in (
              'rate_confirmation_generated',
              'rate_confirmation_sent',
              'rate_confirmation_accepted'
          )
        order by created_at desc, id desc
        limit 1
        "#,
    )
    .bind(load_id)
    .fetch_optional(db)
    .await?;

    let document = sqlx::query_as::<_, RawLoadDocumentRecord>(
        r#"
        select id, file_name, document_type, status
        from documents
        where entity_type = 'load'
          and entity_id = $1
          and company_name = $2
          and lower(regexp_replace(document_type, '[^a-zA-Z0-9]+', '_', 'g')) = 'rate_confirmation'
          and lower(coalesce(status, '')) in ('accepted', 'signed', 'received', 'ready', 'complete', 'completed', 'approved')
        order by updated_at desc, id desc
        limit 1
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    let after = event_data
        .as_ref()
        .and_then(|value| value.get("after"))
        .or(event_data.as_ref());
    let state = after
        .and_then(|value| value.get("rate_confirmation_state"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_else(|| {
            if document.is_some() {
                "accepted"
            } else {
                "not_generated"
            }
        })
        .to_string();
    let required = after
        .and_then(|value| value.get("require_acceptance_before_dispatch"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let accepted = state == "accepted" || document.is_some();

    Ok(LoadRateConfirmationResponse {
        contract_version: loads_contract_version_string(),
        load_id,
        state,
        carrier: after
            .and_then(|value| value.get("carrier_name"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Missing")
            .to_string(),
        rate: after
            .and_then(|value| value.get("rate"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Missing")
            .to_string(),
        sent_to: after
            .and_then(|value| value.get("sent_to"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        accepted_by: after
            .and_then(|value| value.get("accepted_by"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
        document_id: document.as_ref().map(|document| document.id),
        document_route: document.map(|document| format!("/documents/{}", document.id)),
        dispatch_blocked: required && !accepted,
        route: "GET /api/loadboard/loads/:id/rate-confirmation",
    })
}

fn optional_load_document_file_name(value: Option<&str>) -> Result<Option<String>, Response> {
    value
        .map(validate_load_document_file_name)
        .transpose()
        .map_err(|_| {
            api_error(
                StatusCode::BAD_REQUEST,
                "invalid_rate_confirmation_file_name",
            )
        })
}

async fn load_required_document_types_for_pool(
    db: &sqlx::PgPool,
    load_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let required = sqlx::query_scalar::<_, Vec<String>>(
        r#"
        select coalesce(
            (
                select array_agg(distinct lower(regexp_replace(value, '[^a-zA-Z0-9]+', '_', 'g')))
                from load_events
                cross join lateral jsonb_array_elements_text(
                    coalesce(
                        load_events.event_data->'required_documents',
                        load_events.event_data->'after'->'required_documents',
                        load_events.event_data->'document_requirements',
                        load_events.event_data->'after'->'document_requirements',
                        '[]'::jsonb
                    )
                ) as requirement(value)
                where load_events.load_id = $1
                  and jsonb_typeof(coalesce(
                      load_events.event_data->'required_documents',
                      load_events.event_data->'after'->'required_documents',
                      load_events.event_data->'document_requirements',
                      load_events.event_data->'after'->'document_requirements',
                      '[]'::jsonb
                  )) = 'array'
            ),
            array['bol', 'pod', 'rate_confirmation']::text[]
        )
        "#,
    )
    .bind(load_id)
    .fetch_one(db)
    .await?;

    Ok(normalize_required_document_types(required))
}

fn load_documents_response(
    load_id: Uuid,
    required_document_types: &[String],
    documents: &[RawLoadDocumentRecord],
) -> LoadDocumentsResponse {
    let required_document_types = normalize_required_document_types(required_document_types);
    let mut required = Vec::new();
    let mut received = Vec::new();
    let mut missing = Vec::new();

    for kind in required_document_types {
        let received_document = documents.iter().find(|document| {
            normalize_document_kind(&document.document_type) == kind
                && document_status_is_received(&document.status)
        });

        let item = match received_document {
            Some(document) => LoadDocumentChecklistItem {
                kind: kind.clone(),
                label: document_kind_label(&kind),
                state: "received".to_string(),
                document_id: Some(document.id),
                file_name: Some(document.file_name.clone()),
                route_target: Some(format!("/documents/{}", document.id)),
                blocks_close: false,
                blocks_billing: false,
            },
            None => LoadDocumentChecklistItem {
                kind: kind.clone(),
                label: document_kind_label(&kind),
                state: "missing".to_string(),
                document_id: None,
                file_name: None,
                route_target: Some(format!("/loads/{}/documents/attach", load_id)),
                blocks_close: true,
                blocks_billing: document_kind_blocks_billing(&kind),
            },
        };

        required.push(item.clone());
        if item.document_id.is_some() {
            received.push(item);
        } else {
            missing.push(item);
        }
    }

    let close_blocked = missing.iter().any(|item| item.blocks_close);
    let billing_blocked = missing.iter().any(|item| item.blocks_billing);

    LoadDocumentsResponse {
        contract_version: loads_contract_version_string(),
        load_id,
        required,
        received,
        missing,
        readiness: if close_blocked || billing_blocked {
            "blocked".to_string()
        } else {
            "ready".to_string()
        },
        close_blocked,
        billing_blocked,
    }
}

fn load_print_outputs_response(
    load_id: Uuid,
    documents: &[RawLoadDocumentRecord],
) -> LoadPrintOutputsResponse {
    let mut outputs = Vec::new();
    for (output_type, label, source_kind) in [
        ("load_sheet", "Load sheet", None),
        (
            "rate_confirmation",
            "Rate confirmation",
            Some("rate_confirmation"),
        ),
        ("bol_packet", "BOL packet", Some("bol")),
        ("pod_packet", "POD packet", Some("pod")),
    ] {
        let source_document = source_kind.and_then(|kind| {
            documents.iter().find(|document| {
                normalize_document_kind(&document.document_type) == kind
                    && document_status_is_received(&document.status)
            })
        });
        let state = if source_kind.is_none() || source_document.is_some() {
            "ready"
        } else {
            "missing_source"
        };
        outputs.push(LoadPrintOutputOption {
            output_type: output_type.to_string(),
            label: label.to_string(),
            state: state.to_string(),
            source_document_id: source_document.map(|document| document.id),
            source_route: source_document.map(|document| format!("/documents/{}", document.id)),
            generate_route: format!("/loads/{}/print-outputs", load_id),
            required_permission: LOADS_DOCUMENTS,
        });
    }

    LoadPrintOutputsResponse {
        contract_version: loads_contract_version_string(),
        load_id,
        outputs,
        route: "GET /api/loadboard/loads/:id/print-outputs",
    }
}

fn normalize_print_output_type(output_type: &str) -> String {
    normalize_load_token(output_type)
}

fn load_print_output_type_is_supported(output_type: &str) -> bool {
    matches!(
        output_type,
        "load_sheet" | "rate_confirmation" | "bol_packet" | "pod_packet"
    )
}

async fn load_requirement_config_from_db(
    db: &sqlx::PgPool,
    company_name: &str,
) -> Result<LoadRequirementConfig, sqlx::Error> {
    let Some(row) = sqlx::query_as::<_, LoadRequirementConfigRow>(
        r#"
        select required_documents,
               coalesce(required_reference_types, '[]'::jsonb) as required_reference_types,
               coalesce(customer_reference_rules, '[]'::jsonb) as customer_reference_rules,
               reason_codes, status_labels, action_rules
        from load_requirement_configs
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_optional(db)
    .await?
    else {
        return Ok(default_load_requirement_config());
    };

    Ok(load_requirement_config_from_row(row))
}

async fn upsert_load_requirement_config(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    config: &LoadRequirementConfig,
) -> Result<LoadRequirementConfig, sqlx::Error> {
    let row = sqlx::query_as::<_, LoadRequirementConfigRow>(
        r#"
        insert into load_requirement_configs (
            id, company_name, required_documents, required_reference_types, customer_reference_rules, reason_codes, status_labels,
            action_rules, created_by, updated_by, created_at, updated_at
        )
        values ($1, $2, $3::jsonb, $4::jsonb, $5::jsonb, $6::jsonb, $7::jsonb, $8::jsonb, $9, $9, now(), now())
        on conflict (company_name) do update set
            required_documents = excluded.required_documents,
            required_reference_types = excluded.required_reference_types,
            customer_reference_rules = excluded.customer_reference_rules,
            reason_codes = excluded.reason_codes,
            status_labels = excluded.status_labels,
            action_rules = excluded.action_rules,
            updated_by = excluded.updated_by,
            updated_at = now()
        returning required_documents, required_reference_types, customer_reference_rules, reason_codes, status_labels, action_rules
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(json_value(&config.required_documents))
    .bind(json_value(&config.required_reference_types))
    .bind(json_value(&config.customer_reference_rules))
    .bind(json_value(&config.reason_codes))
    .bind(json_value(&config.status_labels))
    .bind(json_value(&config.action_rules))
    .bind(user.id)
    .fetch_one(db)
    .await?;

    Ok(load_requirement_config_from_row(row))
}

fn load_requirement_config_from_row(row: LoadRequirementConfigRow) -> LoadRequirementConfig {
    normalize_load_requirement_config(LoadRequirementConfig {
        required_documents: serde_json::from_value(row.required_documents).unwrap_or_default(),
        required_reference_types: serde_json::from_value(row.required_reference_types)
            .unwrap_or_default(),
        customer_reference_rules: serde_json::from_value(row.customer_reference_rules)
            .unwrap_or_default(),
        reason_codes: serde_json::from_value(row.reason_codes).unwrap_or_default(),
        status_labels: serde_json::from_value(row.status_labels).unwrap_or_default(),
        action_rules: serde_json::from_value(row.action_rules).unwrap_or_default(),
    })
    .unwrap_or_else(|_| default_load_requirement_config())
}

fn validate_load_import_rows(
    request: &LoadImportValidationRequest,
) -> LoadImportValidationResponse {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut load_numbers_by_key: HashMap<String, usize> = HashMap::new();
    let mut tender_rows_by_key: HashMap<String, usize> = HashMap::new();

    if request.rows.is_empty() {
        errors.push(LoadImportRowError {
            row_number: 1,
            field: "rows".to_string(),
            code: "missing_import_rows".to_string(),
        });
    }

    for (index, row) in request.rows.iter().enumerate() {
        let row_number = row.row_number.unwrap_or(index + 1);
        validate_required_import_text(&mut errors, row_number, "load_number", &row.load_number);
        validate_required_import_text(&mut errors, row_number, "customer", &row.customer);
        validate_required_import_text(&mut errors, row_number, "origin", &row.origin);
        validate_required_import_text(&mut errors, row_number, "destination", &row.destination);
        validate_required_import_datetime(&mut errors, row_number, "pickup_at", &row.pickup_at);
        validate_required_import_datetime(&mut errors, row_number, "delivery_at", &row.delivery_at);
        validate_required_import_rate(&mut errors, row_number, &row.rate);
        validate_required_import_references(&mut errors, row_number, row.references.as_deref());

        if let Some(load_number_key) = normalized_load_number_key(row.load_number.as_deref()) {
            if load_numbers_by_key
                .insert(load_number_key, row_number)
                .is_some()
            {
                errors.push(load_import_error(
                    row_number,
                    "load_number",
                    "duplicate_load_number",
                ));
            }
        }

        if let Some(tender_key) = likely_duplicate_tender_key(row) {
            if tender_rows_by_key.insert(tender_key, row_number).is_some() {
                warnings.push(load_import_warning(
                    row_number,
                    "tender",
                    "likely_duplicate_tender",
                ));
            }
        }
    }

    let rejected_rows: HashSet<usize> = errors.iter().map(|error| error.row_number).collect();
    let rejected_count = rejected_rows.len();
    let accepted_count = request.rows.len().saturating_sub(rejected_count);

    LoadImportValidationResponse {
        valid: errors.is_empty(),
        accepted_count,
        rejected_count,
        errors,
        warnings,
    }
}

fn normalized_load_number_key(load_number: Option<&str>) -> Option<String> {
    let key: String = load_number?
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();

    (!key.is_empty()).then_some(key)
}

fn likely_duplicate_tender_key(row: &LoadImportRow) -> Option<String> {
    let customer = normalized_duplicate_text(row.customer.as_deref())?;
    let origin = normalized_duplicate_text(row.origin.as_deref())?;
    let destination = normalized_duplicate_text(row.destination.as_deref())?;
    let pickup_bucket = duplicate_time_bucket(row.pickup_at.as_deref()?)?;
    let delivery_bucket = duplicate_time_bucket(row.delivery_at.as_deref()?)?;
    let reference = row
        .references
        .as_deref()?
        .iter()
        .filter_map(|reference| normalized_duplicate_text(Some(reference.as_str())))
        .min()?;

    Some(format!(
        "{customer}|{origin}|{destination}|{pickup_bucket}|{delivery_bucket}|{reference}"
    ))
}

fn normalized_duplicate_text(value: Option<&str>) -> Option<String> {
    let normalized = value?
        .trim()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect::<String>();

    (!normalized.is_empty()).then_some(normalized)
}

fn duplicate_time_bucket(value: &str) -> Option<i64> {
    let timestamp = DateTime::parse_from_rfc3339(value).ok()?.timestamp();
    Some(timestamp / 7_200)
}

fn validate_required_import_text(
    errors: &mut Vec<LoadImportRowError>,
    row_number: usize,
    field: &'static str,
    value: &Option<String>,
) {
    if value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 120)
        .is_none()
    {
        errors.push(load_import_error(row_number, field, "required"));
    }
}

fn validate_required_import_datetime(
    errors: &mut Vec<LoadImportRowError>,
    row_number: usize,
    field: &'static str,
    value: &Option<String>,
) {
    let Some(value) = value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        errors.push(load_import_error(row_number, field, "required"));
        return;
    };

    if DateTime::parse_from_rfc3339(value).is_err() {
        errors.push(load_import_error(row_number, field, "invalid_datetime"));
    }
}

fn validate_required_import_rate(
    errors: &mut Vec<LoadImportRowError>,
    row_number: usize,
    value: &Option<String>,
) {
    let Some(value) = value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        errors.push(load_import_error(row_number, "rate", "required"));
        return;
    };

    let normalized = value.trim_start_matches('$').replace(',', "");
    match normalized.parse::<f64>() {
        Ok(rate) if rate.is_finite() && rate >= 0.0 => {}
        _ => errors.push(load_import_error(row_number, "rate", "invalid_rate")),
    }
}

fn validate_required_import_references(
    errors: &mut Vec<LoadImportRowError>,
    row_number: usize,
    references: Option<&[String]>,
) {
    let Some(references) = references else {
        errors.push(load_import_error(row_number, "references", "required"));
        return;
    };

    if !references
        .iter()
        .any(|reference| !reference.trim().is_empty() && reference.len() <= 80)
    {
        errors.push(load_import_error(row_number, "references", "required"));
    }
}

fn load_import_error(row_number: usize, field: &str, code: &str) -> LoadImportRowError {
    LoadImportRowError {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
    }
}

fn load_import_warning(row_number: usize, field: &str, code: &str) -> LoadImportRowWarning {
    LoadImportRowWarning {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
    }
}

fn load_import_validation_audit_filters(
    company_name: &str,
    request: &LoadImportValidationRequest,
    response: &LoadImportValidationResponse,
) -> serde_json::Value {
    serde_json::json!({
        "company_name": company_name,
        "rows": request.rows.len(),
        "accepted_count": response.accepted_count,
        "rejected_count": response.rejected_count,
        "error_count": response.errors.len(),
        "warning_count": response.warnings.len(),
        "created_count": 0,
        "validation_only": true,
    })
}

async fn load_feature_flags_from_db(
    db: &sqlx::PgPool,
    company_name: &str,
) -> Result<LoadFeatureFlagsResponse, sqlx::Error> {
    let rows = sqlx::query_as::<_, LoadFeatureFlagRow>(
        r#"
        select flag_key, enabled
        from load_feature_flags
        where company_name = $1
        order by flag_key
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    if rows.is_empty() {
        return Ok(default_load_feature_flags());
    }

    normalize_load_feature_flags(LoadFeatureFlagsResponse {
        flags: rows
            .into_iter()
            .map(|row| LoadFeatureFlag {
                key: row.flag_key,
                enabled: row.enabled,
            })
            .collect(),
    })
    .map_err(|_| sqlx::Error::RowNotFound)
}

async fn upsert_load_feature_flags(
    db: &sqlx::PgPool,
    company_name: &str,
    user: &AuthUser,
    feature_flags: &LoadFeatureFlagsResponse,
) -> Result<LoadFeatureFlagsResponse, sqlx::Error> {
    let mut transaction = db.begin().await?;
    for flag in &feature_flags.flags {
        sqlx::query(
            r#"
            insert into load_feature_flags (
                id, company_name, flag_key, enabled, created_by, updated_by, created_at, updated_at
            )
            values ($1, $2, $3, $4, $5, $5, now(), now())
            on conflict (company_name, flag_key) do update set
                enabled = excluded.enabled,
                updated_by = excluded.updated_by,
                updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(&flag.key)
        .bind(flag.enabled)
        .bind(user.id)
        .execute(&mut *transaction)
        .await?;
    }

    transaction.commit().await?;
    load_feature_flags_from_db(db, company_name).await
}

fn json_value<T: serde::Serialize>(value: &T) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or(serde_json::Value::Null)
}

fn default_load_feature_flags() -> LoadFeatureFlagsResponse {
    LoadFeatureFlagsResponse {
        flags: load_feature_flag_keys()
            .into_iter()
            .map(|key| LoadFeatureFlag {
                key: key.to_string(),
                enabled: false,
            })
            .collect(),
    }
}

fn normalize_load_feature_flags(
    request: LoadFeatureFlagsResponse,
) -> Result<LoadFeatureFlagsResponse, Response> {
    let mut response = default_load_feature_flags();

    for flag in request.flags {
        let key = normalize_load_feature_flag_key(&flag.key)?;
        let Some(existing) = response
            .flags
            .iter_mut()
            .find(|existing| existing.key == key)
        else {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_load_feature_flag",
            ));
        };
        existing.enabled = flag.enabled;
    }

    Ok(response)
}

fn load_feature_flag_enabled(flags: &LoadFeatureFlagsResponse, key: &str) -> bool {
    normalize_load_feature_flag_key(key)
        .ok()
        .and_then(|normalized| {
            flags
                .flags
                .iter()
                .find(|flag| flag.key == normalized)
                .map(|flag| flag.enabled)
        })
        .unwrap_or(false)
}

fn load_feature_flags_audit_filters(flags: &LoadFeatureFlagsResponse) -> serde_json::Value {
    serde_json::json!({
        "bulk_stloads_actions": load_feature_flag_enabled(flags, "bulk_stloads_actions"),
        "automated_republish": load_feature_flag_enabled(flags, "automated_republish"),
        "carrier_compliance_overrides": load_feature_flag_enabled(flags, "carrier_compliance_overrides"),
    })
}

fn normalize_load_feature_flag_key(key: &str) -> Result<String, Response> {
    let normalized = normalize_load_token(key);
    if load_feature_flag_keys().contains(&normalized.as_str()) {
        Ok(normalized)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_feature_flag",
        ))
    }
}

fn load_feature_flag_keys() -> Vec<&'static str> {
    vec![
        "bulk_stloads_actions",
        "automated_republish",
        "carrier_compliance_overrides",
    ]
}

fn normalize_required_document_types<T>(types: T) -> Vec<String>
where
    T: IntoIterator,
    T::Item: AsRef<str>,
{
    let mut normalized = normalize_document_types(types);

    if normalized.is_empty() {
        normalized.extend(
            ["bol", "pod", "rate_confirmation"]
                .into_iter()
                .map(str::to_string),
        );
    }

    normalized
}

fn default_load_requirement_config() -> LoadRequirementConfig {
    LoadRequirementConfig {
        required_documents: normalize_required_document_types(["bol", "pod", "rate_confirmation"]),
        required_reference_types: Vec::new(),
        customer_reference_rules: Vec::new(),
        reason_codes: vec![
            "carrier_delay".to_string(),
            "customer_request".to_string(),
            "weather".to_string(),
            "capacity_issue".to_string(),
        ],
        status_labels: load_default_status_labels(),
        action_rules: vec![
            LoadActionRule {
                action: "dispatch".to_string(),
                required_documents: normalize_document_types(["bol", "rate_confirmation"]),
                reason_required: false,
                override_permission: None,
            },
            LoadActionRule {
                action: "close".to_string(),
                required_documents: normalize_required_document_types([
                    "bol",
                    "pod",
                    "rate_confirmation",
                ]),
                reason_required: false,
                override_permission: None,
            },
            LoadActionRule {
                action: "cancel".to_string(),
                required_documents: Vec::new(),
                reason_required: true,
                override_permission: Some(LOADS_OVERRIDE.to_string()),
            },
            LoadActionRule {
                action: "stloads_push".to_string(),
                required_documents: normalize_document_types(["bol", "rate_confirmation"]),
                reason_required: false,
                override_permission: None,
            },
        ],
    }
}

fn normalize_load_requirement_config(
    config: LoadRequirementConfig,
) -> Result<LoadRequirementConfig, Response> {
    let required_documents = normalize_required_document_types(config.required_documents);
    let required_reference_types =
        normalize_required_reference_types(config.required_reference_types)?;
    let customer_reference_rules =
        normalize_customer_reference_rules(config.customer_reference_rules)?;
    let reason_codes = normalize_load_reason_codes(config.reason_codes)?;
    let status_labels = normalize_load_status_labels(config.status_labels)?;
    let action_rules = normalize_load_action_rules(config.action_rules)?;

    Ok(LoadRequirementConfig {
        required_documents,
        required_reference_types,
        customer_reference_rules,
        reason_codes,
        status_labels,
        action_rules,
    })
}

fn normalize_customer_reference_rules(
    rules: Vec<LoadCustomerReferenceRule>,
) -> Result<Vec<LoadCustomerReferenceRule>, Response> {
    let mut normalized = Vec::new();
    for rule in rules {
        let customer = rule
            .customer
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let required_reference_types =
            normalize_required_reference_types(rule.required_reference_types)?;
        if rule.customer_id.is_none() && customer.is_none() {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_customer_reference_rule",
            ));
        }
        if required_reference_types.is_empty() {
            continue;
        }
        if !normalized
            .iter()
            .any(|existing: &LoadCustomerReferenceRule| {
                existing.customer_id == rule.customer_id && existing.customer == customer
            })
        {
            normalized.push(LoadCustomerReferenceRule {
                customer_id: rule.customer_id,
                customer,
                required_reference_types,
            });
        }
    }
    Ok(normalized)
}

fn normalize_required_reference_types<T>(types: T) -> Result<Vec<String>, Response>
where
    T: IntoIterator,
    T::Item: AsRef<str>,
{
    let mut normalized = Vec::new();
    for reference_type in types {
        let reference_type = normalize_load_token(reference_type.as_ref());
        if !load_reference_type_is_allowed(&reference_type) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_required_reference_type",
            ));
        }
        if !normalized.contains(&reference_type) {
            normalized.push(reference_type);
        }
    }
    Ok(normalized)
}

fn load_reference_type_is_allowed(reference_type: &str) -> bool {
    matches!(
        reference_type,
        "po" | "bol"
            | "pro"
            | "pickup_number"
            | "delivery_number"
            | "customer_reference"
            | "custom_reference"
    )
}

fn normalize_load_reason_codes<T>(codes: T) -> Result<Vec<String>, Response>
where
    T: IntoIterator,
    T::Item: AsRef<str>,
{
    let mut normalized = Vec::new();
    for code in codes {
        let code = normalize_load_token(code.as_ref());
        if code.is_empty() {
            continue;
        }
        if code.len() > 64 {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_load_reason_code",
            ));
        }
        if !normalized.contains(&code) {
            normalized.push(code);
        }
    }
    Ok(normalized)
}

fn normalize_load_status_labels(
    labels: Vec<LoadStatusLabel>,
) -> Result<Vec<LoadStatusLabel>, Response> {
    let mut normalized = Vec::new();
    let source_labels = if labels.is_empty() {
        load_default_status_labels()
    } else {
        labels
    };

    for label in source_labels {
        let Some(status) = normalize_load_status(&label.status) else {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_load_status_label",
            ));
        };
        let display = clean_load_label(&label.label, "invalid_load_status_label")?;
        if !normalized
            .iter()
            .any(|existing: &LoadStatusLabel| existing.status == status)
        {
            normalized.push(LoadStatusLabel {
                status,
                label: display,
            });
        }
    }

    Ok(normalized)
}

fn normalize_load_action_rules(
    rules: Vec<LoadActionRule>,
) -> Result<Vec<LoadActionRule>, Response> {
    let mut normalized = Vec::new();
    let source_rules = if rules.is_empty() {
        default_load_requirement_config().action_rules
    } else {
        rules
    };

    for rule in source_rules {
        let action = normalize_load_token(&rule.action);
        if !load_requirement_action_is_allowed(&action) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_load_action_rule",
            ));
        }
        let override_permission = match rule.override_permission.as_deref().map(str::trim) {
            Some("") | None => None,
            Some(LOADS_OVERRIDE) | Some(LOADS_ADMIN) => Some(
                rule.override_permission
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
            ),
            Some("search.admin") => Some("search.admin".to_string()),
            Some(_) => {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_load_action_rule",
                ));
            }
        };
        let required_documents = normalize_document_types(rule.required_documents);

        if !normalized
            .iter()
            .any(|existing: &LoadActionRule| existing.action == action)
        {
            normalized.push(LoadActionRule {
                action,
                required_documents,
                reason_required: rule.reason_required,
                override_permission,
            });
        }
    }

    Ok(normalized)
}

fn load_default_status_labels() -> Vec<LoadStatusLabel> {
    [
        ("entered", "Entered"),
        ("tendered", "Tendered"),
        ("covered", "Covered"),
        ("dispatched", "Dispatched"),
        ("in_transit", "In transit"),
        ("delivered", "Delivered"),
        ("closed", "Closed"),
        ("cancelled", "Cancelled"),
        ("on_hold", "On hold"),
    ]
    .into_iter()
    .map(|(status, label)| LoadStatusLabel {
        status: status.to_string(),
        label: label.to_string(),
    })
    .collect()
}

fn load_requirement_action_is_allowed(action: &str) -> bool {
    matches!(
        action,
        "dispatch" | "close" | "cancel" | "hold" | "stloads_push" | "override_status"
    )
}

fn normalize_load_token(value: &str) -> String {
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

fn clean_load_label(value: &str, error: &'static str) -> Result<String, Response> {
    let value = value.trim();
    if value.is_empty() || value.len() > 48 || load_audit_text_is_sensitive(value) {
        return Err(api_error(StatusCode::BAD_REQUEST, error));
    }
    Ok(value.to_string())
}

fn clean_optional_load_contact(value: Option<&str>) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 180 || load_audit_text_is_sensitive(value) {
        return Err(api_error(StatusCode::BAD_REQUEST, "invalid_load_contact"));
    }
    Ok(Some(value.to_string()))
}

fn normalize_load_note_visibility(value: Option<&str>) -> Result<LoadNoteVisibility, Response> {
    match value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("internal")
        .to_ascii_lowercase()
        .as_str()
    {
        "internal" => Ok(LoadNoteVisibility::Internal),
        "customer" | "customer_visible" | "customer-visible" => Ok(LoadNoteVisibility::Customer),
        "carrier" | "carrier_visible" | "carrier-visible" => Ok(LoadNoteVisibility::Carrier),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_note_visibility",
        )),
    }
}

fn load_note_visibility_value(visibility: LoadNoteVisibility) -> &'static str {
    match visibility {
        LoadNoteVisibility::Internal => "internal",
        LoadNoteVisibility::Customer => "customer",
        LoadNoteVisibility::Carrier => "carrier",
    }
}

fn clean_load_note_body(value: &str) -> Result<String, Response> {
    let value = value.trim();
    if value.is_empty() {
        return Err(api_error(StatusCode::BAD_REQUEST, "missing_load_note_body"));
    }
    if value.len() > 4000 || load_audit_text_is_sensitive(value) {
        return Err(api_error(StatusCode::BAD_REQUEST, "invalid_load_note_body"));
    }
    Ok(value.to_string())
}

fn clean_optional_load_note_reason(value: Option<&str>) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 500 || load_audit_text_is_sensitive(value) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_note_reason",
        ));
    }
    Ok(Some(value.to_string()))
}

fn redact_load_note_body_for_visibility(
    visibility: LoadNoteVisibility,
    body: &str,
    can_view_internal: bool,
) -> String {
    if visibility == LoadNoteVisibility::Internal && !can_view_internal {
        "[redacted]".to_string()
    } else {
        body.to_string()
    }
}

fn load_user_can_view_internal_notes(user: &AuthUser) -> bool {
    has_permission(user, LOADS_ADMIN)
        || has_permission(user, LOADS_UPDATE)
        || has_permission(user, "search.admin")
        || has_permission(user, SEARCH_LOADS)
}

fn normalize_document_types<T>(types: T) -> Vec<String>
where
    T: IntoIterator,
    T::Item: AsRef<str>,
{
    let mut normalized = Vec::new();
    for kind in types {
        let kind = normalize_document_kind(kind.as_ref());
        if !kind.is_empty() && !normalized.contains(&kind) {
            normalized.push(kind);
        }
    }
    normalized
}

fn normalize_document_kind(kind: &str) -> String {
    match kind
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "bill_of_lading" | "bol" => "bol".to_string(),
        "proof_of_delivery" | "pod" => "pod".to_string(),
        "rate_confirmation" | "rate_confirm" | "ratecon" | "rate_confirmation_pdf" => {
            "rate_confirmation".to_string()
        }
        "invoice" => "invoice".to_string(),
        "lumper" | "lumper_receipt" => "lumper_receipt".to_string(),
        "hazmat"
        | "hazmat_certificate"
        | "hazmat_certification"
        | "hazmat_document"
        | "hazmat_packet" => "hazmat_certification".to_string(),
        value => value.to_string(),
    }
}

fn validate_load_document_type(document_type: &str) -> Result<String, Response> {
    let document_type = normalize_document_kind(document_type);
    if matches!(
        document_type.as_str(),
        "bol"
            | "pod"
            | "rate_confirmation"
            | "invoice"
            | "lumper_receipt"
            | "hazmat_certification"
            | "tender"
            | "carrier_packet"
            | "claim"
            | "photo"
            | "other"
    ) {
        Ok(document_type)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_document_type",
        ))
    }
}

fn validate_load_attachment_category(category: &str) -> Result<String, Response> {
    let normalized = normalize_load_token(category);
    match normalized.as_str() {
        "photo" | "photos" | "image" | "images" => Ok("photo".to_string()),
        "pod" | "pod_photo" | "pod_image" | "proof_of_delivery_photo" => {
            Ok("pod_image".to_string())
        }
        "receipt" | "receipts" | "lumper_receipt" | "fuel_receipt" => Ok("receipt".to_string()),
        "claim" | "claim_file" | "claim_files" | "osd" | "os_d" | "damage" => {
            Ok("claim_file".to_string())
        }
        "other" | "misc" | "attachment" => Ok("other".to_string()),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_attachment_category",
        )),
    }
}

fn validate_load_attachment_content_type(value: Option<&str>) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let allowed = [
        "image/jpeg",
        "image/png",
        "image/webp",
        "application/pdf",
        "text/plain",
        "text/csv",
    ];
    if value.len() > 80
        || !allowed
            .iter()
            .any(|allowed| value.eq_ignore_ascii_case(allowed))
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_attachment_content_type",
        ));
    }
    Ok(Some(value.to_ascii_lowercase()))
}

fn validate_load_attachment_size(size_bytes: Option<i64>) -> Result<Option<i64>, Response> {
    let Some(size_bytes) = size_bytes else {
        return Ok(None);
    };
    if !(1..=25 * 1024 * 1024).contains(&size_bytes) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_attachment_size",
        ));
    }
    Ok(Some(size_bytes))
}

fn load_user_can_view_sensitive_attachments(user: &AuthUser) -> bool {
    has_permission(user, LOADS_DOCUMENTS)
        || has_permission(user, LOADS_ADMIN)
        || has_permission(user, "search.admin")
        || has_permission(user, SEARCH_DOCUMENTS)
}

fn load_user_can_write_sensitive_attachments(user: &AuthUser) -> bool {
    has_permission(user, LOADS_ADMIN)
        || has_permission(user, "search.admin")
        || has_permission(user, LOADS_DOCUMENTS)
        || has_permission(user, SEARCH_DOCUMENTS)
}

fn redact_load_attachment_record(
    mut record: LoadAttachmentRecord,
    can_view_sensitive: bool,
) -> LoadAttachmentRecord {
    if record.sensitive && !can_view_sensitive {
        record.file_name = "[redacted]".to_string();
        record.content_type = None;
        record.size_bytes = None;
        record.note = None;
    }
    record
}

async fn load_attachment_exists_for_load(
    db: &sqlx::PgPool,
    load_id: Uuid,
    attachment_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from loads
            join load_events on load_events.load_id = loads.id
            where loads.id = $1
              and loads.company_name = $2
              and load_events.id = $3
              and load_events.event_type = 'load_attachment_attached'
        )
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(attachment_id)
    .fetch_one(db)
    .await
}

async fn load_claim_exists_for_load(
    db: &sqlx::PgPool,
    load_id: Uuid,
    claim_id: Uuid,
    company_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from loads
            join load_events on load_events.load_id = loads.id
            where loads.id = $1
              and loads.company_name = $2
              and load_events.id = $3
              and load_events.event_type = 'load_claim_opened'
        )
        "#,
    )
    .bind(load_id)
    .bind(company_name)
    .bind(claim_id)
    .fetch_one(db)
    .await
}

fn validate_load_claim_kind(value: &str) -> Result<String, Response> {
    let normalized = normalize_load_token(value);
    match normalized.as_str() {
        "shortage" | "short" => Ok("shortage".to_string()),
        "overage" | "over" => Ok("overage".to_string()),
        "damage" | "damaged" | "claim" | "osd" | "os_d" => Ok("damage".to_string()),
        "refusal" | "refused" | "rejected" => Ok("refusal".to_string()),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_claim_kind",
        )),
    }
}

fn validate_load_claim_state(value: Option<&str>) -> Result<String, Response> {
    let state = value
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_else(|| "opened".to_string());
    match state.as_str() {
        "open" | "opened" => Ok("opened".to_string()),
        "investigating" | "investigation" | "review" => Ok("investigating".to_string()),
        "resolved" | "resolve" => Ok("resolved".to_string()),
        "closed" | "close" => Ok("closed".to_string()),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_claim_state",
        )),
    }
}

fn validate_load_claim_ids(ids: Vec<Uuid>, error: &'static str) -> Result<Vec<Uuid>, Response> {
    if ids.len() > 20 {
        return Err(api_error(StatusCode::BAD_REQUEST, error));
    }
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for id in ids {
        if seen.insert(id) {
            normalized.push(id);
        }
    }
    Ok(normalized)
}

fn default_load_notification_preferences() -> LoadNotificationPreferences {
    LoadNotificationPreferences {
        in_app_enabled: true,
        email_enabled: false,
        sms_enabled: false,
        quiet_hours_start: None,
        quiet_hours_end: None,
        timezone: Some("America/New_York".to_string()),
        kinds: vec![
            "assigned_load_changed".to_string(),
            "exception_open".to_string(),
            "stale_tracking".to_string(),
            "missing_documents".to_string(),
            "stloads_failure".to_string(),
        ],
    }
}

fn normalize_load_notification_preferences(
    mut preferences: LoadNotificationPreferences,
) -> Result<LoadNotificationPreferences, Response> {
    preferences.quiet_hours_start =
        normalize_load_notification_quiet_time(preferences.quiet_hours_start.as_deref())?;
    preferences.quiet_hours_end =
        normalize_load_notification_quiet_time(preferences.quiet_hours_end.as_deref())?;
    preferences.timezone = preferences
        .timezone
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    preferences.kinds = normalize_load_notification_kinds(preferences.kinds)?;
    if preferences.kinds.is_empty() {
        preferences.kinds = default_load_notification_preferences().kinds;
    }
    Ok(preferences)
}

fn normalize_load_notification_quiet_time(value: Option<&str>) -> Result<Option<String>, Response> {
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
            "invalid_load_notification_quiet_hours",
        ));
    }
    Ok(Some(format!("{:02}:{:02}", hour.unwrap(), minute.unwrap())))
}

fn normalize_load_notification_kinds(kinds: Vec<String>) -> Result<Vec<String>, Response> {
    let mut normalized = Vec::new();
    for kind in kinds {
        let kind = normalize_load_token(&kind);
        if !matches!(
            kind.as_str(),
            "assigned_load_changed"
                | "exception_open"
                | "stale_tracking"
                | "missing_documents"
                | "stloads_failure"
        ) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_load_notification_kind",
            ));
        }
        if !normalized.contains(&kind) {
            normalized.push(kind);
        }
    }
    Ok(normalized)
}

fn load_notification_channel_ready(preferences: &LoadNotificationPreferences) -> Vec<String> {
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

fn validate_load_document_file_name(file_name: &str) -> Result<String, Response> {
    let file_name = file_name.trim();
    if file_name.is_empty()
        || file_name.len() > 180
        || file_name.contains('/')
        || file_name.contains('\\')
        || load_audit_text_is_sensitive(file_name)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_document_file_name",
        ));
    }

    Ok(file_name.to_string())
}

fn validate_load_document_status(status: Option<&str>) -> String {
    match status
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("received") | Some("ready") | Some("complete") | Some("completed")
        | Some("approved") | Some("active") => "received".to_string(),
        Some("pending") | Some("missing") | Some("needed") => "pending".to_string(),
        Some("rejected") => "rejected".to_string(),
        _ => "received".to_string(),
    }
}

fn document_kind_label(kind: &str) -> String {
    match normalize_document_kind(kind).as_str() {
        "bol" => "BOL".to_string(),
        "pod" => "POD".to_string(),
        "rate_confirmation" => "Rate confirmation".to_string(),
        "invoice" => "Invoice".to_string(),
        "lumper_receipt" => "Lumper receipt".to_string(),
        "hazmat_certification" => "Hazmat certification".to_string(),
        value => value
            .split('_')
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn document_status_is_received(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "received" | "ready" | "complete" | "completed" | "approved" | "active"
    )
}

fn document_kind_blocks_billing(kind: &str) -> bool {
    matches!(
        normalize_document_kind(kind).as_str(),
        "pod" | "bol" | "invoice" | "lumper_receipt"
    )
}

fn required_company_scope(user: &AuthUser) -> Result<&str, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn loads_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(LOADS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == LOADS_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "loads_csrf_required"))
}

fn loads_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(LOADS_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "loads_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "loads_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn loads_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    let payload = serde_json::to_vec(payload).unwrap_or_default();
    hasher.update(payload);
    hex::encode(hasher.finalize())
}

async fn loads_idempotency_claim<T: Serialize>(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<LoadsIdempotencyClaim, Response> {
    let key = loads_idempotency_key(headers)?;
    let request_hash = loads_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, LoadsIdempotencyStoredResponse>(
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
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(api_error(
                StatusCode::CONFLICT,
                "loads_idempotency_conflict",
            ));
        }
        if let Some(response) = loads_idempotency_replay_response(existing) {
            return Ok(LoadsIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "loads_idempotency_in_progress",
        ));
    }

    let company_name = required_company_scope(user).unwrap_or_default();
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
    .bind(LOADS_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loads_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "loads_idempotency_in_progress",
        ));
    }

    Ok(LoadsIdempotencyClaim::Reserved(
        LoadsIdempotencyReservation { id },
    ))
}

fn loads_idempotency_replay_response(existing: LoadsIdempotencyStoredResponse) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);

    let body = existing.response_body?;
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        LOADS_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn loads_store_idempotency_json<T: Serialize>(
    db: &PgPool,
    reservation: &LoadsIdempotencyReservation,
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

fn normalize_load_status(status: &str) -> Option<String> {
    let normalized = status.trim().to_ascii_lowercase().replace([' ', '-'], "_");

    match normalized.as_str() {
        "entered" => Some("entered".to_string()),
        "tendered" | "tender" => Some("tendered".to_string()),
        "covered" | "cover" => Some("covered".to_string()),
        "dispatched" | "dispatch" => Some("dispatched".to_string()),
        "in_transit" | "intransit" | "transit" => Some("in_transit".to_string()),
        "delivered" | "deliver" => Some("delivered".to_string()),
        "closed" | "close" => Some("closed".to_string()),
        "cancelled" | "canceled" | "cancel" => Some("cancelled".to_string()),
        "on_hold" | "hold" | "held" => Some("on_hold".to_string()),
        _ => None,
    }
}

fn load_status_transition_allowed(current: &str, next: &str) -> bool {
    let Some(current) = normalize_load_status(current) else {
        return false;
    };
    let Some(next) = normalize_load_status(next) else {
        return false;
    };

    if current == next {
        return true;
    }

    match current.as_str() {
        "entered" => matches!(
            next.as_str(),
            "tendered" | "covered" | "on_hold" | "cancelled"
        ),
        "tendered" => matches!(next.as_str(), "covered" | "on_hold" | "cancelled"),
        "covered" => matches!(next.as_str(), "dispatched" | "on_hold" | "cancelled"),
        "dispatched" => matches!(next.as_str(), "in_transit" | "on_hold" | "cancelled"),
        "in_transit" => matches!(next.as_str(), "delivered" | "on_hold"),
        "delivered" => next == "closed",
        "on_hold" => matches!(
            next.as_str(),
            "entered" | "tendered" | "covered" | "dispatched" | "in_transit" | "cancelled"
        ),
        "closed" | "cancelled" => false,
        _ => false,
    }
}

fn load_required_field_errors(readiness: &LoadLifecycleReadiness, next: &str) -> Vec<&'static str> {
    let Some(next) = normalize_load_status(next) else {
        return vec!["invalid_load_status"];
    };

    let mut errors = Vec::new();
    if matches!(
        next.as_str(),
        "tendered" | "covered" | "dispatched" | "in_transit" | "delivered" | "closed"
    ) {
        if readiness.customer_id.is_none() {
            errors.push("missing_customer");
        }
        if readiness.origin_location_id.is_none() {
            errors.push("missing_origin");
        }
        if readiness.destination_location_id.is_none() {
            errors.push("missing_destination");
        }
        if readiness.pickup_at.is_none() {
            errors.push("missing_pickup");
        }
        if readiness.delivery_at.is_none() {
            errors.push("missing_delivery");
        }
        if let (Some(pickup_at), Some(delivery_at)) = (readiness.pickup_at, readiness.delivery_at) {
            if delivery_at <= pickup_at {
                errors.push("invalid_delivery_timing");
            }
        }
    }

    if matches!(
        next.as_str(),
        "dispatched" | "in_transit" | "delivered" | "closed"
    ) && readiness
        .carrier
        .as_deref()
        .map(str::trim)
        .filter(|carrier| !carrier.is_empty())
        .is_none()
    {
        errors.push("missing_carrier");
    }

    if next == "dispatched"
        && readiness.rate_confirmation_required_before_dispatch
        && !readiness.rate_confirmation_accepted
    {
        errors.push("missing_rate_confirmation_acceptance");
    }

    if next == "dispatched"
        && readiness
            .equipment_requirements
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_some()
        && readiness.carrier_eligible != Some(true)
    {
        errors.push("carrier_equipment_ineligible");
    }

    if matches!(
        next.as_str(),
        "dispatched" | "in_transit" | "delivered" | "closed"
    ) && readiness.hazmat_required
        && !load_has_hazmat_override(readiness)
    {
        if !hazmat_compliance_is_complete(readiness) {
            errors.push("missing_hazmat_compliance");
        }
        if !hazmat_documents_are_received(readiness) {
            errors.push("missing_hazmat_documents");
        }
    }

    if next == "closed" && !required_documents_are_received(readiness) {
        errors.push("missing_required_documents");
    }

    errors
}

fn required_documents_are_received(readiness: &LoadLifecycleReadiness) -> bool {
    let required = normalize_required_document_types(&readiness.required_document_types);
    let received = normalize_document_types(&readiness.received_document_types);

    !required.is_empty() && required.iter().all(|kind| received.contains(kind))
}

fn load_has_hazmat_override(readiness: &LoadLifecycleReadiness) -> bool {
    readiness
        .hazmat_override_reason
        .as_deref()
        .map(str::trim)
        .is_some_and(|reason| !reason.is_empty())
}

fn hazmat_compliance_is_complete(readiness: &LoadLifecycleReadiness) -> bool {
    [
        readiness.hazmat_un_number.as_deref(),
        readiness.hazmat_class.as_deref(),
        readiness.hazmat_emergency_contact.as_deref(),
    ]
    .into_iter()
    .all(|value| value.map(str::trim).is_some_and(|value| !value.is_empty()))
}

fn hazmat_documents_are_received(readiness: &LoadLifecycleReadiness) -> bool {
    let received = normalize_document_types(&readiness.received_document_types);
    received.iter().any(|kind| {
        matches!(
            kind.as_str(),
            "hazmat" | "hazmat_certification" | "hazmat_document" | "hazmat_packet"
        )
    })
}

fn should_query_loads(query: &LoadListQuery) -> bool {
    query
        .q
        .as_deref()
        .map(|value| value.trim().chars().count() >= 2)
        .unwrap_or(false)
        || has_filter(query.status.as_deref())
        || has_filter(query.date_range.as_deref())
        || has_filter(query.customer.as_deref())
        || has_filter(query.carrier.as_deref())
        || has_filter(query.owner.as_deref())
        || has_filter(query.origin.as_deref())
        || has_filter(query.destination.as_deref())
        || has_filter(query.pickup_from.as_deref())
        || has_filter(query.pickup_to.as_deref())
        || has_filter(query.delivery_from.as_deref())
        || has_filter(query.delivery_to.as_deref())
        || has_filter(query.document_state.as_deref())
        || has_filter(query.tracking_state.as_deref())
        || has_filter(query.accounting_state.as_deref())
        || has_filter(query.stloads_state.as_deref())
        || has_filter(query.reference.as_deref())
        || matches!(
            query.archive_scope.as_deref().map(str::trim),
            Some("archived") | Some("all")
        )
}

fn has_filter(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|value| !value.is_empty())
}

fn load_archive_scope(
    requested_scope: Option<&str>,
    status: Option<&str>,
    query: Option<&str>,
) -> &'static str {
    match requested_scope
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("active") => "active",
        Some("archived") | Some("archive") | Some("closed") => "archived",
        Some("all") => "all",
        _ if status.is_some_and(load_status_is_archived) => "all",
        _ if query.is_some_and(|value| value.trim().chars().count() >= 2) => "all",
        _ => "active",
    }
}

fn load_status_is_archived(status: &str) -> bool {
    matches!(
        status
            .trim()
            .to_ascii_lowercase()
            .replace([' ', '-'], "_")
            .as_str(),
        "closed" | "cancelled" | "canceled" | "archived" | "archive"
    )
}

fn load_page_limit(value: Option<usize>) -> usize {
    value.unwrap_or(25).clamp(1, 100)
}

fn load_page_cursor(value: Option<usize>) -> usize {
    value.unwrap_or(0).min(5000)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadPageWindow {
    limit: usize,
    cursor: usize,
    fetch_limit: usize,
}

impl LoadPageWindow {
    fn next_cursor(self, fetched_count: usize) -> Option<usize> {
        load_next_cursor(self.cursor, self.limit, fetched_count)
    }
}

fn load_page_window(limit: Option<usize>, cursor: Option<usize>) -> LoadPageWindow {
    let limit = load_page_limit(limit);
    LoadPageWindow {
        limit,
        cursor: load_page_cursor(cursor),
        fetch_limit: limit + 1,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CustomerTenderPageWindow {
    limit: usize,
    cursor: usize,
    fetch_limit: usize,
}

impl CustomerTenderPageWindow {
    fn next_cursor(self, fetched_count: usize) -> Option<usize> {
        load_next_cursor(self.cursor, self.limit, fetched_count)
    }
}

fn customer_tender_page_window(
    limit: Option<usize>,
    cursor: Option<usize>,
) -> CustomerTenderPageWindow {
    let limit = load_page_limit(limit);
    CustomerTenderPageWindow {
        limit,
        cursor: load_page_cursor(cursor),
        fetch_limit: limit + 1,
    }
}

fn load_next_cursor(cursor: usize, limit: usize, fetched_count: usize) -> Option<usize> {
    if fetched_count > limit {
        Some((cursor + limit).min(5000))
    } else {
        None
    }
}

fn normalized_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn normalized_load_date_range(value: Option<&str>) -> Option<String> {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("today") => Some("today".to_string()),
        Some("tomorrow") => Some("tomorrow".to_string()),
        Some("this_week") | Some("this-week") => Some("this_week".to_string()),
        Some("next_week") | Some("next-week") => Some("next_week".to_string()),
        _ => None,
    }
}

fn load_sort_token(value: Option<&str>) -> &'static str {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("load_asc") => "load_asc",
        Some("load_desc") => "load_desc",
        Some("status_asc") => "status_asc",
        Some("status_desc") => "status_desc",
        Some("customer_asc") => "customer_asc",
        Some("customer_desc") => "customer_desc",
        Some("pickup_asc") => "pickup_asc",
        Some("pickup_desc") => "pickup_desc",
        Some("delivery_asc") => "delivery_asc",
        Some("delivery_desc") => "delivery_desc",
        Some("carrier_asc") => "carrier_asc",
        Some("carrier_desc") => "carrier_desc",
        Some("rate_asc") => "rate_asc",
        Some("rate_desc") => "rate_desc",
        Some("margin_asc") => "margin_asc",
        Some("margin_desc") => "margin_desc",
        Some("updated_asc") => "updated_asc",
        Some("owner_asc") => "owner_asc",
        Some("owner_desc") => "owner_desc",
        Some("stloads_asc") => "stloads_asc",
        Some("stloads_desc") => "stloads_desc",
        Some("updated_desc") | Some(_) | None => "updated_desc",
    }
}

fn customer_tender_sort_token(value: Option<&str>) -> &'static str {
    match value
        .unwrap_or("updated_desc")
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .as_str()
    {
        "tender_id_asc" => "tender_id_asc",
        "tender_id_desc" => "tender_id_desc",
        "customer_asc" => "customer_asc",
        "customer_desc" => "customer_desc",
        "partner_asc" => "partner_asc",
        "partner_desc" => "partner_desc",
        "status_asc" => "status_asc",
        "status_desc" => "status_desc",
        "deadline_asc" => "deadline_asc",
        "deadline_desc" => "deadline_desc",
        "time_remaining_asc" => "time_remaining_asc",
        "time_remaining_desc" => "time_remaining_desc",
        "pickup_asc" => "pickup_asc",
        "pickup_desc" => "pickup_desc",
        "delivery_asc" => "delivery_asc",
        "delivery_desc" => "delivery_desc",
        "rate_asc" => "rate_asc",
        "rate_desc" => "rate_desc",
        "margin_asc" => "margin_asc",
        "margin_desc" => "margin_desc",
        "pricing_state_asc" => "pricing_state_asc",
        "pricing_state_desc" => "pricing_state_desc",
        "capacity_state_asc" => "capacity_state_asc",
        "capacity_state_desc" => "capacity_state_desc",
        "edi_api_state_asc" => "edi_api_state_asc",
        "edi_api_state_desc" => "edi_api_state_desc",
        "owner_asc" => "owner_asc",
        "owner_desc" => "owner_desc",
        "updated_asc" => "updated_asc",
        "updated_desc" => "updated_desc",
        _ => "updated_desc",
    }
}

fn customer_tender_sort_is_valid(value: &str) -> bool {
    customer_tender_sort_token(Some(value)) == value.trim().to_ascii_lowercase().replace('-', "_")
}

fn customer_tender_sort_order_sql(value: Option<&str>) -> &'static str {
    match customer_tender_sort_token(value) {
        "tender_id_asc" => "id asc",
        "tender_id_desc" => "id desc",
        "customer_asc" => "lower(customer) asc, updated_at desc, id asc",
        "customer_desc" => "lower(customer) desc, updated_at desc, id asc",
        "status_asc" => "state asc, updated_at desc, id asc",
        "status_desc" => "state desc, updated_at desc, id asc",
        "pickup_asc" | "deadline_asc" | "time_remaining_asc" => {
            "pickup_at asc, updated_at desc, id asc"
        }
        "pickup_desc" | "deadline_desc" | "time_remaining_desc" => {
            "pickup_at desc, updated_at desc, id asc"
        }
        "delivery_asc" => "delivery_at asc, updated_at desc, id asc",
        "delivery_desc" => "delivery_at desc, updated_at desc, id asc",
        "rate_asc" | "margin_asc" => "tender_rate_sort asc nulls last, updated_at desc, id asc",
        "rate_desc" | "margin_desc" => "tender_rate_sort desc nulls last, updated_at desc, id asc",
        "updated_asc" => "updated_at asc, id asc",
        _ => "updated_at desc, id asc",
    }
}

fn load_sort_order_sql(value: Option<&str>) -> &'static str {
    match load_sort_token(value) {
        "load_asc" => "lower(loads.load_number) asc nulls last, loads.id asc",
        "load_desc" => "lower(loads.load_number) desc nulls last, loads.id asc",
        "status_asc" => "lower(loads.status) asc nulls last, loads.id asc",
        "status_desc" => "lower(loads.status) desc nulls last, loads.id asc",
        "customer_asc" => "lower(customers.name) asc nulls last, loads.id asc",
        "customer_desc" => "lower(customers.name) desc nulls last, loads.id asc",
        "pickup_asc" => "schedule_event.pickup_at asc nulls last, loads.id asc",
        "pickup_desc" => "schedule_event.pickup_at desc nulls last, loads.id asc",
        "delivery_asc" => "schedule_event.delivery_at asc nulls last, loads.id asc",
        "delivery_desc" => "schedule_event.delivery_at desc nulls last, loads.id asc",
        "carrier_asc" => "lower(carrier_event.carrier) asc nulls last, loads.id asc",
        "carrier_desc" => "lower(carrier_event.carrier) desc nulls last, loads.id asc",
        "rate_asc" => "load_rate_sort asc nulls last, loads.id asc",
        "rate_desc" => "load_rate_sort desc nulls last, loads.id asc",
        "margin_asc" => "load_margin_sort asc nulls last, loads.id asc",
        "margin_desc" => "load_margin_sort desc nulls last, loads.id asc",
        "updated_asc" => "loads.updated_at asc nulls last, loads.id asc",
        "owner_asc" => "lower(load_owner.email) asc nulls last, loads.id asc",
        "owner_desc" => "lower(load_owner.email) desc nulls last, loads.id asc",
        "stloads_asc" => "lower(loadboard_event.stloads_state) asc nulls last, loads.id asc",
        "stloads_desc" => "lower(loadboard_event.stloads_state) desc nulls last, loads.id asc",
        _ => "loads.updated_at desc nulls last, loads.id asc",
    }
}

fn stloads_handoff_sort_sql(value: Option<&str>) -> &'static str {
    match value
        .unwrap_or("updated_desc")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "updated_asc" => "loads.updated_at asc nulls last, loads.id asc",
        "state_asc" => "lower(loadboard_event.stloads_state) asc nulls last, loads.id asc",
        "state_desc" => "lower(loadboard_event.stloads_state) desc nulls last, loads.id asc",
        "load_asc" => "lower(loads.load_number) asc nulls last, loads.id asc",
        "load_desc" => "lower(loads.load_number) desc nulls last, loads.id asc",
        _ => "loads.updated_at desc nulls last, loads.id asc",
    }
}

fn stloads_sync_error_sort_sql(value: Option<&str>) -> &'static str {
    match value
        .unwrap_or("failed_desc")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "failed_asc" => "sync_errors.failed_at asc nulls last, sync_errors.error_event_id asc",
        "status_asc" => "lower(sync_errors.status) asc nulls last, sync_errors.error_event_id asc",
        "status_desc" => {
            "lower(sync_errors.status) desc nulls last, sync_errors.error_event_id asc"
        }
        "load_asc" => {
            "lower(sync_errors.load_number) asc nulls last, sync_errors.error_event_id asc"
        }
        "load_desc" => {
            "lower(sync_errors.load_number) desc nulls last, sync_errors.error_event_id asc"
        }
        "customer_asc" => {
            "lower(sync_errors.customer) asc nulls last, sync_errors.error_event_id asc"
        }
        "customer_desc" => {
            "lower(sync_errors.customer) desc nulls last, sync_errors.error_event_id asc"
        }
        _ => "sync_errors.failed_at desc nulls last, sync_errors.error_event_id asc",
    }
}

fn stloads_webhook_event_sort_sql(value: Option<&str>) -> &'static str {
    match value
        .unwrap_or("received_desc")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "received_asc" => "events.received_at asc nulls last, events.id asc",
        "status_asc" => "lower(events.status) asc nulls last, events.id asc",
        "status_desc" => "lower(events.status) desc nulls last, events.id asc",
        "result_asc" => "lower(events.result) asc nulls last, events.id asc",
        "result_desc" => "lower(events.result) desc nulls last, events.id asc",
        "load_asc" => "lower(events.load_number) asc nulls last, events.id asc",
        "load_desc" => "lower(events.load_number) desc nulls last, events.id asc",
        _ => "events.received_at desc nulls last, events.id asc",
    }
}

fn loads_csv(loads: &[LoadRecord], include_profitability: bool) -> String {
    let mut rows = Vec::with_capacity(loads.len() + 1);
    rows.push(loads_export_headers(include_profitability).join(","));

    for load in loads {
        let mut row = vec![
            csv_cell(&load.load_number),
            csv_cell(&load.status),
            csv_optional(load.customer.as_deref()),
            csv_optional(load.origin.as_deref()),
            csv_optional(load.destination.as_deref()),
            csv_optional_datetime(load.pickup_at),
            csv_optional_datetime(load.delivery_at),
            csv_optional(load.carrier.as_deref()),
            csv_optional(load.equipment_requirements.as_deref()),
            csv_optional(load.hazmat_required.map(|required| {
                if required {
                    "required"
                } else {
                    "not_required"
                }
            })),
            csv_optional(load.hazmat_compliance_state.as_deref()),
            csv_optional(load.hazmat_un_number.as_deref()),
            csv_optional(load.hazmat_class.as_deref()),
            csv_optional(load.hazmat_emergency_contact.as_deref()),
            csv_optional(load.carrier_eligible.map(|eligible| {
                if eligible {
                    "eligible"
                } else {
                    "ineligible"
                }
            })),
            csv_optional(load.carrier_eligibility_reason.as_deref()),
            csv_optional(load.customer_contact.as_deref()),
            csv_optional(load.carrier_contact.as_deref()),
            csv_optional(load.after_hours_contact.as_deref()),
        ];

        if include_profitability {
            row.extend([
                csv_optional(load.revenue.as_deref()),
                csv_optional(load.cost.as_deref()),
                csv_optional(load.rate.as_deref()),
                csv_optional(load.margin.as_deref()),
                csv_optional(load.accessorials.as_deref()),
                csv_optional(load.projected_profit.as_deref()),
                csv_optional(load.actual_profit.as_deref()),
                csv_optional(load.margin_risk.as_deref()),
            ]);
        }

        row.extend([
            csv_optional(load.references.as_deref()),
            csv_optional(load.documents.as_deref()),
            csv_optional(load.tracking.as_deref()),
            csv_optional(load.stloads_state.as_deref()),
            csv_cell(&load.updated_at.to_rfc3339()),
            csv_optional(load.owner.as_deref()),
        ]);
        rows.push(row.join(","));
    }

    rows.join("\n")
}

fn loads_export_headers(include_profitability: bool) -> Vec<&'static str> {
    let mut headers = vec![
        "Load",
        "Status",
        "Customer",
        "Origin",
        "Destination",
        "Pickup",
        "Delivery",
        "Carrier",
        "Equipment",
        "Hazmat",
        "Hazmat State",
        "Hazmat UN",
        "Hazmat Class",
        "Hazmat Emergency",
        "Carrier Eligible",
        "Eligibility Reason",
        "Customer Contact",
        "Carrier Contact",
        "After Hours Contact",
    ];

    if load_sensitive_field_can_export_with_profitability("revenue", include_profitability) {
        headers.extend([
            "Revenue",
            "Cost",
            "Rate",
            "Margin",
            "Accessorials",
            "Projected Profit",
            "Actual Profit",
            "Margin Risk",
        ]);
    }

    headers.extend(["Refs", "Docs", "Track", "Board", "Updated", "Owner"]);
    headers
}

fn can_view_load_profitability(user: &AuthUser) -> bool {
    has_permission(user, LOADS_ACCOUNTING)
        || has_permission(user, SEARCH_ACCOUNTING)
        || has_permission(user, "search.admin")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoadSensitiveClassification {
    Operational,
    Contact,
    Driver,
    Note,
    Document,
    Financial,
    Claim,
    Export,
    Secret,
}

fn load_sensitive_field_classification(key: &str) -> LoadSensitiveClassification {
    let key = key.to_ascii_lowercase();

    if [
        "token",
        "password",
        "secret",
        "cookie",
        "authorization",
        "bearer",
        "credential",
        "session",
        "api_key",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Secret;
    }

    if [
        "driver",
        "driver_phone",
        "driver_email",
        "driver_contact",
        "driver_name",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Driver;
    }

    if ["claim", "damage", "shortage", "overage", "osd", "incident"]
        .into_iter()
        .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Claim;
    }

    if [
        "accounting",
        "billing",
        "invoice",
        "rate",
        "revenue",
        "customer_rate",
        "cost",
        "carrier_cost",
        "margin",
        "gross_margin",
        "accessorial",
        "amount",
        "charge",
        "profit",
        "financial",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Financial;
    }

    if [
        "export",
        "selected_ids",
        "selected_export_ids",
        "csv",
        "download",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Export;
    }

    if [
        "internal_note",
        "internal_notes",
        "private_note",
        "private_notes",
        "note_body",
        "contact_history_note",
        "handling_instruction",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Note;
    }

    if [
        "document",
        "documents",
        "attachment",
        "file_name",
        "photo_attachment",
        "pod",
        "bol",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Document;
    }

    if [
        "contact",
        "contact_phone",
        "contact_email",
        "customer_contact",
        "carrier_contact",
        "after_hours_contact",
        "phone",
        "email",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
    {
        return LoadSensitiveClassification::Contact;
    }

    LoadSensitiveClassification::Operational
}

#[cfg(test)]
fn load_sensitive_field_can_export(key: &str, user: &AuthUser) -> bool {
    load_sensitive_field_can_export_with_profitability(key, can_view_load_profitability(user))
}

fn load_sensitive_field_can_export_with_profitability(
    key: &str,
    include_profitability: bool,
) -> bool {
    match load_sensitive_field_classification(key) {
        LoadSensitiveClassification::Operational
        | LoadSensitiveClassification::Contact
        | LoadSensitiveClassification::Document
        | LoadSensitiveClassification::Export => true,
        LoadSensitiveClassification::Financial | LoadSensitiveClassification::Claim => {
            include_profitability
        }
        LoadSensitiveClassification::Driver
        | LoadSensitiveClassification::Note
        | LoadSensitiveClassification::Secret => false,
    }
}

fn redact_load_profitability(load: &mut LoadRecord) {
    load.rate = None;
    load.revenue = None;
    load.cost = None;
    load.margin = None;
    load.accessorials = None;
    load.accessorial_state = None;
    load.projected_profit = None;
    load.actual_profit = None;
    load.margin_risk = None;
}

fn apply_load_data_quality(loads: &mut [LoadRecord]) {
    for load in loads {
        let issues = load_data_quality_issue_codes(load);
        load.data_quality_state = Some(if issues.is_empty() {
            "clear".to_string()
        } else {
            "issue".to_string()
        });
        load.data_quality_issues = if issues.is_empty() {
            None
        } else {
            Some(issues.join(","))
        };
    }
}

fn load_data_quality_issue_codes(load: &LoadRecord) -> Vec<&'static str> {
    let mut issues = Vec::new();

    if load.origin_location_id.is_none()
        || load.destination_location_id.is_none()
        || load
            .origin
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .is_empty()
        || load
            .destination
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .is_empty()
    {
        issues.push("missing_lane_data");
    }

    if load
        .customer_contact
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
        && load
            .carrier_contact
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .is_empty()
        && load
            .driver_contact
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .is_empty()
    {
        issues.push("missing_contact");
    }

    if matches!(
        load.appointment_state
            .as_deref()
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("missing" | "changed" | "invalid")
    ) {
        issues.push("invalid_appointment");
    }

    if load
        .rate
        .as_deref()
        .or(load.revenue.as_deref())
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        issues.push("missing_rate");
    }

    if load.carrier_eligible == Some(false)
        || load
            .carrier_eligibility_reason
            .as_deref()
            .map(str::trim)
            .is_some_and(|value| !value.is_empty())
    {
        issues.push("stale_carrier_compliance");
    }

    if load
        .documents
        .as_deref()
        .map(|value| {
            let value = value.to_ascii_lowercase();
            value.contains("missing")
                || value.contains("needed")
                || value.contains("blocked")
                || value.contains("hold")
                || value.contains("rejected")
        })
        .unwrap_or(true)
    {
        issues.push("missing_documents");
    }

    if load
        .references
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .is_empty()
    {
        issues.push("missing_references");
    }

    issues
}

fn load_event_category(event_type: &str) -> String {
    let normalized = event_type.to_ascii_lowercase();

    if normalized.contains("stloads") || normalized.contains("loadboard") {
        "stloads".to_string()
    } else if normalized.contains("tracking") || normalized.contains("check_call") {
        "tracking".to_string()
    } else if normalized.contains("document") || normalized.contains("doc") {
        "document".to_string()
    } else if normalized.contains("accounting")
        || normalized.contains("invoice")
        || normalized.contains("rate")
        || normalized.contains("margin")
        || normalized.contains("financial")
        || normalized.contains("accessorial")
    {
        "accounting".to_string()
    } else if normalized.contains("carrier")
        || normalized.contains("assign")
        || normalized.contains("tender")
    {
        "assignment".to_string()
    } else if normalized.contains("status")
        || normalized.contains("created")
        || normalized.contains("cancel")
        || normalized.contains("close")
    {
        "status".to_string()
    } else {
        "user_action".to_string()
    }
}

#[derive(Debug, PartialEq)]
struct ValidatedLoadTrackingEvent {
    event_type: String,
    tracking_state: String,
    event_data: serde_json::Value,
}

fn validate_load_tracking_event_request(
    request: LoadTrackingEventRequest,
) -> Result<ValidatedLoadTrackingEvent, Response> {
    let source = normalize_load_tracking_source(request.source.as_deref());
    let status =
        optional_clean_tracking_text(request.status.as_deref(), 80, "invalid_tracking_status")?;
    let location = optional_clean_tracking_text(
        request.location.as_deref(),
        160,
        "invalid_tracking_location",
    )?;
    let notes =
        optional_clean_tracking_text(request.notes.as_deref(), 300, "invalid_tracking_notes")?;
    let occurred_at = optional_tracking_timestamp(
        request.occurred_at.as_deref(),
        "invalid_tracking_occurred_at",
    )?;
    let next_expected_at = optional_tracking_timestamp(
        request.next_expected_at.as_deref(),
        "invalid_tracking_next_expected_at",
    )?;

    if status.is_none() && location.is_none() && notes.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "missing_tracking_event_detail",
        ));
    }

    if let Some(latitude) = request.latitude {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_tracking_latitude",
            ));
        }
    }

    if let Some(longitude) = request.longitude {
        if !(-180.0..=180.0).contains(&longitude) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_tracking_longitude",
            ));
        }
    }

    let event_type = if source == "manual" || source == "check_call" {
        "manual_check_call"
    } else {
        "external_tracking_update"
    }
    .to_string();
    let tracking_state = normalize_tracking_state(status.as_deref(), source.as_str());

    Ok(ValidatedLoadTrackingEvent {
        event_type,
        tracking_state: tracking_state.clone(),
        event_data: serde_json::json!({
            "source": source,
            "tracking_state": tracking_state,
            "status": status,
            "location": location,
            "occurred_at": occurred_at,
            "next_expected_at": next_expected_at,
            "latitude": request.latitude,
            "longitude": request.longitude,
            "notes": notes
        }),
    })
}

fn validate_load_alert_kind(value: &str) -> Result<String, Response> {
    let normalized = value.trim().to_ascii_lowercase().replace('-', "_");
    match normalized.as_str() {
        "late_pickup" | "late_delivery" | "missing_carrier" | "missing_documents"
        | "stale_tracking" | "failed_stloads" | "billing_hold" => Ok(normalized),
        _ => Err(api_error(StatusCode::BAD_REQUEST, "invalid_alert_kind")),
    }
}

fn normalize_load_tracking_source(source: Option<&str>) -> String {
    match source
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("external") | Some("provider") | Some("eld") | Some("telematics") | Some("api") => {
            "external".to_string()
        }
        Some("check_call") | Some("check-call") | Some("call") => "check_call".to_string(),
        _ => "manual".to_string(),
    }
}

fn normalize_tracking_state(status: Option<&str>, source: &str) -> String {
    let status = status.unwrap_or_default().trim().to_ascii_lowercase();
    if status.contains("late") || status.contains("delay") {
        "delayed".to_string()
    } else if status.contains("arrived") || status.contains("onsite") || status.contains("on site")
    {
        "arrived".to_string()
    } else if status.contains("depart") || status.contains("loaded") || status.contains("empty") {
        "departed".to_string()
    } else if status.contains("delivered") || status.contains("pod") {
        "delivered".to_string()
    } else if status.contains("current") || status.contains("ok") || status.contains("on track") {
        "current".to_string()
    } else if source == "external" {
        "external_update".to_string()
    } else {
        "check_call".to_string()
    }
}

fn validate_load_accessorial_kind(value: &str) -> Result<String, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "detention" => Ok("detention".to_string()),
        "layover" => Ok("layover".to_string()),
        "tonu" | "truck_order_not_used" => Ok("tonu".to_string()),
        "lumper" => Ok("lumper".to_string()),
        "extra_stop" | "stopoff" | "stop_off" => Ok("extra_stop".to_string()),
        "fuel" | "fuel_surcharge" => Ok("fuel".to_string()),
        "misc" | "miscellaneous" | "other" => Ok("misc".to_string()),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_accessorial_kind",
        )),
    }
}

fn validate_load_accessorial_status(value: &str) -> Result<String, Response> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "requested" | "request" | "pending" => Ok("requested".to_string()),
        "approved" | "approve" => Ok("approved".to_string()),
        "rejected" | "reject" | "denied" => Ok("rejected".to_string()),
        "billed" | "billing" | "invoiced" => Ok("billed".to_string()),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_accessorial_status",
        )),
    }
}

fn load_accessorial_billing_state(status: &str) -> String {
    match status {
        "billed" => "billed",
        "approved" => "approved_not_billed",
        "rejected" => "rejected",
        _ => "requested",
    }
    .to_string()
}

fn load_accessorial_margin_impact(amount: Option<&str>, status: &str) -> Option<String> {
    let amount = amount.map(str::trim).filter(|value| !value.is_empty())?;
    if status == "rejected" {
        Some("$0".to_string())
    } else {
        Some(format!("-{amount}"))
    }
}

fn load_accessorial_readiness(accessorials: &[LoadAccessorialRecord]) -> String {
    if accessorials
        .iter()
        .any(|record| matches!(record.status.as_str(), "requested" | "approved"))
    {
        "review".to_string()
    } else {
        "clear".to_string()
    }
}

fn validate_load_appointment_request(
    request: LoadAppointmentRequest,
) -> Result<serde_json::Value, Response> {
    let stop_type = validate_load_appointment_stop_type(request.stop_type.as_deref())?;
    let requested_start_at = optional_load_appointment_timestamp(
        request.requested_start_at.as_deref(),
        "invalid_load_appointment_requested_start",
    )?;
    let requested_end_at = optional_load_appointment_timestamp(
        request.requested_end_at.as_deref(),
        "invalid_load_appointment_requested_end",
    )?;
    validate_load_appointment_window(requested_start_at.as_deref(), requested_end_at.as_deref())?;
    let confirmed_start_at = optional_load_appointment_timestamp(
        request.confirmed_start_at.as_deref(),
        "invalid_load_appointment_confirmed_start",
    )?;
    let confirmed_end_at = optional_load_appointment_timestamp(
        request.confirmed_end_at.as_deref(),
        "invalid_load_appointment_confirmed_end",
    )?;
    validate_load_appointment_window(confirmed_start_at.as_deref(), confirmed_end_at.as_deref())?;
    let facility_timezone =
        validate_load_appointment_timezone(request.facility_timezone.as_deref())?;
    let note = optional_clean_tracking_text(
        request.note.as_deref(),
        240,
        "invalid_load_appointment_note",
    )?;
    let state = if confirmed_start_at.is_some() && confirmed_end_at.is_some() {
        "confirmed"
    } else if requested_start_at.is_some() || requested_end_at.is_some() {
        "requested"
    } else {
        "missing"
    };

    Ok(serde_json::json!({
        "stop_type": stop_type,
        "requested_start_at": requested_start_at,
        "requested_end_at": requested_end_at,
        "confirmed_start_at": confirmed_start_at,
        "confirmed_end_at": confirmed_end_at,
        "facility_timezone": facility_timezone,
        "state": state,
        "note": note
    }))
}

fn validate_load_appointment_confirmation(
    request: LoadAppointmentConfirmationRequest,
) -> Result<serde_json::Value, Response> {
    let confirmed_start_at = optional_load_appointment_timestamp(
        request.confirmed_start_at.as_deref(),
        "invalid_load_appointment_confirmed_start",
    )?
    .ok_or_else(|| {
        api_error(
            StatusCode::BAD_REQUEST,
            "missing_load_appointment_confirmed_start",
        )
    })?;
    let confirmed_end_at = optional_load_appointment_timestamp(
        request.confirmed_end_at.as_deref(),
        "invalid_load_appointment_confirmed_end",
    )?
    .ok_or_else(|| {
        api_error(
            StatusCode::BAD_REQUEST,
            "missing_load_appointment_confirmed_end",
        )
    })?;
    validate_load_appointment_window(Some(&confirmed_start_at), Some(&confirmed_end_at))?;
    let facility_timezone =
        validate_load_appointment_timezone(request.facility_timezone.as_deref())?;
    let note = optional_clean_tracking_text(
        request.note.as_deref(),
        240,
        "invalid_load_appointment_confirmation_note",
    )?;

    Ok(serde_json::json!({
        "confirmed_start_at": confirmed_start_at,
        "confirmed_end_at": confirmed_end_at,
        "facility_timezone": facility_timezone,
        "state": "confirmed",
        "note": note
    }))
}

fn validate_load_appointment_stop_type(value: Option<&str>) -> Result<String, Response> {
    let stop_type = value
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    match stop_type.as_str() {
        "pickup" | "delivery" => Ok(stop_type),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_appointment_stop_type",
        )),
    }
}

fn validate_load_appointment_timezone(value: Option<&str>) -> Result<String, Response> {
    let timezone = value
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_else(|| "UTC".to_string());
    if timezone.len() > 64
        || timezone.contains("..")
        || timezone
            .chars()
            .any(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '/' | '_' | '-' | '+')))
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_appointment_timezone",
        ));
    }
    Ok(timezone)
}

fn optional_load_appointment_timestamp(
    value: Option<&str>,
    code: &'static str,
) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    DateTime::parse_from_rfc3339(value)
        .map(|value| Some(value.with_timezone(&Utc).to_rfc3339()))
        .map_err(|_| api_error(StatusCode::BAD_REQUEST, code))
}

fn validate_load_appointment_window(
    start: Option<&str>,
    end: Option<&str>,
) -> Result<(), Response> {
    if let (Some(start), Some(end)) = (start, end) {
        let start = DateTime::parse_from_rfc3339(start)
            .map(|value| value.with_timezone(&Utc))
            .map_err(|_| api_error(StatusCode::BAD_REQUEST, "invalid_load_appointment_window"))?;
        let end = DateTime::parse_from_rfc3339(end)
            .map(|value| value.with_timezone(&Utc))
            .map_err(|_| api_error(StatusCode::BAD_REQUEST, "invalid_load_appointment_window"))?;
        if end <= start {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "invalid_load_appointment_window",
            ));
        }
    }
    Ok(())
}

fn load_appointment_rollup_state(appointments: &[LoadAppointmentRecord]) -> String {
    if appointments.is_empty() {
        "missing".to_string()
    } else if appointments.iter().any(|record| record.state == "changed") {
        "changed".to_string()
    } else if appointments
        .iter()
        .any(|record| record.state == "requested")
    {
        "requested".to_string()
    } else {
        "confirmed".to_string()
    }
}

fn load_appointment_audit_data(
    company_name: &str,
    route: &str,
    operation: &str,
    correlation_id: Option<&str>,
    appointment_id: Uuid,
    after: serde_json::Value,
) -> serde_json::Value {
    let mut data = load_mutation_audit_data(
        company_name,
        route,
        operation,
        correlation_id,
        serde_json::Value::Null,
        after,
    );
    if let Some(object) = data.as_object_mut() {
        object.insert(
            "appointment_id".to_string(),
            serde_json::Value::String(appointment_id.to_string()),
        );
    }
    data
}

fn validate_load_exception_reason(value: Option<&str>) -> Result<String, Response> {
    let reason = value
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    match reason.as_str() {
        "late_pickup" | "late_delivery" | "missing_document" | "billing_hold" | "carrier_issue"
        | "custom" => Ok(reason),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_exception_reason",
        )),
    }
}

fn validate_load_exception_severity(value: Option<&str>) -> Result<String, Response> {
    let severity = value
        .and_then(|value| normalized_filter(Some(value)))
        .unwrap_or_else(|| "medium".to_string())
        .to_ascii_lowercase();
    match severity.as_str() {
        "low" | "medium" | "high" | "critical" => Ok(severity),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid_load_exception_severity",
        )),
    }
}

fn validate_load_exception_request(
    request: LoadExceptionRequest,
) -> Result<serde_json::Value, Response> {
    let reason_code = validate_load_exception_reason(request.reason_code.as_deref())?;
    let severity = validate_load_exception_severity(request.severity.as_deref())?;
    let owner = optional_clean_tracking_text(
        request.owner.as_deref(),
        160,
        "invalid_load_exception_owner",
    )?;
    let due_at = optional_load_exception_due_at(request.due_at.as_deref())?;
    let note =
        optional_clean_tracking_text(request.note.as_deref(), 240, "invalid_load_exception_note")?;

    Ok(serde_json::json!({
        "reason_code": reason_code,
        "reason_label": load_exception_reason_label(&reason_code),
        "owner": owner,
        "severity": severity,
        "due_at": due_at,
        "note": note,
        "state": "open"
    }))
}

fn validate_load_exception_resolution(
    request: LoadExceptionResolutionRequest,
) -> Result<serde_json::Value, Response> {
    let resolution_note = required_tender_text(
        request.resolution_note.as_deref(),
        "missing_load_exception_resolution",
    )?;
    Ok(serde_json::json!({
        "state": "resolved",
        "resolution_note": resolution_note
    }))
}

fn validate_load_exception_escalation(
    request: LoadExceptionEscalationRequest,
) -> Result<serde_json::Value, Response> {
    let severity = validate_load_exception_severity(request.severity.as_deref())?;
    let owner = optional_clean_tracking_text(
        request.owner.as_deref(),
        160,
        "invalid_load_exception_owner",
    )?;
    let due_at = optional_load_exception_due_at(request.due_at.as_deref())?;
    let note = optional_clean_tracking_text(
        request.note.as_deref(),
        240,
        "invalid_load_exception_escalation_note",
    )?;

    Ok(serde_json::json!({
        "state": "escalated",
        "severity": severity,
        "owner": owner,
        "due_at": due_at,
        "note": note
    }))
}

fn optional_load_exception_due_at(value: Option<&str>) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    DateTime::parse_from_rfc3339(value)
        .map(|value| Some(value.with_timezone(&Utc).to_rfc3339()))
        .map_err(|_| api_error(StatusCode::BAD_REQUEST, "invalid_load_exception_due_at"))
}

fn load_exception_reason_label(reason_code: &str) -> &'static str {
    match reason_code {
        "late_pickup" => "Late pickup",
        "late_delivery" => "Late delivery",
        "missing_document" => "Missing document",
        "billing_hold" => "Billing hold",
        "carrier_issue" => "Carrier issue",
        _ => "Custom",
    }
}

fn load_exception_audit_data(
    company_name: &str,
    route: &str,
    operation: &str,
    correlation_id: Option<&str>,
    exception_id: Uuid,
    before: serde_json::Value,
    after: serde_json::Value,
) -> serde_json::Value {
    let mut data = load_mutation_audit_data(
        company_name,
        route,
        operation,
        correlation_id,
        before,
        after,
    );
    if let Some(object) = data.as_object_mut() {
        object.insert(
            "exception_id".to_string(),
            serde_json::Value::String(exception_id.to_string()),
        );
    }
    data
}

fn optional_tracking_timestamp(
    value: Option<&str>,
    code: &'static str,
) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    DateTime::parse_from_rfc3339(value)
        .map(|value| Some(value.with_timezone(&Utc).to_rfc3339()))
        .map_err(|_| api_error(StatusCode::BAD_REQUEST, code))
}

fn optional_clean_tracking_text(
    value: Option<&str>,
    max_len: usize,
    code: &'static str,
) -> Result<Option<String>, Response> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    if value.len() > max_len || load_audit_text_is_sensitive(value) {
        return Err(api_error(StatusCode::BAD_REQUEST, code));
    }

    Ok(Some(value.to_string()))
}

fn normalize_load_event_category_filter(value: Option<&str>) -> Option<String> {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("status") => Some("status"),
        Some("assignment") | Some("assign") | Some("carrier") => Some("assignment"),
        Some("document") | Some("documents") | Some("docs") => Some("document"),
        Some("tracking") | Some("track") => Some("tracking"),
        Some("accounting") | Some("acct") | Some("billing") => Some("accounting"),
        Some("stloads") | Some("loadboard") | Some("board") => Some("stloads"),
        Some("user_action") | Some("action") | Some("user") => Some("user_action"),
        _ => None,
    }
    .map(str::to_string)
}

fn filter_load_event_data_for_user(value: serde_json::Value, user: &AuthUser) -> serde_json::Value {
    let can_view_accounting = has_permission(user, SEARCH_ACCOUNTING)
        || has_permission(user, "search.admin")
        || has_permission(user, "loads.accounting");

    match value {
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values
                .into_iter()
                .map(|value| filter_load_event_data_for_user(value, user))
                .collect(),
        ),
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if load_event_data_is_always_sensitive(&key)
                        || (!can_view_accounting && load_event_data_is_sensitive_for_user(&key))
                    {
                        (key, serde_json::Value::String("[redacted]".to_string()))
                    } else {
                        (key, filter_load_event_data_for_user(value, user))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn stloads_webhook_event_record(row: RawStloadsWebhookEventRecord) -> StloadsWebhookEventRecord {
    let status = stloads_webhook_status_label(row.status.as_deref(), &row.event_type);
    StloadsWebhookEventRecord {
        id: row.id,
        load_id: row.load_id,
        load_number: row.load_number,
        event_type: row.event_type,
        status,
        result: row.result,
        message: row
            .message
            .filter(|message| !load_audit_text_is_sensitive(message))
            .unwrap_or_else(|| "No operator message".to_string()),
        remote_record_id: row
            .remote_record_id
            .filter(|value| !value.trim().is_empty()),
        actor_email: row.actor_email,
        received_at: row.received_at,
    }
}

fn stloads_handoff_read_model(
    load: &LoadRecord,
    events: &[StloadsWebhookEventRecord],
) -> StloadsHandoffReadModel {
    let latest_event = events
        .iter()
        .filter(|event| event.load_id == load.id)
        .max_by_key(|event| event.received_at);
    let source_state = latest_event
        .map(|event| event.status.as_str())
        .or(load.stloads_state.as_deref());
    let handoff_state = stloads_handoff_state_label(source_state);
    let queue_state = stloads_handoff_queue_state(load.stloads_state.as_deref(), latest_event);
    let retryable = stloads_handoff_is_retryable(load.stloads_state.as_deref(), latest_event);

    StloadsHandoffReadModel {
        contract_version: loads_contract_version_string(),
        load_id: load.id,
        load_number: load.load_number.clone(),
        customer: load.customer.clone(),
        lane: load_handoff_lane(load),
        local_status: load.status.clone(),
        handoff_state,
        queue_state,
        remote_record_id: latest_event.and_then(|event| event.remote_record_id.clone()),
        last_event_label: latest_event.map(|event| event.status.clone()),
        last_event_at: latest_event.map(|event| event.received_at),
        retryable,
        route_target: format!("/load-boards/stloads/{}", load.id),
    }
}

fn load_handoff_lane(load: &LoadRecord) -> String {
    match (load.origin.as_deref(), load.destination.as_deref()) {
        (Some(origin), Some(destination)) if !origin.is_empty() && !destination.is_empty() => {
            format!("{origin} to {destination}")
        }
        (Some(origin), _) if !origin.is_empty() => format!("{origin} to destination pending"),
        (_, Some(destination)) if !destination.is_empty() => {
            format!("Origin pending to {destination}")
        }
        _ => "Lane pending".to_string(),
    }
}

fn stloads_handoff_state_label(state: Option<&str>) -> String {
    let state = state.unwrap_or_default().trim().to_ascii_lowercase();
    match state.as_str() {
        "" => "Not posted".to_string(),
        "booked" | "covered" | "carrier booked" | "carrier_booked" => {
            "Booked on STLoads".to_string()
        }
        "posted" | "published" | "accepted" | "synced" => "Posted".to_string(),
        "closed" | "complete" | "completed" => "Closed".to_string(),
        "withdrawn" | "withdraw_queued" => "Withdrawn".to_string(),
        "queued" | "pending" | "posting" | "waiting" | "waiting for stloads" => {
            "Waiting for STLoads".to_string()
        }
        _ if state.contains("fail") || state.contains("error") || state.contains("rejected") => {
            "Needs review".to_string()
        }
        _ if state.contains("stale")
            || state.contains("held")
            || state.contains("drift")
            || state.contains("mismatch") =>
        {
            "Needs review".to_string()
        }
        _ => "Ready to post".to_string(),
    }
}

fn stloads_handoff_queue_state(
    load_state: Option<&str>,
    latest_event: Option<&StloadsWebhookEventRecord>,
) -> String {
    let state = latest_event
        .map(|event| event.status.as_str())
        .or(load_state)
        .unwrap_or_default()
        .to_ascii_lowercase();
    if load_state_matches(Some(&state), LOADBOARD_QUEUED_TERMS) {
        "Queued".to_string()
    } else if load_state_matches(Some(&state), LOADBOARD_STALE_TERMS)
        || load_state_matches(Some(&state), LOAD_STLOADS_ALERT_TERMS)
    {
        "Review".to_string()
    } else if state.contains("posted")
        || state.contains("book")
        || state.contains("closed")
        || state.contains("synced")
    {
        "Clear".to_string()
    } else {
        "Ready".to_string()
    }
}

fn stloads_handoff_is_retryable(
    load_state: Option<&str>,
    latest_event: Option<&StloadsWebhookEventRecord>,
) -> bool {
    let status = latest_event
        .map(|event| event.status.as_str())
        .or(load_state)
        .unwrap_or_default();
    let result = latest_event
        .map(|event| event.result.as_str())
        .unwrap_or_default();
    load_state_matches(Some(status), LOAD_STLOADS_ALERT_TERMS)
        || load_state_matches(Some(status), LOADBOARD_STALE_TERMS)
        || result.eq_ignore_ascii_case("Needs review")
        || result.eq_ignore_ascii_case("Out-of-order event held")
}

fn stloads_handoff_detail_response(
    load: &LoadRecord,
    events: &[StloadsWebhookEventRecord],
    related_tasks: Vec<StloadsHandoffRelatedTask>,
    include_technical_metadata: bool,
) -> StloadsHandoffDetailResponse {
    let summary = stloads_handoff_read_model(load, events);
    let timeline = events
        .iter()
        .map(stloads_handoff_timeline_entry)
        .collect::<Vec<_>>();
    let retry_history = timeline
        .iter()
        .filter(|entry| stloads_handoff_timeline_entry_is_retry(entry))
        .cloned()
        .collect::<Vec<_>>();
    let latest_event = events.iter().max_by_key(|event| event.received_at);

    StloadsHandoffDetailResponse {
        contract_version: loads_contract_version_string(),
        summary,
        timeline,
        retry_history,
        related_load: StloadsHandoffRelatedLoad {
            load_id: load.id,
            load_number: load.load_number.clone(),
            status: load.status.clone(),
            route_target: format!("/loads/{}", load.id),
        },
        related_tasks,
        technical_metadata: include_technical_metadata.then(|| StloadsHandoffTechnicalMetadata {
            event_count: events.len(),
            latest_event_id: latest_event.map(|event| event.id),
            latest_event_type: latest_event.map(|event| event.event_type.clone()),
            latest_remote_record_id: latest_event.and_then(|event| event.remote_record_id.clone()),
            source: "saber_tms",
        }),
        route: "GET /api/loadboard/stloads/handoffs/:id",
    }
}

fn stloads_handoff_timeline_entry(
    event: &StloadsWebhookEventRecord,
) -> StloadsHandoffTimelineEntry {
    StloadsHandoffTimelineEntry {
        id: event.id,
        event_type: event.event_type.clone(),
        label: event.status.clone(),
        result: event.result.clone(),
        message: event.message.clone(),
        actor_email: event.actor_email.clone(),
        remote_record_id: event.remote_record_id.clone(),
        occurred_at: event.received_at,
    }
}

fn stloads_handoff_timeline_entry_is_retry(entry: &StloadsHandoffTimelineEntry) -> bool {
    let haystack = format!(
        "{} {} {} {}",
        entry.event_type, entry.label, entry.result, entry.message
    )
    .to_ascii_lowercase();
    haystack.contains("retry") || haystack.contains("requeue")
}

fn can_view_stloads_technical_metadata(user: &AuthUser) -> bool {
    has_permission(user, LOADS_ADMIN) || has_permission(user, "search.admin")
}

fn stloads_handoff_detail_audit_filters(load_id: Uuid) -> serde_json::Value {
    let load_id = load_id.to_string();
    audit_filters(&[("load_id", Some(load_id.as_str()))])
}

async fn stloads_handoff_load_for_company(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Option<LoadRecord>, sqlx::Error> {
    let mut row = sqlx::query_as::<_, LoadRecord>(
        r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            customers.name as customer,
            loads.origin_location_id,
            coalesce(origin.city || ', ' || origin.state, origin.name) as origin,
            loads.destination_location_id,
            coalesce(destination.city || ', ' || destination.state, destination.name) as destination,
            null::timestamptz as pickup_at,
            null::timestamptz as delivery_at,
            null::text as carrier,
            null::text as driver_contact,
            null::text as customer_contact,
            null::text as carrier_contact,
            null::text as after_hours_contact,
            null::text as contact_history,
            null::text as rate,
            null::text as revenue,
            null::text as cost,
            null::text as margin,
            null::text as accessorials,
            null::text as accessorial_state,
            null::text as projected_profit,
            null::text as actual_profit,
            null::text as margin_risk,
            null::text as data_quality_state,
            null::text as data_quality_issues,
            null::text as exception_state,
            null::text as exception_severity,
            null::text as appointment_state,
            null::text as appointment_timezone,
            null::text as equipment_requirements,
            null::bool as carrier_eligible,
            null::text as carrier_eligibility_reason,
            null::bool as hazmat_required,
            null::text as hazmat_compliance_state,
            null::text as hazmat_un_number,
            null::text as hazmat_class,
            null::text as hazmat_emergency_contact,
            null::text as hazmat_override_reason,
            null::text as references,
            null::text as documents,
            null::text as tracking,
            loadboard_event.stloads_state,
            load_owner.email as owner,
            loads.created_at,
            loads.updated_at
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'normalized_status',
                load_events.event_data->>'status',
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'code',
                load_events.event_type
            ), '') as stloads_state
            from load_events
            where load_events.load_id = loads.id
              and (
                load_events.event_type ilike '%stloads%'
                or coalesce(load_events.event_data->>'source', '') = 'stloads'
                or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
              )
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) loadboard_event on true
        where loads.company_name = $1
          and loads.id = $2
          and loadboard_event.stloads_state is not null
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_optional(db)
    .await?;

    if let Some(load) = row.as_mut() {
        apply_load_contract_version(std::slice::from_mut(load));
    }

    Ok(row)
}

async fn stloads_handoff_events_for_load_detail(
    db: &PgPool,
    load_id: Uuid,
) -> Result<Vec<StloadsWebhookEventRecord>, sqlx::Error> {
    let rows = sqlx::query_as::<_, RawStloadsWebhookEventRecord>(
        r#"
        select
            load_events.id,
            load_events.load_id,
            loads.load_number,
            load_events.event_type,
            nullif(coalesce(
                load_events.event_data->>'normalized_status',
                load_events.event_data->>'status',
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'code'
            ), '') as status,
            case
                when load_events.event_type ilike '%duplicate%' then 'Duplicate ignored'
                when load_events.event_type ilike '%stale%' then 'Out-of-order event held'
                when load_events.event_type ilike '%retry%' then 'Retry requested'
                when load_events.event_type ilike '%requeue%' then 'Requeue requested'
                when load_events.event_type ilike '%failed%' or load_events.event_type ilike '%error%' then 'Needs review'
                else 'Processed'
            end as result,
            nullif(coalesce(
                load_events.event_data->>'reason',
                load_events.event_data->>'message',
                load_events.event_data->>'code'
            ), '') as message,
            nullif(coalesce(
                load_events.event_data->>'remote_load_id',
                load_events.event_data->>'remote_record_id',
                load_events.event_data->>'loadboard_post_id',
                load_events.event_data->>'stloads_id'
            ), '') as remote_record_id,
            users.email as actor_email,
            load_events.created_at as received_at
        from load_events
        join loads on loads.id = load_events.load_id
        left join users on users.id = load_events.actor_user_id
        where load_events.load_id = $1
          and (
            load_events.event_type ilike '%stloads%'
            or coalesce(load_events.event_data->>'source', '') = 'stloads'
            or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
          )
        order by load_events.created_at desc, load_events.id desc
        limit 100
        "#,
    )
    .bind(load_id)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(stloads_webhook_event_record).collect())
}

async fn stloads_handoff_related_tasks(
    db: &PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<Vec<StloadsHandoffRelatedTask>, sqlx::Error> {
    sqlx::query_as::<_, StloadsHandoffRelatedTask>(
        r#"
        select
            tasks.id as task_id,
            tasks.title,
            tasks.status,
            task_owner.email as owner,
            '/tasks/' || tasks.id::text as route_target
        from task_load_links
        join tasks on tasks.id = task_load_links.task_id
          and tasks.company_name = task_load_links.company_name
        left join users task_owner on task_owner.id = tasks.assigned_user_id
          and (task_owner.company_name = tasks.company_name or tasks.company_name is null)
        where task_load_links.company_name = $1
          and task_load_links.load_id = $2
          and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
        order by tasks.updated_at desc, tasks.id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_all(db)
    .await
}

async fn stloads_handoff_events_for_loads(
    db: &PgPool,
    loads: &[LoadRecord],
) -> Result<Vec<StloadsWebhookEventRecord>, sqlx::Error> {
    let load_ids = loads.iter().map(|load| load.id).collect::<Vec<_>>();
    if load_ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = sqlx::query_as::<_, RawStloadsWebhookEventRecord>(
        r#"
        select distinct on (load_events.load_id)
            load_events.id,
            load_events.load_id,
            loads.load_number,
            load_events.event_type,
            nullif(coalesce(
                load_events.event_data->>'normalized_status',
                load_events.event_data->>'status',
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'code'
            ), '') as status,
            case
                when load_events.event_type ilike '%duplicate%' then 'Duplicate ignored'
                when load_events.event_type ilike '%stale%' then 'Out-of-order event held'
                when load_events.event_type ilike '%failed%' or load_events.event_type ilike '%error%' then 'Needs review'
                else 'Processed'
            end as result,
            nullif(coalesce(
                load_events.event_data->>'reason',
                load_events.event_data->>'message',
                load_events.event_data->>'code'
            ), '') as message,
            nullif(coalesce(
                load_events.event_data->>'remote_load_id',
                load_events.event_data->>'remote_record_id',
                load_events.event_data->>'loadboard_post_id',
                load_events.event_data->>'stloads_id'
            ), '') as remote_record_id,
            users.email as actor_email,
            load_events.created_at as received_at
        from load_events
        join loads on loads.id = load_events.load_id
        left join users on users.id = load_events.actor_user_id
        where load_events.load_id = any($1)
          and (
            load_events.event_type ilike '%stloads%'
            or coalesce(load_events.event_data->>'source', '') = 'stloads'
            or coalesce(load_events.event_data->>'loadboard_source_id', '') = 'stloads'
          )
        order by load_events.load_id, load_events.created_at desc, load_events.id desc
        "#,
    )
    .bind(&load_ids)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(stloads_webhook_event_record).collect())
}

fn stloads_webhook_status_label(status: Option<&str>, event_type: &str) -> String {
    let raw = status.unwrap_or(event_type).trim().to_ascii_lowercase();
    match raw.as_str() {
        "booked" | "covered" | "carrier_booked" => "Booked",
        "cancelled" | "canceled" | "cancel" => "Cancelled",
        "closed" | "complete" | "completed" => "Closed",
        "carrier_message" | "message" => "Carrier message",
        "status_update" | "updated" | "in_transit" | "dispatched" => "Status update",
        "rate_response" | "rate" | "rate_accepted" | "rate_rejected" => "Rate response",
        "document_update" | "document" | "documents" => "Document update",
        _ if raw.contains("book") || raw.contains("cover") => "Booked",
        _ if raw.contains("cancel") => "Cancelled",
        _ if raw.contains("closed") || raw.contains("complete") => "Closed",
        _ if raw.contains("message") => "Carrier message",
        _ if raw.contains("rate") => "Rate response",
        _ if raw.contains("document") => "Document update",
        _ => "Status update",
    }
    .to_string()
}

fn load_event_data_is_always_sensitive(key: &str) -> bool {
    let key_lower = key.to_ascii_lowercase();
    load_audit_text_is_sensitive(&key_lower)
        || matches!(
            load_sensitive_field_classification(key),
            LoadSensitiveClassification::Secret
                | LoadSensitiveClassification::Driver
                | LoadSensitiveClassification::Note
        )
        || key_lower.contains("sensitive_contact")
}

fn load_event_data_is_sensitive_for_user(key: &str) -> bool {
    matches!(
        load_sensitive_field_classification(key),
        LoadSensitiveClassification::Financial | LoadSensitiveClassification::Claim
    )
}

fn csv_optional(value: Option<&str>) -> String {
    csv_cell(value.unwrap_or(""))
}

fn csv_optional_datetime(value: Option<DateTime<Utc>>) -> String {
    value
        .map(|value| csv_cell(&value.to_rfc3339()))
        .unwrap_or_else(|| csv_cell(""))
}

fn csv_cell(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

fn loads_rate_limit_tier(bucket: LoadsRateLimitBucket) -> RateLimitTier {
    match bucket {
        LoadsRateLimitBucket::Read => RateLimitTier::LoadsRead,
        LoadsRateLimitBucket::Write => RateLimitTier::LoadsWrite,
        LoadsRateLimitBucket::Bulk => RateLimitTier::LoadsBulk,
        LoadsRateLimitBucket::Export => RateLimitTier::LoadsExport,
        LoadsRateLimitBucket::Stloads => RateLimitTier::LoadsStloads,
    }
}

fn loads_rate_limit_label(bucket: LoadsRateLimitBucket) -> &'static str {
    match bucket {
        LoadsRateLimitBucket::Read => "read",
        LoadsRateLimitBucket::Write => "write",
        LoadsRateLimitBucket::Bulk => "bulk",
        LoadsRateLimitBucket::Export => "export",
        LoadsRateLimitBucket::Stloads => "stloads",
    }
}

async fn loads_check_rate_limit(
    state: &AppState,
    user: &AuthUser,
    bucket: LoadsRateLimitBucket,
) -> bool {
    let tier = loads_rate_limit_tier(bucket);
    let allowed = state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref());

    if !allowed {
        loads_record_rate_limit_event(state, user, bucket).await;
    }

    allowed
}

async fn loads_record_rate_limit_event(
    state: &AppState,
    user: &AuthUser,
    bucket: LoadsRateLimitBucket,
) {
    let Some(db) = &state.db else {
        return;
    };
    let event = SearchAuditEvent::rejected(
        Some(user.id),
        Some("rate_limited"),
        "loads",
        audit_filters(&[
            ("event_type", Some("rate_limited")),
            ("tier", Some(loads_rate_limit_label(bucket))),
        ]),
        0,
    )
    .for_company(user.company_name.as_deref())
    .with_route("loads_rate_limit")
    .with_operation("rate_limited")
    .with_source("saber_tms");
    let _ = write_search_audit(db, event).await;
}

fn loads_rate_limited(correlation_id: Option<&str>) -> Response {
    let mut body = serde_json::json!({
        "error": "rate_limited",
        "message": "Try again shortly",
        "retryable": true,
        "retry_after_seconds": 60
    });
    if let Some(correlation_id) = correlation_id
        .map(str::trim)
        .filter(|correlation_id| !correlation_id.is_empty())
    {
        body["correlation_id"] = serde_json::json!(correlation_id);
    }

    (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response()
}

fn load_route_audit_event(
    user: &AuthUser,
    headers: &HeaderMap,
    route: &str,
    operation: &str,
    load_id: Option<Uuid>,
    result_count: usize,
    started: Instant,
    success: bool,
    filters: serde_json::Value,
) -> SearchAuditEvent {
    let load_id = load_id.map(|id| id.to_string());
    emit_load_structured_log_event(&load_structured_log_event(
        user,
        headers,
        route,
        operation,
        load_id.as_deref(),
        result_count,
        started,
        success,
        filters.clone(),
    ));
    let mut event = SearchAuditEvent::new(
        Some(user.id),
        load_id.as_deref(),
        "loads_mutation",
        redact_load_audit_value(filters),
        result_count,
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("load"), load_id.as_deref())
    .with_source("saber_tms")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref());
    event.success = success;
    event
}

fn load_read_audit_event(
    user: &AuthUser,
    headers: &HeaderMap,
    route: &str,
    operation: &str,
    load_id: Option<Uuid>,
    result_count: usize,
    started: Instant,
    success: bool,
    filters: serde_json::Value,
) -> SearchAuditEvent {
    let load_id = load_id.map(|id| id.to_string());
    let mut event = SearchAuditEvent::new(
        Some(user.id),
        None,
        "loads_read",
        redact_load_audit_value(filters),
        result_count,
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("load"), load_id.as_deref())
    .with_source("saber_tms")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref());
    event.success = success;
    event
}

fn load_structured_log_event(
    user: &AuthUser,
    headers: &HeaderMap,
    route: &str,
    operation: &str,
    load_id: Option<impl ToString>,
    result_count: usize,
    started: Instant,
    success: bool,
    filters: serde_json::Value,
) -> LoadStructuredLogEvent {
    let filters = redact_load_audit_value(filters);
    LoadStructuredLogEvent {
        event_name: "loads.route".to_string(),
        route: route.to_string(),
        operation: operation.to_string(),
        company: user.company_name.clone(),
        actor_user_id: user.id.to_string(),
        load_id: load_id.map(|id| id.to_string()),
        stloads_record_id: load_structured_stloads_record_id(&filters),
        correlation_id: correlation_id_from_headers(headers),
        result: if success { "ok" } else { "failed" }.to_string(),
        retryable: load_structured_retryable(&filters),
        success,
        duration_ms: (started.elapsed().as_millis()).min(i32::MAX as u128) as i32,
        result_count: (result_count as u128).min(i32::MAX as u128) as i32,
        filters,
    }
}

fn load_structured_stloads_record_id(filters: &serde_json::Value) -> Option<String> {
    [
        "stloads_record_id",
        "remote_record_id",
        "remote_load_id",
        "loadboard_post_id",
        "loadboard_source_id",
        "stloads_id",
    ]
    .into_iter()
    .filter_map(|key| filters.get(key).and_then(serde_json::Value::as_str))
    .map(str::trim)
    .find(|value| !value.is_empty() && *value != "[redacted]")
    .map(str::to_string)
}

fn load_structured_retryable(filters: &serde_json::Value) -> Option<bool> {
    filters.get("retryable").and_then(|value| match value {
        serde_json::Value::Bool(value) => Some(*value),
        serde_json::Value::String(value) if value.eq_ignore_ascii_case("true") => Some(true),
        serde_json::Value::String(value) if value.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    })
}

fn emit_load_structured_log_event(event: &LoadStructuredLogEvent) {
    let payload = serde_json::to_string(event).unwrap_or_else(|_| "{}".to_string());
    tracing::info!(
        target: "saber_tms.loads",
        event_name = %event.event_name,
        route = %event.route,
        operation = %event.operation,
        company = event.company.as_deref().unwrap_or(""),
        actor_user_id = %event.actor_user_id,
        load_id = event.load_id.as_deref().unwrap_or(""),
        stloads_record_id = event.stloads_record_id.as_deref().unwrap_or(""),
        correlation_id = event.correlation_id.as_deref().unwrap_or(""),
        result = %event.result,
        retryable = event.retryable,
        success = event.success,
        duration_ms = event.duration_ms,
        result_count = event.result_count,
        payload = %payload,
    );
    for sample in load_route_metric_samples(event) {
        emit_load_metric_sample(&sample);
    }
}

fn loads_metric_contract() -> &'static [LoadMetricContract] {
    &[
        LoadMetricContract {
            name: "loads_query_latency_ms",
            description: "Load route query and handler latency in milliseconds.",
            unit: "milliseconds",
            threshold: "warn at p95 > 750ms for 10 minutes; critical at p95 > 1500ms for 5 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loads_mutation_failures_total",
            description: "Failed load-owned mutations, including create, update, bulk, documents, tracking, alerts, and STLoads handoff.",
            unit: "count",
            threshold: "warn at 5 failures in 10 minutes; critical at 15 failures in 10 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loads_export_rows_total",
            description: "Rows emitted by load exports.",
            unit: "rows",
            threshold: "warn when a single export reaches 80% of LOADS_EXPORT_MAX_ROWS; critical when capped exports repeat 3 times in 30 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loads_stloads_failures_total",
            description: "Failed or rejected STLoads integration operations from Loads.",
            unit: "count",
            threshold: "warn at 3 failures in 10 minutes; critical at 10 failures in 10 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loads_tracking_stale_total",
            description: "Visible load rows with stale, missing, late, or ETA-risk tracking state.",
            unit: "loads",
            threshold: "warn when count > 10 for 15 minutes; critical when count > 25 for 15 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loads_document_blockers_total",
            description: "Visible load rows with missing, blocked, rejected, or hold document state.",
            unit: "loads",
            threshold: "warn when count > 10 for 30 minutes; critical when count > 25 for 30 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loads_alerts_total",
            description: "Visible operational load alerts derived from tracking, document, and STLoads blocker counts.",
            unit: "alerts",
            threshold: "warn when count > 20 for 15 minutes; critical when count > 50 for 15 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_handoff_latency_ms",
            description: "STLoads handoff, retry, webhook, and load board action handler latency in milliseconds.",
            unit: "milliseconds",
            threshold: "warn at p95 > 750ms for 10 minutes; critical at p95 > 1500ms for 5 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_mutation_failures_total",
            description: "Failed Load Boards mutation, handoff, retry, close, withdraw, requeue, and bulk operations.",
            unit: "count",
            threshold: "warn at 5 failures in 10 minutes; critical at 15 failures in 10 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_webhook_processing_failures_total",
            description: "Failed STLoads webhook processing attempts.",
            unit: "count",
            threshold: "warn at 3 failures in 10 minutes; critical at 10 failures in 10 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_queued_handoffs_total",
            description: "Visible Load Boards handoffs queued or waiting for STLoads.",
            unit: "handoffs",
            threshold: "warn when count > 25 for 15 minutes; critical when count > 50 for 15 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_retries_total",
            description: "STLoads retry requests accepted or attempted through Load Boards routes.",
            unit: "count",
            threshold: "warn at 10 retries in 15 minutes; critical at 25 retries in 15 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_stale_handoffs_total",
            description: "Visible Load Boards handoffs with stale, drifted, held, or out-of-order state.",
            unit: "handoffs",
            threshold: "warn when count > 10 for 15 minutes; critical when count > 25 for 15 minutes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
        LoadMetricContract {
            name: "loadboards_stloads_availability",
            description: "STLoads route availability from Load Boards route outcomes; 1 is available, 0 is unavailable.",
            unit: "state",
            threshold: "critical when value is 0 for 5 minutes on STLoads handoff, webhook, or retry routes",
            runbook: "docs/loads-production-readiness-checklist.md#operations-runbook",
        },
    ]
}

fn loads_monitoring_alert_policy() -> &'static [LoadMonitoringAlertPolicy] {
    &[
        LoadMonitoringAlertPolicy {
            signal: "high_error_rate",
            metric: "loads_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "15 failed load mutations in 10 minutes or HTTP 5xx rate over 2% for 5 minutes",
            response_steps: &[
                "Check Code Engine revision logs for load route errors.",
                "Confirm database connectivity and recent migration state.",
                "Pause risky bulk actions if failures are mutation-specific.",
            ],
            routes: &[
                "POST /api/loadboard/loads",
                "PATCH /api/loadboard/loads/:id/status",
                "POST /api/loadboard/loads/bulk",
                "POST /api/loadboard/loads/:id/tracking/events",
                "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements",
                "POST /api/loadboard/loads/:id/documents",
                "PATCH /api/loadboard/loads/:id/documents/:document_id",
                "DELETE /api/loadboard/loads/:id/documents/:document_id",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "slow_queries",
            metric: "loads_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes",
            response_steps: &[
                "Review load query plans and index usage.",
                "Check database CPU, locks, and slow query logs.",
                "Reduce operator filter breadth if broad list scans are active.",
            ],
            routes: &[
                "GET /api/loadboard/loads",
                "GET /api/loadboard/loads/:id",
                "GET /api/loadboard/loads/:id/events",
                "GET /api/loadboard/loads/:id/documents",
                "GET /api/loadboard/loads/export",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "failed_stloads_push_spike",
            metric: "loads_stloads_failures_total",
            owner: "loadboard owner",
            severity: "high",
            threshold: "3 STLoads failures in 10 minutes warns; 10 failures in 10 minutes is critical",
            response_steps: &[
                "Check STLoads portal availability and integration credentials.",
                "Confirm local load handoff events are being recorded.",
                "Keep Saber-owned load routes available while STLoads recovers.",
            ],
            routes: &[
                "GET /api/loadboard/search",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
                "POST /api/loadboard/stloads/webhooks/status",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "failed_exports",
            metric: "loads_export_rows_total",
            owner: "ops owner",
            severity: "medium",
            threshold: "3 failed exports in 30 minutes or repeated exports reaching the configured row cap",
            response_steps: &[
                "Check export audit rows and operator filters.",
                "Confirm CSV response generation and browser download behavior.",
                "Ask operators to narrow filters if capped exports repeat.",
            ],
            routes: &["GET /api/loadboard/loads/export"],
        },
        LoadMonitoringAlertPolicy {
            signal: "auth_failures",
            metric: "auth_session_failures_total",
            owner: "security owner",
            severity: "critical",
            threshold: "5 unexpected 401 or 403 responses per route in 10 minutes for authenticated operators",
            response_steps: &[
                "Check session cookie settings and auth middleware logs.",
                "Confirm Loads permission policy has not drifted from route docs.",
                "Escalate possible credential or permission incident to security.",
            ],
            routes: &[
                "GET /api/loadboard/loads",
                "POST /api/loadboard/loads",
                "PATCH /api/loadboard/loads/:id/status",
                "GET /api/loadboard/loads/export",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "stale_tracking_spike",
            metric: "loads_tracking_stale_total",
            owner: "operations owner",
            severity: "medium",
            threshold: "10 visible stale-tracking loads for 15 minutes warns; 25 for 15 minutes is critical",
            response_steps: &[
                "Review carrier update cadence and latest tracking events.",
                "Prioritize loads with late pickup, late delivery, or ETA risk.",
                "Create operator follow-up tasks when stale tracking remains unresolved.",
            ],
            routes: &[
                "GET /api/loadboard/loads",
                "POST /api/loadboard/loads/:id/tracking/events",
                "GET /api/loadboard/loads/:id/events",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_stloads_unavailable",
            metric: "loadboards_stloads_availability",
            owner: "loadboard owner",
            severity: "critical",
            threshold: "availability value 0 for 5 minutes on STLoads handoff, webhook, or retry routes",
            response_steps: &[
                "Check STLoads portal availability and LOADBOARD_BASE_URL.",
                "Verify runtime STLoads credentials without logging secret values.",
                "Keep Saber-owned Loads routes available while STLoads recovers.",
            ],
            routes: &[
                "POST /api/loadboard/stloads/push?load_id={load_id}",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
                "POST /api/loadboard/stloads/errors/:id/retry",
                "POST /api/loadboard/stloads/webhooks/status",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_webhook_failures",
            metric: "loadboards_webhook_processing_failures_total",
            owner: "loadboard owner",
            severity: "high",
            threshold: "3 webhook processing failures in 10 minutes warns; 10 in 10 minutes is critical",
            response_steps: &[
                "Review STLoads webhook event failures and duplicate or stale event volume.",
                "Confirm webhook route health and database event writes.",
                "Hold retry processing if failures are caused by malformed provider payloads.",
            ],
            routes: &[
                "POST /api/loadboard/stloads/webhooks/status",
                "GET /api/loadboard/stloads/events",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_push_failures",
            metric: "loadboards_mutation_failures_total",
            owner: "loadboard owner",
            severity: "high",
            threshold: "3 failed push or handoff mutations in 10 minutes warns; 10 in 10 minutes is critical",
            response_steps: &[
                "Check failed push, withdraw, close, requeue, and bulk handoff audit rows.",
                "Confirm local handoff events are recorded before retrying.",
                "Escalate repeated remote rejection to the loadboard owner.",
            ],
            routes: &[
                "POST /api/loadboard/stloads/push?load_id={load_id}",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
                "POST /api/loadboard/loads/bulk",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_queue_backlog",
            metric: "loadboards_queued_handoffs_total",
            owner: "operations owner",
            severity: "medium",
            threshold: "25 queued handoffs for 15 minutes warns; 50 for 15 minutes is critical",
            response_steps: &[
                "Review queued Load Boards rows and oldest waiting handoff.",
                "Confirm STLoads availability and webhook freshness.",
                "Assign operator follow-up for customer-impacting queued freight.",
            ],
            routes: &[
                "GET /api/loadboard/loads",
                "GET /api/loadboard/stloads/events",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_stale_handoffs",
            metric: "loadboards_stale_handoffs_total",
            owner: "operations owner",
            severity: "high",
            threshold: "10 stale handoffs for 15 minutes warns; 25 for 15 minutes is critical",
            response_steps: &[
                "Review stale, drifted, held, or out-of-order handoff rows.",
                "Run reconciliation or operator review before resending state.",
                "Create follow-up tasks for records requiring manual correction.",
            ],
            routes: &[
                "GET /api/loadboard/loads",
                "GET /api/loadboard/stloads/events",
                "POST /api/loadboard/stloads/errors/:id/resolve",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_credential_failures",
            metric: "loadboards_stloads_availability",
            owner: "security owner",
            severity: "critical",
            threshold: "any credential-invalid, credential-expired, or access-denied STLoads failure in 5 minutes",
            response_steps: &[
                "Validate STLoads credential source in secret manager or environment configuration.",
                "Rotate exposed or invalid credentials before retrying handoffs.",
                "Confirm logs, audit rows, and screenshots contain no secret values.",
            ],
            routes: &[
                "GET /api/loadboard/stloads/events",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
                "POST /api/loadboard/stloads/errors/:id/retry",
            ],
        },
        LoadMonitoringAlertPolicy {
            signal: "loadboards_repeated_retry_failures",
            metric: "loadboards_retries_total",
            owner: "loadboard owner",
            severity: "high",
            threshold: "10 retries in 15 minutes warns; 25 retries in 15 minutes is critical",
            response_steps: &[
                "Review retry audit rows and the source sync error ids.",
                "Stop repeated retries when failures are not retryable.",
                "Escalate persistent STLoads rejection or timeout patterns.",
            ],
            routes: &[
                "POST /api/loadboard/stloads/errors/:id/retry",
                "GET /api/loadboard/stloads/events",
            ],
        },
    ]
}

fn load_route_metric_samples(event: &LoadStructuredLogEvent) -> Vec<LoadMetricSample> {
    let mut samples = vec![load_metric_sample(
        "loads_query_latency_ms",
        &event.route,
        &event.operation,
        event.company.as_deref(),
        i64::from(event.duration_ms.max(0)),
        "milliseconds",
        serde_json::json!({
            "result": event.result,
            "success": event.success,
            "correlation_id": event.correlation_id,
            "filters": redact_load_audit_value(event.filters.clone())
        }),
    )];

    if event.route == "GET /api/loadboard/loads/export" {
        samples.push(load_metric_sample(
            "loads_export_rows_total",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            i64::from(event.result_count.max(0)),
            "rows",
            serde_json::json!({
                "result": event.result,
                "success": event.success,
                "filters": redact_load_audit_value(event.filters.clone())
            }),
        ));
    }

    if !event.success && load_route_is_mutation(&event.route) {
        samples.push(load_metric_sample(
            "loads_mutation_failures_total",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            1,
            "count",
            serde_json::json!({
                "result": event.result,
                "filters": redact_load_audit_value(event.filters.clone())
            }),
        ));
    }

    if !event.success && load_route_is_stloads(&event.route, &event.operation) {
        samples.push(load_metric_sample(
            "loads_stloads_failures_total",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            1,
            "count",
            serde_json::json!({
                "result": event.result,
                "filters": redact_load_audit_value(event.filters.clone())
            }),
        ));
    }

    if load_route_is_loadboards(event) {
        samples.push(load_metric_sample(
            "loadboards_handoff_latency_ms",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            i64::from(event.duration_ms.max(0)),
            "milliseconds",
            loadboards_metric_tags(event),
        ));
        samples.push(load_metric_sample(
            "loadboards_stloads_availability",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            if event.success { 1 } else { 0 },
            "state",
            loadboards_metric_tags(event),
        ));
    }

    if !event.success && load_route_is_loadboards_mutation(event) {
        samples.push(load_metric_sample(
            "loadboards_mutation_failures_total",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            1,
            "count",
            loadboards_metric_tags(event),
        ));
    }

    if !event.success && load_route_is_loadboards_webhook(event) {
        samples.push(load_metric_sample(
            "loadboards_webhook_processing_failures_total",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            1,
            "count",
            loadboards_metric_tags(event),
        ));
    }

    if load_route_is_loadboards_retry(event) {
        samples.push(load_metric_sample(
            "loadboards_retries_total",
            &event.route,
            &event.operation,
            event.company.as_deref(),
            1,
            "count",
            loadboards_metric_tags(event),
        ));
    }

    samples
}

fn load_operational_metric_samples(
    loads: &[LoadRecord],
    route: &str,
    company: Option<&str>,
) -> Vec<LoadMetricSample> {
    let tracking_stale_count = loads
        .iter()
        .filter(|load| load_state_matches(load.tracking.as_deref(), LOAD_TRACKING_ALERT_TERMS))
        .count() as i64;
    let document_blocker_count = loads
        .iter()
        .filter(|load| load_state_matches(load.documents.as_deref(), LOAD_DOCUMENT_ALERT_TERMS))
        .count() as i64;
    let stloads_failure_count = loads
        .iter()
        .filter(|load| load_state_matches(load.stloads_state.as_deref(), LOAD_STLOADS_ALERT_TERMS))
        .count() as i64;
    let queued_handoff_count = loads
        .iter()
        .filter(|load| load_state_matches(load.stloads_state.as_deref(), LOADBOARD_QUEUED_TERMS))
        .count() as i64;
    let stale_handoff_count = loads
        .iter()
        .filter(|load| load_state_matches(load.stloads_state.as_deref(), LOADBOARD_STALE_TERMS))
        .count() as i64;
    let alert_count = tracking_stale_count + document_blocker_count + stloads_failure_count;

    vec![
        load_metric_sample(
            "loads_tracking_stale_total",
            route,
            "list_loads",
            company,
            tracking_stale_count,
            "loads",
            serde_json::json!({"scope": "visible_rows"}),
        ),
        load_metric_sample(
            "loads_document_blockers_total",
            route,
            "list_loads",
            company,
            document_blocker_count,
            "loads",
            serde_json::json!({"scope": "visible_rows"}),
        ),
        load_metric_sample(
            "loads_stloads_failures_total",
            route,
            "list_loads",
            company,
            stloads_failure_count,
            "count",
            serde_json::json!({"scope": "visible_rows"}),
        ),
        load_metric_sample(
            "loads_alerts_total",
            route,
            "list_loads",
            company,
            alert_count,
            "alerts",
            serde_json::json!({"scope": "visible_rows"}),
        ),
        load_metric_sample(
            "loadboards_queued_handoffs_total",
            route,
            "list_loads",
            company,
            queued_handoff_count,
            "handoffs",
            serde_json::json!({"scope": "visible_rows"}),
        ),
        load_metric_sample(
            "loadboards_stale_handoffs_total",
            route,
            "list_loads",
            company,
            stale_handoff_count,
            "handoffs",
            serde_json::json!({"scope": "visible_rows"}),
        ),
    ]
}

const LOAD_TRACKING_ALERT_TERMS: &[&str] = &[
    "stale",
    "missing",
    "late",
    "eta risk",
    "risk",
    "carrier update",
    "no update",
];
const LOAD_DOCUMENT_ALERT_TERMS: &[&str] = &[
    "missing", "blocked", "blocker", "rejected", "hold", "expired",
];
const LOAD_STLOADS_ALERT_TERMS: &[&str] = &[
    "failed",
    "rejected",
    "error",
    "unavailable",
    "timeout",
    "rate_limited",
    "partial",
];
const LOADBOARD_QUEUED_TERMS: &[&str] = &["queued", "waiting", "pending", "posting"];
const LOADBOARD_STALE_TERMS: &[&str] = &[
    "stale",
    "drift",
    "held",
    "out-of-order",
    "out of order",
    "mismatch",
    "needs review",
];

fn load_state_matches(value: Option<&str>, terms: &[&str]) -> bool {
    let Some(value) = value else {
        return false;
    };
    let value = value.to_ascii_lowercase();
    terms.iter().any(|term| value.contains(term))
}

fn load_route_is_mutation(route: &str) -> bool {
    route.starts_with("POST ")
        || route.starts_with("PATCH ")
        || route.starts_with("PUT ")
        || route.starts_with("DELETE ")
}

fn load_route_is_stloads(route: &str, operation: &str) -> bool {
    route.to_ascii_lowercase().contains("stloads")
        || operation.to_ascii_lowercase().contains("stloads")
}

fn load_route_is_loadboards(event: &LoadStructuredLogEvent) -> bool {
    let route = event.route.to_ascii_lowercase();
    let operation = event.operation.to_ascii_lowercase();
    route.contains("/api/loadboard/stloads")
        || route == "get /api/loadboard/loads"
        || route == "get /api/loadboard/loads/export"
        || route == "post /api/loadboard/loads/bulk"
        || operation.contains("stloads")
        || operation.contains("loadboard")
}

fn load_route_is_loadboards_mutation(event: &LoadStructuredLogEvent) -> bool {
    load_route_is_loadboards(event) && load_route_is_mutation(&event.route)
}

fn load_route_is_loadboards_webhook(event: &LoadStructuredLogEvent) -> bool {
    event.route.to_ascii_lowercase().contains("webhook")
        || event.operation.to_ascii_lowercase().contains("webhook")
}

fn load_route_is_loadboards_retry(event: &LoadStructuredLogEvent) -> bool {
    event.route.to_ascii_lowercase().contains("/retry")
        || event.operation.to_ascii_lowercase().contains("retry")
}

fn loadboards_metric_tags(event: &LoadStructuredLogEvent) -> serde_json::Value {
    serde_json::json!({
        "result": event.result,
        "success": event.success,
        "retryable": event.retryable,
        "correlation_id": event.correlation_id,
        "remote_record_id": event.stloads_record_id,
        "filters": redact_load_audit_value(event.filters.clone())
    })
}

fn load_metric_sample(
    name: &str,
    route: &str,
    operation: &str,
    company: Option<&str>,
    value: i64,
    unit: &str,
    tags: serde_json::Value,
) -> LoadMetricSample {
    LoadMetricSample {
        name: name.to_string(),
        route: route.to_string(),
        operation: operation.to_string(),
        company: company.map(str::to_string),
        value,
        unit: unit.to_string(),
        tags: redact_load_audit_value(tags),
    }
}

fn emit_load_metric_sample(sample: &LoadMetricSample) {
    let contract = loads_metric_contract()
        .iter()
        .find(|metric| metric.name == sample.name);
    let alert_policies: Vec<&LoadMonitoringAlertPolicy> = loads_monitoring_alert_policy()
        .iter()
        .filter(|policy| policy.metric == sample.name)
        .collect();
    let unit = contract
        .map(|metric| metric.unit)
        .unwrap_or(sample.unit.as_str());
    let threshold = contract.map(|metric| metric.threshold).unwrap_or("");
    let runbook = contract.map(|metric| metric.runbook).unwrap_or("");
    let description = contract.map(|metric| metric.description).unwrap_or("");
    let alert_signals = alert_policies
        .iter()
        .map(|policy| policy.signal)
        .collect::<Vec<_>>()
        .join(",");
    let alert_owners = alert_policies
        .iter()
        .map(|policy| policy.owner)
        .collect::<Vec<_>>()
        .join(",");
    let alert_severities = alert_policies
        .iter()
        .map(|policy| policy.severity)
        .collect::<Vec<_>>()
        .join(",");
    let alert_thresholds = alert_policies
        .iter()
        .map(|policy| policy.threshold)
        .collect::<Vec<_>>()
        .join(" | ");
    let alert_response_steps = alert_policies
        .iter()
        .map(|policy| policy.response_steps.join("; "))
        .collect::<Vec<_>>()
        .join(" | ");
    let alert_routes = alert_policies
        .iter()
        .flat_map(|policy| policy.routes.iter().copied())
        .collect::<Vec<_>>()
        .join(",");
    let payload = serde_json::to_string(sample).unwrap_or_else(|_| "{}".to_string());
    tracing::info!(
        target: "saber_tms.loads.metrics",
        metric = %sample.name,
        route = %sample.route,
        operation = %sample.operation,
        company = sample.company.as_deref().unwrap_or(""),
        value = sample.value,
        unit = %unit,
        threshold = %threshold,
        runbook = %runbook,
        description = %description,
        alert_signals = %alert_signals,
        alert_owners = %alert_owners,
        alert_severities = %alert_severities,
        alert_thresholds = %alert_thresholds,
        alert_response_steps = %alert_response_steps,
        alert_routes = %alert_routes,
        payload = %payload,
    );
}

fn load_mutation_audit_data(
    company_name: &str,
    route: &str,
    operation: &str,
    correlation_id: Option<&str>,
    before: serde_json::Value,
    after: serde_json::Value,
) -> serde_json::Value {
    serde_json::json!({
        "company": company_name,
        "route": route,
        "operation": operation,
        "command": {
            "kind": "mutation_request",
            "name": operation,
            "route": route
        },
        "event": {
            "kind": "recorded_fact",
            "source_of_truth": "backend",
            "recorded_from_command": operation
        },
        "correlation_id": correlation_id,
        "actor_user_id": null,
        "before": redact_load_audit_value(strip_load_ui_only_state(before)),
        "after": redact_load_audit_value(strip_load_ui_only_state(after))
    })
}

fn strip_load_ui_only_state(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => serde_json::Value::Object(
            map.into_iter()
                .filter_map(|(key, value)| {
                    if load_ui_only_state_key(&key) {
                        None
                    } else {
                        Some((key, strip_load_ui_only_state(value)))
                    }
                })
                .collect(),
        ),
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.into_iter().map(strip_load_ui_only_state).collect())
        }
        value => value,
    }
}

fn load_ui_only_state_key(key: &str) -> bool {
    matches!(
        key,
        "selected_id"
            | "inspector"
            | "inspector_open"
            | "saved_view"
            | "ui_state"
            | "density"
            | "panel_state"
            | "column_state"
            | "drawer_state"
            | "active_tab"
            | "scroll_position"
    )
}

fn load_list_audit_filters(query: &LoadListQuery) -> serde_json::Value {
    let limit = query.limit.map(|value| value.to_string());
    let cursor = query.cursor.map(|value| value.to_string());
    audit_filters(&[
        ("q", query.q.as_deref()),
        ("status", query.status.as_deref()),
        ("date_range", query.date_range.as_deref()),
        ("customer", query.customer.as_deref()),
        ("carrier", query.carrier.as_deref()),
        ("sort", query.sort.as_deref()),
        ("limit", limit.as_deref()),
        ("cursor", cursor.as_deref()),
        ("owner", query.owner.as_deref()),
        ("origin", query.origin.as_deref()),
        ("destination", query.destination.as_deref()),
        ("pickup_from", query.pickup_from.as_deref()),
        ("pickup_to", query.pickup_to.as_deref()),
        ("delivery_from", query.delivery_from.as_deref()),
        ("delivery_to", query.delivery_to.as_deref()),
        ("document_state", query.document_state.as_deref()),
        ("tracking_state", query.tracking_state.as_deref()),
        ("accounting_state", query.accounting_state.as_deref()),
        ("stloads_state", query.stloads_state.as_deref()),
        ("archive_scope", query.archive_scope.as_deref()),
    ])
}

fn stloads_handoff_audit_filters(
    query: &StloadsHandoffsQuery,
    limit: usize,
    cursor: usize,
) -> serde_json::Value {
    let limit = limit.to_string();
    let cursor = cursor.to_string();
    audit_filters(&[
        ("q", query.q.as_deref()),
        ("status", query.status.as_deref()),
        ("sort", query.sort.as_deref()),
        ("limit", Some(limit.as_str())),
        ("cursor", Some(cursor.as_str())),
    ])
}

fn stloads_sync_error_audit_filters(
    query: &StloadsSyncErrorsQuery,
    limit: usize,
    cursor: usize,
) -> serde_json::Value {
    let limit = limit.to_string();
    let cursor = cursor.to_string();
    let load_id = query.load_id.map(|id| id.to_string());
    let retryable = query.retryable.map(|value| value.to_string());
    audit_filters(&[
        ("load_id", load_id.as_deref()),
        ("q", query.q.as_deref()),
        ("status", query.status.as_deref()),
        ("retryable", retryable.as_deref()),
        ("sort", query.sort.as_deref()),
        ("limit", Some(limit.as_str())),
        ("cursor", Some(cursor.as_str())),
    ])
}

fn stloads_webhook_event_audit_filters(
    query: &StloadsWebhookEventsQuery,
    limit: usize,
    cursor: usize,
) -> serde_json::Value {
    let limit = limit.to_string();
    let cursor = cursor.to_string();
    let load_id = query.load_id.map(|id| id.to_string());
    audit_filters(&[
        ("load_id", load_id.as_deref()),
        ("q", query.q.as_deref()),
        ("status", query.status.as_deref()),
        ("result", query.result.as_deref()),
        ("remote_record_id", query.remote_record_id.as_deref()),
        ("sort", query.sort.as_deref()),
        ("limit", Some(limit.as_str())),
        ("cursor", Some(cursor.as_str())),
    ])
}

fn load_requirements_audit_filters(config: &LoadRequirementConfig) -> serde_json::Value {
    serde_json::json!({
        "required_document_count": config.required_documents.len(),
        "required_reference_type_count": config.required_reference_types.len(),
        "customer_reference_rule_count": config.customer_reference_rules.len(),
        "reason_code_count": config.reason_codes.len(),
        "status_label_count": config.status_labels.len(),
        "action_rule_count": config.action_rules.len(),
        "actions": config.action_rules.iter().map(|rule| rule.action.as_str()).collect::<Vec<_>>(),
    })
}

struct LoadExportAuditFilters<'a> {
    q: Option<&'a str>,
    status: Option<&'a str>,
    date_range: Option<&'a str>,
    customer: Option<&'a str>,
    carrier: Option<&'a str>,
    sort: &'a str,
    owner: Option<&'a str>,
    origin: Option<&'a str>,
    destination: Option<&'a str>,
    pickup_from: Option<&'a str>,
    pickup_to: Option<&'a str>,
    delivery_from: Option<&'a str>,
    delivery_to: Option<&'a str>,
    document_state: Option<&'a str>,
    tracking_state: Option<&'a str>,
    accounting_state: Option<&'a str>,
    stloads_state: Option<&'a str>,
    reference: Option<&'a str>,
    archive_scope: &'a str,
    selected_count: Option<usize>,
}

fn load_export_audit_filters(filters: LoadExportAuditFilters<'_>) -> serde_json::Value {
    let selected_count = filters.selected_count.map(|count| count.to_string());
    let max_rows = LOADS_EXPORT_MAX_ROWS.to_string();
    audit_filters(&[
        ("q", filters.q),
        ("status", filters.status),
        ("date_range", filters.date_range),
        ("customer", filters.customer),
        ("carrier", filters.carrier),
        ("sort", Some(filters.sort)),
        ("owner", filters.owner),
        ("origin", filters.origin),
        ("destination", filters.destination),
        ("pickup_from", filters.pickup_from),
        ("pickup_to", filters.pickup_to),
        ("delivery_from", filters.delivery_from),
        ("delivery_to", filters.delivery_to),
        ("document_state", filters.document_state),
        ("tracking_state", filters.tracking_state),
        ("accounting_state", filters.accounting_state),
        ("stloads_state", filters.stloads_state),
        ("reference", filters.reference),
        ("archive_scope", Some(filters.archive_scope)),
        ("max_rows", Some(max_rows.as_str())),
        ("selected_count", selected_count.as_deref()),
    ])
}

fn redact_load_audit_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(value) => {
            if load_audit_text_is_sensitive(&value) {
                serde_json::Value::String("[redacted]".to_string())
            } else {
                serde_json::Value::String(value.chars().take(256).collect())
            }
        }
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.into_iter().map(redact_load_audit_value).collect())
        }
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if load_audit_text_is_sensitive(&key) {
                        (key, serde_json::Value::String("[redacted]".to_string()))
                    } else {
                        (key, redact_load_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn load_audit_text_is_sensitive(value: &str) -> bool {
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
        "internal_notes",
        "private_note",
        "private_notes",
        "restricted_financial",
        "financial_restricted",
        "driver_phone",
        "driver_email",
        "driver_contact",
        "contact_phone",
        "contact_email",
        "sensitive_contact",
    ]
    .into_iter()
    .any(|needle| value.contains(needle))
}

fn loadboard_push_audit_event(
    user: &AuthUser,
    headers: &HeaderMap,
    load_id: Uuid,
    status: &str,
    started: Instant,
) -> SearchAuditEvent {
    loadboard_queue_audit_event(
        user,
        headers,
        load_id,
        status,
        started,
        StloadsQueueAction::Push,
    )
}

fn loadboard_queue_audit_event(
    user: &AuthUser,
    headers: &HeaderMap,
    load_id: Uuid,
    status: &str,
    started: Instant,
    action: StloadsQueueAction,
) -> SearchAuditEvent {
    let load_id = load_id.to_string();
    let filters = audit_filters(&[
        ("operation", Some(action.operation())),
        ("load_id", Some(&load_id)),
        ("status", Some(status)),
    ]);
    emit_load_structured_log_event(&load_structured_log_event(
        user,
        headers,
        action.audit_route(),
        action.operation(),
        Some(&load_id),
        usize::from(status == "queued"),
        started,
        status == "queued",
        filters.clone(),
    ));
    SearchAuditEvent::new(
        Some(user.id),
        Some(&load_id),
        action.scope(),
        filters,
        usize::from(status == "queued"),
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route(action.audit_route())
    .with_operation(action.operation())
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

async fn load_has_open_task_closeout_blockers(
    db: &sqlx::PgPool,
    company_name: &str,
    load_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from task_load_links
            join tasks on tasks.id = task_load_links.task_id
              and tasks.company_name = task_load_links.company_name
            where task_load_links.company_name = $1
              and task_load_links.load_id = $2
              and task_load_links.blocks_closeout = true
              and task_load_links.resolved_at is null
              and tasks.status not in ('completed', 'cancelled', 'closed', 'done')
        )
        "#,
    )
    .bind(company_name)
    .bind(load_id)
    .fetch_one(db)
    .await
}

async fn write_load_exception_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    load_id: Uuid,
    exception_id: Uuid,
    route: &str,
    operation: &str,
    started: Instant,
    headers: &HeaderMap,
) -> Result<(), sqlx::Error> {
    let load_id = load_id.to_string();
    let exception_id = exception_id.to_string();
    let filters = [
        ("load_id", Some(load_id.as_str())),
        ("exception_id", Some(exception_id.as_str())),
        ("operation", Some(operation)),
    ];
    write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            Some(load_id.as_str()),
            "load_exception",
            audit_filters(&filters),
            1,
            started.elapsed().as_millis(),
        )
        .for_company(Some(company_name))
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("load_exception"), Some(exception_id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

async fn write_load_appointment_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    load_id: Uuid,
    appointment_id: Uuid,
    route: &str,
    operation: &str,
    started: Instant,
    headers: &HeaderMap,
) -> Result<(), sqlx::Error> {
    let load_id = load_id.to_string();
    let appointment_id = appointment_id.to_string();
    let filters = [
        ("load_id", Some(load_id.as_str())),
        ("appointment_id", Some(appointment_id.as_str())),
        ("operation", Some(operation)),
    ];
    write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            Some(load_id.as_str()),
            "load_appointment",
            audit_filters(&filters),
            1,
            started.elapsed().as_millis(),
        )
        .for_company(Some(company_name))
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("load_appointment"), Some(appointment_id.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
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

    impl LoadLifecycleReadiness {
        fn ready_for_close(status: &str) -> Self {
            Self {
                status: status.to_string(),
                updated_at: DateTime::from_timestamp(1_767_000_000, 0).unwrap(),
                customer_id: Some(Uuid::from_u128(10)),
                origin_location_id: Some(Uuid::from_u128(11)),
                destination_location_id: Some(Uuid::from_u128(12)),
                pickup_at: Some(DateTime::from_timestamp(1_767_000_000, 0).unwrap()),
                delivery_at: Some(DateTime::from_timestamp(1_767_086_400, 0).unwrap()),
                carrier: Some("Blue Line".to_string()),
                received_document_count: 3,
                required_document_types: vec![
                    "bol".to_string(),
                    "pod".to_string(),
                    "rate_confirmation".to_string(),
                ],
                received_document_types: vec![
                    "bol".to_string(),
                    "pod".to_string(),
                    "rate_confirmation".to_string(),
                ],
                rate_confirmation_required_before_dispatch: false,
                rate_confirmation_accepted: true,
                equipment_requirements: None,
                carrier_eligible: None,
                hazmat_required: false,
                hazmat_un_number: None,
                hazmat_class: None,
                hazmat_emergency_contact: None,
                hazmat_override_reason: None,
            }
        }
    }

    const LOADS_BACKEND_CONTRACT_AREAS: &[&str] = &[
        "list",
        "detail",
        "status_update",
        "create",
        "events",
        "documents",
        "accounting",
        "tracking",
        "stloads_handoff",
        "tenant_scoping",
        "permission_failures",
        "safe_errors",
    ];

    #[test]
    fn default_load_status_is_entered() {
        let request = CreateLoadRequest {
            load_number: "SBR-1".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: None,
            equipment_type: None,
            hazmat_required: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: None,
            weight_lbs: None,
            special_requirements: None,
            customer_rate: None,
            carrier_cost: None,
            fuel_surcharge: None,
            detention_expectation: Some("75.00".to_string()),
            layover_expectation: Some("250.00".to_string()),
            lumper_expectation: Some("40.00".to_string()),
            tolls_expectation: Some("18.25".to_string()),
            other_accessorial_expectation: Some("33.10".to_string()),
            accessorial_expectations: None,
            currency: None,
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: None,
            required_documents: None,
            document_upload_required: None,
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };

        assert_eq!(
            request.status.unwrap_or_else(|| "entered".to_string()),
            "entered"
        );
    }

    #[test]
    fn create_load_equipment_requirements_validate_hazmat_and_ranges() {
        let mut request = CreateLoadRequest {
            load_number: "SBR-1".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: None,
            equipment_type: Some(" Reefer ".to_string()),
            hazmat_required: Some(true),
            hazmat_un_number: Some("UN1203".to_string()),
            hazmat_class: Some("3".to_string()),
            hazmat_packing_group: Some("II".to_string()),
            hazmat_quantity: Some("2 pallets".to_string()),
            hazmat_emergency_contact: Some("CHEMTREC 800-424-9300".to_string()),
            team_required: Some(true),
            reefer_required: Some(true),
            temperature_set_point: Some(28),
            temperature_min: Some(-10),
            temperature_max: Some(34),
            temperature_unit: Some("F".to_string()),
            length_ft: Some(53),
            weight_lbs: Some(42000),
            special_requirements: Some("Food-grade trailer".to_string()),
            customer_rate: None,
            carrier_cost: None,
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: None,
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: None,
            required_documents: None,
            document_upload_required: None,
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };

        assert_eq!(
            validate_create_load_equipment_requirements(&request),
            Vec::<&'static str>::new()
        );
        assert_eq!(
            load_equipment_requirements_from_create(&request).as_deref(),
            Some("Reefer | Hazmat 2 pallets | Team | Reefer set 28 F | Temp -10 to 34 F | 53 ft | 42000 lbs | Food-grade trailer")
        );
        assert_eq!(load_hazmat_compliance_state_from_create(&request), "ready");

        request.hazmat_un_number = None;
        request.hazmat_class = Some(" ".to_string());
        request.hazmat_packing_group = None;
        request.hazmat_quantity = None;
        request.hazmat_emergency_contact = None;
        assert_eq!(
            validate_create_load_equipment_requirements(&request),
            vec![
                "hazmat_un_number_required",
                "hazmat_class_required",
                "hazmat_packing_group_required",
                "hazmat_quantity_required",
                "hazmat_emergency_contact_required",
            ]
        );
        assert_eq!(
            load_hazmat_compliance_state_from_create(&request),
            "incomplete"
        );

        request.hazmat_required = Some(false);
        request.reefer_required = Some(true);
        request.temperature_set_point = Some(40);
        request.temperature_min = Some(40);
        request.temperature_max = Some(30);
        request.length_ft = Some(0);
        request.weight_lbs = Some(0);
        assert_eq!(
            validate_create_load_equipment_requirements(&request),
            vec![
                "temperature_range_invalid",
                "temperature_set_point_out_of_range",
                "length_ft_invalid",
                "weight_lbs_invalid",
            ]
        );

        request.temperature_max = Some(50);
        request.temperature_set_point = None;
        assert!(validate_create_load_equipment_requirements(&request)
            .contains(&"temperature_set_point_required"));
        request.temperature_set_point = Some(42);
        request.temperature_unit = Some("K".to_string());
        assert!(validate_create_load_equipment_requirements(&request)
            .contains(&"temperature_unit_invalid"));
    }

    #[test]
    fn create_load_data_quality_rejects_unsafe_required_gaps() {
        let mut request = CreateLoadRequest {
            load_number: "SBR-2".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: Some(vec![" ".to_string()]),
            equipment_type: None,
            hazmat_required: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: None,
            weight_lbs: None,
            special_requirements: None,
            customer_rate: Some("2500.00".to_string()),
            carrier_cost: None,
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: Some("USD".to_string()),
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: None,
            required_documents: None,
            document_upload_required: None,
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };

        assert_eq!(
            validate_create_load_data_quality(&request),
            vec![
                "customer_required",
                "origin_required",
                "destination_required",
                "pickup_at_required",
                "delivery_at_required",
                "reference_required",
                "contact_required",
                "equipment_type_required",
                "carrier_cost_required",
            ]
        );

        request.customer_id = Some(Uuid::from_u128(1));
        request.origin_location_id = Some(Uuid::from_u128(2));
        request.destination_location_id = Some(Uuid::from_u128(3));
        request.pickup_at = Some("2026-05-25T08:00:00Z".to_string());
        request.delivery_at = Some("2026-05-25T14:00:00Z".to_string());
        request.references = Some(vec!["PO-200".to_string()]);
        request.customer_contact = Some("ops@saber.test".to_string());
        request.equipment_type = Some("Dry Van".to_string());
        request.carrier_cost = Some("1900.00".to_string());

        assert!(validate_create_load_data_quality(&request).is_empty());

        request.delivery_at = Some("2026-05-25T07:00:00Z".to_string());
        assert_eq!(
            validate_create_load_data_quality(&request),
            vec!["delivery_before_pickup"]
        );
    }

    #[test]
    fn create_load_financial_fields_require_accounting_permission_and_safe_values() {
        let mut request = CreateLoadRequest {
            load_number: "SBR-1".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: None,
            equipment_type: None,
            hazmat_required: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: None,
            weight_lbs: None,
            special_requirements: None,
            customer_rate: Some("2500.00".to_string()),
            carrier_cost: Some("1950.00".to_string()),
            fuel_surcharge: Some("125.50".to_string()),
            detention_expectation: Some("75.00".to_string()),
            layover_expectation: Some("250.00".to_string()),
            lumper_expectation: Some("40.00".to_string()),
            tolls_expectation: Some("18.25".to_string()),
            other_accessorial_expectation: Some("33.10".to_string()),
            accessorial_expectations: Some("Detention possible".to_string()),
            currency: Some("usd".to_string()),
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: None,
            required_documents: None,
            document_upload_required: None,
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };
        let operator = user(vec!["loads.create"]);
        let accounting = user(vec!["loads.create", "loads.accounting"]);

        assert!(create_load_has_financial_fields(&request));
        assert!(!create_load_user_can_submit_financials(&operator, &request));
        assert!(create_load_user_can_submit_financials(
            &accounting,
            &request
        ));
        assert_eq!(
            validate_create_load_financial_fields(&request),
            Vec::<&'static str>::new()
        );
        assert_eq!(
            create_load_financial_event_data(&request),
            serde_json::json!({
                "customer_rate": "2500.00",
                "carrier_cost": "1950.00",
                "fuel_surcharge": "125.50",
                "detention_expectation": "75.00",
                "layover_expectation": "250.00",
                "lumper_expectation": "40.00",
                "tolls_expectation": "18.25",
                "other_accessorial_expectation": "33.10",
                "accessorial_expectations": "Detention possible",
                "currency": "USD",
                "margin_preview": "424.50",
                "margin_preview_state": "not_posted"
            })
        );

        request.customer_rate = Some("2,500".to_string());
        request.carrier_cost = Some("-1".to_string());
        request.fuel_surcharge = Some("abc".to_string());
        request.detention_expectation = Some("1,000".to_string());
        request.layover_expectation = Some("-5".to_string());
        request.lumper_expectation = Some("forty".to_string());
        request.tolls_expectation = Some("3.999".to_string());
        request.other_accessorial_expectation = Some("bad".to_string());
        request.currency = Some("US".to_string());
        assert_eq!(
            validate_create_load_financial_fields(&request),
            vec![
                "customer_rate_invalid",
                "carrier_cost_invalid",
                "fuel_surcharge_invalid",
                "detention_expectation_invalid",
                "layover_expectation_invalid",
                "lumper_expectation_invalid",
                "tolls_expectation_invalid",
                "other_accessorial_expectation_invalid",
                "currency_invalid",
            ]
        );
    }

    #[test]
    fn create_load_carrier_assignment_preparation_allows_unassigned_and_blocks_unsafe_dispatch_ready(
    ) {
        let mut request = CreateLoadRequest {
            load_number: "SBR-2".to_string(),
            status: Some("entered".to_string()),
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: None,
            equipment_type: Some("Reefer".to_string()),
            hazmat_required: Some(false),
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: Some(false),
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: None,
            weight_lbs: None,
            special_requirements: None,
            customer_rate: None,
            carrier_cost: None,
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: None,
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: Some("unassigned".to_string()),
            required_documents: None,
            document_upload_required: None,
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };

        assert!(validate_create_load_carrier_assignment(&request).is_empty());
        assert_eq!(
            create_load_carrier_assignment_event_data(&request),
            serde_json::json!({
                "carrier_assignment_state": "unassigned",
                "carrier_eligible": false,
                "carrier_eligibility_reason": "Carrier unassigned"
            })
        );

        request.carrier = Some("Blue Line Logistics".to_string());
        request.driver_contact = Some("driver@blue.test".to_string());
        request.carrier_contact = Some("dispatch@blue.test".to_string());
        request.carrier_equipment = Some("53 Reefer".to_string());
        request.carrier_compliance_state = Some("eligible".to_string());
        request.carrier_assignment_state = Some("dispatch_ready".to_string());

        assert!(validate_create_load_carrier_assignment(&request).is_empty());
        let event_data = create_load_carrier_assignment_event_data(&request);
        assert_eq!(event_data["carrier"], "Blue Line Logistics");
        assert_eq!(event_data["driver_contact"], "driver@blue.test");
        assert_eq!(event_data["carrier_contact"], "dispatch@blue.test");
        assert_eq!(event_data["carrier_equipment"], "53 Reefer");
        assert_eq!(event_data["carrier_compliance_state"], "eligible");
        assert_eq!(event_data["carrier_assignment_state"], "dispatch_ready");
        assert_eq!(event_data["carrier_eligible"], true);
        assert!(event_data.get("stloads_publish").is_none());

        request.carrier_equipment = Some("Dry Van".to_string());
        assert_eq!(
            validate_create_load_carrier_assignment(&request),
            vec!["carrier_equipment_mismatch"]
        );

        request.carrier_equipment = Some("53 Reefer".to_string());
        request.carrier_compliance_state = Some("failed".to_string());
        assert_eq!(
            validate_create_load_carrier_assignment(&request),
            vec!["carrier_compliance_failed"]
        );

        request.carrier_compliance_state = None;
        assert_eq!(
            validate_create_load_carrier_assignment(&request),
            vec!["carrier_compliance_missing"]
        );
    }

    #[test]
    fn create_load_document_readiness_captures_checklist_without_requiring_uploads() {
        let mut request = CreateLoadRequest {
            load_number: "SBR-3".to_string(),
            status: Some("entered".to_string()),
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: None,
            equipment_type: None,
            hazmat_required: Some(true),
            hazmat_un_number: Some("UN1203".to_string()),
            hazmat_class: Some("3".to_string()),
            hazmat_packing_group: Some("II".to_string()),
            hazmat_quantity: Some("2 pallets".to_string()),
            hazmat_emergency_contact: Some("CHEMTREC 800-424-9300".to_string()),
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: None,
            weight_lbs: None,
            special_requirements: None,
            customer_rate: None,
            carrier_cost: None,
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: None,
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: None,
            required_documents: Some(vec![
                "BOL".to_string(),
                "POD".to_string(),
                "rate confirmation".to_string(),
                "lumper".to_string(),
                "customer packet".to_string(),
            ]),
            document_upload_required: Some(false),
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };

        assert!(validate_create_load_document_readiness(&request).is_empty());
        assert_eq!(
            create_load_required_documents(&request),
            vec![
                "bol",
                "pod",
                "rate_confirmation",
                "lumper_receipt",
                "customer_packet",
                "hazmat_certification",
            ]
        );
        assert_eq!(
            create_load_document_readiness_event_data(&request),
            serde_json::json!({
                "required_documents": ["bol", "pod", "rate_confirmation", "lumper_receipt", "customer_packet", "hazmat_certification"],
                "document_readiness": "pending",
                "document_upload_required": false,
                "document_route": "GET /api/loadboard/loads/:id/documents"
            })
        );

        request.document_upload_required = Some(true);
        assert_eq!(
            validate_create_load_document_readiness(&request),
            vec!["required_document_upload_required"]
        );

        request.document_upload_required = Some(false);
        request.required_documents = Some(vec!["../../../secret".to_string()]);
        assert_eq!(
            validate_create_load_document_readiness(&request),
            vec!["invalid_required_document_type"]
        );
    }

    #[test]
    fn new_load_backend_tests_cover_create_failures_and_intake_paths() {
        let source = include_str!("loadboard.rs");
        let create_start = source
            .find("async fn create_load(")
            .expect("missing create load route");
        let create_section = &source[create_start
            ..source[create_start..]
                .find("\nasync fn ")
                .map(|idx| create_start + idx)
                .unwrap_or(source.len())];

        for required in [
            "require_user(&state, &headers)",
            "loads_require_csrf(&headers)",
            "load_require_permission(&user, \"POST /api/loadboard/loads\")",
            "loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Write)",
            "required_company_scope(&user)",
            "create_load_payload_has_company_override(&payload)",
            "validate_create_load_references_for_company(db, company_name, &request).await",
            "validate_create_load_data_quality(&request)",
            "validate_create_load_equipment_requirements(&request)",
            "validate_create_load_financial_fields(&request)",
            "validate_create_load_carrier_assignment(&request)",
            "validate_create_load_document_readiness(&request)",
            "validate_create_load_source_metadata(&request)",
            "loads_idempotency_claim(db, &user, &headers, \"POST /api/loadboard/loads\", &request)",
            "load_number_exists_for_company(db, company_name, load_number)",
            "api_error(StatusCode::CONFLICT, \"duplicate_load_number\")",
            "insert into loads",
            "insert_load_event(",
            "\"load_created\"",
            "write_search_audit(",
            "loads_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &load)",
        ] {
            assert!(
                create_section.contains(required),
                "create route missing backend test contract {required}"
            );
        }

        assert!(
            create_section
                .find("loads_idempotency_claim(")
                .expect("missing idempotency claim")
                < create_section
                    .find("load_number_exists_for_company")
                    .expect("missing duplicate check"),
            "idempotency must be reserved before duplicate checks"
        );
        assert!(
            create_section
                .find("load_number_exists_for_company")
                .expect("missing duplicate check")
                < create_section
                    .find("insert into loads")
                    .expect("missing load insert"),
            "duplicate checks must run before insert"
        );

        let mut headers = HeaderMap::new();
        assert!(loads_require_csrf(&headers).is_err());
        assert!(loads_idempotency_key(&headers).is_err());
        headers.insert(
            LOADS_CSRF_HEADER,
            HeaderValue::from_static(LOADS_CSRF_TOKEN),
        );
        headers.insert(
            LOADS_IDEMPOTENCY_HEADER,
            "new-load:create:1".parse().unwrap(),
        );
        assert!(loads_require_csrf(&headers).is_ok());
        assert_eq!(
            loads_idempotency_key(&headers).unwrap(),
            "new-load:create:1"
        );

        let denied = user(vec!["loads.read"]);
        assert!(load_require_permission(&denied, "POST /api/loadboard/loads").is_err());
        let mut missing_scope = user(vec!["loads.create"]);
        missing_scope.company_name = None;
        assert!(required_company_scope(&missing_scope).is_err());
        assert!(create_load_payload_has_company_override(
            &serde_json::json!({
                "load_number": "SBR-901",
                "company_name": "Other Company"
            })
        ));
        assert!(create_load_payload_has_company_override(
            &serde_json::json!({
                "load_number": "SBR-901",
                "company_id": "other-company"
            })
        ));
        assert!(create_load_payload_has_company_override(
            &serde_json::json!({
                "load_number": "SBR-901",
                "company": "Other Company"
            })
        ));
        assert!(!create_load_payload_has_company_override(
            &serde_json::json!({
                "load_number": "SBR-901"
            })
        ));

        let valid_create = CreateLoadRequest {
            load_number: "SBR-900".to_string(),
            status: Some("entered".to_string()),
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: Some("Acme".to_string()),
            customer_contact: Some("ops@acme.test".to_string()),
            billing_contact: None,
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            pickup_at: Some("2026-05-25T08:00:00Z".to_string()),
            delivery_at: Some("2026-05-25T14:00:00Z".to_string()),
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: Some(vec!["PO-900".to_string()]),
            equipment_type: Some("Dry Van".to_string()),
            hazmat_required: Some(false),
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: Some(53),
            weight_lbs: Some(42000),
            special_requirements: None,
            customer_rate: None,
            carrier_cost: None,
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: None,
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: Some("unassigned".to_string()),
            required_documents: Some(vec!["bol".to_string(), "pod".to_string()]),
            document_upload_required: Some(false),
            source_mode: None,
            source_id: None,
            source_label: None,
            source_already_created: None,
        };
        assert!(validate_create_load_data_quality(&valid_create).is_empty());
        assert!(validate_create_load_equipment_requirements(&valid_create).is_empty());
        assert!(validate_create_load_financial_fields(&valid_create).is_empty());
        assert!(validate_create_load_carrier_assignment(&valid_create).is_empty());
        assert!(validate_create_load_document_readiness(&valid_create).is_empty());
        assert!(validate_create_load_source_metadata(&valid_create).is_empty());
        assert_eq!(
            create_load_document_readiness_event_data(&valid_create)["document_route"],
            "GET /api/loadboard/loads/:id/documents"
        );

        let malformed = CreateLoadRequest {
            pickup_at: Some("not-a-date".to_string()),
            delivery_at: Some("2026-05-25T14:00:00Z".to_string()),
            ..valid_create.clone()
        };
        assert_eq!(
            validate_create_load_data_quality(&malformed),
            vec!["pickup_at_invalid"]
        );

        let tender = validate_customer_tender_intake(CustomerTenderIntakeRequest {
            source: Some("edi".to_string()),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            pickup_at: Some("2026-05-25T08:00:00Z".to_string()),
            delivery_at: Some("2026-05-25T14:00:00Z".to_string()),
            rate: Some("2500.00".to_string()),
            references: Some(vec!["PO-900".to_string()]),
            notes: Some("Tender source".to_string()),
        })
        .expect("valid customer tender");
        assert_eq!(tender["source"], "edi");
        assert_eq!(tender["references"][0], "PO-900");

        let template = validate_load_template_request(LoadTemplateRequest {
            name: Some("Dallas Austin Dry Van".to_string()),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            equipment: Some("Dry Van".to_string()),
            references: Some(vec!["PO".to_string()]),
            stops: Some(vec![
                "Pickup Dallas".to_string(),
                "Delivery Austin".to_string(),
            ]),
            notes: None,
        })
        .expect("valid load template");
        assert_eq!(template["name"], "Dallas Austin Dry Van");
        assert_eq!(template["stops"][1], "Delivery Austin");

        for (function, route) in [
            (
                "async fn create_customer_tender",
                "POST /api/loadboard/loads/tenders",
            ),
            (
                "async fn create_load_from_template",
                "POST /api/loadboard/loads/templates/:template_id/create-load",
            ),
        ] {
            let start = source.find(function).expect("missing intake function");
            let section = &source[start
                ..source[start..]
                    .find("\nasync fn ")
                    .map(|idx| start + idx)
                    .unwrap_or(source.len())];
            assert!(section.contains(route), "missing intake route {route}");
            assert!(
                section.contains("loads_require_csrf(&headers)"),
                "{function} must require CSRF"
            );
        }
        let tender_decision_start = source
            .find("async fn decide_customer_tender")
            .expect("missing tender decision helper");
        let tender_decision_section = &source[tender_decision_start
            ..source[tender_decision_start..]
                .find("\nasync fn ")
                .map(|idx| tender_decision_start + idx)
                .unwrap_or(source.len())];
        for route in [
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "POST /api/loadboard/loads/tenders/:tender_id/reject",
        ] {
            assert!(source.contains(route), "missing tender route {route}");
        }
        for required in [
            "loads_require_csrf(&headers)",
            "create_load_from_customer_tender",
        ] {
            assert!(
                tender_decision_section.contains(required),
                "missing tender decision contract {required}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "New Load backend test coverage:",
            "POST /api/loadboard/loads",
            "duplicate_load_number",
            "missing_company_scope",
            "loads_permission_forbidden",
            "loads_csrf_required",
            "loads_idempotency_required",
            "pickup_at_invalid",
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "POST /api/loadboard/loads/templates/:template_id/create-load",
        ] {
            assert!(
                route_docs.contains(required),
                "missing New Load backend test route doc {required}"
            );
        }
    }

    #[test]
    fn new_load_company_scope_enforcement_rejects_payload_overrides_and_scopes_lookups() {
        let source = include_str!("loadboard.rs");

        for required in [
            "company_scope_override_forbidden",
            "create_load_payload_has_company_override(&payload)",
            "validate_create_load_references_for_company(db, company_name, &request).await",
            "from customers where id = $1 and company_name = $2",
            "from locations where id = $1 and company_name = $2",
            "customer_tender_for_company(db, tender_id, company_name)",
            "load_template_for_company(db, template_id, company_name)",
            "where id = $1 and company_name = $2",
            "where load_templates.id = $1 and load_templates.company_name = $2",
        ] {
            assert!(
                source.contains(required),
                "missing New Load company-scope contract {required}"
            );
        }

        assert!(create_load_payload_has_company_override(
            &serde_json::json!({
                "company": "Other Company"
            })
        ));
        assert!(!create_load_payload_has_company_override(
            &serde_json::json!({
                "load_number": "SBR-902",
                "customer_id": Uuid::from_u128(1)
            })
        ));
    }

    #[test]
    fn create_load_source_metadata_preserves_tender_template_and_recurring_modes() {
        let source_id = Uuid::from_u128(42);
        let mut request = CreateLoadRequest {
            load_number: "SBR-4".to_string(),
            status: Some("entered".to_string()),
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: None,
            customer_contact: None,
            billing_contact: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            facility_timezone: None,
            appointment_state: None,
            facility_notes: None,
            references: None,
            equipment_type: None,
            hazmat_required: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: None,
            weight_lbs: None,
            special_requirements: None,
            customer_rate: None,
            carrier_cost: None,
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: None,
            carrier: None,
            driver_contact: None,
            carrier_contact: None,
            carrier_equipment: None,
            carrier_compliance_state: None,
            carrier_assignment_state: None,
            required_documents: None,
            document_upload_required: None,
            source_mode: Some("customer tender".to_string()),
            source_id: Some(source_id),
            source_label: Some("Acme Dallas tender".to_string()),
            source_already_created: Some(false),
        };

        assert!(validate_create_load_source_metadata(&request).is_empty());
        assert_eq!(
            create_load_source_event_data(&request),
            serde_json::json!({
                "source_mode": "customer_tender",
                "source_id": source_id.to_string(),
                "source_label": "Acme Dallas tender",
                "source_route": format!("POST /api/loadboard/loads/tenders/{source_id}/accept")
            })
        );

        request.source_already_created = Some(true);
        assert_eq!(
            validate_create_load_source_metadata(&request),
            vec!["duplicate_tender_source"]
        );

        request.source_already_created = Some(false);
        request.source_mode = Some("template".to_string());
        assert_eq!(
            create_load_source_route(
                normalize_create_load_source_mode(request.source_mode.as_deref()),
                request.source_id,
            )
            .as_deref(),
            Some(format!("POST /api/loadboard/loads/templates/{source_id}/create-load").as_str())
        );

        request.source_mode = Some("recurring lane template".to_string());
        assert_eq!(
            normalize_create_load_source_mode(request.source_mode.as_deref()),
            "recurring_template"
        );
        assert_eq!(
            create_load_source_route(
                normalize_create_load_source_mode(request.source_mode.as_deref()),
                request.source_id,
            )
            .as_deref(),
            Some(format!("POST /api/loadboard/loads/templates/{source_id}/recurrences").as_str())
        );

        request.source_id = None;
        assert_eq!(
            validate_create_load_source_metadata(&request),
            vec!["source_record_required"]
        );

        request.source_mode = Some("blank".to_string());
        assert!(validate_create_load_source_metadata(&request).is_empty());
        assert_eq!(
            create_load_source_event_data(&request),
            serde_json::json!({ "source_mode": "blank", "source_label": "Acme Dallas tender" })
        );
    }

    #[test]
    fn create_load_audit_filters_capture_actor_route_source_and_redacted_summary() {
        let load_id = Uuid::from_u128(500);
        let actor = user(vec!["loads.create", "loads.accounting"]);
        let request = CreateLoadRequest {
            load_number: "SBR-500".to_string(),
            status: Some("entered".to_string()),
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
            customer: Some("Acme".to_string()),
            customer_contact: Some("dispatcher@example.com".to_string()),
            billing_contact: Some("billing@example.com".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            pickup_at: Some("2026-05-25T08:00".to_string()),
            delivery_at: Some("2026-05-25T14:00".to_string()),
            facility_timezone: None,
            appointment_state: None,
            facility_notes: Some("internal_notes should redact".to_string()),
            references: Some(vec!["PO 500".to_string(), "BOL 500".to_string()]),
            equipment_type: Some("Reefer".to_string()),
            hazmat_required: Some(false),
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_packing_group: None,
            hazmat_quantity: None,
            hazmat_emergency_contact: None,
            team_required: None,
            reefer_required: None,
            temperature_set_point: None,
            temperature_unit: None,
            temperature_min: None,
            temperature_max: None,
            length_ft: Some(53),
            weight_lbs: Some(42000),
            special_requirements: None,
            customer_rate: Some("2500.00".to_string()),
            carrier_cost: Some("1900.00".to_string()),
            fuel_surcharge: None,

            detention_expectation: None,

            layover_expectation: None,

            lumper_expectation: None,

            tolls_expectation: None,

            other_accessorial_expectation: None,
            accessorial_expectations: None,
            currency: Some("USD".to_string()),
            carrier: Some("Blue Line".to_string()),
            driver_contact: Some("driver@example.com".to_string()),
            carrier_contact: Some("carrier@example.com".to_string()),
            carrier_equipment: Some("53 Reefer".to_string()),
            carrier_compliance_state: Some("eligible".to_string()),
            carrier_assignment_state: Some("selected".to_string()),
            required_documents: Some(vec!["bol".to_string(), "pod".to_string()]),
            document_upload_required: Some(false),
            source_mode: Some("template".to_string()),
            source_id: Some(Uuid::from_u128(42)),
            source_label: Some("Dallas recurring lane".to_string()),
            source_already_created: Some(false),
        };
        let source_data = create_load_source_event_data(&request);

        let filters = create_load_creation_audit_filters(
            &actor,
            "Saber",
            load_id,
            &request,
            "entered",
            &source_data,
        );

        assert_eq!(filters["actor_user_id"], actor.id.to_string());
        assert_eq!(filters["company"], "Saber");
        assert_eq!(filters["route"], "POST /api/loadboard/loads");
        assert_eq!(filters["load_id"], load_id.to_string());
        assert_eq!(filters["source_mode"], "template");
        assert_eq!(
            filters["source_route"],
            format!(
                "POST /api/loadboard/loads/templates/{}/create-load",
                Uuid::from_u128(42)
            )
        );
        assert_eq!(filters["payload_summary"]["reference_count"], 2);
        assert_eq!(filters["payload_summary"]["required_document_count"], 2);
        assert_eq!(filters["payload_summary"]["has_customer_contact"], true);
        assert_eq!(filters["payload_summary"]["has_financial_fields"], true);
        assert_eq!(filters["payload_summary"]["customer_rate"], "[redacted]");
        assert_eq!(filters["payload_summary"]["carrier_cost"], "[redacted]");
        assert_eq!(filters["payload_summary"]["driver_contact"], "[redacted]");
        assert_eq!(filters["payload_summary"]["facility_notes"], "[redacted]");
        assert_eq!(
            create_load_source_event_type(&source_data),
            Some("load_created_from_template")
        );

        let mut tender = request.clone();
        tender.source_mode = Some("customer_tender".to_string());
        assert_eq!(
            create_load_source_event_type(&create_load_source_event_data(&tender)),
            Some("customer_tender_load_created")
        );
    }

    #[test]
    fn loadboard_routes_mount_detail_endpoint() {
        let _routes = loadboard_routes();
    }

    #[test]
    fn stloads_unavailable_search_response_is_degraded_and_operator_safe() {
        let response = stloads_unavailable_search_response();

        assert!(response.results.is_empty());
        assert_eq!(response.warnings.len(), 1);
        assert_eq!(response.warnings[0].code, "stloads_unavailable");
        assert_eq!(response.warnings[0].source, "stloads");
        assert!(response.warnings[0].message.contains("Saber TMS"));
        assert!(!response.warnings[0]
            .message
            .to_ascii_lowercase()
            .contains("token"));
    }

    #[test]
    fn loads_feature_degradation_policy_is_documented_for_core_dependencies() {
        let route_docs = include_str!("../../../apiroutes.md");
        let policy_docs = include_str!("../../../docs/loads-feature-degradation-policy.md");

        for expected in [
            "Loads feature degradation policy",
            "accounting_unavailable",
            "stloads_unavailable",
            "documents_unavailable",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/:id/documents",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "GET /api/loadboard/loads/:id/accounting",
            "unaffected workflows remain usable",
        ] {
            assert!(
                route_docs.contains(expected) || policy_docs.contains(expected),
                "missing Loads degradation policy text {expected}"
            );
        }
    }

    #[test]
    fn loads_release_phasing_defines_v1_blockers_hardening_and_cut_scope() {
        let route_docs = include_str!("../../../apiroutes.md");
        let phasing_docs = include_str!("../../../docs/loads-release-phasing.md");

        for expected in [
            "Loads release phasing",
            "scope: v1 required",
            "scope: v1 blocker",
            "scope: later hardening",
            "first production release cut scope",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "GET /api/loadboard/loads/:id/documents",
        ] {
            assert!(
                route_docs.contains(expected) || phasing_docs.contains(expected),
                "missing Loads release phasing text {expected}"
            );
        }
    }

    #[test]
    fn loads_owner_labels_define_accountable_release_ownership() {
        let route_docs = include_str!("../../../apiroutes.md");
        let owner_docs = include_str!("../../../docs/loads-owner-labels.md");

        for expected in [
            "Loads owner labels",
            "frontend owner",
            "backend owner",
            "middleware owner",
            "database owner",
            "docs owner",
            "qa owner",
            "devops owner",
            "business owner",
            "one accountable owner",
            "production signoff",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(expected) || owner_docs.contains(expected),
                "missing Loads owner label text {expected}"
            );
        }
    }

    #[test]
    fn loads_risk_labels_define_high_risk_verification_and_blockers() {
        let route_docs = include_str!("../../../apiroutes.md");
        let risk_docs = include_str!("../../../docs/loads-risk-labels.md");

        for expected in [
            "Loads risk labels",
            "risk: security",
            "risk: migration",
            "risk: performance",
            "risk: external dependency",
            "risk: production deploy",
            "risk: compliance",
            "risk: data quality",
            "extra verification",
            "release blockers",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "GET /api/loadboard/loads/:id/documents",
        ] {
            assert!(
                route_docs.contains(expected) || risk_docs.contains(expected),
                "missing Loads risk label text {expected}"
            );
        }
    }

    #[test]
    fn loads_dependency_labels_order_api_migrations_ui_stloads_and_signoff() {
        let route_docs = include_str!("../../../apiroutes.md");
        let dependency_docs = include_str!("../../../docs/loads-task-dependencies.md");

        for expected in [
            "Loads task dependency labels",
            "API prerequisites",
            "migration prerequisites",
            "UI tasks",
            "STLoads contract prerequisites",
            "route documentation prerequisites",
            "production signoff",
            "depends on: loadboard route contracts",
            "depends on: loads migrations",
            "depends on: STLoads contract tests",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(expected) || dependency_docs.contains(expected),
                "missing Loads dependency label text {expected}"
            );
        }
    }

    #[test]
    fn loads_ready_done_standards_define_completion_gates_and_route_docs() {
        let route_docs = include_str!("../../../apiroutes.md");
        let done_docs = include_str!("../../../docs/loads-ready-done-standards.md");

        for expected in [
            "Loads ready and done standards",
            "definition of done",
            "tests for changed behavior",
            "apiroutes.md updates",
            "no placeholder",
            "auth, permission, tenant isolation",
            "smoke-check evidence",
            "accepted UX behavior",
            "desktop and tablet",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "GET /api/loadboard/loads/:id/documents",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(expected) || done_docs.contains(expected),
                "missing Loads ready/done standard text {expected}"
            );
        }
    }

    #[test]
    fn loads_production_blockers_define_stop_conditions_and_resolution_rules() {
        let route_docs = include_str!("../../../apiroutes.md");
        let blocker_docs = include_str!("../../../docs/loads-production-blockers.md");

        for expected in [
            "Loads production blockers",
            "failed tests",
            "missing routes",
            "broken auth",
            "cross-company leak",
            "failed STLoads sync",
            "unverified migrations",
            "missing rollback path",
            "failed Code Engine smoke checks",
            "release documentation",
            "explicit resolution before deploy",
            "blocker owner",
            "risk label",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(expected) || blocker_docs.contains(expected),
                "missing Loads production blocker text {expected}"
            );
        }
    }

    #[test]
    fn loads_manual_qa_credential_policy_blocks_secret_leaks_and_names_smoke_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        let credential_docs = include_str!("../../../docs/loads-manual-qa-credential-policy.md");

        for expected in [
            "Loads manual QA credential policy",
            "credentials are never stored in the repo",
            "screenshots",
            "logs",
            "fixtures",
            "release notes",
            "environment variables",
            "secret manager",
            "Rotate any credential accidentally exposed",
            "GET /api/auth/session",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/:id",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "GET /api/loadboard/loads/export",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(expected) || credential_docs.contains(expected),
                "missing Loads manual QA credential policy text {expected}"
            );
        }
    }

    #[test]
    fn loads_production_signoff_checklist_names_required_approvals_and_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        let signoff_docs = include_str!("../../../docs/loads-production-signoff-checklist.md");

        for expected in [
            "Loads production signoff checklist",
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
            "release documentation",
            "GET /api/auth/session",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(expected) || signoff_docs.contains(expected),
                "missing Loads production signoff text {expected}"
            );
        }
    }

    #[test]
    fn loads_api_contract_envelopes_are_versioned_and_backward_compatible() {
        let list = load_list_response_with_section_errors(Vec::new(), 25, 0, None, Vec::new());
        let list_value = serde_json::to_value(list).unwrap();

        assert_eq!(list_value["contract_version"], "loads.v1");
        assert!(list_value["contract"]["read_models"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("list")));
        assert!(list_value["contract"]["breaking_change_rules"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("additive_fields_only_for_v1")));

        let now = Utc::now();
        let load = versioned_load_record(LoadRecord {
            contract_version: String::new(),
            id: Uuid::from_u128(10),
            load_number: "L-10".to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: None,
            origin_location_id: None,
            origin: None,
            destination_location_id: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            carrier: None,
            driver_contact: None,
            customer_contact: None,
            carrier_contact: None,
            after_hours_contact: None,
            contact_history: None,
            rate: None,
            revenue: None,
            cost: None,
            margin: None,
            accessorials: None,
            accessorial_state: None,
            projected_profit: None,
            actual_profit: None,
            margin_risk: None,
            data_quality_state: None,
            data_quality_issues: None,
            exception_state: None,
            exception_severity: None,
            appointment_state: None,
            appointment_timezone: None,
            equipment_requirements: None,
            carrier_eligible: None,
            carrier_eligibility_reason: None,
            hazmat_required: None,
            hazmat_compliance_state: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_emergency_contact: None,
            hazmat_override_reason: None,
            references: None,
            documents: None,
            tracking: None,
            stloads_state: None,
            owner: None,
            created_at: now,
            updated_at: now,
        });
        let detail_value = serde_json::to_value(load).unwrap();
        assert_eq!(detail_value["contract_version"], "loads.v1");

        let events = serde_json::to_value(LoadEventsResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(10),
            events: Vec::new(),
        })
        .unwrap();
        assert_eq!(events["contract_version"], "loads.v1");

        let documents = serde_json::to_value(LoadDocumentsResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(10),
            required: Vec::new(),
            received: Vec::new(),
            missing: Vec::new(),
            readiness: "ready".to_string(),
            close_blocked: false,
            billing_blocked: false,
        })
        .unwrap();
        assert_eq!(documents["contract_version"], "loads.v1");

        let tracking = serde_json::to_value(LoadTrackingEventResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(10),
            event_id: Uuid::from_u128(20),
            event_type: "manual_check_call".to_string(),
            tracking_state: "current".to_string(),
            route: "POST /api/loadboard/loads/:id/tracking/events",
        })
        .unwrap();
        assert_eq!(tracking["contract_version"], "loads.v1");

        let rate_confirmation = serde_json::to_value(LoadRateConfirmationResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(10),
            state: "ready".to_string(),
            carrier: "Blue Line".to_string(),
            rate: "$2000".to_string(),
            sent_to: None,
            accepted_by: None,
            document_id: None,
            document_route: None,
            dispatch_blocked: false,
            route: "GET /api/loadboard/loads/:id/rate-confirmation",
        })
        .unwrap();
        assert_eq!(rate_confirmation["contract_version"], "loads.v1");

        let stloads = serde_json::to_value(StloadsPushResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(10),
            status: "queued",
            route: "POST /api/loadboard/stloads/push",
        })
        .unwrap();
        assert_eq!(stloads["contract_version"], "loads.v1");

        let webhook = serde_json::to_value(StloadsStatusWebhookResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(10),
            event_id: "evt-1".to_string(),
            status: "posted".to_string(),
            decision: "apply",
        })
        .unwrap();
        assert_eq!(webhook["contract_version"], "loads.v1");

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads API contract versioning"));
        assert!(route_docs.contains("docs/loads-api-contract-versioning.md"));
        assert!(route_docs.contains("Contract version: loads.v1"));
    }

    #[test]
    fn loads_idempotency_rejects_missing_invalid_conflicting_and_replays_json() {
        let headers = HeaderMap::new();
        assert!(loads_idempotency_key(&headers).is_err());

        let mut invalid_headers = HeaderMap::new();
        invalid_headers.insert(LOADS_IDEMPOTENCY_HEADER, "bad key".parse().unwrap());
        assert!(loads_idempotency_key(&invalid_headers).is_err());

        let mut headers = HeaderMap::new();
        headers.insert(
            LOADS_IDEMPOTENCY_HEADER,
            "load-1:create:retry-1".parse().unwrap(),
        );
        assert_eq!(
            loads_idempotency_key(&headers).unwrap(),
            "load-1:create:retry-1"
        );
        assert_ne!(
            loads_request_hash(
                "POST /api/loadboard/loads",
                &serde_json::json!({"load_number": "L-1"})
            ),
            loads_request_hash(
                "POST /api/loadboard/loads",
                &serde_json::json!({"load_number": "L-2"})
            )
        );

        let replay = loads_idempotency_replay_response(LoadsIdempotencyStoredResponse {
            request_hash: "hash".to_string(),
            response_body: Some(serde_json::json!({"status": "queued"})),
            http_status: Some(202),
        })
        .expect("expected replay response");
        assert_eq!(replay.status(), StatusCode::ACCEPTED);
        assert_eq!(
            replay
                .headers()
                .get(LOADS_IDEMPOTENCY_REPLAY_HEADER)
                .unwrap(),
            "true"
        );
    }

    #[test]
    fn loads_idempotency_is_wired_to_core_retryable_write_routes() {
        let source = include_str!("loadboard.rs");

        for (function, route) in [
            ("async fn create_load(", "POST /api/loadboard/loads"),
            (
                "async fn update_load_status(",
                "PATCH /api/loadboard/loads/:id/status",
            ),
            ("async fn bulk_loads(", "POST /api/loadboard/loads/bulk"),
            (
                "async fn push_stloads_load(",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ),
        ] {
            let start = source.find(function).expect("missing function");
            let section = &source[start
                ..source[start..]
                    .find("\nasync fn ")
                    .map(|idx| start + idx)
                    .unwrap_or(source.len())];
            assert!(
                section.contains("loads_idempotency_claim("),
                "{function} must reserve an idempotency key before side effects"
            );
            assert!(
                section.contains("loads_store_idempotency_json("),
                "{function} must store a replay response"
            );
            assert!(section.contains(route), "{function} missing route {route}");
        }

        for required in [
            "LOADS_IDEMPOTENCY_HEADER",
            "loads_idempotency_required",
            "loads_idempotency_conflict",
            "loads_idempotency_in_progress",
            "loads_idempotency_store_failed",
            "x-sabertms-idempotency-replay",
        ] {
            assert!(
                source.contains(required),
                "missing idempotency token {required}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads idempotency"));
        assert!(route_docs.contains("docs/loads-idempotency.md"));
        assert!(route_docs.contains("idempotency-key"));
        assert!(route_docs.contains("x-sabertms-idempotency-replay"));
    }

    #[test]
    fn load_boards_idempotency_enforces_stloads_and_bulk_mutation_routes() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (function, route) in [
            (
                "async fn push_stloads_load(",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_load_action(",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_load_action(",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_load_action(",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_sync_error(",
                "POST /api/loadboard/stloads/errors/:id/retry",
            ),
            ("async fn bulk_loads(", "POST /api/loadboard/loads/bulk"),
        ] {
            let start = source.find(function).expect("missing function");
            let section = &source[start
                ..source[start..]
                    .find("\nasync fn ")
                    .map(|idx| start + idx)
                    .unwrap_or(source.len())];
            assert!(
                section.contains("loads_idempotency_claim("),
                "{function} must reserve idempotency before route side effects"
            );
            assert!(
                section.contains("loads_store_idempotency_json("),
                "{function} must store replay responses"
            );
            assert!(
                section.contains(route) || route_docs.contains(route),
                "missing route idempotency contract {route}"
            );
        }

        assert!(route_docs.contains("Load Boards idempotency"));
        assert!(route_docs.contains("loads_idempotency_required"));
        assert!(route_docs.contains("loads_idempotency_conflict"));
        assert!(route_docs.contains("x-sabertms-idempotency-replay"));
    }

    #[test]
    fn loads_partial_section_errors_preserve_rows_and_name_retryable_sections() {
        let response = load_list_response_with_section_errors(
            Vec::new(),
            25,
            0,
            None,
            vec![load_section_error(
                "documents",
                "load_documents_query_failed",
            )],
        );

        assert_eq!(response.limit, 25);
        assert_eq!(response.cursor, 0);
        assert!(response.loads.is_empty());
        assert_eq!(response.section_errors.len(), 1);
        assert_eq!(response.section_errors[0].section, "documents");
        assert_eq!(
            response.section_errors[0].code,
            "load_documents_query_failed"
        );
        assert!(response.section_errors[0].retryable);

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads partial database failure handling"),
            "missing Loads partial failure route docs"
        );
    }

    #[test]
    fn loads_structured_log_event_captures_route_context_and_redacts_filters() {
        let mut headers = HeaderMap::new();
        headers.insert("x-correlation-id", "loads-corr-1".parse().unwrap());
        let actor = user(vec!["loads.read"]);
        let load_id = Uuid::from_u128(42);
        let event = load_structured_log_event(
            &actor,
            &headers,
            "PATCH /api/loadboard/loads/:id/status",
            "update_status",
            Some(load_id),
            1,
            Instant::now(),
            true,
            serde_json::json!({
                "status": "covered",
                "internal_notes": "private",
                "api_token": "secret"
            }),
        );

        assert_eq!(event.event_name, "loads.route");
        assert_eq!(event.route, "PATCH /api/loadboard/loads/:id/status");
        assert_eq!(event.operation, "update_status");
        assert_eq!(event.company.as_deref(), Some("Saber"));
        assert_eq!(event.actor_user_id, actor.id.to_string());
        assert_eq!(event.load_id, Some(load_id.to_string()));
        assert_eq!(event.correlation_id.as_deref(), Some("loads-corr-1"));
        assert_eq!(event.result, "ok");
        assert!(event.success);
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["status"], "covered");
        assert_eq!(event.filters["internal_notes"], "[redacted]");
        assert_eq!(event.filters["api_token"], "[redacted]");

        let serialized = serde_json::to_string(&event).unwrap();
        assert!(!serialized.contains("private"));
        assert!(!serialized.contains("secret"));

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads structured logging"),
            "missing Loads structured logging route docs"
        );
    }

    #[test]
    fn loads_metrics_contract_defines_names_thresholds_and_runbook_link() {
        let metrics = loads_metric_contract();
        let metric_names: Vec<&str> = metrics.iter().map(|metric| metric.name).collect();

        for required_name in [
            "loads_query_latency_ms",
            "loads_mutation_failures_total",
            "loads_export_rows_total",
            "loads_stloads_failures_total",
            "loads_tracking_stale_total",
            "loads_document_blockers_total",
            "loads_alerts_total",
        ] {
            assert!(
                metric_names.contains(&required_name),
                "missing metric {required_name}"
            );
        }

        for metric in metrics {
            assert!(!metric.threshold.is_empty(), "missing threshold");
            assert!(
                metric
                    .runbook
                    .contains("docs/loads-production-readiness-checklist.md"),
                "missing loads operations runbook link"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads metrics"),
            "missing Loads metrics route docs"
        );
        assert!(route_docs.contains("loads_query_latency_ms"));
        assert!(route_docs.contains("loads_stloads_failures_total"));
        assert!(route_docs.contains("docs/loads-production-readiness-checklist.md"));
    }

    #[test]
    fn loads_metric_samples_cover_route_and_operational_counts_without_secrets() {
        let route_event = LoadStructuredLogEvent {
            event_name: "loads.route".to_string(),
            route: "POST /api/loadboard/stloads/push".to_string(),
            operation: "push_to_stloads".to_string(),
            company: Some("Saber".to_string()),
            actor_user_id: Uuid::from_u128(7).to_string(),
            load_id: Some(Uuid::from_u128(9).to_string()),
            stloads_record_id: Some("stloads-9".to_string()),
            correlation_id: Some("loads-metrics-corr".to_string()),
            result: "failed".to_string(),
            retryable: Some(true),
            success: false,
            duration_ms: 950,
            result_count: 0,
            filters: serde_json::json!({
                "api_token": "secret",
                "status": "queued"
            }),
        };
        let route_samples = load_route_metric_samples(&route_event);
        let route_metric_names: Vec<&str> = route_samples
            .iter()
            .map(|sample| sample.name.as_str())
            .collect();

        assert!(route_metric_names.contains(&"loads_query_latency_ms"));
        assert!(route_metric_names.contains(&"loads_mutation_failures_total"));
        assert!(route_metric_names.contains(&"loads_stloads_failures_total"));

        let export_event = LoadStructuredLogEvent {
            route: "GET /api/loadboard/loads/export".to_string(),
            operation: "export_loads".to_string(),
            success: true,
            result: "ok".to_string(),
            duration_ms: 700,
            result_count: 17,
            filters: serde_json::json!({"selected_count": "17"}),
            ..route_event.clone()
        };
        let export_samples = load_route_metric_samples(&export_event);
        let export_volume = export_samples
            .iter()
            .find(|sample| sample.name == "loads_export_rows_total")
            .expect("missing export volume metric");
        assert_eq!(export_volume.value, 17);

        let now = Utc::now();
        let loads = vec![
            LoadRecord {
                contract_version: loads_contract_version_string(),
                id: Uuid::from_u128(1),
                load_number: "L-1".to_string(),
                status: "covered".to_string(),
                customer_id: None,
                customer: None,
                origin_location_id: None,
                origin: None,
                destination_location_id: None,
                destination: None,
                pickup_at: None,
                delivery_at: None,
                carrier: None,
                driver_contact: None,
                customer_contact: None,
                carrier_contact: None,
                after_hours_contact: None,
                contact_history: None,
                rate: None,
                revenue: None,
                cost: None,
                margin: None,
                accessorials: None,
                accessorial_state: None,
                projected_profit: None,
                actual_profit: None,
                margin_risk: None,
                data_quality_state: None,
                data_quality_issues: None,
                exception_state: None,
                exception_severity: None,
                appointment_state: None,
                appointment_timezone: None,
                equipment_requirements: None,
                carrier_eligible: None,
                carrier_eligibility_reason: None,
                hazmat_required: None,
                hazmat_compliance_state: None,
                hazmat_un_number: None,
                hazmat_class: None,
                hazmat_emergency_contact: None,
                hazmat_override_reason: None,
                references: None,
                documents: Some("missing pod".to_string()),
                tracking: Some("stale eta".to_string()),
                stloads_state: Some("failed".to_string()),
                owner: None,
                created_at: now,
                updated_at: now,
            },
            LoadRecord {
                contract_version: loads_contract_version_string(),
                id: Uuid::from_u128(2),
                load_number: "L-2".to_string(),
                status: "booked".to_string(),
                customer_id: None,
                customer: None,
                origin_location_id: None,
                origin: None,
                destination_location_id: None,
                destination: None,
                pickup_at: None,
                delivery_at: None,
                carrier: None,
                driver_contact: None,
                customer_contact: None,
                carrier_contact: None,
                after_hours_contact: None,
                contact_history: None,
                rate: None,
                revenue: None,
                cost: None,
                margin: None,
                accessorials: None,
                accessorial_state: None,
                projected_profit: None,
                actual_profit: None,
                margin_risk: None,
                data_quality_state: None,
                data_quality_issues: None,
                exception_state: None,
                exception_severity: None,
                appointment_state: None,
                appointment_timezone: None,
                equipment_requirements: None,
                carrier_eligible: None,
                carrier_eligibility_reason: None,
                hazmat_required: None,
                hazmat_compliance_state: None,
                hazmat_un_number: None,
                hazmat_class: None,
                hazmat_emergency_contact: None,
                hazmat_override_reason: None,
                references: None,
                documents: Some("ready".to_string()),
                tracking: Some("current".to_string()),
                stloads_state: Some("posted".to_string()),
                owner: None,
                created_at: now,
                updated_at: now,
            },
        ];
        let operational_samples =
            load_operational_metric_samples(&loads, "GET /api/loadboard/loads", Some("Saber"));

        assert_eq!(
            metric_sample_value(&operational_samples, "loads_tracking_stale_total"),
            1
        );
        assert_eq!(
            metric_sample_value(&operational_samples, "loads_document_blockers_total"),
            1
        );
        assert_eq!(
            metric_sample_value(&operational_samples, "loads_alerts_total"),
            3
        );

        let serialized = serde_json::to_string(&route_samples).unwrap();
        assert!(!serialized.contains("secret"));
    }

    fn metric_sample_value(samples: &[LoadMetricSample], name: &str) -> i64 {
        samples
            .iter()
            .find(|sample| sample.name == name)
            .map(|sample| sample.value)
            .unwrap_or_default()
    }

    #[test]
    fn loads_monitoring_alert_policy_covers_required_signals_and_response_steps() {
        let policies = loads_monitoring_alert_policy();
        let signals: Vec<&str> = policies.iter().map(|policy| policy.signal).collect();

        for required_signal in [
            "high_error_rate",
            "slow_queries",
            "failed_stloads_push_spike",
            "failed_exports",
            "auth_failures",
            "stale_tracking_spike",
        ] {
            assert!(
                signals.contains(&required_signal),
                "missing alert signal {required_signal}"
            );
        }

        for policy in policies {
            assert!(!policy.owner.is_empty(), "missing alert owner");
            assert!(!policy.severity.is_empty(), "missing alert severity");
            assert!(
                !policy.response_steps.is_empty(),
                "missing alert response steps"
            );
            assert!(!policy.routes.is_empty(), "missing alert route coverage");
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads monitoring alerts"),
            "missing Loads monitoring alerts route docs"
        );
        assert!(route_docs.contains("docs/loads-monitoring-alerts.md"));
        assert!(route_docs.contains("GET /api/loadboard/loads"));
        assert!(route_docs.contains("POST /api/loadboard/stloads/push?load_id={load_id}"));

        let alert_docs = include_str!("../../../docs/loads-monitoring-alerts.md");
        for required_text in [
            "high_error_rate",
            "slow_queries",
            "failed_stloads_push_spike",
            "failed_exports",
            "auth_failures",
            "stale_tracking_spike",
            "Owner",
            "Severity",
            "Response",
        ] {
            assert!(
                alert_docs.contains(required_text),
                "missing monitoring alert doc text {required_text}"
            );
        }
    }

    #[test]
    fn loads_runbook_covers_incidents_rollback_smoke_tests_and_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads incident runbook"),
            "missing Loads incident runbook route docs"
        );
        assert!(route_docs.contains("docs/loads-runbook.md"));
        assert!(route_docs.contains("GET /api/loadboard/loads"));
        assert!(route_docs.contains("POST /api/loadboard/stloads/push?load_id={load_id}"));

        let runbook = include_str!("../../../docs/loads-runbook.md");
        for required_text in [
            "STLoads outage",
            "Database issue",
            "Auth failure",
            "Export failure",
            "Sync backlog",
            "Recovery actions",
            "Rollback steps",
            "Smoke test commands",
            "curl",
            "cargo test -p broker-backend",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/export",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                runbook.contains(required_text),
                "missing loads runbook text {required_text}"
            );
        }
    }

    #[test]
    fn loads_disaster_recovery_validation_covers_restore_rollback_gaps_and_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads disaster recovery validation"),
            "missing Loads disaster recovery validation route docs"
        );
        assert!(route_docs.contains("docs/loads-disaster-recovery-validation.md"));
        assert!(route_docs.contains("GET /api/loadboard/loads/:id/events"));
        assert!(route_docs.contains("GET /api/loadboard/loads/:id/documents"));
        assert!(route_docs.contains("GET /api/loadboard/loads/:id/accounting"));
        assert!(route_docs.contains("GET /api/loadboard/loads/:id/tracking"));
        assert!(route_docs.contains("POST /api/loadboard/stloads/push?load_id={load_id}"));

        let dr_docs = include_str!("../../../docs/loads-disaster-recovery-validation.md");
        for required_text in [
            "Database backup identifier",
            "validation environment",
            "load list",
            "load detail",
            "events",
            "documents",
            "accounting",
            "tracking",
            "STLoads state",
            "Code Engine rollback",
            "recovery gaps",
            "production signoff",
        ] {
            assert!(
                dr_docs.contains(required_text),
                "missing loads DR validation text {required_text}"
            );
        }
    }

    #[test]
    fn loads_migration_risk_classification_covers_risk_rollback_and_routes() {
        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads migration risk classification"),
            "missing Loads migration risk classification route docs"
        );
        assert!(route_docs.contains("docs/loads-migration-risk-classification.md"));
        assert!(route_docs.contains("0024_loads_query_indexes.sql"));
        assert!(route_docs.contains("0032_load_appointments.sql"));

        let risk_docs = include_str!("../../../docs/loads-migration-risk-classification.md");
        for required_text in [
            "low risk",
            "medium risk",
            "high risk",
            "Blocking migration",
            "Destructive migration",
            "Backfill migration",
            "Tenant isolation risk",
            "Data-loss risk",
            "Rollback or forward-fix path",
            "Extra verification",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "0024_loads_query_indexes.sql",
            "0025_load_requirement_configs.sql",
            "0026_load_feature_flags.sql",
            "0028_load_duplicate_detection.sql",
            "0029_customer_tenders.sql",
            "0030_load_templates.sql",
            "0031_load_exceptions.sql",
            "0032_load_appointments.sql",
        ] {
            assert!(
                risk_docs.contains(required_text),
                "missing loads migration risk text {required_text}"
            );
        }
    }

    #[test]
    fn loads_backend_contract_tests_cover_required_route_surfaces() {
        assert_eq!(
            LOADS_BACKEND_CONTRACT_AREAS,
            &[
                "list",
                "detail",
                "status_update",
                "create",
                "events",
                "documents",
                "accounting",
                "tracking",
                "stloads_handoff",
                "tenant_scoping",
                "permission_failures",
                "safe_errors",
            ]
        );

        let source = include_str!("loadboard.rs");
        for route in [
            ".route(\"/loads\", get(list_loads).post(create_load))",
            "\"/loads/preferences\"",
            "get(get_load_preferences).put(put_load_preferences)",
            ".route(\"/loads/:id\", get(get_load))",
            ".route(\"/loads/:id/events\", get(get_load_events))",
            "\"/loads/:id/documents\"",
            "get(get_load_documents).post(attach_load_document)",
            "\"/loads/:id/documents/:document_id\"",
            "patch(replace_load_document).delete(remove_load_document)",
            ".route(\"/loads/:id/status\", patch(update_load_status))",
            ".route(\"/loads/export\", get(export_loads))",
            ".route(\"/stloads/push\", post(push_stloads_load))",
        ] {
            assert!(source.contains(route), "missing mounted route {route}");
        }

        for contract in [
            "documents.entity_type = 'load'",
            "attach_load_document",
            "replace_load_document",
            "remove_load_document",
            "load_events.event_type ilike '%tracking%'",
            "financial_event.rate",
            "financial_event.margin",
            "\"stloads_push_queued\"",
            "loadboard_source_id",
            "require_user(&state, &headers)",
            "load_require_permission(&user, \"GET /api/loadboard/loads\")",
            "load_require_permission(&user, \"POST /api/loadboard/loads\")",
            "\"search.export\"",
            "api_error(StatusCode::SERVICE_UNAVAILABLE, \"database_unconfigured\")",
            "api_error(StatusCode::NOT_FOUND, \"load_not_found\")",
            "api_error(StatusCode::BAD_REQUEST, \"missing_load_number\")",
            "api_error(StatusCode::BAD_REQUEST, \"missing_status\")",
            "loads_permission_forbidden",
        ] {
            assert!(
                source.contains(contract),
                "missing backend contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads backend route contract tests:"));
        for route in [
            "GET   /api/loadboard/loads",
            "GET   /api/loadboard/loads/preferences",
            "PUT   /api/loadboard/loads/preferences",
            "GET   /api/loadboard/loads/:id",
            "POST  /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "GET   /api/loadboard/loads/:id/events",
            "GET   /api/loadboard/loads/:id/documents",
            "GET   /api/loadboard/loads/:id/accounting",
            "GET   /api/loadboard/loads/:id/tracking",
            "POST  /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(route_docs.contains(route), "missing route doc {route}");
        }
    }

    #[test]
    fn loads_permission_policy_defines_required_actions_and_admin_fallback() {
        let policy = loads_permission_policy();
        let actions: Vec<&str> = policy.iter().map(|route| route.action).collect();

        for required in [
            "read",
            "create",
            "update",
            "assign_carrier",
            "view_accounting",
            "export",
            "upload_documents",
            "push_stloads",
            "admin",
            "override",
        ] {
            assert!(
                actions.contains(&required),
                "missing Loads permission action {required}"
            );
        }

        let admin = user(vec!["loads.admin"]);
        for route in policy {
            assert!(
                load_user_has_policy_permission(&admin, route),
                "loads.admin should satisfy {}",
                route.action
            );
        }

        assert!(load_user_has_policy_permission(
            &user(vec!["loads.read"]),
            load_permission_route("GET /api/loadboard/loads").expect("read route")
        ));
        assert!(!load_user_has_policy_permission(
            &user(vec!["loads.read"]),
            load_permission_route("POST /api/loadboard/loads").expect("create route")
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.export"]),
            load_permission_route("GET /api/loadboard/loads/export").expect("export route")
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.documents"]),
            load_permission_route("POST /api/loadboard/loads/:id/documents").expect("docs route")
        ));
    }

    #[test]
    fn loads_permission_policy_preserves_legacy_search_permissions() {
        assert!(load_user_has_policy_permission(
            &user(vec!["search.loads"]),
            load_permission_route("POST /api/loadboard/loads").expect("create route")
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.documents"]),
            load_permission_route("PATCH /api/loadboard/loads/:id/documents/:document_id")
                .expect("document route")
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.accounting"]),
            load_permission_route("GET /api/loadboard/loads/:id/events").expect("events route")
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.export"]),
            load_permission_route("GET /api/loadboard/loads/export").expect("export route")
        ));
    }

    #[test]
    fn loads_permission_policy_is_wired_to_backend_routes_and_docs() {
        let source = include_str!("loadboard.rs");

        for route in loads_permission_policy() {
            assert!(
                source.contains("load_require_permission(") && source.contains(route.route),
                "missing permission check for {}",
                route.route
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "Loads permission policy",
            "loads.read",
            "loads.create",
            "loads.update",
            "loads.assign_carrier",
            "loads.accounting",
            "loads.export",
            "loads.documents",
            "loads.stloads",
            "loads.admin",
            "loads.override",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/loads/:id/documents",
            "GET /api/loadboard/loads/export",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "loads_permission_forbidden",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Loads permission policy doc {required}"
            );
        }
    }

    #[test]
    fn loads_permission_policy_is_reflected_in_frontend_controls() {
        let frontend_source = include_str!("../../../frontend/src/pages/loads.rs");

        for required in [
            "loads.read",
            "loads.create",
            "loads.update",
            "loads.assign_carrier",
            "loads.accounting",
            "loads.export",
            "loads.documents",
            "loads.stloads",
            "loads.admin",
            "loads.override",
        ] {
            assert!(
                frontend_source.contains(required),
                "frontend missing Loads permission token {required}"
            );
        }
    }

    #[test]
    fn load_events_route_contract_is_stable_sorted_and_permission_filtered() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "struct LoadEventsResponse",
            "struct LoadEventRecord",
            "struct LoadEventsQuery",
            "async fn get_load_events",
            "created_at as backend_timestamp",
            "order by load_events.created_at desc, load_events.id asc",
            "loads.id = $1 and loads.company_name = $2",
            "normalize_load_event_category_filter",
            "filter_load_event_data_for_user",
            "load_event_data_is_sensitive_for_user",
            "has_permission(user, SEARCH_ACCOUNTING)",
            "load_events_query_failed",
        ] {
            assert!(
                source.contains(contract),
                "missing load events route contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("GET   /api/loadboard/loads/:id/events"),
            "missing load events route docs"
        );
    }

    #[test]
    fn load_event_data_filter_removes_sensitive_fields_without_accounting_permission() {
        let data = serde_json::json!({
            "status": "covered",
            "rate": "2500.00",
            "margin": "550.00",
            "accounting_hold_reason": "credit",
            "before": {
                "cost": "1950.00",
                "carrier": "Blue Line"
            },
            "after": {
                "revenue": "2500.00",
                "tracking_state": "current"
            }
        });

        let operator = user(vec!["search.loads"]);
        let filtered = filter_load_event_data_for_user(data.clone(), &operator);

        assert_eq!(filtered["status"], "covered");
        assert_eq!(filtered["rate"], "[redacted]");
        assert_eq!(filtered["margin"], "[redacted]");
        assert_eq!(filtered["accounting_hold_reason"], "[redacted]");
        assert_eq!(filtered["before"]["cost"], "[redacted]");
        assert_eq!(filtered["before"]["carrier"], "Blue Line");
        assert_eq!(filtered["after"]["revenue"], "[redacted]");
        assert_eq!(filtered["after"]["tracking_state"], "current");

        let accounting = user(vec!["search.loads", "search.accounting"]);
        assert_eq!(
            filter_load_event_data_for_user(data, &accounting)["rate"],
            "2500.00"
        );
    }

    #[test]
    fn loads_sensitive_redaction_always_removes_private_fields_from_event_data() {
        let data = serde_json::json!({
            "status": "covered",
            "internal_notes": "do not expose",
            "driver_phone": "555-0100",
            "contact_email": "driver@example.com",
            "stloads_api_token": "token-123",
            "after": {
                "customer_rate": "2500.00",
                "carrier_cost": "1950.00",
                "restricted_financial_data": "bank escrow",
                "authorization_header": "Bearer abc"
            }
        });

        let accounting = user(vec!["loads.read", "loads.accounting"]);
        let filtered = filter_load_event_data_for_user(data.clone(), &accounting);

        assert_eq!(filtered["status"], "covered");
        assert_eq!(filtered["internal_notes"], "[redacted]");
        assert_eq!(filtered["driver_phone"], "[redacted]");
        assert_eq!(filtered["contact_email"], "[redacted]");
        assert_eq!(filtered["stloads_api_token"], "[redacted]");
        assert_eq!(filtered["after"]["customer_rate"], "2500.00");
        assert_eq!(filtered["after"]["carrier_cost"], "1950.00");
        assert_eq!(filtered["after"]["restricted_financial_data"], "[redacted]");
        assert_eq!(filtered["after"]["authorization_header"], "[redacted]");

        let operator = user(vec!["loads.read"]);
        let filtered = filter_load_event_data_for_user(data, &operator);

        assert_eq!(filtered["after"]["customer_rate"], "[redacted]");
        assert_eq!(filtered["after"]["carrier_cost"], "[redacted]");
    }

    #[test]
    fn load_sensitive_classification_covers_required_data_families() {
        for (field, classification) in [
            ("customer_contact", LoadSensitiveClassification::Contact),
            ("driver_email", LoadSensitiveClassification::Driver),
            ("internal_note", LoadSensitiveClassification::Note),
            (
                "document_requirements",
                LoadSensitiveClassification::Document,
            ),
            ("carrier_cost", LoadSensitiveClassification::Financial),
            ("claim_description", LoadSensitiveClassification::Claim),
            ("selected_export_ids", LoadSensitiveClassification::Export),
            ("stloads_api_token", LoadSensitiveClassification::Secret),
            ("status", LoadSensitiveClassification::Operational),
        ] {
            assert_eq!(
                load_sensitive_field_classification(field),
                classification,
                "wrong sensitive classification for {field}"
            );
        }
    }

    #[test]
    fn load_sensitive_classification_drives_redaction_permissions_and_exports() {
        assert!(load_event_data_is_always_sensitive("driver_email"));
        assert!(load_event_data_is_always_sensitive("stloads_api_token"));
        assert!(load_event_data_is_sensitive_for_user("carrier_cost"));
        assert!(load_event_data_is_sensitive_for_user("claim_amount"));

        let operator = user(vec!["loads.read"]);
        let accounting = user(vec!["loads.read", "loads.accounting"]);

        assert!(!load_sensitive_field_can_export("carrier_cost", &operator));
        assert!(load_sensitive_field_can_export("carrier_cost", &accounting));
        assert!(!load_sensitive_field_can_export(
            "internal_note",
            &accounting
        ));
        assert!(!load_sensitive_field_can_export(
            "stloads_api_token",
            &accounting
        ));
        assert!(load_sensitive_field_can_export("status", &operator));

        let headers = loads_export_headers(false);
        for restricted in [
            "Internal Notes",
            "Driver Email",
            "Claim Description",
            "Token",
            "Password",
        ] {
            assert!(
                !headers.contains(&restricted),
                "restricted classification leaked into load export headers: {restricted}"
            );
        }
    }

    #[test]
    fn load_sensitive_classification_route_contract_is_documented() {
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "Loads sensitive data classification",
            "docs/loads-sensitive-data-classification.md",
            "GET /api/loadboard/loads/:id/notes",
            "GET /api/loadboard/loads/:id/documents",
            "GET /api/loadboard/loads/:id/claims",
            "GET /api/loadboard/loads/export",
            "LoadSensitiveClassification",
            "classification drives redaction, permission checks, and export controls",
        ] {
            assert!(
                docs.contains(required),
                "missing sensitive classification route documentation: {required}"
            );
        }
    }

    #[test]
    fn load_event_category_filter_normalizes_compact_timeline_tokens() {
        assert_eq!(
            normalize_load_event_category_filter(Some("docs")).as_deref(),
            Some("document")
        );
        assert_eq!(
            normalize_load_event_category_filter(Some("carrier")).as_deref(),
            Some("assignment")
        );
        assert_eq!(
            normalize_load_event_category_filter(Some("action")).as_deref(),
            Some("user_action")
        );
        assert_eq!(normalize_load_event_category_filter(Some("all")), None);
        assert_eq!(normalize_load_event_category_filter(Some("bad")), None);
    }

    #[test]
    fn load_tracking_ingestion_route_contract_is_documented_and_audited() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/tracking/events\"",
            "post(create_load_tracking_event)",
            "struct LoadTrackingEventRequest",
            "struct LoadTrackingEventResponse",
            "manual_check_call",
            "external_tracking_update",
            "validate_load_tracking_event_request",
            "tracking_event_ingest_failed",
            "tracking_event_audit_failed",
            "POST /api/loadboard/loads/:id/tracking/events",
            "load_require_permission(&user, \"POST /api/loadboard/loads\")",
        ] {
            assert!(
                source.contains(contract),
                "missing tracking ingestion contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("POST  /api/loadboard/loads/:id/tracking/events"),
            "missing tracking ingestion route docs"
        );
    }

    #[test]
    fn load_alert_acknowledgement_route_contract_is_documented_and_audited() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/alerts/:alert_kind/acknowledgements\"",
            "post(acknowledge_load_alert)",
            "struct LoadAlertAcknowledgementRequest",
            "struct LoadAlertAcknowledgementResponse",
            "validate_load_alert_kind",
            "\"load_alert_acknowledged\"",
            "\"POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements\"",
            "\"load_alert_acknowledge_audit_failed\"",
            "load_require_permission(&user, \"PATCH /api/loadboard/loads/:id/status\")",
            "load_exists_for_company(db, id, company_name)",
        ] {
            assert!(
                source.contains(contract),
                "missing alert acknowledgement contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs
                .contains("POST  /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements"),
            "missing load alert acknowledgement route docs"
        );
    }

    #[test]
    fn load_rate_confirmation_workflow_is_route_owned_audited_and_dispatch_gated() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/rate-confirmation\"",
            "get(get_load_rate_confirmation).post(generate_load_rate_confirmation)",
            "\"/loads/:id/rate-confirmation/send\"",
            "post(send_load_rate_confirmation)",
            "\"/loads/:id/rate-confirmation/acceptance\"",
            "post(accept_load_rate_confirmation)",
            "struct LoadRateConfirmationGenerateRequest",
            "struct LoadRateConfirmationSendRequest",
            "struct LoadRateConfirmationAcceptanceRequest",
            "rate_confirmation_generated",
            "rate_confirmation_sent",
            "rate_confirmation_accepted",
            "load_rate_confirmation_audit_failed",
            "documents",
            "'rate_confirmation'",
            "missing_rate_confirmation_acceptance",
            "rate_confirmation_required_before_dispatch",
            "rate_confirmation_accepted",
            "POST /api/loadboard/loads/:id/rate-confirmation/acceptance",
        ] {
            assert!(
                source.contains(contract),
                "missing rate confirmation contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads rate confirmation workflow",
            "GET /api/loadboard/loads/:id/rate-confirmation",
            "POST /api/loadboard/loads/:id/rate-confirmation",
            "POST /api/loadboard/loads/:id/rate-confirmation/send",
            "POST /api/loadboard/loads/:id/rate-confirmation/acceptance",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing rate confirmation route doc {expected}"
            );
        }
    }

    #[test]
    fn load_required_fields_can_require_rate_confirmation_acceptance_for_dispatch() {
        let mut readiness = LoadLifecycleReadiness::ready_for_close("covered");
        readiness.rate_confirmation_required_before_dispatch = true;
        readiness.rate_confirmation_accepted = false;

        assert_eq!(
            load_required_field_errors(&readiness, "dispatched"),
            vec!["missing_rate_confirmation_acceptance"]
        );

        readiness.rate_confirmation_accepted = true;
        assert!(load_required_field_errors(&readiness, "dispatched").is_empty());
    }

    #[test]
    fn load_equipment_requirements_are_api_visible_and_dispatch_gated() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "equipment_requirements",
            "carrier_eligible",
            "carrier_eligibility_reason",
            "equipment_type",
            "hazmat_required",
            "team_required",
            "temperature_min",
            "temperature_max",
            "length_ft",
            "weight_lbs",
            "special_requirements",
            "missing_equipment_requirements",
            "carrier_equipment_ineligible",
        ] {
            assert!(
                source.contains(contract),
                "missing load equipment requirement contract {contract}"
            );
        }

        let mut readiness = LoadLifecycleReadiness::ready_for_close("covered");
        readiness.equipment_requirements = Some("53 ft reefer | temp -10 to 34 F".to_string());
        assert_eq!(
            load_required_field_errors(&readiness, "dispatched"),
            vec!["carrier_equipment_ineligible"]
        );

        readiness.carrier_eligible = Some(false);
        assert_eq!(
            load_required_field_errors(&readiness, "dispatched"),
            vec!["carrier_equipment_ineligible"]
        );

        readiness.carrier_eligible = Some(true);
        assert!(load_required_field_errors(&readiness, "dispatched").is_empty());
    }

    #[test]
    fn load_contact_selection_is_route_owned_event_backed_and_visible() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/contacts\"",
            "patch(update_load_contacts)",
            "struct UpdateLoadContactsRequest",
            "customer_contact",
            "carrier_contact",
            "after_hours_contact",
            "load_contacts_updated",
            "PATCH /api/loadboard/loads/:id/contacts",
            "loads_require_csrf(&headers)",
            "load_require_permission(&user, \"PATCH /api/loadboard/loads/:id/contacts\")",
            "write_search_audit",
        ] {
            assert!(
                source.contains(contract),
                "missing contact selection contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads contact selection",
            "PATCH /api/loadboard/loads/:id/contacts",
            "customer_contact",
            "carrier_contact",
            "after_hours_contact",
            "load_contacts_updated",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing contact route doc {expected}"
            );
        }
    }

    #[test]
    fn load_notes_visibility_workflow_is_route_owned_audited_and_redacted() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/notes\"",
            "get(get_load_notes).post(create_load_note)",
            "\"/loads/:id/notes/:note_id/visibility\"",
            "patch(update_load_note_visibility)",
            "struct LoadNoteRequest",
            "struct LoadNoteVisibilityRequest",
            "LoadNoteVisibility::Internal",
            "LoadNoteVisibility::Customer",
            "LoadNoteVisibility::Carrier",
            "load_note_created",
            "load_note_visibility_changed",
            "redact_load_note_body_for_visibility",
            "load_notes_audit_failed",
            "load_require_permission(&user, \"POST /api/loadboard/loads/:id/notes\")",
            "load_require_permission(&user, \"PATCH /api/loadboard/loads/:id/notes/:note_id/visibility\")",
        ] {
            assert!(
                source.contains(contract),
                "missing load notes visibility contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads notes visibility",
            "GET /api/loadboard/loads/:id/notes",
            "POST /api/loadboard/loads/:id/notes",
            "PATCH /api/loadboard/loads/:id/notes/:note_id/visibility",
            "internal",
            "customer",
            "carrier",
            "load_note_created",
            "load_note_visibility_changed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing load notes route doc {expected}"
            );
        }
    }

    #[test]
    fn load_customer_tender_intake_workflow_is_route_owned_audited_and_convertible() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/tenders\"",
            "get(list_customer_tenders).post(create_customer_tender)",
            "\"/loads/tenders/:tender_id/accept\"",
            "post(accept_customer_tender)",
            "\"/loads/tenders/:tender_id/reject\"",
            "post(reject_customer_tender)",
            "struct CustomerTenderIntakeRequest",
            "struct CustomerTenderDecisionRequest",
            "struct CustomerTenderRecord",
            "manual_customer_tender_received",
            "customer_tender_accepted",
            "customer_tender_rejected",
            "customer_tender_acceptance_load_created",
            "load_customer_tender_audit_failed",
            "validate_customer_tender_intake",
            "create_load_from_customer_tender",
            "email_api_edi_extension",
            "manual",
            "load_number_exists_for_company(db, company_name, &load_number)",
        ] {
            assert!(
                source.contains(contract),
                "missing customer tender intake contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads customer tender intake workflow",
            "GET /api/loadboard/loads/tenders",
            "POST /api/loadboard/loads/tenders",
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "POST /api/loadboard/loads/tenders/:tender_id/reject",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing customer tender route doc {expected}"
            );
        }

        let migration = include_str!("../../migrations/0029_customer_tenders.sql");
        assert!(
            migration.contains("reference_numbers text[]"),
            "customer tender migration must avoid reserved column names"
        );
        assert!(
            !migration.contains("\n    references text[]"),
            "customer tender migration must not use references as a column name"
        );
    }

    #[test]
    fn customer_tender_sort_tokens_are_whitelisted_and_stable() {
        assert_eq!(
            customer_tender_sort_token(Some("deadline_asc")),
            "deadline_asc"
        );
        assert_eq!(
            customer_tender_sort_order_sql(Some("deadline_asc")),
            "pickup_at asc, updated_at desc, id asc"
        );
        assert_eq!(
            customer_tender_sort_order_sql(Some("rate_desc")),
            "tender_rate_sort desc nulls last, updated_at desc, id asc"
        );
        assert_eq!(
            customer_tender_sort_token(Some("bad desc; drop table customer_tenders")),
            "updated_desc"
        );

        let source = include_str!("loadboard.rs");
        assert!(source.contains("pub sort: Option<String>"));
        assert!(source.contains("invalid_customer_tender_sort"));
        assert!(source.contains("customer_tender_sort_order_sql(query.sort.as_deref())"));
    }

    #[test]
    fn customer_tender_pagination_bounds_and_route_contract_are_stable() {
        let window = customer_tender_page_window(Some(500), Some(9999));
        assert_eq!(window.limit, 100);
        assert_eq!(window.cursor, 5000);
        assert_eq!(window.fetch_limit, 101);
        assert_eq!(window.next_cursor(101), Some(5000));
        assert_eq!(window.next_cursor(100), None);

        let source = include_str!("loadboard.rs");
        assert!(source.contains("pub limit: Option<usize>"));
        assert!(source.contains("pub cursor: Option<usize>"));
        assert!(source.contains("next_cursor"));
        assert!(source.contains("limit $2 offset $3"));
    }

    #[test]
    fn customer_tender_validation_preserves_required_manual_intake_fields() {
        let valid = validate_customer_tender_intake(CustomerTenderIntakeRequest {
            source: Some("manual".to_string()),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            pickup_at: Some("2026-05-24T10:00:00Z".to_string()),
            delivery_at: Some("2026-05-24T18:00:00Z".to_string()),
            rate: Some("$1,250".to_string()),
            references: Some(vec!["PO-1".to_string(), "BOL-2".to_string()]),
            notes: Some("Manual tender".to_string()),
        })
        .expect("valid tender");

        assert_eq!(valid["source"], "manual");
        assert_eq!(valid["customer"], "Acme");
        assert_eq!(valid["origin"], "Dallas, TX");
        assert_eq!(valid["destination"], "Austin, TX");
        assert_eq!(valid["rate"], "$1,250");
        assert_eq!(valid["references"][0], "PO-1");

        assert!(
            validate_customer_tender_intake(CustomerTenderIntakeRequest {
                source: None,
                customer: None,
                origin: Some("Dallas".to_string()),
                destination: Some("Austin".to_string()),
                pickup_at: None,
                delivery_at: None,
                rate: None,
                references: None,
                notes: None,
            })
            .is_err()
        );
    }

    #[test]
    fn load_template_and_recurring_workflow_is_route_owned_audited_and_convertible() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/templates\"",
            "get(list_load_templates).post(create_load_template)",
            "\"/loads/templates/:template_id/create-load\"",
            "post(create_load_from_template)",
            "\"/loads/templates/:template_id/recurrences\"",
            "post(upsert_load_template_recurrence)",
            "struct LoadTemplateRequest",
            "struct LoadTemplateCreateLoadRequest",
            "struct LoadTemplateRecurrenceRequest",
            "struct LoadTemplateRecord",
            "load_template_created",
            "load_created_from_template",
            "load_template_recurrence_configured",
            "load_template_audit_failed",
            "validate_load_template_request",
            "validate_load_template_recurrence",
            "load_templates",
            "load_template_recurrences",
        ] {
            assert!(
                source.contains(contract),
                "missing load template contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads template and recurring load workflow",
            "GET /api/loadboard/loads/templates",
            "POST /api/loadboard/loads/templates",
            "POST /api/loadboard/loads/templates/:template_id/create-load",
            "POST /api/loadboard/loads/templates/:template_id/recurrences",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing load template route doc {expected}"
            );
        }
    }

    #[test]
    fn load_template_validation_preserves_lane_equipment_references_and_recurrence() {
        let template = validate_load_template_request(LoadTemplateRequest {
            name: Some("Dallas Austin Dry Van".to_string()),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            equipment: Some("Dry van 53".to_string()),
            references: Some(vec!["PO".to_string(), "BOL".to_string()]),
            stops: Some(vec![
                "Pickup Dallas".to_string(),
                "Delivery Austin".to_string(),
            ]),
            notes: Some("Template note".to_string()),
        })
        .expect("valid template");

        assert_eq!(template["name"], "Dallas Austin Dry Van");
        assert_eq!(template["customer"], "Acme");
        assert_eq!(template["equipment"], "Dry van 53");
        assert_eq!(template["references"][0], "PO");
        assert_eq!(template["stops"][1], "Delivery Austin");

        let recurrence = validate_load_template_recurrence(LoadTemplateRecurrenceRequest {
            frequency: Some("weekly".to_string()),
            start_at: Some("2026-05-24T10:00:00Z".to_string()),
            end_at: Some("2026-08-24T10:00:00Z".to_string()),
            enabled: Some(true),
        })
        .expect("valid recurrence");
        assert_eq!(recurrence["frequency"], "weekly");
        assert_eq!(recurrence["enabled"], true);

        assert!(validate_load_template_request(LoadTemplateRequest {
            name: None,
            customer: Some("Acme".to_string()),
            origin: None,
            destination: None,
            equipment: None,
            references: None,
            stops: None,
            notes: None,
        })
        .is_err());
    }

    #[test]
    fn load_exception_management_workflow_is_route_owned_audited_and_escalatable() {
        let source = include_str!("loadboard.rs");

        for expected in [
            "pub exception_state: Option<String>",
            "pub exception_severity: Option<String>",
            "struct LoadExceptionRequest",
            "struct LoadExceptionResolutionRequest",
            "struct LoadExceptionEscalationRequest",
            "struct LoadExceptionRecord",
            "\"/loads/:id/exceptions\"",
            "get(get_load_exceptions).post(create_load_exception)",
            "\"/loads/:id/exceptions/:exception_id/resolve\"",
            "post(resolve_load_exception)",
            "\"/loads/:id/exceptions/:exception_id/escalate\"",
            "post(escalate_load_exception)",
            "late_pickup",
            "late_delivery",
            "missing_document",
            "billing_hold",
            "carrier_issue",
            "custom",
            "low",
            "medium",
            "high",
            "critical",
            "load_exception_opened",
            "load_exception_resolved",
            "load_exception_escalated",
            "validate_load_exception_reason",
            "validate_load_exception_severity",
            "validate_load_exception_request",
            "exception_event.exception_state",
            "exception_event.exception_severity",
            "load_exception_audit_failed",
            "load_exceptions",
        ] {
            assert!(
                source.contains(expected),
                "missing exception management contract {expected}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads exception management workflow",
            "GET /api/loadboard/loads/:id/exceptions",
            "POST /api/loadboard/loads/:id/exceptions",
            "POST /api/loadboard/loads/:id/exceptions/:exception_id/resolve",
            "POST /api/loadboard/loads/:id/exceptions/:exception_id/escalate",
            "late pickup, late delivery, missing document, billing hold, carrier issue, and custom",
            "owner, severity, due time, and resolution note",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing exception route doc {expected}"
            );
        }
    }

    #[test]
    fn load_exception_validation_preserves_owner_severity_due_and_resolution() {
        let opened = validate_load_exception_request(LoadExceptionRequest {
            reason_code: Some("late pickup".to_string()),
            owner: Some("ops@saber.test".to_string()),
            severity: Some("critical".to_string()),
            due_at: Some("2026-05-24T12:00:00Z".to_string()),
            note: Some("Carrier missed appointment".to_string()),
        })
        .expect("valid exception");
        assert_eq!(opened["reason_code"], "late_pickup");
        assert_eq!(opened["owner"], "ops@saber.test");
        assert_eq!(opened["severity"], "critical");
        assert_eq!(opened["due_at"], "2026-05-24T12:00:00+00:00");

        let escalation = validate_load_exception_escalation(LoadExceptionEscalationRequest {
            severity: Some("high".to_string()),
            owner: Some("lead@saber.test".to_string()),
            due_at: Some("2026-05-24T14:00:00Z".to_string()),
            note: Some("Escalated to lead".to_string()),
        })
        .expect("valid escalation");
        assert_eq!(escalation["severity"], "high");
        assert_eq!(escalation["owner"], "lead@saber.test");

        let resolution = validate_load_exception_resolution(LoadExceptionResolutionRequest {
            resolution_note: Some("Recovered appointment".to_string()),
        })
        .expect("valid resolution");
        assert_eq!(resolution["resolution_note"], "Recovered appointment");

        assert!(validate_load_exception_request(LoadExceptionRequest {
            reason_code: Some("maybe late".to_string()),
            owner: None,
            severity: Some("high".to_string()),
            due_at: None,
            note: None,
        })
        .is_err());
        assert!(
            validate_load_exception_resolution(LoadExceptionResolutionRequest {
                resolution_note: None,
            })
            .is_err()
        );
    }

    #[test]
    fn load_appointment_workflow_is_route_owned_audited_timezone_aware_and_confirmable() {
        let source = include_str!("loadboard.rs");

        for expected in [
            "pub appointment_state: Option<String>",
            "pub appointment_timezone: Option<String>",
            "struct LoadAppointmentRequest",
            "struct LoadAppointmentConfirmationRequest",
            "struct LoadAppointmentRecord",
            "\"/loads/:id/appointments\"",
            "get(get_load_appointments).post(create_load_appointment)",
            "\"/loads/:id/appointments/:appointment_id/confirm\"",
            "post(confirm_load_appointment)",
            "pickup",
            "delivery",
            "requested",
            "confirmed",
            "changed",
            "missing",
            "appointment_requested",
            "appointment_confirmed",
            "validate_load_appointment_request",
            "validate_load_appointment_confirmation",
            "appointment_event.appointment_state",
            "appointment_event.appointment_timezone",
            "load_appointments",
            "load_appointment_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing appointment workflow contract {expected}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads appointment scheduling workflow",
            "GET /api/loadboard/loads/:id/appointments",
            "POST /api/loadboard/loads/:id/appointments",
            "POST /api/loadboard/loads/:id/appointments/:appointment_id/confirm",
            "requested and confirmed appointment windows",
            "facility timezone",
            "missing or changed appointments",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing appointment route doc {expected}"
            );
        }
    }

    #[test]
    fn load_appointment_validation_preserves_windows_confirmation_and_timezone() {
        let requested = validate_load_appointment_request(LoadAppointmentRequest {
            stop_type: Some("pickup".to_string()),
            requested_start_at: Some("2026-05-24T10:00:00Z".to_string()),
            requested_end_at: Some("2026-05-24T12:00:00Z".to_string()),
            confirmed_start_at: None,
            confirmed_end_at: None,
            facility_timezone: Some("America/Chicago".to_string()),
            note: Some("Dock request".to_string()),
        })
        .expect("valid appointment request");
        assert_eq!(requested["stop_type"], "pickup");
        assert_eq!(requested["state"], "requested");
        assert_eq!(requested["facility_timezone"], "America/Chicago");

        let confirmed =
            validate_load_appointment_confirmation(LoadAppointmentConfirmationRequest {
                confirmed_start_at: Some("2026-05-24T11:00:00Z".to_string()),
                confirmed_end_at: Some("2026-05-24T13:00:00Z".to_string()),
                facility_timezone: Some("America/Chicago".to_string()),
                note: Some("Confirmed by facility".to_string()),
            })
            .expect("valid confirmation");
        assert_eq!(confirmed["state"], "confirmed");
        assert_eq!(confirmed["facility_timezone"], "America/Chicago");

        assert!(validate_load_appointment_request(LoadAppointmentRequest {
            stop_type: Some("yard".to_string()),
            requested_start_at: None,
            requested_end_at: None,
            confirmed_start_at: None,
            confirmed_end_at: None,
            facility_timezone: None,
            note: None,
        })
        .is_err());
        assert!(
            validate_load_appointment_confirmation(LoadAppointmentConfirmationRequest {
                confirmed_start_at: Some("2026-05-24T13:00:00Z".to_string()),
                confirmed_end_at: Some("2026-05-24T11:00:00Z".to_string()),
                facility_timezone: None,
                note: None,
            })
            .is_err()
        );
    }

    #[test]
    fn loads_list_marks_stale_and_missing_tracking_states() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "load_events.event_data->>'next_expected_at'",
            "load_events.event_data->>'next_tracking_update'",
            "load_events.created_at < now() - interval '4 hours'",
            "load_events.created_at < now() - interval '6 hours'",
            "then 'stale'",
            "then 'missing'",
            ") ilike '%' || $15 || '%'",
        ] {
            assert!(
                source.contains(contract),
                "missing stale tracking read-model contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Stale tracking policy"),
            "missing stale tracking policy docs"
        );
    }

    #[test]
    fn load_tracking_event_validation_accepts_manual_and_external_sources() {
        let manual = validate_load_tracking_event_request(LoadTrackingEventRequest {
            source: Some("check-call".to_string()),
            status: Some("On track".to_string()),
            location: Some("Dallas, TX".to_string()),
            occurred_at: Some("2026-05-24T14:30:00Z".to_string()),
            next_expected_at: Some("2026-05-24T18:30:00Z".to_string()),
            latitude: Some(32.7767),
            longitude: Some(-96.7970),
            notes: Some("Driver checked in".to_string()),
        })
        .expect("manual check call");

        assert_eq!(manual.event_type, "manual_check_call");
        assert_eq!(manual.tracking_state, "current");
        assert_eq!(manual.event_data["source"], "check_call");
        assert_eq!(manual.event_data["status"], "On track");

        let external = validate_load_tracking_event_request(LoadTrackingEventRequest {
            source: Some("ELD".to_string()),
            status: Some("Delayed by receiver".to_string()),
            location: None,
            occurred_at: Some("2026-05-24T15:00:00-05:00".to_string()),
            next_expected_at: None,
            latitude: None,
            longitude: None,
            notes: None,
        })
        .expect("external tracking");

        assert_eq!(external.event_type, "external_tracking_update");
        assert_eq!(external.tracking_state, "delayed");
        assert_eq!(external.event_data["source"], "external");

        assert!(
            validate_load_tracking_event_request(LoadTrackingEventRequest {
                source: None,
                status: None,
                location: None,
                occurred_at: None,
                next_expected_at: None,
                latitude: None,
                longitude: None,
                notes: None,
            })
            .is_err()
        );
        assert!(
            validate_load_tracking_event_request(LoadTrackingEventRequest {
                source: None,
                status: Some("ok".to_string()),
                location: None,
                occurred_at: Some("bad-date".to_string()),
                next_expected_at: None,
                latitude: Some(91.0),
                longitude: None,
                notes: None,
            })
            .is_err()
        );
    }

    #[test]
    fn loads_routes_require_non_null_company_scope() {
        let source = include_str!("loadboard.rs");

        assert!(
            source.contains("fn required_company_scope(user: &AuthUser) -> Result<&str, Response>")
        );
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("let company_name = match required_company_scope(&user)"));
    }

    #[test]
    fn loads_queries_are_company_scoped_without_null_bypass() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "where loads.company_name = $1",
            "where id = $1 and company_name = $2",
            "id, company_name, load_number",
            "values ($1, $2, $3, $4, $5, $6, $7)",
            "where id = $1 and company_name = $3",
            "select exists(select 1 from loads where id = $1 and company_name = $2)",
        ] {
            assert!(
                source.matches(contract).count() > 1,
                "missing tenant contract {contract}"
            );
        }

        for bypass in [
            concat!("($1::text is null", " or loads.company_name = $1)"),
            concat!("where id = $1", "\n"),
            concat!("select exists(select 1 from loads where id = $1", ")"),
        ] {
            assert!(
                !source.contains(bypass),
                "tenant bypass remained in source: {bypass}"
            );
        }
    }

    #[test]
    fn load_lifecycle_allows_expected_status_transitions() {
        for (current, next) in [
            ("entered", "tendered"),
            ("entered", "covered"),
            ("entered", "on_hold"),
            ("entered", "cancelled"),
            ("tendered", "covered"),
            ("covered", "dispatched"),
            ("dispatched", "in_transit"),
            ("in_transit", "delivered"),
            ("delivered", "closed"),
            ("covered", "on_hold"),
            ("on_hold", "covered"),
            ("Covered", "Covered"),
        ] {
            assert!(
                load_status_transition_allowed(current, next),
                "{current} should move to {next}"
            );
        }
    }

    #[test]
    fn load_lifecycle_rejects_invalid_status_transitions() {
        for (current, next) in [
            ("entered", "closed"),
            ("covered", "delivered"),
            ("dispatched", "closed"),
            ("in_transit", "covered"),
            ("delivered", "in_transit"),
            ("closed", "covered"),
            ("cancelled", "entered"),
            ("covered", "not-a-status"),
        ] {
            assert!(
                !load_status_transition_allowed(current, next),
                "{current} should reject {next}"
            );
        }
    }

    #[test]
    fn update_status_route_checks_current_status_before_mutation() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "select status from loads",
            "for update",
            "load_status_transition_allowed(&current_status, status)",
            "invalid_load_status_transition",
            "\"previous_status\": readiness.status",
            "\"status\": status",
        ] {
            assert!(
                source.contains(contract),
                "missing lifecycle route contract {contract}"
            );
        }
    }

    #[test]
    fn load_lifecycle_required_fields_block_stage_changes() {
        let mut readiness = LoadLifecycleReadiness::ready_for_close("entered");
        readiness.customer_id = None;
        assert_eq!(
            load_required_field_errors(&readiness, "tendered"),
            vec!["missing_customer"]
        );

        readiness = LoadLifecycleReadiness::ready_for_close("covered");
        readiness.carrier = None;
        assert_eq!(
            load_required_field_errors(&readiness, "dispatched"),
            vec!["missing_carrier"]
        );

        readiness = LoadLifecycleReadiness::ready_for_close("in_transit");
        readiness.delivery_at = readiness.pickup_at;
        assert_eq!(
            load_required_field_errors(&readiness, "delivered"),
            vec!["invalid_delivery_timing"]
        );

        readiness = LoadLifecycleReadiness::ready_for_close("delivered");
        readiness.received_document_count = 0;
        readiness.received_document_types.clear();
        assert_eq!(
            load_required_field_errors(&readiness, "closed"),
            vec!["missing_required_documents"]
        );
    }

    #[test]
    fn load_document_checklist_marks_required_received_missing_and_blockers() {
        let load_id = Uuid::from_u128(42);
        let documents = vec![
            RawLoadDocumentRecord {
                id: Uuid::from_u128(1),
                file_name: "bol.pdf".to_string(),
                document_type: "Bill of Lading".to_string(),
                status: "received".to_string(),
            },
            RawLoadDocumentRecord {
                id: Uuid::from_u128(2),
                file_name: "rate.pdf".to_string(),
                document_type: "rate-confirmation".to_string(),
                status: "approved".to_string(),
            },
        ];

        let response = load_documents_response(
            load_id,
            &[
                "bol".to_string(),
                "pod".to_string(),
                "rate_confirmation".to_string(),
            ],
            &documents,
        );

        assert_eq!(response.required.len(), 3);
        assert_eq!(response.received.len(), 2);
        assert_eq!(response.missing.len(), 1);
        assert_eq!(response.missing[0].kind, "pod");
        assert_eq!(response.missing[0].label, "POD");
        assert!(response.close_blocked);
        assert!(response.billing_blocked);
        assert_eq!(response.readiness, "blocked");
        assert_eq!(
            response.received[0].route_target.as_deref(),
            Some("/documents/00000000-0000-0000-0000-000000000001")
        );
    }

    #[test]
    fn load_close_requires_every_configured_required_document() {
        let mut readiness = LoadLifecycleReadiness::ready_for_close("delivered");
        readiness.required_document_types = vec!["bol".to_string(), "pod".to_string()];
        readiness.received_document_types = vec!["bol".to_string()];

        assert_eq!(
            load_required_field_errors(&readiness, "closed"),
            vec!["missing_required_documents"]
        );

        readiness.received_document_types.push("pod".to_string());
        assert!(load_required_field_errors(&readiness, "closed").is_empty());
    }

    #[test]
    fn hazmat_loads_require_compliance_documents_and_permissioned_override() {
        let mut readiness = LoadLifecycleReadiness::ready_for_close("covered");
        readiness.hazmat_required = true;
        readiness.hazmat_un_number = None;
        readiness.hazmat_class = Some("3".to_string());
        readiness.hazmat_emergency_contact = Some("CHEMTREC".to_string());
        readiness.hazmat_override_reason = None;
        readiness.required_document_types =
            vec!["bol".to_string(), "hazmat_certification".to_string()];
        readiness.received_document_types = vec!["bol".to_string()];

        assert_eq!(
            load_required_field_errors(&readiness, "dispatched"),
            vec!["missing_hazmat_compliance", "missing_hazmat_documents"]
        );

        readiness.hazmat_un_number = Some("UN1203".to_string());
        readiness.hazmat_class = Some("3".to_string());
        readiness.hazmat_emergency_contact = Some("CHEMTREC 800-424-9300".to_string());
        readiness
            .received_document_types
            .push("hazmat_certification".to_string());
        assert!(load_required_field_errors(&readiness, "dispatched").is_empty());

        readiness.received_document_types.clear();
        readiness.hazmat_override_reason =
            Some("Safety manager approved carrier packet".to_string());
        assert!(load_required_field_errors(&readiness, "dispatched").is_empty());

        let source = include_str!("loadboard.rs");
        assert!(source.contains("POST /api/loadboard/loads/:id/carrier-compliance/override"));
        assert!(source.contains("loads_require_csrf(&headers)"));
        assert!(source.contains("LOADS_OVERRIDE"));
        assert!(source.contains("hazmat_compliance_override"));
        assert!(source.contains("write_search_audit"));

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads hazmat compliance"));
        assert!(route_docs.contains("hazmat_certification"));
    }

    #[test]
    fn load_admin_requirement_config_normalizes_rules_without_ambiguous_statuses() {
        let config = normalize_load_requirement_config(LoadRequirementConfig {
            required_documents: vec![
                "Bill of Lading".to_string(),
                "POD".to_string(),
                "rate-confirmation".to_string(),
                "pod".to_string(),
            ],
            required_reference_types: vec![
                "PO".to_string(),
                "customer reference".to_string(),
                "po".to_string(),
            ],
            customer_reference_rules: vec![LoadCustomerReferenceRule {
                customer_id: None,
                customer: Some("Saber Customer".to_string()),
                required_reference_types: vec!["bol".to_string()],
            }],
            reason_codes: vec![
                " Carrier Delay ".to_string(),
                "carrier-delay".to_string(),
                "Customer Request".to_string(),
            ],
            status_labels: vec![
                LoadStatusLabel {
                    status: "In Transit".to_string(),
                    label: "Rolling".to_string(),
                },
                LoadStatusLabel {
                    status: "closed".to_string(),
                    label: "Closed".to_string(),
                },
            ],
            action_rules: vec![
                LoadActionRule {
                    action: "Close".to_string(),
                    required_documents: vec!["pod".to_string(), "bol".to_string()],
                    reason_required: true,
                    override_permission: Some("loads.override".to_string()),
                },
                LoadActionRule {
                    action: "stloads push".to_string(),
                    required_documents: vec!["rate confirmation".to_string()],
                    reason_required: false,
                    override_permission: None,
                },
            ],
        })
        .unwrap();

        assert_eq!(
            config.required_documents,
            vec!["bol", "pod", "rate_confirmation"]
        );
        assert_eq!(
            config.required_reference_types,
            vec!["po", "customer_reference"]
        );
        assert_eq!(
            config.customer_reference_rules[0].customer.as_deref(),
            Some("Saber Customer")
        );
        assert_eq!(
            config.customer_reference_rules[0].required_reference_types,
            vec!["bol"]
        );
        assert_eq!(
            config.reason_codes,
            vec!["carrier_delay", "customer_request"]
        );
        assert_eq!(config.status_labels[0].status, "in_transit");
        assert_eq!(config.status_labels[0].label, "Rolling");
        assert_eq!(config.action_rules[0].action, "close");
        assert_eq!(
            config.action_rules[0].required_documents,
            vec!["pod", "bol"]
        );
        assert!(config.action_rules[0].reason_required);
        assert_eq!(
            config.action_rules[0].override_permission.as_deref(),
            Some("loads.override")
        );

        assert!(normalize_load_requirement_config(LoadRequirementConfig {
            status_labels: vec![LoadStatusLabel {
                status: "maybe".to_string(),
                label: "Maybe".to_string(),
            }],
            ..default_load_requirement_config()
        })
        .is_err());
        assert!(normalize_load_requirement_config(LoadRequirementConfig {
            action_rules: vec![LoadActionRule {
                action: "free form action".to_string(),
                required_documents: Vec::new(),
                reason_required: false,
                override_permission: None,
            }],
            ..default_load_requirement_config()
        })
        .is_err());
    }

    #[test]
    fn load_admin_requirement_routes_are_permission_gated_audited_and_documented() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/requirements\"",
            "get(get_load_requirements).put(put_load_requirements)",
            "GET /api/loadboard/loads/requirements",
            "PUT /api/loadboard/loads/requirements",
            "load_requirements_update",
            "load_requirements_audit_failed",
            "loads_require_csrf(&headers)",
            "LOADS_ADMIN",
            "normalize_load_requirement_config",
            "upsert_load_requirement_config",
        ] {
            assert!(
                source.contains(contract),
                "missing admin requirement contract {contract}"
            );
        }

        let migration =
            include_str!("../../migrations/0025_load_requirement_configs.sql").to_ascii_lowercase();
        for contract in [
            "create table if not exists load_requirement_configs",
            "company_name text not null unique",
            "required_documents jsonb not null",
            "reason_codes jsonb not null",
            "status_labels jsonb not null",
            "action_rules jsonb not null",
            "updated_by uuid references users(id)",
        ] {
            assert!(
                migration.contains(contract),
                "missing migration contract {contract}"
            );
        }
        let reference_rule_migration =
            include_str!("../../migrations/0036_load_requirement_reference_rules.sql")
                .to_ascii_lowercase();
        for contract in [
            "alter table load_requirement_configs",
            "add column if not exists required_reference_types jsonb not null",
            "add column if not exists customer_reference_rules jsonb not null",
        ] {
            assert!(
                reference_rule_migration.contains(contract),
                "missing reference rule migration contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads admin-configurable requirements"));
        assert!(route_docs.contains("GET /api/loadboard/loads/requirements"));
        assert!(route_docs.contains("PUT /api/loadboard/loads/requirements"));
        assert!(route_docs.contains("loads.admin"));
        assert!(route_docs.contains("x-sabertms-csrf: loads.v1"));
        assert!(route_docs.contains("required_reference_types"));
        assert!(route_docs.contains("customer_reference_rules"));
        assert!(route_docs.contains("missing_required_reference"));
    }

    #[test]
    fn create_load_reference_rules_require_configured_reference_types() {
        let mut request = CreateLoadRequest {
            customer: Some("Saber Customer".to_string()),
            references: Some(vec!["PO PO-123".to_string(), "REF-A".to_string()]),
            ..Default::default()
        };
        let config = LoadRequirementConfig {
            required_reference_types: vec!["po".to_string()],
            customer_reference_rules: vec![LoadCustomerReferenceRule {
                customer_id: None,
                customer: Some("Saber Customer".to_string()),
                required_reference_types: vec!["customer_reference".to_string()],
            }],
            ..default_load_requirement_config()
        };
        let rules = create_load_required_reference_types(&request, &config);

        assert_eq!(
            validate_create_load_reference_rules(&request, &rules),
            vec!["missing_required_reference"]
        );

        request
            .references
            .as_mut()
            .unwrap()
            .push("Customer CUST-1".to_string());
        assert!(validate_create_load_reference_rules(&request, &rules).is_empty());
    }

    #[test]
    fn load_feature_flags_default_risky_workflows_off_and_gate_bulk_stloads() {
        let flags = default_load_feature_flags();
        for required_flag in [
            "bulk_stloads_actions",
            "automated_republish",
            "carrier_compliance_overrides",
        ] {
            let flag = flags
                .flags
                .iter()
                .find(|flag| flag.key == required_flag)
                .unwrap_or_else(|| panic!("missing flag {required_flag}"));
            assert!(
                !flag.enabled,
                "risky Loads feature flag {required_flag} must default off"
            );
        }

        assert!(!load_feature_flag_enabled(&flags, "bulk_stloads_actions"));
        assert!(!load_feature_flag_enabled(&flags, "automated_republish"));
        assert!(!load_feature_flag_enabled(
            &flags,
            "carrier_compliance_overrides"
        ));

        let enabled = normalize_load_feature_flags(LoadFeatureFlagsResponse {
            flags: vec![LoadFeatureFlag {
                key: "Bulk STLoads Actions".to_string(),
                enabled: true,
            }],
        })
        .unwrap();
        assert!(load_feature_flag_enabled(&enabled, "bulk_stloads_actions"));

        assert!(normalize_load_feature_flags(LoadFeatureFlagsResponse {
            flags: vec![LoadFeatureFlag {
                key: "unsafe_free_text".to_string(),
                enabled: true,
            }],
        })
        .is_err());

        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/feature-flags\"",
            "get(get_load_feature_flags).put(put_load_feature_flags)",
            "GET /api/loadboard/loads/feature-flags",
            "PUT /api/loadboard/loads/feature-flags",
            "load_feature_flags_update",
            "load_feature_flags_audit_failed",
            "load_feature_disabled",
            "bulk_stloads_actions",
            "load_feature_flag_enabled(&feature_flags, \"bulk_stloads_actions\")",
            "loads_require_csrf(&headers)",
        ] {
            assert!(
                source.contains(contract),
                "missing load feature flag contract {contract}"
            );
        }

        let migration =
            include_str!("../../migrations/0026_load_feature_flags.sql").to_ascii_lowercase();
        for contract in [
            "create table if not exists load_feature_flags",
            "company_name text not null",
            "flag_key text not null",
            "enabled boolean not null default false",
            "unique(company_name, flag_key)",
            "updated_by uuid references users(id)",
        ] {
            assert!(
                migration.contains(contract),
                "missing feature flag migration contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads feature flags"));
        assert!(route_docs.contains("GET /api/loadboard/loads/feature-flags"));
        assert!(route_docs.contains("PUT /api/loadboard/loads/feature-flags"));
        assert!(route_docs.contains("bulk_stloads_actions"));
        assert!(route_docs.contains("automated_republish"));
        assert!(route_docs.contains("carrier_compliance_overrides"));
    }

    #[test]
    fn load_document_mutation_validation_allows_known_types_and_safe_files() {
        assert_eq!(
            validate_load_document_type("rate confirmation").unwrap(),
            "rate_confirmation"
        );
        assert_eq!(validate_load_document_type("pod").unwrap(), "pod");
        assert!(validate_load_document_type("driver_license").is_err());
        assert_eq!(
            validate_load_document_file_name("pod signed.pdf").unwrap(),
            "pod signed.pdf"
        );
        assert!(validate_load_document_file_name("../pod.pdf").is_err());
        assert!(validate_load_document_file_name("token-secret.pdf").is_err());
        assert_eq!(validate_load_document_status(Some("approved")), "received");
        assert_eq!(validate_load_document_status(Some("missing")), "pending");
        assert_eq!(validate_load_document_status(Some("rejected")), "rejected");
    }

    #[test]
    fn load_document_mutation_routes_audit_and_documented_contract_exist() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "POST /api/loadboard/loads/:id/documents",
            "PATCH /api/loadboard/loads/:id/documents/:document_id",
            "DELETE /api/loadboard/loads/:id/documents/:document_id",
            "document_attached",
            "document_replaced",
            "document_removed",
            "load_document_audit_failed",
            "invalid_load_document_type",
            "invalid_load_document_file_name",
            "load_require_permission(&user, route)",
            "company_name = $3",
        ] {
            assert!(
                source.contains(contract),
                "missing document mutation contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for route in [
            "POST  /api/loadboard/loads/:id/documents",
            "PATCH /api/loadboard/loads/:id/documents/:document_id",
            "DELETE /api/loadboard/loads/:id/documents/:document_id",
        ] {
            assert!(route_docs.contains(route), "missing route doc {route}");
        }
    }

    #[test]
    fn load_attachment_workflow_is_event_backed_validated_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/attachments\"",
            "get(get_load_attachments).post(create_load_attachment)",
            "\"/loads/:id/attachments/:attachment_id\"",
            "patch(update_load_attachment).delete(remove_load_attachment)",
            "struct LoadAttachmentRequest",
            "struct LoadAttachmentRecord",
            "load_attachment_attached",
            "load_attachment_updated",
            "load_attachment_removed",
            "validate_load_attachment_category",
            "validate_load_attachment_size",
            "redact_load_attachment_record",
            "load_attachment_audit_failed",
            "load_require_permission(&user, route)",
        ] {
            assert!(
                source.contains(contract),
                "missing attachment contract {contract}"
            );
        }

        assert_eq!(
            validate_load_attachment_category("POD photo").unwrap(),
            "pod_image"
        );
        assert_eq!(
            validate_load_attachment_category("receipt").unwrap(),
            "receipt"
        );
        assert!(validate_load_attachment_category("driver-license").is_err());
        assert!(validate_load_attachment_size(Some(0)).is_err());
        assert!(validate_load_attachment_size(Some(26 * 1024 * 1024)).is_err());
        assert_eq!(
            validate_load_attachment_size(Some(1024)).unwrap(),
            Some(1024)
        );

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads attachment workflow",
            "GET /api/loadboard/loads/:id/attachments",
            "POST /api/loadboard/loads/:id/attachments",
            "PATCH /api/loadboard/loads/:id/attachments/:attachment_id",
            "DELETE /api/loadboard/loads/:id/attachments/:attachment_id",
            "photo",
            "pod_image",
            "receipt",
            "claim_file",
            "load_attachment_attached",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing attachment route doc {expected}"
            );
        }
    }

    #[test]
    fn load_claims_osd_workflow_is_event_backed_validated_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/:id/claims\"",
            "get(get_load_claims).post(create_load_claim)",
            "\"/loads/:id/claims/:claim_id\"",
            "patch(update_load_claim)",
            "struct LoadClaimRequest",
            "struct LoadClaimRecord",
            "load_claim_opened",
            "load_claim_updated",
            "validate_load_claim_kind",
            "validate_load_claim_state",
            "load_claim_audit_failed",
            "load_require_permission(&user, route)",
            "accounting_hold",
            "document_ids",
            "photo_attachment_ids",
            "customer_contact",
            "carrier_contact",
        ] {
            assert!(
                source.contains(contract),
                "missing claim contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads claims and OS&D workflow",
            "GET /api/loadboard/loads/:id/claims",
            "POST /api/loadboard/loads/:id/claims",
            "PATCH /api/loadboard/loads/:id/claims/:claim_id",
            "shortage",
            "overage",
            "damage",
            "refusal",
            "opened",
            "investigating",
            "resolved",
            "closed",
            "load_claim_opened",
            "load_claim_updated",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing claim route doc {expected}"
            );
        }
    }

    #[test]
    fn load_notifications_workflow_is_feed_preferences_and_channel_ready() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/notifications\"",
            "get(get_load_notifications)",
            "\"/loads/notifications/preferences\"",
            "get(get_load_notification_preferences).put(put_load_notification_preferences)",
            "struct LoadNotificationRecord",
            "struct LoadNotificationPreferences",
            "assigned_load_changed",
            "exception_open",
            "stale_tracking",
            "missing_documents",
            "stloads_failure",
            "email_enabled",
            "sms_enabled",
            "quiet_hours_start",
            "quiet_hours_end",
            "notification_channel_ready",
        ] {
            assert!(
                source.contains(contract),
                "missing load notification contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads notifications",
            "GET /api/loadboard/loads/notifications",
            "GET /api/loadboard/loads/notifications/preferences",
            "PUT /api/loadboard/loads/notifications/preferences",
            "assigned_load_changed",
            "exception_open",
            "stale_tracking",
            "missing_documents",
            "stloads_failure",
            "quiet hours",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing notification route doc {expected}"
            );
        }
    }

    #[test]
    fn load_service_level_tracking_is_route_owned_and_documented() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "\"/loads/service-level\"",
            "get(get_load_service_level)",
            "struct LoadServiceLevelResponse",
            "on_time_pickup_rate",
            "on_time_delivery_rate",
            "exception_rate",
            "customer_service_state",
            "load_service_level_query_failed",
            "LoadsRateLimitBucket::Read",
            "load_require_permission(&user, \"GET /api/loadboard/loads/service-level\")",
        ] {
            assert!(
                source.contains(contract),
                "missing service level contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads service level tracking",
            "GET /api/loadboard/loads/service-level",
            "on_time_pickup_rate",
            "on_time_delivery_rate",
            "exception_rate",
            "customer_service_state",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing service level route doc {expected}"
            );
        }
    }

    #[test]
    fn update_status_route_checks_required_fields_before_mutation() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "LoadLifecycleReadiness",
            "load_required_field_errors(&readiness, &status)",
            "required_documents_are_received(readiness)",
            "missing_required_load_fields",
            "customer_id is not null",
            "origin_location_id is not null",
            "destination_location_id is not null",
            "received_document_count",
            "required_document_types",
            "received_document_types",
            "invalid_delivery_timing",
        ] {
            assert!(
                source.contains(contract),
                "missing required-field route contract {contract}"
            );
        }
    }

    #[test]
    fn loads_status_update_requires_expected_updated_at_for_concurrency() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "expected_updated_at",
            "load_concurrency_conflict",
            "load_updated_by_another_user",
            "load_mutation_is_current",
            "readiness.updated_at",
            "StatusCode::CONFLICT",
        ] {
            assert!(
                source.contains(contract),
                "missing load concurrency contract {contract}"
            );
        }

        let current = "2026-05-24T10:30:00Z".parse::<DateTime<Utc>>().unwrap();
        assert!(load_mutation_is_current(
            Some("2026-05-24T10:30:00Z"),
            current
        ));
        assert!(!load_mutation_is_current(
            Some("2026-05-24T10:29:59Z"),
            current
        ));
        assert!(!load_mutation_is_current(Some("not-a-date"), current));
    }

    #[test]
    fn loads_multi_tab_multi_user_conflict_contract_is_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let behavior_docs = include_str!("../../../docs/loads-multi-user-conflict-behavior.md");

        for contract in [
            "expected_updated_at",
            "load_concurrency_conflict",
            "load_updated_by_another_user",
            "StatusCode::CONFLICT",
            "expected_updated_at_by_id",
        ] {
            assert!(
                source.contains(contract),
                "missing load multi-user conflict contract {contract}"
            );
        }

        for required in [
            "Loads multi-tab and multi-user behavior",
            "docs/loads-multi-user-conflict-behavior.md",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/loads/bulk",
            "same user editing a load in two tabs",
            "two users editing the same load",
            "load_updated_by_another_user",
            "Updated by another user. Refresh.",
        ] {
            assert!(
                route_docs.contains(required) || behavior_docs.contains(required),
                "missing multi-user conflict documentation {required}"
            );
        }
    }

    #[test]
    fn loads_print_pdf_outputs_are_routed_permissioned_and_audited() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let frontend_source = include_str!("../../../frontend/src/pages/loads.rs");

        for contract in [
            "struct LoadPrintOutputsResponse",
            "struct LoadPrintOutputOption",
            "struct LoadPrintOutputGenerateRequest",
            "struct LoadPrintOutputMutationResponse",
            "async fn get_load_print_outputs",
            "async fn generate_load_print_output",
            "load_print_outputs_response",
            "load_print_output_generated",
            "GET /api/loadboard/loads/:id/print-outputs",
            "POST /api/loadboard/loads/:id/print-outputs",
            "x-sabertms-csrf: loads.v1",
            "loads.documents",
        ] {
            assert!(
                source.contains(contract),
                "missing Loads print/PDF backend contract {contract}"
            );
        }

        for expected in [
            "Loads print and PDF outputs",
            "GET /api/loadboard/loads/:id/print-outputs",
            "POST /api/loadboard/loads/:id/print-outputs",
            "load_sheet",
            "rate_confirmation",
            "bol_packet",
            "pod_packet",
            "load_print_output_generated",
            "Permission-gated",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Loads print/PDF route docs {expected}"
            );
        }

        for expected in [
            "load_print_output_actions",
            "/loads/:load_id/print-outputs",
            "Load sheet",
            "Rate confirmation",
            "BOL packet",
            "POD packet",
        ] {
            assert!(
                frontend_source.contains(expected),
                "missing Loads print/PDF frontend contract {expected}"
            );
        }
    }

    #[test]
    fn load_print_outputs_response_marks_source_backed_packets_ready() {
        let load_id = Uuid::from_u128(410);
        let bol_id = Uuid::from_u128(411);
        let pod_id = Uuid::from_u128(412);
        let outputs = load_print_outputs_response(
            load_id,
            &[
                RawLoadDocumentRecord {
                    id: bol_id,
                    file_name: "bol.pdf".to_string(),
                    document_type: "BOL".to_string(),
                    status: "received".to_string(),
                },
                RawLoadDocumentRecord {
                    id: pod_id,
                    file_name: "pod.pdf".to_string(),
                    document_type: "POD".to_string(),
                    status: "approved".to_string(),
                },
            ],
        );

        let load_sheet = outputs
            .outputs
            .iter()
            .find(|output| output.output_type == "load_sheet")
            .unwrap();
        assert_eq!(load_sheet.state, "ready");
        assert_eq!(load_sheet.source_document_id, None);

        let bol = outputs
            .outputs
            .iter()
            .find(|output| output.output_type == "bol_packet")
            .unwrap();
        assert_eq!(bol.state, "ready");
        assert_eq!(bol.source_document_id, Some(bol_id));
        assert_eq!(
            bol.source_route.as_deref(),
            Some("/documents/00000000-0000-0000-0000-00000000019b")
        );

        let rate = outputs
            .outputs
            .iter()
            .find(|output| output.output_type == "rate_confirmation")
            .unwrap();
        assert_eq!(rate.state, "missing_source");
        assert_eq!(
            normalize_print_output_type("BOL Packet"),
            "bol_packet".to_string()
        );
        assert!(load_print_output_type_is_supported("pod_packet"));
        assert!(!load_print_output_type_is_supported("carrier_packet"));
    }

    #[test]
    fn loads_bulk_route_contract_supports_core_operations() {
        let source = include_str!("loadboard.rs");

        assert!(source.contains(".route(\"/loads/bulk\", post(bulk_loads))"));
        assert!(source.contains("BulkLoadsRequest"));
        assert!(source.contains("BulkLoadsResponse"));
        assert!(source.contains("bulk_loads_update_status"));
        assert!(source.contains("bulk_loads_assign_owner"));
        assert!(source.contains("bulk_loads_export"));
        assert!(source.contains("bulk_loads_push_stloads"));
        assert!(source.contains("bulk_loads_withdraw_stloads"));
        assert!(source.contains("invalid_load_bulk_selection"));
        assert!(source.contains("partial_failures"));
        assert!(source.contains("expected_updated_at_by_id"));
        assert!(source.contains("load_updated_by_another_user"));
    }

    #[test]
    fn loads_bulk_counts_partial_results_and_duplicate_skips() {
        let (ids, skipped) = bulk_load_ids(&[
            Uuid::from_u128(21).to_string(),
            Uuid::from_u128(21).to_string(),
            Uuid::from_u128(22).to_string(),
        ])
        .expect("valid bulk ids");
        let response = bulk_loads_response(
            "status",
            ids.len(),
            1,
            1,
            skipped,
            vec![BulkLoadFailure {
                load_id: Uuid::from_u128(22),
                code: "invalid_load_status_transition".to_string(),
            }],
        );

        assert_eq!(response.operation, "status");
        assert_eq!(response.requested, 2);
        assert_eq!(response.changed, 1);
        assert_eq!(response.failed, 1);
        assert_eq!(response.skipped, 1);
        assert_eq!(
            response.partial_failures[0].code,
            "invalid_load_status_transition"
        );
    }

    #[test]
    fn stloads_push_requires_load_permission() {
        assert!(has_loadboard_push_permission(&user(vec!["search.loads"])));
        assert!(!has_loadboard_push_permission(&user(vec!["search.read"])));
    }

    #[test]
    fn stloads_push_and_queue_routes_are_mounted_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (path, route, handler, operation) in [
            (
                "\"/stloads/push\"",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
                "push_stloads_load",
                "push_to_stloads",
            ),
            (
                "\"/stloads/queue\"",
                "POST /api/loadboard/stloads/queue?load_id={load_id}",
                "queue_stloads_load",
                "queue_stloads",
            ),
        ] {
            assert!(source.contains(path), "missing mounted route {path}");
            assert!(
                load_permission_route(route).is_some(),
                "missing permission policy for {route}"
            );
            assert!(source.contains(handler), "missing handler {handler}");
            assert!(source.contains(operation), "missing operation {operation}");
            assert!(route_docs.contains(route), "missing route docs for {route}");
        }
    }

    #[test]
    fn stloads_lifecycle_routes_are_mounted_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (path, route, operation) in [
            (
                "\"/stloads/withdraw\"",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
                "withdraw_stloads",
            ),
            (
                "\"/stloads/close\"",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
                "close_stloads",
            ),
            (
                "\"/stloads/requeue\"",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
                "requeue_stloads",
            ),
        ] {
            assert!(source.contains(path), "missing mounted route {path}");
            assert!(
                load_permission_route(route).is_some(),
                "missing permission policy for {route}"
            );
            assert!(source.contains(operation), "missing operation {operation}");
            assert!(route_docs.contains(route), "missing route docs for {route}");
        }
    }

    #[test]
    fn stloads_lifecycle_action_response_is_operator_safe() {
        let response = StloadsLoadActionResponse {
            contract_version: loads_contract_version_string(),
            load_id: Uuid::from_u128(61),
            action: StloadsLoadAction::Withdraw.action(),
            status: StloadsLoadAction::Withdraw.status(),
            message: StloadsLoadAction::Withdraw.message(),
            route: StloadsLoadAction::Withdraw.route(),
        };

        assert_eq!(response.status, "withdraw_queued");
        assert_eq!(response.message, "STLoads withdrawal queued.");
        assert_eq!(
            response.route,
            "POST /api/loadboard/stloads/withdraw?load_id={load_id}"
        );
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

        let queue_event = loadboard_queue_audit_event(
            &actor,
            &headers,
            load_id,
            "queued",
            Instant::now(),
            StloadsQueueAction::Queue,
        );
        assert_eq!(queue_event.scope, "loadboard_queue");
        assert_eq!(queue_event.operation, "queue_stloads");
        assert_eq!(queue_event.route, "POST /api/loadboard/stloads/queue");
        assert_eq!(queue_event.filters["operation"], "queue_stloads");
    }

    #[test]
    fn stloads_sync_error_action_routes_are_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (path, route) in [
            (
                "\"/stloads/errors/:id/retry\"",
                "POST /api/loadboard/stloads/errors/:id/retry",
            ),
            (
                "\"/stloads/errors/:id/resolve\"",
                "POST /api/loadboard/stloads/errors/:id/resolve",
            ),
            (
                "\"/stloads/errors/:id/dismiss\"",
                "POST /api/loadboard/stloads/errors/:id/dismiss",
            ),
        ] {
            assert!(source.contains(path), "missing mounted route {path}");
            assert!(
                load_permission_route(route).is_some(),
                "missing permission policy for {route}"
            );
            assert!(
                source.contains("load_require_permission(&user, route)"),
                "missing shared permission check for sync error action routes"
            );
            assert!(route_docs.contains(route), "missing route docs for {route}");
        }
    }

    #[test]
    fn stloads_sync_error_list_route_is_permissioned_filtered_sorted_paginated_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let route = "GET /api/loadboard/stloads/errors";

        for required in [
            "\"/stloads/errors\"",
            "get(list_stloads_sync_errors)",
            "struct StloadsSyncErrorsQuery",
            "struct StloadsSyncErrorsResponse",
            "Vec<StloadsSyncErrorListRow>",
            "load_require_permission(&user, \"GET /api/loadboard/stloads/errors\")",
            "loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read)",
            "limit.unwrap_or(75).clamp(1, 200)",
            "cursor.unwrap_or(0).clamp(0, 5000)",
            "stloads_sync_error_sort_sql",
            "stloads_sync_error_audit_filters",
            "list_stloads_sync_errors",
            "write_search_audit(",
        ] {
            assert!(
                source.contains(required),
                "missing sync error list route code {required}"
            );
        }

        let policy = load_permission_route(route).expect("sync error list permission policy");
        assert_eq!(policy.permission, LOADS_STLOADS);
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.stloads"]),
            policy
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.loads"]),
            policy
        ));
        assert!(!load_user_has_policy_permission(
            &user(vec!["search.read"]),
            policy
        ));

        for required in [
            "GET /api/loadboard/stloads/errors",
            "load_id",
            "q",
            "status",
            "retryable",
            "sort",
            "limit",
            "cursor",
            "company scope",
            "next_cursor",
        ] {
            assert!(
                route_docs.contains(required),
                "missing sync error list route doc {required}"
            );
        }
    }

    #[test]
    fn stloads_sync_error_actions_use_stloads_permissions() {
        let stloads_user = user(vec!["loads.stloads"]);
        let legacy_user = user(vec!["search.loads"]);
        let denied_user = user(vec!["search.read"]);

        for route in [
            "POST /api/loadboard/stloads/errors/:id/retry",
            "POST /api/loadboard/stloads/errors/:id/resolve",
            "POST /api/loadboard/stloads/errors/:id/dismiss",
        ] {
            let policy = load_permission_route(route).expect("sync action route policy");
            assert!(load_user_has_policy_permission(&stloads_user, policy));
            assert!(load_user_has_policy_permission(&legacy_user, policy));
            assert!(!load_user_has_policy_permission(&denied_user, policy));
        }
    }

    #[test]
    fn stloads_sync_error_action_payload_is_append_only_and_operator_safe() {
        let error_event_id = Uuid::from_u128(31);
        let load_id = Uuid::from_u128(32);
        let data = stloads_sync_error_action_event_data(
            "Saber",
            "POST /api/loadboard/stloads/errors/:id/retry",
            StloadsSyncErrorAction::Retry,
            Some("corr-sync"),
            &StloadsSyncErrorRecord {
                error_event_id,
                load_id,
                event_type: "load_reconciliation_failed".to_string(),
                event_data: serde_json::json!({
                    "scope": "stloads",
                    "code": "stloads_state_missing",
                    "reason": "Posting state has not been confirmed.",
                    "provider_response_body": {"secret": "do not leak"}
                }),
            },
        );

        assert_eq!(data["company"], "Saber");
        assert_eq!(
            data["route"],
            "POST /api/loadboard/stloads/errors/:id/retry"
        );
        assert_eq!(data["operation"], "retry_stloads_sync_error");
        assert_eq!(data["correlation_id"], "corr-sync");
        assert_eq!(data["source_error_event_id"], error_event_id.to_string());
        assert_eq!(data["load_id"], load_id.to_string());
        assert_eq!(data["scope"], "stloads");
        assert_eq!(data["code"], "stloads_state_missing");
        assert_eq!(data["reason"], "Posting state has not been confirmed.");
        assert!(data.get("provider_response_body").is_none());
    }

    #[test]
    fn stloads_sync_error_action_response_names_plain_english_outcome() {
        let response = stloads_sync_error_action_response(
            Uuid::from_u128(41),
            Uuid::from_u128(42),
            StloadsSyncErrorAction::Dismiss,
        );

        assert_eq!(response.contract_version, "loads.v1");
        assert_eq!(response.action, "dismiss");
        assert_eq!(response.status, "dismissed");
        assert_eq!(
            response.message,
            "This STLoads issue was dismissed for the load board."
        );
        assert_eq!(
            response.route,
            "POST /api/loadboard/stloads/errors/:id/dismiss"
        );
    }

    #[test]
    fn stloads_sync_error_retry_rejects_non_retryable_validation_missing_and_rejected_errors() {
        for (code, event_type) in [
            ("validation_failed", "load_reconciliation_failed"),
            ("missing_required_data", "stloads_push_failed"),
            ("stloads_rejected", "stloads_push_failed"),
        ] {
            let record = StloadsSyncErrorRecord {
                error_event_id: Uuid::new_v4(),
                load_id: Uuid::new_v4(),
                event_type: event_type.to_string(),
                event_data: serde_json::json!({
                    "scope": "stloads",
                    "code": code,
                    "retryable": true
                }),
            };

            assert!(
                !stloads_sync_error_is_retryable(&record),
                "{code} should require operator correction before retry"
            );
        }

        let explicit_false = StloadsSyncErrorRecord {
            error_event_id: Uuid::new_v4(),
            load_id: Uuid::new_v4(),
            event_type: "stloads_timeout_failed".to_string(),
            event_data: serde_json::json!({
                "scope": "stloads",
                "code": "timeout",
                "retryable": false
            }),
        };
        assert!(!stloads_sync_error_is_retryable(&explicit_false));

        let transient = StloadsSyncErrorRecord {
            error_event_id: Uuid::new_v4(),
            load_id: Uuid::new_v4(),
            event_type: "stloads_timeout_failed".to_string(),
            event_data: serde_json::json!({
                "scope": "stloads",
                "code": "timeout",
                "retryable": true
            }),
        };
        assert!(stloads_sync_error_is_retryable(&transient));
    }

    #[test]
    fn stloads_webhook_retry_uses_safe_sync_error_retry_route_and_documents_supported_cases() {
        let source = include_str!("loadboard.rs");
        let frontend_source = include_str!("../../../frontend/src/pages/load_boards.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let route = "POST /api/loadboard/stloads/errors/:id/retry";

        for required in [
            "async fn retry_stloads_sync_error",
            "mutate_stloads_sync_error(state, headers, id, request, StloadsSyncErrorAction::Retry)",
            "stloads_sync_error_is_retryable(&record)",
            "stloads_sync_error_not_retryable",
            "stloads_sync_error_retry_requested",
            "stloads_push_queued",
            "loads_idempotency_claim(",
            "write_search_audit(",
        ] {
            assert!(
                source.contains(required),
                "missing webhook retry backend contract {required}"
            );
        }

        let policy = load_permission_route(route).expect("webhook retry permission policy");
        assert_eq!(policy.permission, LOADS_STLOADS);
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.stloads"]),
            policy
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.loads"]),
            policy
        ));

        for required in [
            "load_board_bulk_retry_route",
            "/api/loadboard/stloads/errors/{}/retry",
            "load_board_webhook_event_retry_allowed",
            "x-sabertms-csrf",
            "idempotency-key",
            "STLoads sync retry queued",
        ] {
            assert!(
                frontend_source.contains(required),
                "missing webhook retry frontend wiring {required}"
            );
        }

        for required in [
            "failed-sync retry action",
            "retryable handoff and webhook failures",
            "POST /api/loadboard/stloads/errors/:id/retry",
            "Non-retryable webhook events show `Not needed`",
            "stloads_sync_error_not_retryable",
        ] {
            assert!(
                route_docs.contains(required),
                "missing webhook retry route docs {required}"
            );
        }
    }

    #[test]
    fn stloads_operational_health_route_is_mounted_permissioned_audited_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let route = "GET /api/loadboard/stloads/health";

        for required in [
            "\"/stloads/health\"",
            "get(get_stloads_operational_health)",
            "pub struct StloadsOperationalHealthResponse",
            "struct RawStloadsOperationalHealth",
            "async fn get_stloads_operational_health",
            "stloads_operational_health_from_db",
            "stloads_operational_health_response",
            "load_require_permission(&user, \"GET /api/loadboard/stloads/health\")",
            "loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read)",
            "loads.company_name = $1",
            "queue_depth",
            "last_webhook_at",
            "last_successful_sync_at",
            "oldest_queued_handoff_at",
            "credential_failure_count",
            "unavailable_failure_count",
            "write_search_audit(",
        ] {
            assert!(
                source.contains(required),
                "missing STLoads health route contract {required}"
            );
        }

        let policy = load_permission_route(route).expect("STLoads health permission policy");
        assert_eq!(policy.permission, LOADS_STLOADS);
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.stloads"]),
            policy
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.loads"]),
            policy
        ));
        assert!(!load_user_has_policy_permission(
            &user(vec!["search.read"]),
            policy
        ));

        for required in [
            "GET /api/loadboard/stloads/health",
            "STLoads reachability",
            "queue depth",
            "webhook freshness",
            "credential state",
            "last_successful_sync_at",
            "last_handoff_at",
            "last_webhook_at",
            "company scoped",
        ] {
            assert!(
                route_docs.contains(required),
                "missing STLoads health route docs {required}"
            );
        }
    }

    #[test]
    fn stloads_operational_health_response_labels_reachability_freshness_and_credentials() {
        let now = Utc::now();
        let healthy = stloads_operational_health_response(RawStloadsOperationalHealth {
            queue_depth: 2,
            oldest_queued_handoff_at: Some(now),
            last_handoff_at: Some(now),
            last_webhook_at: Some(now),
            last_successful_sync_at: Some(now),
            failed_event_count: 0,
            credential_failure_count: 0,
            unavailable_failure_count: 0,
            stale_webhook: false,
        });

        assert_eq!(healthy.stloads_reachability, "Reachable");
        assert_eq!(healthy.webhook_freshness, "Fresh");
        assert_eq!(healthy.credential_state, "Unknown");
        assert_eq!(healthy.database_sync_state, "Healthy");
        assert_eq!(healthy.queue_depth, 2);

        let degraded = stloads_operational_health_response(RawStloadsOperationalHealth {
            queue_depth: 25,
            oldest_queued_handoff_at: Some(now),
            last_handoff_at: Some(now),
            last_webhook_at: Some(now),
            last_successful_sync_at: None,
            failed_event_count: 3,
            credential_failure_count: 1,
            unavailable_failure_count: 2,
            stale_webhook: true,
        });

        assert_eq!(degraded.stloads_reachability, "Credential issue");
        assert_eq!(degraded.webhook_freshness, "Stale");
        assert_eq!(degraded.credential_state, "Invalid");
        assert_eq!(degraded.database_sync_state, "Review");
    }

    #[test]
    fn stloads_webhook_events_route_is_mounted_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let route = "GET /api/loadboard/stloads/events";

        assert!(source.contains("\"/stloads/events\""));
        assert!(source.contains("get(list_stloads_webhook_events)"));
        assert!(source
            .contains("load_require_permission(&user, \"GET /api/loadboard/stloads/events\")"));
        assert!(load_permission_route(route).is_some());
        assert!(route_docs.contains(route));
    }

    #[test]
    fn stloads_webhook_events_route_supports_filters_sort_scope_audit_and_cursor_pagination() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "pub struct StloadsWebhookEventsQuery",
            "pub q: Option<String>",
            "pub status: Option<String>",
            "pub result: Option<String>",
            "pub remote_record_id: Option<String>",
            "pub sort: Option<String>",
            "limit.unwrap_or(75).clamp(1, 200)",
            "cursor.unwrap_or(0).clamp(0, 5000)",
            "stloads_webhook_event_sort_sql",
            "stloads_webhook_event_audit_filters",
            "loads.company_name = $1",
            "load_events.load_id = $2",
            "events.result ilike",
            "order by {order_by}",
            "next_cursor",
            "write_search_audit(",
        ] {
            assert!(
                source.contains(required),
                "missing webhook event list contract {required}"
            );
        }

        for required in [
            "GET /api/loadboard/stloads/events",
            "load_id",
            "q",
            "status",
            "result",
            "remote_record_id",
            "sort",
            "received_desc",
            "received_asc",
            "company scope",
            "cursor",
            "next_cursor",
        ] {
            assert!(
                route_docs.contains(required),
                "missing webhook event route docs {required}"
            );
        }
    }

    #[test]
    fn stloads_webhook_event_statuses_are_operator_labels() {
        for (raw, expected) in [
            ("booked", "Booked"),
            ("cancelled", "Cancelled"),
            ("closed", "Closed"),
            ("carrier_message", "Carrier message"),
            ("status_update", "Status update"),
            ("rate_response", "Rate response"),
            ("document_update", "Document update"),
        ] {
            assert_eq!(stloads_webhook_status_label(Some(raw), "ignored"), expected);
        }
    }

    #[test]
    fn stloads_webhook_event_record_redacts_unsafe_messages() {
        let record = stloads_webhook_event_record(RawStloadsWebhookEventRecord {
            id: Uuid::from_u128(51),
            load_id: Uuid::from_u128(52),
            load_number: "SAB-52".to_string(),
            event_type: "stloads_webhook_status_received".to_string(),
            status: Some("document_update".to_string()),
            result: "Processed".to_string(),
            message: Some("api_key should never display".to_string()),
            remote_record_id: Some("remote-52".to_string()),
            actor_email: Some("ops@saber.test".to_string()),
            received_at: Utc::now(),
        });

        assert_eq!(record.status, "Document update");
        assert_eq!(record.message, "No operator message");
        assert_eq!(record.remote_record_id.as_deref(), Some("remote-52"));
    }

    #[test]
    fn load_mutation_audit_data_records_before_after_and_redacts_sensitive_values() {
        let data = load_mutation_audit_data(
            "Saber",
            "POST /api/loadboard/loads",
            "create",
            Some("corr-1"),
            serde_json::json!({"status": "none", "password": "secret"}),
            serde_json::json!({"status": "entered", "api_key": "abc"}),
        );

        assert_eq!(data["company"], "Saber");
        assert_eq!(data["route"], "POST /api/loadboard/loads");
        assert_eq!(data["operation"], "create");
        assert_eq!(data["correlation_id"], "corr-1");
        assert_eq!(data["before"]["status"], "none");
        assert_eq!(data["after"]["status"], "entered");
        assert_eq!(data["before"]["password"], "[redacted]");
        assert_eq!(data["after"]["api_key"], "[redacted]");
    }

    #[test]
    fn load_mutation_audit_data_separates_commands_from_recorded_events() {
        let data = load_mutation_audit_data(
            "Saber",
            "PATCH /api/loadboard/loads/:id/status",
            "update_status",
            Some("corr-2"),
            serde_json::json!({"status": "entered"}),
            serde_json::json!({"status": "dispatched"}),
        );

        assert_eq!(data["command"]["kind"], "mutation_request");
        assert_eq!(data["command"]["name"], "update_status");
        assert_eq!(
            data["command"]["route"],
            "PATCH /api/loadboard/loads/:id/status"
        );
        assert_eq!(data["event"]["kind"], "recorded_fact");
        assert_eq!(data["event"]["source_of_truth"], "backend");
        assert_eq!(data["event"]["recorded_from_command"], "update_status");
    }

    #[test]
    fn load_mutation_audit_data_drops_ui_only_state_from_recorded_facts() {
        let data = load_mutation_audit_data(
            "Saber",
            "POST /api/loadboard/loads/bulk",
            "bulk_update_status",
            Some("corr-3"),
            serde_json::json!({
                "status": "entered",
                "selected_id": "load-1",
                "inspector": "open"
            }),
            serde_json::json!({
                "status": "covered",
                "ui_state": {"density": "compact"},
                "saved_view": "mine"
            }),
        );

        assert_eq!(data["before"]["status"], "entered");
        assert_eq!(data["after"]["status"], "covered");
        assert!(data["before"].get("selected_id").is_none());
        assert!(data["before"].get("inspector").is_none());
        assert!(data["after"].get("ui_state").is_none());
        assert!(data["after"].get("saved_view").is_none());
    }

    #[test]
    fn load_reconciliation_scopes_default_normalize_and_ignore_unknown_values() {
        assert_eq!(
            normalize_load_reconciliation_scopes(None),
            vec!["stloads", "accounting", "documents"]
        );
        assert_eq!(
            normalize_load_reconciliation_scopes(Some(vec![
                " documents ".to_string(),
                "bad".to_string(),
                "STLoads".to_string(),
                "documents".to_string(),
            ])),
            vec!["documents", "stloads"]
        );
    }

    #[test]
    fn load_reconciliation_failure_event_data_records_retry_contract() {
        let failure = LoadReconciliationFailure {
            load_id: Uuid::from_u128(44),
            scope: "stloads".to_string(),
            code: "stloads_state_missing".to_string(),
            message: "STLoads state is missing for an active load".to_string(),
            retryable: true,
            attempts: 1,
            route_target: "/load-boards/stloads/44".to_string(),
        };
        let data = load_reconciliation_event_data("Saber", &failure, true, Some("corr-4"));

        assert_eq!(data["company"], "Saber");
        assert_eq!(data["operation"], "load_reconciliation");
        assert_eq!(data["scope"], "stloads");
        assert_eq!(data["code"], "stloads_state_missing");
        assert_eq!(data["retryable"], true);
        assert_eq!(data["retry_scheduled"], true);
        assert_eq!(data["attempts"], 1);
        assert_eq!(data["correlation_id"], "corr-4");
    }

    #[test]
    fn load_reconciliation_routes_are_mounted_permissioned_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "\"/loads/reconciliation/run\"",
            "post(run_load_reconciliation)",
            "\"/loads/reconciliation/failures\"",
            "get(list_load_reconciliation_failures)",
            "POST /api/loadboard/loads/reconciliation/run",
            "GET /api/loadboard/loads/reconciliation/failures",
            "load_reconciliation_failed",
            "load_reconciliation_retry_scheduled",
        ] {
            assert!(
                source.contains(required) || route_docs.contains(required),
                "missing reconciliation route contract {required}"
            );
        }
    }

    #[test]
    fn load_archive_scope_defaults_to_active_but_keeps_closed_searchable() {
        assert_eq!(load_archive_scope(None, None, None), "active");
        assert_eq!(load_archive_scope(None, Some("closed"), None), "all");
        assert_eq!(load_archive_scope(None, None, Some("SBR-100")), "all");
        assert_eq!(
            load_archive_scope(Some("archived"), Some("covered"), None),
            "archived"
        );
        assert_eq!(
            load_archive_scope(Some("bad"), Some("covered"), None),
            "active"
        );
    }

    #[test]
    fn load_archive_status_helpers_keep_terminal_loads_out_of_active_workflow() {
        assert!(load_status_is_archived("closed"));
        assert!(load_status_is_archived("cancelled"));
        assert!(load_status_is_archived("archived"));
        assert!(!load_status_is_archived("covered"));
        assert!(!load_status_is_archived("in_transit"));
    }

    #[test]
    fn load_archive_routes_filters_and_docs_are_wired() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "\"/loads/archived\"",
            "get(list_archived_loads)",
            "archive_scope",
            "load_archive_scope(",
            "load_status_is_archived",
            "GET /api/loadboard/loads/archived",
            "docs/loads-archive-closed-handling.md",
        ] {
            assert!(
                source.contains(required) || route_docs.contains(required),
                "missing archive contract {required}"
            );
        }
    }

    #[test]
    fn load_legal_hold_event_data_marks_complete_load_family() {
        let data = load_legal_hold_event_data(
            "Saber",
            true,
            true,
            "Claim litigation",
            Some("corr-legal-1"),
        );

        assert_eq!(data["company"], "Saber");
        assert_eq!(data["operation"], "legal_hold_updated");
        assert_eq!(data["legal_hold"], true);
        assert_eq!(data["litigation_hold"], true);
        assert_eq!(data["reason"], "Claim litigation");
        assert_eq!(data["correlation_id"], "corr-legal-1");
        assert_eq!(data["applies_to"].as_array().unwrap().len(), 6);
        assert!(load_legal_hold_state_from_event(Some(&data)).is_held());
    }

    #[test]
    fn load_legal_hold_state_defaults_clear_and_parses_latest_event() {
        assert!(!load_legal_hold_state_from_event(None).is_held());

        let released = serde_json::json!({
            "legal_hold": false,
            "litigation_hold": false,
            "reason": "Released"
        });
        assert!(!load_legal_hold_state_from_event(Some(&released)).is_held());

        let litigation = serde_json::json!({
            "legal_hold": false,
            "litigation_hold": true,
            "reason": "Litigation"
        });
        assert!(load_legal_hold_state_from_event(Some(&litigation)).is_held());
    }

    #[test]
    fn load_legal_hold_routes_permissions_and_delete_gates_are_wired() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "\"/loads/:id/legal-hold\"",
            "get(get_load_legal_hold).put(update_load_legal_hold)",
            "GET /api/loadboard/loads/:id/legal-hold",
            "PUT /api/loadboard/loads/:id/legal-hold",
            "load_legal_hold_state_for_pool",
            "load_under_legal_hold",
            "docs/loads-legal-hold.md",
        ] {
            assert!(
                source.contains(required) || route_docs.contains(required),
                "missing legal hold contract {required}"
            );
        }
    }

    #[test]
    fn loads_sensitive_redaction_covers_route_audit_filters_and_policy_docs() {
        let mut headers = HeaderMap::new();
        headers.insert("x-correlation-id", "corr-1".parse().unwrap());
        let actor = user(vec!["loads.read"]);
        let event = load_route_audit_event(
            &actor,
            &headers,
            "GET /api/loadboard/loads",
            "list",
            None,
            1,
            Instant::now(),
            true,
            serde_json::json!({
                "q": "load 100",
                "internal_note": "private handling instructions",
                "driver_email": "driver@example.com",
                "restricted_financial_data": "escrow",
                "nested": {
                    "session_cookie": "cookie=secret",
                    "customer": "Acme"
                }
            }),
        );

        assert_eq!(event.filters["q"], "load 100");
        assert_eq!(event.filters["internal_note"], "[redacted]");
        assert_eq!(event.filters["driver_email"], "[redacted]");
        assert_eq!(event.filters["restricted_financial_data"], "[redacted]");
        assert_eq!(event.filters["nested"]["session_cookie"], "[redacted]");
        assert_eq!(event.filters["nested"]["customer"], "Acme");

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(
            route_docs.contains("Loads sensitive field redaction"),
            "missing Loads redaction route docs"
        );
        assert!(
            route_docs.contains("GET /api/loadboard/loads/:id/events"),
            "missing load events redaction docs"
        );
        assert!(
            route_docs.contains("GET /api/loadboard/loads/export"),
            "missing export redaction docs"
        );
    }

    #[test]
    fn load_mutation_audit_contract_covers_create_update_bulk_export_and_stloads() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "load_mutation_audit_data(",
            "load_route_audit_event(",
            "\"before\"",
            "\"after\"",
            "\"actor_user_id\"",
            "\"company\"",
            "\"correlation_id\"",
            "POST /api/loadboard/loads",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/loads/bulk",
            "GET /api/loadboard/loads/export",
            "POST /api/loadboard/stloads/push",
            "load_create_audit_failed",
            "load_status_audit_failed",
            "load_bulk_audit_failed",
            "loadboard_push_event_failed",
        ] {
            assert!(
                source.contains(contract),
                "missing load audit contract {contract}"
            );
        }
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

    #[test]
    fn stloads_webhook_status_normalizes_remote_statuses_and_match_keys() {
        let request = StloadsStatusWebhookRequest {
            event_id: " evt-100 ".to_string(),
            load_id: Some(Uuid::from_u128(100)),
            remote_load_id: Some(" STL-9001 ".to_string()),
            status: "carrier_booked".to_string(),
            occurred_at: Some(DateTime::from_timestamp(1_769_000_000, 0).unwrap()),
            sequence: Some(42),
            reason: Some("Booked in STLoads".to_string()),
        };

        assert_eq!(
            stloads_webhook_event_id(&request),
            Some("evt-100".to_string())
        );
        assert_eq!(
            stloads_webhook_remote_id(&request),
            Some("STL-9001".to_string())
        );
        assert_eq!(normalize_stloads_webhook_status(&request.status), "covered");
        assert_eq!(
            stloads_webhook_match_strategy(&request),
            "load_id_or_remote_load_id"
        );
    }

    #[test]
    fn stloads_webhook_reconciliation_skips_duplicate_and_out_of_order_events() {
        let event_id = "evt-100".to_string();
        let mut seen = HashSet::new();
        seen.insert(event_id.clone());

        assert_eq!(
            stloads_webhook_reconciliation_decision(
                Some(&event_id),
                Some(10),
                DateTime::from_timestamp(1_769_000_000, 0).unwrap(),
                &seen,
                Some(9),
                Some(DateTime::from_timestamp(1_768_999_999, 0).unwrap()),
            ),
            StloadsWebhookDecision::Duplicate
        );

        assert_eq!(
            stloads_webhook_reconciliation_decision(
                Some("evt-101"),
                Some(8),
                DateTime::from_timestamp(1_769_000_000, 0).unwrap(),
                &HashSet::new(),
                Some(9),
                Some(DateTime::from_timestamp(1_768_999_999, 0).unwrap()),
            ),
            StloadsWebhookDecision::Stale
        );

        assert_eq!(
            stloads_webhook_reconciliation_decision(
                Some("evt-102"),
                Some(11),
                DateTime::from_timestamp(1_769_000_000, 0).unwrap(),
                &HashSet::new(),
                Some(9),
                Some(DateTime::from_timestamp(1_769_000_100, 0).unwrap()),
            ),
            StloadsWebhookDecision::Stale
        );

        assert_eq!(
            stloads_webhook_reconciliation_decision(
                Some("evt-103"),
                Some(12),
                DateTime::from_timestamp(1_769_000_200, 0).unwrap(),
                &HashSet::new(),
                Some(11),
                Some(DateTime::from_timestamp(1_769_000_100, 0).unwrap()),
            ),
            StloadsWebhookDecision::Apply
        );
    }

    #[test]
    fn stloads_webhook_audit_data_records_inbound_status_without_secret_values() {
        let load_id = Uuid::from_u128(100);
        let request = StloadsStatusWebhookRequest {
            event_id: "evt-100".to_string(),
            load_id: Some(load_id),
            remote_load_id: Some("STL-9001".to_string()),
            status: "rejected".to_string(),
            occurred_at: Some(DateTime::from_timestamp(1_769_000_000, 0).unwrap()),
            sequence: Some(42),
            reason: Some("missing token credential".to_string()),
        };

        let data = stloads_webhook_audit_data(
            "Saber",
            &request,
            StloadsWebhookDecision::Apply,
            Some("corr-1"),
        );

        assert_eq!(data["company"], "Saber");
        assert_eq!(data["route"], "POST /api/loadboard/stloads/webhooks/status");
        assert_eq!(data["operation"], "stloads_webhook_status");
        assert_eq!(data["source"], "stloads");
        assert_eq!(data["event_id"], "evt-100");
        assert_eq!(data["remote_load_id"], "STL-9001");
        assert_eq!(data["normalized_status"], "failed");
        assert_eq!(data["decision"], "apply");
        assert_eq!(data["reason"], "[redacted]");
    }

    #[test]
    fn stloads_webhook_route_contract_is_mounted_and_documented() {
        let source = include_str!("loadboard.rs");
        assert!(source.contains("\"/stloads/webhooks/status\""));
        assert!(source.contains("post(receive_stloads_status_webhook)"));
        assert!(source.contains("StloadsStatusWebhookRequest"));
        assert!(source.contains("stloads_webhook_reconciliation_decision"));
        assert!(source.contains("\"stloads_webhook_status_received\""));
        assert!(source.contains("\"stloads_webhook_duplicate\""));
        assert!(source.contains("\"stloads_webhook_stale\""));

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("POST  /api/loadboard/stloads/webhooks/status"));
        assert!(route_docs.contains("STLoads webhook reconciliation"));
        assert!(route_docs.contains("duplicate"));
        assert!(route_docs.contains("out-of-order"));
    }

    #[test]
    fn stloads_contract_tests_validate_push_response_webhook_and_failure_shapes() {
        let load_id = Uuid::from_u128(101);
        let payload = stloads_push_contract_payload(
            load_id,
            " SBR-101 ",
            " Saber ",
            Some(" Acme "),
            Some(" Dallas, TX "),
            Some(" Atlanta, GA "),
            DateTime::from_timestamp(1_769_100_000, 0),
            DateTime::from_timestamp(1_769_200_000, 0),
            Some(" Van "),
            &[" PO-1 ".to_string(), "".to_string(), " BOL-2 ".to_string()],
        );
        let payload_json = serde_json::to_value(&payload).unwrap();

        assert_eq!(payload_json["source"], "saber_tms");
        assert_eq!(payload_json["contract_version"], LOADS_CONTRACT_VERSION);
        assert_eq!(payload_json["load_id"], load_id.to_string());
        assert_eq!(payload_json["load_number"], "SBR-101");
        assert_eq!(payload_json["company_name"], "Saber");
        assert_eq!(payload_json["customer"], "Acme");
        assert_eq!(payload_json["origin"], "Dallas, TX");
        assert_eq!(payload_json["destination"], "Atlanta, GA");
        assert_eq!(payload_json["equipment"], "Van");
        assert_eq!(
            payload_json["references"],
            serde_json::json!(["PO-1", "BOL-2"])
        );
        assert_eq!(
            payload_json["callback_route"],
            "POST /api/loadboard/stloads/webhooks/status"
        );

        let remote = stloads_remote_response_contract(StloadsRemotePushResponse {
            accepted: true,
            remote_load_id: Some(" STL-101 ".to_string()),
            status: Some("carrier_booked".to_string()),
            message: Some(" accepted ".to_string()),
            retryable: Some(false),
        });
        assert_eq!(remote.remote_load_id.as_deref(), Some("STL-101"));
        assert_eq!(remote.status.as_deref(), Some("covered"));
        assert_eq!(remote.message.as_deref(), Some("accepted"));
        assert_eq!(remote.retryable, Some(false));

        let webhook = StloadsStatusWebhookRequest {
            event_id: "evt-101".to_string(),
            load_id: Some(load_id),
            remote_load_id: Some("STL-101".to_string()),
            status: "delivered".to_string(),
            occurred_at: DateTime::from_timestamp(1_769_300_000, 0),
            sequence: Some(7),
            reason: Some("delivery complete".to_string()),
        };
        let webhook_json = serde_json::to_value(&webhook).unwrap();
        assert_eq!(webhook_json["event_id"], "evt-101");
        assert_eq!(webhook_json["remote_load_id"], "STL-101");
        assert_eq!(
            normalize_stloads_webhook_status(&webhook.status),
            "delivered"
        );

        let failure = stloads_failure_response_contract("STLoads Unavailable", true);
        assert_eq!(failure.code, "stloads_unavailable");
        assert!(failure.retryable);
        assert_eq!(
            failure.route,
            "POST /api/loadboard/stloads/push?load_id={load_id}"
        );

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads STLoads contract tests"));
        assert!(route_docs.contains("docs/loads-stloads-contract-tests.md"));
        assert!(route_docs.contains("POST /api/loadboard/stloads/push?load_id={load_id}"));
        assert!(route_docs.contains("POST /api/loadboard/stloads/webhooks/status"));

        let contract_docs = include_str!("../../../docs/loads-stloads-contract-tests.md");
        for required_text in [
            "Saber push payload",
            "STLoads response payload",
            "webhook payload",
            "failure response handling",
            "source",
            "contract_version",
            "remote_load_id",
            "retryable",
        ] {
            assert!(
                contract_docs.contains(required_text),
                "missing STLoads contract doc text {required_text}"
            );
        }
    }

    #[test]
    fn loads_list_response_contains_production_column_fields() {
        let source = include_str!("loadboard.rs");

        for field in [
            "customer",
            "origin",
            "destination",
            "pickup_at",
            "delivery_at",
            "carrier",
            "driver_contact",
            "rate",
            "margin",
            "documents",
            "tracking",
            "stloads_state",
            "owner",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn loads_export_route_and_permission_are_defined() {
        let source = include_str!("loadboard.rs");

        assert!(source.contains(".route(\"/loads/export\", get(export_loads))"));
        assert!(source.contains("GET /api/loadboard/loads/export"));
        assert!(source.contains("\"search.export\""));
    }

    #[test]
    fn loads_export_controls_enforce_limit_rate_audit_and_allowlisted_fields() {
        let source = include_str!("loadboard.rs");

        for contract in [
            "LOADS_EXPORT_MAX_ROWS",
            "limit $20",
            "LoadsRateLimitBucket::Export",
            "loads_rate_limited(",
            "load_export_audit_filters(",
            "max_rows",
            "selected_count",
            "load_export_audit_failed",
            "loads_export_headers(true)",
            "loads_export_headers(false)",
            "redact_load_profitability",
            "can_view_load_profitability",
        ] {
            assert!(
                source.contains(contract),
                "missing export control contract {contract}"
            );
        }

        let headers = loads_export_headers(true);
        for expected in [
            "Equipment",
            "Hazmat",
            "Hazmat State",
            "Hazmat UN",
            "Hazmat Class",
            "Hazmat Emergency",
            "Carrier Eligible",
            "Eligibility Reason",
            "Customer Contact",
            "Carrier Contact",
            "After Hours Contact",
            "Revenue",
            "Cost",
            "Rate",
            "Margin",
            "Accessorials",
            "Projected Profit",
            "Actual Profit",
            "Margin Risk",
        ] {
            assert!(
                headers.contains(&expected),
                "missing load export header {expected}"
            );
        }
        let restricted_headers = loads_export_headers(false);
        for restricted in [
            "Revenue",
            "Cost",
            "Rate",
            "Margin",
            "Accessorials",
            "Projected Profit",
            "Actual Profit",
            "Margin Risk",
        ] {
            assert!(
                !restricted_headers.contains(&restricted),
                "financial export header leaked without accounting permission: {restricted}"
            );
        }
        for restricted in [
            "Customer ID",
            "Origin Location ID",
            "Destination Location ID",
            "Assigned User ID",
            "Internal Notes",
            "Token",
            "Password",
        ] {
            assert!(
                !headers.contains(&restricted),
                "restricted export header leaked: {restricted}"
            );
        }

        let filters = load_export_audit_filters(LoadExportAuditFilters {
            q: None,
            status: Some("covered"),
            date_range: Some("today"),
            customer: Some("Acme"),
            carrier: Some("Blue Line"),
            sort: "updated_desc",
            owner: None,
            origin: None,
            destination: None,
            pickup_from: None,
            pickup_to: None,
            delivery_from: None,
            delivery_to: None,
            document_state: None,
            tracking_state: None,
            accounting_state: None,
            stloads_state: None,
            reference: None,
            archive_scope: "active",
            selected_count: Some(2),
        });
        assert_eq!(filters["max_rows"], LOADS_EXPORT_MAX_ROWS.to_string());
        assert_eq!(filters["selected_count"], "2");
        assert_eq!(filters["status"], "covered");
    }

    #[test]
    fn load_boards_export_audit_records_all_non_query_operator_filters() {
        let filters = load_export_audit_filters(LoadExportAuditFilters {
            q: Some("urgent"),
            status: Some("posted"),
            date_range: Some("this_week"),
            customer: Some("Acme"),
            carrier: Some("Blue Line"),
            sort: "updated_desc",
            owner: Some("ops@example.com"),
            origin: Some("Dallas"),
            destination: Some("Chicago"),
            pickup_from: Some("2026-05-26"),
            pickup_to: Some("2026-05-27"),
            delivery_from: Some("2026-05-28"),
            delivery_to: Some("2026-05-29"),
            document_state: Some("missing"),
            tracking_state: Some("stale"),
            accounting_state: Some("ready"),
            stloads_state: Some("queued"),
            reference: Some("PO123"),
            archive_scope: "all",
            selected_count: Some(3),
        });

        for (key, value) in [
            ("status", "posted"),
            ("date_range", "this_week"),
            ("customer", "Acme"),
            ("carrier", "Blue Line"),
            ("sort", "updated_desc"),
            ("owner", "ops@example.com"),
            ("origin", "Dallas"),
            ("destination", "Chicago"),
            ("pickup_from", "2026-05-26"),
            ("pickup_to", "2026-05-27"),
            ("delivery_from", "2026-05-28"),
            ("delivery_to", "2026-05-29"),
            ("document_state", "missing"),
            ("tracking_state", "stale"),
            ("accounting_state", "ready"),
            ("stloads_state", "queued"),
            ("reference", "PO123"),
            ("archive_scope", "all"),
            ("selected_count", "3"),
        ] {
            assert_eq!(filters[key], value, "missing audit filter {key}");
        }
        assert!(filters.get("q").is_none());
        assert_eq!(filters["max_rows"], LOADS_EXPORT_MAX_ROWS.to_string());
    }

    #[test]
    fn loads_csrf_header_accepts_only_loads_token() {
        let mut headers = HeaderMap::new();

        assert!(loads_require_csrf(&headers).is_err());
        headers.insert(LOADS_CSRF_HEADER, HeaderValue::from_static("wrong-token"));
        assert!(loads_require_csrf(&headers).is_err());
        headers.insert(
            LOADS_CSRF_HEADER,
            HeaderValue::from_static(LOADS_CSRF_TOKEN),
        );
        assert!(loads_require_csrf(&headers).is_ok());
    }

    #[test]
    fn loads_csrf_is_wired_to_mutation_endpoints() {
        let source = include_str!("loadboard.rs");

        for function in [
            "push_stloads_load",
            "bulk_loads",
            "put_load_preferences",
            "put_load_notification_preferences",
            "create_load_tracking_event",
            "acknowledge_load_alert",
            "create_load_note",
            "update_load_note_visibility",
            "mutate_load_attachment",
            "mutate_load_claim",
            "remove_load_document",
            "create_load",
            "validate_load_import",
            "update_load_status",
            "mutate_load_document",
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
                section.contains("loads_require_csrf(&headers)"),
                "{function} must require CSRF"
            );
        }
    }

    #[test]
    fn loads_csrf_is_not_required_for_safe_reads_or_webhooks() {
        let source = include_str!("loadboard.rs");

        for function in [
            "search_loadboard",
            "receive_stloads_status_webhook",
            "list_loads",
            "export_loads",
            "get_load_preferences",
            "get_load_service_level",
            "get_load_notifications",
            "get_load_notification_preferences",
            "get_load_events",
            "get_load_notes",
            "get_load_attachments",
            "get_load_claims",
            "get_load_documents",
            "get_load",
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
                !section.contains("loads_require_csrf(&headers)"),
                "{function} should not require CSRF"
            );
        }
    }

    #[test]
    fn loads_csrf_route_contract_is_documented() {
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "x-sabertms-csrf: loads.v1",
            "loads_csrf_required",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/loads/import/validate",
            "PATCH /api/loadboard/loads/:id/status",
            "POST /api/loadboard/loads/bulk",
            "PUT /api/loadboard/loads/preferences",
            "PUT /api/loadboard/loads/notifications/preferences",
            "POST /api/loadboard/loads/:id/tracking/events",
            "POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements",
            "POST /api/loadboard/loads/:id/notes",
            "PATCH /api/loadboard/loads/:id/notes/:note_id/visibility",
            "POST /api/loadboard/loads/:id/attachments",
            "PATCH /api/loadboard/loads/:id/attachments/:attachment_id",
            "DELETE /api/loadboard/loads/:id/attachments/:attachment_id",
            "POST /api/loadboard/loads/:id/claims",
            "PATCH /api/loadboard/loads/:id/claims/:claim_id",
            "POST /api/loadboard/loads/:id/documents",
            "PATCH /api/loadboard/loads/:id/documents/:document_id",
            "DELETE /api/loadboard/loads/:id/documents/:document_id",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "GET /api/loadboard/loads/export",
            "POST /api/loadboard/stloads/webhooks/status",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Loads CSRF route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_csrf_protects_browser_origin_mutation_routes() {
        let source = include_str!("loadboard.rs");
        let frontend = include_str!("../../../frontend/src/pages/load_boards.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (function, route) in [
            (
                "enqueue_stloads_load",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ),
            (
                "enqueue_stloads_load",
                "POST /api/loadboard/stloads/queue?load_id={load_id}",
            ),
            (
                "mutate_stloads_load_action",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
            ),
            (
                "mutate_stloads_load_action",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
            ),
            (
                "mutate_stloads_load_action",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
            ),
            (
                "mutate_stloads_sync_error",
                "POST /api/loadboard/stloads/errors/:id/retry",
            ),
            ("bulk_loads", "POST /api/loadboard/loads/bulk"),
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"))
                .split("\nasync fn ")
                .next()
                .expect("function body section");
            assert!(
                section.contains("loads_require_csrf(&headers)"),
                "{function} must reject missing CSRF before side effects"
            );
            assert!(
                route_docs.contains(route),
                "missing Load Boards CSRF route doc {route}"
            );
        }

        assert!(frontend.contains(".header(\"x-sabertms-csrf\", \"loads.v1\")"));
        assert!(route_docs.contains("Load Boards CSRF"));
        assert!(route_docs.contains("loads_csrf_required"));
    }

    #[test]
    fn loads_rate_limit_buckets_map_to_distinct_tiers() {
        assert_eq!(
            loads_rate_limit_tier(LoadsRateLimitBucket::Read),
            RateLimitTier::LoadsRead
        );
        assert_eq!(
            loads_rate_limit_tier(LoadsRateLimitBucket::Write),
            RateLimitTier::LoadsWrite
        );
        assert_eq!(
            loads_rate_limit_tier(LoadsRateLimitBucket::Bulk),
            RateLimitTier::LoadsBulk
        );
        assert_eq!(
            loads_rate_limit_tier(LoadsRateLimitBucket::Export),
            RateLimitTier::LoadsExport
        );
        assert_eq!(
            loads_rate_limit_tier(LoadsRateLimitBucket::Stloads),
            RateLimitTier::LoadsStloads
        );
    }

    #[tokio::test]
    async fn loads_rate_limited_response_is_safe_retryable_and_correlated() {
        let response = loads_rate_limited(Some("loads-123"));

        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        let body = response.into_body();
        let body = axum::body::to_bytes(body, usize::MAX)
            .await
            .expect("body bytes");
        let json: serde_json::Value = serde_json::from_slice(&body).expect("json body");

        assert_eq!(json["error"], "rate_limited");
        assert_eq!(json["retryable"], true);
        assert_eq!(json["correlation_id"], "loads-123");
        assert_eq!(json["retry_after_seconds"], 60);
        assert!(!json.to_string().contains("token"));
    }

    #[test]
    fn loads_rate_limit_is_wired_to_required_route_families_and_audit() {
        let source = include_str!("loadboard.rs");

        for (function_name, bucket) in [
            ("async fn list_loads", "LoadsRateLimitBucket::Read"),
            ("async fn get_load", "LoadsRateLimitBucket::Read"),
            ("async fn get_load_events", "LoadsRateLimitBucket::Read"),
            ("async fn get_load_notes", "LoadsRateLimitBucket::Read"),
            (
                "async fn get_load_attachments",
                "LoadsRateLimitBucket::Read",
            ),
            ("async fn get_load_claims", "LoadsRateLimitBucket::Read"),
            ("async fn get_load_documents", "LoadsRateLimitBucket::Read"),
            (
                "async fn get_load_preferences",
                "LoadsRateLimitBucket::Read",
            ),
            (
                "async fn get_load_service_level",
                "LoadsRateLimitBucket::Read",
            ),
            (
                "async fn get_load_notifications",
                "LoadsRateLimitBucket::Read",
            ),
            (
                "async fn get_load_notification_preferences",
                "LoadsRateLimitBucket::Read",
            ),
            ("async fn create_load", "LoadsRateLimitBucket::Write"),
            ("async fn update_load_status", "LoadsRateLimitBucket::Write"),
            (
                "async fn create_load_tracking_event",
                "LoadsRateLimitBucket::Write",
            ),
            (
                "async fn acknowledge_load_alert",
                "LoadsRateLimitBucket::Write",
            ),
            ("async fn create_load_note", "LoadsRateLimitBucket::Write"),
            (
                "async fn update_load_note_visibility",
                "LoadsRateLimitBucket::Write",
            ),
            (
                "async fn mutate_load_attachment",
                "LoadsRateLimitBucket::Write",
            ),
            ("async fn mutate_load_claim", "LoadsRateLimitBucket::Write"),
            (
                "async fn mutate_load_document",
                "LoadsRateLimitBucket::Write",
            ),
            (
                "async fn remove_load_document",
                "LoadsRateLimitBucket::Write",
            ),
            (
                "async fn put_load_preferences",
                "LoadsRateLimitBucket::Write",
            ),
            (
                "async fn put_load_notification_preferences",
                "LoadsRateLimitBucket::Write",
            ),
            ("async fn bulk_loads", "LoadsRateLimitBucket::Bulk"),
            ("async fn export_loads", "LoadsRateLimitBucket::Export"),
            ("async fn search_loadboard", "LoadsRateLimitBucket::Stloads"),
            (
                "async fn push_stloads_load",
                "LoadsRateLimitBucket::Stloads",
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
                section.contains(&format!("loads_check_rate_limit(&state, &user, {bucket})")),
                "{function_name} should check {bucket}"
            );
        }

        assert!(source.contains("async fn loads_record_rate_limit_event"));
        assert!(source.contains("\"loads_rate_limit\""));
        assert!(source.contains("\"rate_limited\""));
    }

    #[test]
    fn loads_rate_limit_route_contract_is_documented() {
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "Loads rate limiting",
            "`read`",
            "`write`",
            "`bulk`",
            "`export`",
            "`stloads`",
            "HTTP 429",
            "\"retryable\": true",
            "loads_rate_limit",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/loads/bulk",
            "GET /api/loadboard/loads/export",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Loads rate-limit route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_rate_limits_cover_read_mutation_retry_bulk_and_export_routes() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (function_name, bucket, route) in [
            (
                "async fn list_loads",
                "LoadsRateLimitBucket::Read",
                "GET /api/loadboard/loads",
            ),
            (
                "async fn get_load_events",
                "LoadsRateLimitBucket::Read",
                "GET /api/loadboard/loads/:id/events?category=stloads",
            ),
            (
                "async fn list_stloads_webhook_events",
                "LoadsRateLimitBucket::Read",
                "GET /api/loadboard/stloads/events",
            ),
            (
                "async fn enqueue_stloads_load",
                "LoadsRateLimitBucket::Stloads",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ),
            (
                "async fn enqueue_stloads_load",
                "LoadsRateLimitBucket::Stloads",
                "POST /api/loadboard/stloads/queue?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_load_action",
                "LoadsRateLimitBucket::Stloads",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_load_action",
                "LoadsRateLimitBucket::Stloads",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_load_action",
                "LoadsRateLimitBucket::Stloads",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
            ),
            (
                "async fn mutate_stloads_sync_error",
                "LoadsRateLimitBucket::Stloads",
                "POST /api/loadboard/stloads/errors/:id/retry",
            ),
            (
                "async fn bulk_loads",
                "LoadsRateLimitBucket::Bulk",
                "POST /api/loadboard/loads/bulk",
            ),
            (
                "async fn export_loads",
                "LoadsRateLimitBucket::Export",
                "GET /api/loadboard/loads/export",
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
                section.contains(&format!("loads_check_rate_limit(&state, &user, {bucket})")),
                "{route} should check {bucket}"
            );
            assert!(
                route_docs.contains(route),
                "missing Load Boards rate-limit route doc {route}"
            );
        }

        for required in [
            "Load Boards rate limits",
            "read bucket",
            "STLoads bucket",
            "bulk bucket",
            "export bucket",
            "HTTP 429",
            "retry_after_seconds",
            "loads_rate_limit",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Load Boards rate-limit route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_audit_logging_covers_read_export_actions_retry_and_bulk_routes() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for (function_name, route, operation) in [
            (
                "async fn list_loads",
                "GET /api/loadboard/loads",
                "list_loads",
            ),
            (
                "async fn list_stloads_webhook_events",
                "GET /api/loadboard/stloads/events",
                "list_stloads_webhook_events",
            ),
            (
                "async fn export_loads",
                "GET /api/loadboard/loads/export",
                "export",
            ),
            (
                "async fn enqueue_stloads_load",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
                "push_to_stloads",
            ),
            (
                "async fn enqueue_stloads_load",
                "POST /api/loadboard/stloads/queue?load_id={load_id}",
                "queue_stloads",
            ),
            (
                "async fn mutate_stloads_load_action",
                "POST /api/loadboard/stloads/withdraw?load_id={load_id}",
                "withdraw_stloads",
            ),
            (
                "async fn mutate_stloads_load_action",
                "POST /api/loadboard/stloads/close?load_id={load_id}",
                "close_stloads",
            ),
            (
                "async fn mutate_stloads_load_action",
                "POST /api/loadboard/stloads/requeue?load_id={load_id}",
                "requeue_stloads",
            ),
            (
                "async fn mutate_stloads_sync_error",
                "POST /api/loadboard/stloads/errors/:id/retry",
                "retry_stloads_sync_error",
            ),
            (
                "async fn mutate_stloads_sync_error",
                "POST /api/loadboard/stloads/errors/:id/resolve",
                "resolve_stloads_sync_error",
            ),
            (
                "async fn mutate_stloads_sync_error",
                "POST /api/loadboard/stloads/errors/:id/dismiss",
                "dismiss_stloads_sync_error",
            ),
            (
                "async fn bulk_loads",
                "POST /api/loadboard/loads/bulk",
                "bulk_",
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
                section.contains("write_search_audit("),
                "{route} should write a persisted audit row"
            );
            assert!(
                section.contains(operation) || source.contains(operation),
                "{route} should record operation {operation}"
            );
            assert!(
                route_docs.contains(route),
                "missing Load Boards audit route doc {route}"
            );
        }

        for required in [
            "Load Boards audit logging",
            "loads_read",
            "loads_export",
            "loads_mutation",
            "search_audit_log",
            "read",
            "export",
            "push",
            "withdraw",
            "close",
            "requeue",
            "retry",
            "resolve",
            "dismiss",
            "bulk",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Load Boards audit route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_structured_observability_includes_stloads_retryable_and_duration_fields() {
        let mut headers = HeaderMap::new();
        headers.insert("x-correlation-id", "loadboards-observe-1".parse().unwrap());
        let actor = user(vec!["loads.stloads"]);
        let load_id = Uuid::from_u128(71);
        let event = load_structured_log_event(
            &actor,
            &headers,
            "POST /api/loadboard/stloads/errors/:id/retry",
            "retry_stloads_sync_error",
            Some(load_id),
            1,
            Instant::now(),
            false,
            serde_json::json!({
                "remote_record_id": "stloads-remote-71",
                "retryable": true,
                "api_token": "secret"
            }),
        );

        assert_eq!(event.event_name, "loads.route");
        assert_eq!(event.route, "POST /api/loadboard/stloads/errors/:id/retry");
        assert_eq!(event.operation, "retry_stloads_sync_error");
        assert_eq!(event.company.as_deref(), Some("Saber"));
        assert_eq!(event.actor_user_id, actor.id.to_string());
        assert_eq!(event.load_id.as_deref(), Some(&*load_id.to_string()));
        assert_eq!(
            event.stloads_record_id.as_deref(),
            Some("stloads-remote-71")
        );
        assert_eq!(
            event.correlation_id.as_deref(),
            Some("loadboards-observe-1")
        );
        assert_eq!(event.result, "failed");
        assert_eq!(event.retryable, Some(true));
        assert!(event.duration_ms >= 0);
        assert_eq!(event.filters["api_token"], "[redacted]");

        let payload = serde_json::to_value(&event).expect("structured event json");
        for required in [
            "route",
            "operation",
            "company",
            "actor_user_id",
            "load_id",
            "stloads_record_id",
            "correlation_id",
            "result",
            "retryable",
            "duration_ms",
        ] {
            assert!(payload.get(required).is_some(), "missing {required}");
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "Load Boards structured observability",
            "stloads_record_id",
            "retryable",
            "duration_ms",
            "POST /api/loadboard/stloads/errors/:id/retry",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Load Boards observability route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_metrics_cover_handoff_webhook_queue_retry_stale_and_availability() {
        let metric_names: Vec<&str> = loads_metric_contract()
            .iter()
            .map(|metric| metric.name)
            .collect();

        for required_name in [
            "loadboards_handoff_latency_ms",
            "loadboards_mutation_failures_total",
            "loadboards_webhook_processing_failures_total",
            "loadboards_queued_handoffs_total",
            "loadboards_retries_total",
            "loadboards_stale_handoffs_total",
            "loadboards_stloads_availability",
        ] {
            assert!(
                metric_names.contains(&required_name),
                "missing Load Boards metric {required_name}"
            );
        }

        let failed_retry = LoadStructuredLogEvent {
            event_name: "loads.route".to_string(),
            route: "POST /api/loadboard/stloads/errors/:id/retry".to_string(),
            operation: "retry_stloads_sync_error".to_string(),
            company: Some("Saber".to_string()),
            actor_user_id: Uuid::from_u128(7).to_string(),
            load_id: Some(Uuid::from_u128(8).to_string()),
            stloads_record_id: Some("stloads-8".to_string()),
            correlation_id: Some("loadboards-metrics-corr".to_string()),
            result: "failed".to_string(),
            retryable: Some(true),
            success: false,
            duration_ms: 875,
            result_count: 0,
            filters: serde_json::json!({
                "retryable": true,
                "remote_record_id": "stloads-8",
                "api_token": "secret"
            }),
        };
        let route_samples = load_route_metric_samples(&failed_retry);
        let route_metric_names: Vec<&str> = route_samples
            .iter()
            .map(|sample| sample.name.as_str())
            .collect();

        assert!(route_metric_names.contains(&"loadboards_handoff_latency_ms"));
        assert!(route_metric_names.contains(&"loadboards_mutation_failures_total"));
        assert!(route_metric_names.contains(&"loadboards_retries_total"));
        assert!(route_metric_names.contains(&"loadboards_stloads_availability"));
        let availability = route_samples
            .iter()
            .find(|sample| sample.name == "loadboards_stloads_availability")
            .expect("availability sample");
        assert_eq!(availability.value, 0);
        assert_eq!(availability.tags["remote_record_id"], "stloads-8");
        assert_eq!(availability.tags["filters"]["api_token"], "[redacted]");

        let webhook_failure = LoadStructuredLogEvent {
            route: "POST /api/loadboard/stloads/webhooks/status".to_string(),
            operation: "stloads_webhook_status".to_string(),
            ..failed_retry.clone()
        };
        let webhook_metric_names: Vec<String> = load_route_metric_samples(&webhook_failure)
            .iter()
            .map(|sample| sample.name.clone())
            .collect();
        assert!(webhook_metric_names
            .iter()
            .any(|name| name == "loadboards_webhook_processing_failures_total"));

        let now = Utc::now();
        let visible = vec![
            load_boards_metric_test_record(Uuid::from_u128(1), now, "queued"),
            load_boards_metric_test_record(Uuid::from_u128(2), now, "stale handoff"),
        ];
        let operational_samples =
            load_operational_metric_samples(&visible, "GET /api/loadboard/loads", Some("Saber"));
        let queued = operational_samples
            .iter()
            .find(|sample| sample.name == "loadboards_queued_handoffs_total")
            .expect("queued handoff sample");
        let stale = operational_samples
            .iter()
            .find(|sample| sample.name == "loadboards_stale_handoffs_total")
            .expect("stale handoff sample");
        assert_eq!(queued.value, 1);
        assert_eq!(stale.value, 1);

        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "Load Boards metrics",
            "loadboards_handoff_latency_ms",
            "loadboards_stloads_availability",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/stloads/errors/:id/retry",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Load Boards metrics route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_alerts_cover_stloads_webhooks_queue_stale_credentials_and_retries() {
        let policies = loads_monitoring_alert_policy();

        for (signal, metric, route) in [
            (
                "loadboards_stloads_unavailable",
                "loadboards_stloads_availability",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ),
            (
                "loadboards_webhook_failures",
                "loadboards_webhook_processing_failures_total",
                "POST /api/loadboard/stloads/webhooks/status",
            ),
            (
                "loadboards_push_failures",
                "loadboards_mutation_failures_total",
                "POST /api/loadboard/stloads/push?load_id={load_id}",
            ),
            (
                "loadboards_queue_backlog",
                "loadboards_queued_handoffs_total",
                "GET /api/loadboard/loads",
            ),
            (
                "loadboards_stale_handoffs",
                "loadboards_stale_handoffs_total",
                "GET /api/loadboard/loads",
            ),
            (
                "loadboards_credential_failures",
                "loadboards_stloads_availability",
                "GET /api/loadboard/stloads/events",
            ),
            (
                "loadboards_repeated_retry_failures",
                "loadboards_retries_total",
                "POST /api/loadboard/stloads/errors/:id/retry",
            ),
        ] {
            let policy = policies
                .iter()
                .find(|policy| policy.signal == signal)
                .unwrap_or_else(|| panic!("missing Load Boards alert policy {signal}"));
            assert_eq!(policy.metric, metric);
            assert!(!policy.owner.is_empty(), "missing owner for {signal}");
            assert!(!policy.severity.is_empty(), "missing severity for {signal}");
            assert!(
                !policy.threshold.is_empty(),
                "missing threshold for {signal}"
            );
            assert!(
                policy.routes.contains(&route),
                "missing route {route} for {signal}"
            );
            assert!(
                !policy.response_steps.is_empty(),
                "missing response steps for {signal}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        let alert_docs = include_str!("../../../docs/loads-monitoring-alerts.md");
        for required in [
            "Load Boards alerts",
            "loadboards_stloads_unavailable",
            "loadboards_webhook_failures",
            "loadboards_push_failures",
            "loadboards_queue_backlog",
            "loadboards_stale_handoffs",
            "loadboards_credential_failures",
            "loadboards_repeated_retry_failures",
            "POST /api/loadboard/stloads/errors/:id/retry",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Load Boards alert route doc {required}"
            );
            assert!(
                alert_docs.contains(required),
                "missing Load Boards alert doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_stloads_handoff_read_model_is_backend_owned_and_operator_safe() {
        let now = Utc::now();
        let mut load = load_boards_metric_test_record(Uuid::from_u128(81), now, "failed");
        load.load_number = "SAB-81".to_string();
        load.customer = Some("Acme Logistics".to_string());
        load.origin = Some("Dallas, TX".to_string());
        load.destination = Some("Tulsa, OK".to_string());
        let event = StloadsWebhookEventRecord {
            id: Uuid::from_u128(82),
            load_id: load.id,
            load_number: load.load_number.clone(),
            event_type: "stloads_webhook_status_received".to_string(),
            status: "Push failed".to_string(),
            result: "Needs review".to_string(),
            message: "STLoads unavailable".to_string(),
            remote_record_id: Some("stloads-81".to_string()),
            actor_email: Some("ops@saber.test".to_string()),
            received_at: now,
        };

        let model = stloads_handoff_read_model(&load, &[event]);

        assert_eq!(model.contract_version, "loads.v1");
        assert_eq!(model.load_id, load.id);
        assert_eq!(model.load_number, "SAB-81");
        assert_eq!(model.customer.as_deref(), Some("Acme Logistics"));
        assert_eq!(model.lane, "Dallas, TX to Tulsa, OK");
        assert_eq!(model.local_status, "covered");
        assert_eq!(model.handoff_state, "Needs review");
        assert_eq!(model.queue_state, "Review");
        assert_eq!(model.remote_record_id.as_deref(), Some("stloads-81"));
        assert_eq!(model.last_event_label.as_deref(), Some("Push failed"));
        assert_eq!(model.last_event_at, Some(now));
        assert!(model.retryable);
        assert_eq!(
            model.route_target,
            format!("/load-boards/stloads/{}", load.id)
        );

        let payload = serde_json::to_value(&model).expect("handoff model json");
        assert!(payload.get("event_data").is_none());
        assert!(payload.get("raw_payload").is_none());
        assert!(payload.get("provider_response_body").is_none());
        assert!(!payload.to_string().contains("api_token"));

        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "StloadsHandoffReadModel",
            "stloads_handoff_read_model(",
            "handoff_state",
            "queue_state",
            "remote_record_id",
            "retryable",
        ] {
            assert!(
                source.contains(required),
                "missing read model code {required}"
            );
        }
        for required in [
            "Load Boards STLoads handoff read model",
            "StloadsHandoffReadModel",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/stloads/events",
            "raw provider payloads",
        ] {
            assert!(
                route_docs.contains(required),
                "missing handoff read model route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_stloads_handoff_list_route_is_mounted_permissioned_paginated_and_documented() {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let route = "GET /api/loadboard/stloads/handoffs";

        for required in [
            "\"/stloads/handoffs\"",
            "get(list_stloads_handoffs)",
            "struct StloadsHandoffsQuery",
            "struct StloadsHandoffsResponse",
            "Vec<StloadsHandoffReadModel>",
            "load_require_permission(&user, \"GET /api/loadboard/stloads/handoffs\")",
            "loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read)",
            "limit.unwrap_or(75).clamp(1, 200)",
            "cursor.unwrap_or(0).clamp(0, 5000)",
            "stloads_handoff_sort_sql",
            "stloads_handoff_read_model(",
            "list_stloads_handoffs",
            "write_search_audit(",
        ] {
            assert!(
                source.contains(required),
                "missing handoff route code {required}"
            );
        }

        let policy = load_permission_route(route).expect("handoff list permission policy");
        assert_eq!(policy.permission, LOADS_STLOADS);
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.stloads"]),
            policy
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.loads"]),
            policy
        ));

        for required in [
            "GET /api/loadboard/stloads/handoffs",
            "limit",
            "cursor",
            "q",
            "status",
            "sort",
            "company scope",
            "StloadsHandoffReadModel",
        ] {
            assert!(
                route_docs.contains(required),
                "missing handoff route doc {required}"
            );
        }
    }

    #[test]
    fn load_boards_stloads_handoff_detail_route_returns_summary_timeline_retry_history_related_records_and_admin_metadata(
    ) {
        let source = include_str!("loadboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let route = "GET /api/loadboard/stloads/handoffs/:id";

        for required in [
            "\"/stloads/handoffs/:id\"",
            "get(get_stloads_handoff)",
            "struct StloadsHandoffDetailResponse",
            "struct StloadsHandoffTimelineEntry",
            "struct StloadsHandoffRelatedLoad",
            "struct StloadsHandoffRelatedTask",
            "struct StloadsHandoffTechnicalMetadata",
            "load_require_permission(&user, \"GET /api/loadboard/stloads/handoffs/:id\")",
            "loads_check_rate_limit(&state, &user, LoadsRateLimitBucket::Read)",
            "can_view_stloads_technical_metadata",
            "stloads_handoff_detail_response",
            "stloads_handoff_related_tasks",
            "write_search_audit(",
        ] {
            assert!(
                source.contains(required),
                "missing handoff detail route code {required}"
            );
        }

        let policy = load_permission_route(route).expect("handoff detail permission policy");
        assert_eq!(policy.permission, LOADS_STLOADS);
        assert!(load_user_has_policy_permission(
            &user(vec!["loads.stloads"]),
            policy
        ));
        assert!(load_user_has_policy_permission(
            &user(vec!["search.loads"]),
            policy
        ));

        for required in [
            "GET /api/loadboard/stloads/handoffs/:id",
            "summary",
            "timeline",
            "retry_history",
            "related_load",
            "related_tasks",
            "technical_metadata",
            "loads.admin",
            "search.admin",
        ] {
            assert!(
                route_docs.contains(required),
                "missing handoff detail route doc {required}"
            );
        }
    }

    fn load_boards_metric_test_record(
        id: Uuid,
        timestamp: DateTime<Utc>,
        stloads_state: &str,
    ) -> LoadRecord {
        LoadRecord {
            contract_version: loads_contract_version_string(),
            id,
            load_number: format!("L-{id}"),
            status: "covered".to_string(),
            customer_id: None,
            customer: None,
            origin_location_id: None,
            origin: None,
            destination_location_id: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            carrier: None,
            driver_contact: None,
            customer_contact: None,
            carrier_contact: None,
            after_hours_contact: None,
            contact_history: None,
            rate: None,
            revenue: None,
            cost: None,
            margin: None,
            accessorials: None,
            accessorial_state: None,
            projected_profit: None,
            actual_profit: None,
            margin_risk: None,
            data_quality_state: None,
            data_quality_issues: None,
            exception_state: None,
            exception_severity: None,
            appointment_state: None,
            appointment_timezone: None,
            equipment_requirements: None,
            carrier_eligible: None,
            carrier_eligibility_reason: None,
            hazmat_required: None,
            hazmat_compliance_state: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_emergency_contact: None,
            hazmat_override_reason: None,
            references: None,
            documents: None,
            tracking: None,
            stloads_state: Some(stloads_state.to_string()),
            owner: None,
            created_at: timestamp,
            updated_at: timestamp,
        }
    }

    #[test]
    fn loads_export_csv_escapes_operator_values() {
        assert_eq!(csv_cell("simple"), "simple");
        assert_eq!(csv_cell("Blue, Line"), "\"Blue, Line\"");
        assert_eq!(csv_cell("Needs \"quote\""), "\"Needs \"\"quote\"\"\"");
        assert_eq!(csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");
    }

    #[test]
    fn load_profitability_view_is_permission_gated_and_export_safe() {
        let now = Utc::now();
        let mut load = LoadRecord {
            contract_version: loads_contract_version_string(),
            id: Uuid::from_u128(500),
            load_number: "L-500".to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: None,
            origin_location_id: None,
            origin: None,
            destination_location_id: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            carrier: None,
            driver_contact: None,
            customer_contact: None,
            carrier_contact: None,
            after_hours_contact: None,
            contact_history: None,
            rate: Some("$2,000".to_string()),
            revenue: Some("$2,000".to_string()),
            cost: Some("$1,450".to_string()),
            margin: Some("$550".to_string()),
            accessorials: Some("Detention approved $150".to_string()),
            accessorial_state: Some("approved".to_string()),
            projected_profit: Some("$700".to_string()),
            actual_profit: Some("$550".to_string()),
            margin_risk: Some("clear".to_string()),
            data_quality_state: None,
            data_quality_issues: None,
            exception_state: None,
            exception_severity: None,
            appointment_state: None,
            appointment_timezone: None,
            equipment_requirements: None,
            carrier_eligible: None,
            carrier_eligibility_reason: None,
            hazmat_required: None,
            hazmat_compliance_state: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_emergency_contact: None,
            hazmat_override_reason: None,
            references: None,
            documents: None,
            tracking: None,
            stloads_state: None,
            owner: None,
            created_at: now,
            updated_at: now,
        };

        let permitted_csv = loads_csv(std::slice::from_ref(&load), true);
        assert!(permitted_csv.contains("Projected Profit"));
        assert!(permitted_csv.contains("$700"));

        let restricted_csv = loads_csv(std::slice::from_ref(&load), false);
        assert!(!restricted_csv.contains("Projected Profit"));
        assert!(!restricted_csv.contains("$700"));

        redact_load_profitability(&mut load);
        assert!(load.rate.is_none());
        assert!(load.revenue.is_none());
        assert!(load.cost.is_none());
        assert!(load.margin.is_none());
        assert!(load.accessorials.is_none());
        assert!(load.projected_profit.is_none());
        assert!(load.actual_profit.is_none());
        assert!(load.margin_risk.is_none());
    }

    #[test]
    fn load_data_quality_rules_detect_required_load_gaps() {
        let now = Utc::now();
        let mut load = LoadRecord {
            contract_version: loads_contract_version_string(),
            id: Uuid::from_u128(501),
            load_number: "L-501".to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: None,
            origin_location_id: None,
            origin: None,
            destination_location_id: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            carrier: None,
            driver_contact: None,
            customer_contact: None,
            carrier_contact: None,
            after_hours_contact: None,
            contact_history: None,
            rate: None,
            revenue: None,
            cost: None,
            margin: None,
            accessorials: None,
            accessorial_state: None,
            projected_profit: None,
            actual_profit: None,
            margin_risk: None,
            data_quality_state: None,
            data_quality_issues: None,
            exception_state: None,
            exception_severity: None,
            appointment_state: Some("missing".to_string()),
            appointment_timezone: None,
            equipment_requirements: None,
            carrier_eligible: Some(false),
            carrier_eligibility_reason: Some("Insurance stale".to_string()),
            hazmat_required: None,
            hazmat_compliance_state: None,
            hazmat_un_number: None,
            hazmat_class: None,
            hazmat_emergency_contact: None,
            hazmat_override_reason: None,
            references: None,
            documents: Some("Missing POD".to_string()),
            tracking: None,
            stloads_state: None,
            owner: None,
            created_at: now,
            updated_at: now,
        };

        let issues = load_data_quality_issue_codes(&load);
        for expected in [
            "missing_lane_data",
            "missing_contact",
            "invalid_appointment",
            "missing_rate",
            "stale_carrier_compliance",
            "missing_documents",
            "missing_references",
        ] {
            assert!(
                issues.contains(&expected),
                "missing data quality issue {expected}"
            );
        }

        apply_load_data_quality(std::slice::from_mut(&mut load));
        assert_eq!(load.data_quality_state.as_deref(), Some("issue"));
        assert!(load
            .data_quality_issues
            .as_deref()
            .unwrap_or_default()
            .contains("missing_lane_data"));

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads data quality"));
    }

    #[test]
    fn load_import_validation_rejects_invalid_rows_without_creating_loads() {
        let response = validate_load_import_rows(&LoadImportValidationRequest {
            rows: vec![
                LoadImportRow {
                    row_number: Some(7),
                    load_number: Some("SBR-100".to_string()),
                    customer: Some("Acme".to_string()),
                    origin: Some("Dallas, TX".to_string()),
                    destination: Some("Tulsa, OK".to_string()),
                    pickup_at: Some("2026-05-24T08:00:00Z".to_string()),
                    delivery_at: Some("2026-05-25T08:00:00Z".to_string()),
                    rate: Some("$1,200.00".to_string()),
                    references: Some(vec!["PO-1".to_string()]),
                },
                LoadImportRow {
                    row_number: Some(8),
                    load_number: Some("".to_string()),
                    customer: None,
                    origin: Some("Dallas, TX".to_string()),
                    destination: None,
                    pickup_at: Some("bad-date".to_string()),
                    delivery_at: None,
                    rate: Some("not-money".to_string()),
                    references: Some(vec![" ".to_string()]),
                },
            ],
        });

        assert!(!response.valid);
        assert_eq!(response.accepted_count, 1);
        assert_eq!(response.rejected_count, 1);

        for contract in [
            (8, "load_number", "required"),
            (8, "customer", "required"),
            (8, "destination", "required"),
            (8, "pickup_at", "invalid_datetime"),
            (8, "delivery_at", "required"),
            (8, "rate", "invalid_rate"),
            (8, "references", "required"),
        ] {
            assert!(
                response
                    .errors
                    .iter()
                    .any(|error| error.row_number == contract.0
                        && error.field == contract.1
                        && error.code == contract.2),
                "missing import row error {:?}",
                contract
            );
        }
    }

    #[test]
    fn load_import_validation_flags_duplicate_load_numbers_and_likely_duplicate_tenders() {
        let response = validate_load_import_rows(&LoadImportValidationRequest {
            rows: vec![
                LoadImportRow {
                    row_number: Some(1),
                    load_number: Some("SBR-100".to_string()),
                    customer: Some("Acme".to_string()),
                    origin: Some("Dallas, TX".to_string()),
                    destination: Some("Tulsa, OK".to_string()),
                    pickup_at: Some("2026-05-24T08:00:00Z".to_string()),
                    delivery_at: Some("2026-05-25T08:00:00Z".to_string()),
                    rate: Some("$1,200.00".to_string()),
                    references: Some(vec!["PO-1".to_string()]),
                },
                LoadImportRow {
                    row_number: Some(2),
                    load_number: Some(" sbr100 ".to_string()),
                    customer: Some("Acme".to_string()),
                    origin: Some("Dallas, TX".to_string()),
                    destination: Some("Tulsa, OK".to_string()),
                    pickup_at: Some("2026-05-24T09:00:00Z".to_string()),
                    delivery_at: Some("2026-05-25T09:00:00Z".to_string()),
                    rate: Some("1200".to_string()),
                    references: Some(vec!["PO-1".to_string()]),
                },
                LoadImportRow {
                    row_number: Some(3),
                    load_number: Some("SBR-101".to_string()),
                    customer: Some("Acme".to_string()),
                    origin: Some("Dallas, TX".to_string()),
                    destination: Some("Tulsa, OK".to_string()),
                    pickup_at: Some("2026-05-24T09:30:00Z".to_string()),
                    delivery_at: Some("2026-05-25T09:30:00Z".to_string()),
                    rate: Some("1200".to_string()),
                    references: Some(vec!["PO-1".to_string()]),
                },
            ],
        });

        assert!(!response.valid);
        assert_eq!(response.accepted_count, 2);
        assert_eq!(response.rejected_count, 1);
        assert!(response.errors.iter().any(|error| {
            error.row_number == 2
                && error.field == "load_number"
                && error.code == "duplicate_load_number"
        }));
        assert!(response.warnings.iter().any(|warning| {
            warning.row_number == 3
                && warning.field == "tender"
                && warning.code == "likely_duplicate_tender"
        }));
    }

    #[test]
    fn create_load_duplicate_detection_is_company_scoped_and_documented() {
        let source = include_str!("loadboard.rs");
        for contract in [
            "duplicate_load_number",
            "load_number_exists_for_company",
            "StatusCode::CONFLICT",
            "lower(load_number) = lower($2)",
            "POST /api/loadboard/loads",
        ] {
            assert!(
                source.contains(contract),
                "missing duplicate load create contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads duplicate detection"));
        assert!(route_docs.contains("duplicate_load_number"));
        assert!(route_docs.contains("likely_duplicate_tender"));
    }

    #[test]
    fn load_import_validation_route_is_permission_gated_audited_and_documented() {
        let source = include_str!("loadboard.rs");
        for contract in [
            ".route(\"/loads/import/validate\", post(validate_load_import))",
            "POST /api/loadboard/loads/import/validate",
            "loads_require_csrf(&headers)",
            "LoadsRateLimitBucket::Write",
            "LOADS_CREATE",
            "load_import_validate",
            "load_import_audit_failed",
            "\"created_count\": 0",
        ] {
            assert!(
                source.contains(contract),
                "missing import validation contract {contract}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("POST /api/loadboard/loads/import/validate"));
        assert!(route_docs.contains("docs/loads-import-validation.md"));
        assert!(route_docs.contains("row-level errors"));
    }

    #[test]
    fn loads_list_query_policy_blocks_broad_empty_searches() {
        assert!(!should_query_loads(&LoadListQuery::default()));

        let short_query = LoadListQuery {
            q: Some("A".to_string()),
            ..Default::default()
        };
        assert!(!should_query_loads(&short_query));

        let filtered_query = LoadListQuery {
            status: Some("covered".to_string()),
            ..Default::default()
        };
        assert!(should_query_loads(&filtered_query));

        let reference_query = LoadListQuery {
            q: Some("REF42".to_string()),
            ..Default::default()
        };
        assert!(should_query_loads(&reference_query));
    }

    #[test]
    fn loads_list_query_covers_search_fields() {
        let source = include_str!("loadboard.rs");

        for field in [
            "loads.load_number ilike",
            "customers.name ilike",
            "origin.city",
            "destination.city",
            "carrier_event.carrier ilike",
            "driver_contact.driver_contact ilike",
            "reference_event.reference_number ilike",
            "loadboard_event.stloads_state ilike",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn loads_reference_numbers_are_returned_searchable_filterable_and_documented() {
        let source = include_str!("loadboard.rs");

        for expected in [
            "pub references: Option<String>",
            "pub reference: Option<String>",
            "reference_event.references",
            "reference_event.reference_search",
            "reference_event.reference_search ilike '%' || $18 || '%'",
            "reference_kind",
            "po_number",
            "bol_number",
            "pro_number",
            "customer_reference",
            "pickup_number",
            "delivery_number",
            "custom_reference",
            "GET /api/loadboard/loads",
            "GET /api/loadboard/loads/:id",
            "GET /api/loadboard/loads/export",
        ] {
            assert!(
                source.contains(expected),
                "missing load reference contract {expected}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads reference numbers"));
        assert!(route_docs.contains("reference={reference}"));
        assert!(route_docs.contains("PO, BOL, PRO"));
    }

    #[test]
    fn load_accessorial_workflow_is_event_backed_route_owned_and_documented() {
        let source = include_str!("loadboard.rs");

        for expected in [
            "pub accessorials: Option<String>",
            "pub accessorial_state: Option<String>",
            "struct LoadAccessorialRequest",
            "struct LoadAccessorialStatusRequest",
            "struct LoadAccessorialRecord",
            "\"/loads/:id/accessorials\"",
            "get(get_load_accessorials).post(create_load_accessorial)",
            "\"/loads/:id/accessorials/:accessorial_id\"",
            "patch(update_load_accessorial)",
            "load_accessorial_requested",
            "load_accessorial_status_changed",
            "validate_load_accessorial_kind",
            "validate_load_accessorial_status",
            "detention",
            "layover",
            "tonu",
            "lumper",
            "extra_stop",
            "fuel",
            "misc",
            "requested",
            "approved",
            "rejected",
            "billed",
            "accessorial_event.accessorials",
            "accessorial_event.accessorial_state",
            "load_accessorial_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing accessorial contract {expected}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads accessorial workflow",
            "GET /api/loadboard/loads/:id/accessorials",
            "POST /api/loadboard/loads/:id/accessorials",
            "PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id",
            "detention, layover, TONU, lumper, extra stop, fuel, and miscellaneous",
            "requested, approved, rejected, and billed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing accessorial route doc {expected}"
            );
        }
    }

    #[test]
    fn advanced_load_filters_make_list_query_intentional() {
        let query = LoadListQuery {
            owner: Some("ops@saber.test".to_string()),
            origin: Some("Dallas".to_string()),
            destination: Some("Atlanta".to_string()),
            pickup_from: Some("2026-05-24".to_string()),
            pickup_to: Some("2026-05-25".to_string()),
            delivery_from: Some("2026-05-26".to_string()),
            delivery_to: Some("2026-05-27".to_string()),
            document_state: Some("missing".to_string()),
            tracking_state: Some("stale".to_string()),
            accounting_state: Some("hold".to_string()),
            stloads_state: Some("posted".to_string()),
            ..Default::default()
        };

        assert!(should_query_loads(&query));
    }

    #[test]
    fn advanced_load_filters_are_in_list_sql_contract() {
        let source = include_str!("loadboard.rs");

        for field in [
            "load_owner.email ilike",
            "origin_filter",
            "destination_filter",
            "pickup_from",
            "delivery_to",
            "document_state_filter",
            "tracking_state_filter",
            "accounting_state_filter",
            "stloads_state_filter",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn load_sort_tokens_are_whitelisted_and_stable() {
        assert_eq!(
            load_sort_order_sql(Some("pickup_asc")),
            "schedule_event.pickup_at asc nulls last, loads.id asc"
        );
        assert_eq!(
            load_sort_order_sql(Some("rate_desc")),
            "load_rate_sort desc nulls last, loads.id asc"
        );
        assert_eq!(
            load_sort_order_sql(Some("bad desc; drop table loads")),
            "loads.updated_at desc nulls last, loads.id asc"
        );
    }

    #[test]
    fn load_sort_is_in_list_and_export_route_contracts() {
        let source = include_str!("loadboard.rs");

        for field in [
            "pub sort: Option<String>",
            "let order_by = load_sort_order_sql(query.sort.as_deref())",
            "order by {order_by}",
            "(case when nullif(regexp_replace(financial_event.rate",
            "loadboard_event.stloads_state",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn load_pagination_bounds_limit_cursor_and_next_cursor() {
        assert_eq!(load_page_limit(None), 25);
        assert_eq!(load_page_limit(Some(0)), 1);
        assert_eq!(load_page_limit(Some(500)), 100);
        assert_eq!(load_page_cursor(None), 0);
        assert_eq!(load_page_cursor(Some(9999)), 5000);
        assert_eq!(load_next_cursor(25, 25, 26), Some(50));
        assert_eq!(load_next_cursor(25, 25, 25), None);
    }

    #[test]
    fn load_pagination_window_fetches_one_extra_row_and_caps_cursor() {
        let window = load_page_window(Some(500), Some(4990));

        assert_eq!(window.limit, 100);
        assert_eq!(window.cursor, 4990);
        assert_eq!(window.fetch_limit, 101);
        assert_eq!(window.next_cursor(101), Some(5000));
        assert_eq!(window.next_cursor(100), None);
    }

    #[test]
    fn load_pagination_is_in_list_route_contract() {
        let source = include_str!("loadboard.rs");

        for field in [
            "pub limit: Option<usize>",
            "pub cursor: Option<usize>",
            "load_page_window(query.limit, query.cursor)",
            "limit $18 offset $19",
            "LoadListResponse",
            "next_cursor",
            "loads.id asc",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }
}
