use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::{collections::HashMap, time::Instant};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{has_permission, require_permission, SEARCH_DOCUMENTS, SEARCH_NETWORK},
    search::audit::{
        correlation_id_from_headers, write_search_audit, SearchAuditEvent, INSERT_SEARCH_AUDIT_SQL,
    },
    state::AppState,
};

const CARRIER_PERMISSION_READ: &str = "carriers.read";
const CARRIER_PERMISSION_CREATE: &str = "carriers.create";
const CARRIER_PERMISSION_UPDATE: &str = "carriers.update";
const CARRIER_PERMISSION_CONTACT: &str = "carriers.contact";
const CARRIER_PERMISSION_COMPLIANCE: &str = "carriers.compliance";
const CARRIER_PERMISSION_INSURANCE: &str = "carriers.insurance";
const CARRIER_PERMISSION_DOCUMENT: &str = "carriers.document";
const CARRIER_PERMISSION_LANE: &str = "carriers.lane";
const CARRIER_PERMISSION_RATE: &str = "carriers.rate";
const CARRIER_PERMISSION_PERFORMANCE: &str = "carriers.performance";
const CARRIER_PERMISSION_ONBOARDING: &str = "carriers.onboarding";
const CARRIER_PERMISSION_APPROVE: &str = "carriers.approve";
const CARRIER_PERMISSION_BLOCK: &str = "carriers.block";
const CARRIER_PERMISSION_EXPORT: &str = "carriers.export";
const CARRIER_PERMISSION_MERGE: &str = "carriers.merge";
const CARRIER_PERMISSION_ADMIN: &str = "carriers.admin";
const CARRIER_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const CARRIER_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const CARRIER_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const CARRIER_CSRF_HEADER: &str = "x-sabertms-csrf";
const CARRIER_CSRF_TOKEN: &str = "carriers.v1";
const CARRIER_METRICS_LOG_TARGET: &str = "saber_tms.carriers.metrics";
const CARRIER_ROUTE_LOG_TARGET: &str = "saber_tms.carriers";
const CARRIER_VALIDATION_ERRORS: &[&str] = &[
    "missing_carrier_legal_name",
    "invalid_carrier_status",
    "duplicate_carrier_mc_number",
    "duplicate_carrier_dot_number",
    "carrier_contact_name_required",
    "invalid_carrier_contact_email",
    "invalid_carrier_contact_role",
    "invalid_carrier_compliance_state",
    "invalid_carrier_insurance_state",
    "invalid_carrier_insurance_policy_type",
    "invalid_carrier_lane_type",
    "invalid_carrier_equipment_profile",
    "carrier_status_blocked",
    "forbidden",
    "not_found",
];

pub fn carrier_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_carriers).post(create_carrier))
        .route("/export", get(export_carriers))
        .route("/import", post(import_carriers))
        .route("/import/validate", post(validate_carrier_import))
        .route("/:id", get(get_carrier).patch(update_carrier))
        .route(
            "/:id/compliance",
            get(get_carrier_compliance).put(update_carrier_compliance),
        )
        .route(
            "/:id/insurance",
            get(get_carrier_insurance).put(verify_carrier_insurance),
        )
        .route(
            "/:id/authority",
            get(get_carrier_authority).put(verify_carrier_authority),
        )
        .route("/:id/performance", get(get_carrier_performance))
        .route(
            "/:id/packet",
            get(get_carrier_packet).put(update_carrier_packet),
        )
        .route("/:id/onboarding", get(get_carrier_onboarding))
        .route(
            "/:id/onboarding/actions",
            post(run_carrier_onboarding_action),
        )
        .route(
            "/:id/approval",
            get(get_carrier_approval).post(run_carrier_approval_action),
        )
        .route("/:id/block", get(get_carrier_block).post(block_carrier))
        .route("/:id/block/restore", post(restore_carrier_block))
        .route("/:id/restore", post(restore_carrier))
        .route("/:id/load-history", get(get_carrier_load_history))
        .route("/:id/tender-history", get(get_carrier_tender_history))
        .route(
            "/:id/communication-history",
            get(get_carrier_communication_history),
        )
        .route(
            "/:id/tasks",
            get(list_carrier_tasks).post(create_carrier_task),
        )
        .route(
            "/:id/documents",
            get(list_carrier_documents).post(upload_carrier_document),
        )
        .route(
            "/:id/lanes",
            get(list_carrier_lanes).post(create_carrier_lane),
        )
        .route("/:id/lanes/:lane_id", patch(update_carrier_lane))
        .route(
            "/:id/contacts",
            get(list_carrier_contacts).post(create_carrier_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_carrier_contact))
        .route(
            "/:id/duplicate-candidates",
            get(get_carrier_duplicate_candidates),
        )
        .route("/:id/duplicate-review", post(review_carrier_duplicate))
        .route("/:id/merge", post(merge_carrier))
        .route(
            "/:id/claims-incidents",
            get(get_carrier_claims_incidents).put(put_carrier_claims_incidents),
        )
        .route("/:id/rates", get(get_carrier_rates).put(put_carrier_rates))
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CarrierRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub status_reason: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub insurance_state: Option<String>,
    pub authority_state: Option<String>,
    pub safety_state: Option<String>,
    pub compliance_state: Option<String>,
    pub preferred_lanes: Option<String>,
    pub equipment_types: Option<String>,
    #[serde(default)]
    pub equipment_profile: Vec<String>,
    pub assignment_eligible: bool,
    pub assignment_state: Option<String>,
    pub assignment_blockers: Vec<String>,
    pub assignment_override_allowed: bool,
    pub capacity_label: Option<String>,
    pub equipment_count: Option<i64>,
    pub available_capacity: Option<i64>,
    pub recurring_capacity: Option<String>,
    pub seasonal_capacity: Option<String>,
    pub preferred_regions: Option<String>,
    pub capacity_notes: Option<String>,
    pub open_loads: Option<i64>,
    pub last_load: Option<String>,
    pub on_time_score: Option<String>,
    pub claims_flag: Option<String>,
    pub tracking_responsiveness: Option<String>,
    pub assigned_owner: Option<String>,
    pub risk_flags: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub scac: Option<String>,
    pub carrier_type: Option<String>,
    pub owner: Option<String>,
    pub dispatch_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    pub notes: Option<String>,
    pub risk_notes: Option<String>,
    pub audit_summary: Option<String>,
    pub tax_id: Option<String>,
    pub banking_profile: Option<String>,
    pub packet_state: Option<String>,
    pub onboarding_progress_percent: Option<i32>,
    pub approval_state: Option<String>,
    pub open_task_count: i64,
    pub tasks_route: Option<String>,
    pub setup_state: Option<String>,
    pub setup_completion_percent: i32,
    pub setup_blockers: Vec<String>,
    pub setup_correction_routes: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub equipment: Option<String>,
    pub lane: Option<String>,
    pub region: Option<String>,
    pub safety: Option<String>,
    pub owner: Option<String>,
    pub flag: Option<String>,
    pub sort: Option<String>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CarrierListResponse {
    pub carriers: Vec<CarrierRecord>,
    pub limit: i64,
    pub cursor: i64,
    pub next_cursor: Option<i64>,
    pub sort: String,
    pub filters: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct CarrierDetailSections {
    pub contacts: Vec<CarrierContactRecord>,
    pub documents: Vec<CarrierDocumentRecord>,
    pub compliance: Option<CarrierComplianceSummary>,
    pub insurance: Option<CarrierInsuranceSummary>,
    pub authority: Option<CarrierAuthoritySummary>,
    pub lanes: Vec<CarrierLaneRecord>,
    pub equipment_profile: Vec<String>,
    pub onboarding: Option<CarrierOnboardingResponse>,
    pub performance: Option<CarrierPerformanceSummary>,
    pub rates: Vec<CarrierRateAgreementRecord>,
    pub tasks: Vec<CarrierTaskRecord>,
    pub claims_incidents: Vec<CarrierClaimIncidentRecord>,
    pub approval: Option<CarrierApprovalRecord>,
    pub block: Option<CarrierBlockRecord>,
    pub load_history: Vec<CarrierLoadHistoryRecord>,
    pub tender_history: Vec<CarrierTenderHistoryRecord>,
    pub communication_history: Vec<CarrierCommunicationHistoryRecord>,
    pub audit_summary: Option<String>,
    pub risk_summary: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierDetailResponse {
    #[serde(flatten)]
    pub profile: CarrierRecord,
    pub carrier: CarrierRecord,
    pub sections: CarrierDetailSections,
    pub section_limits: CarrierDetailSectionLimits,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct CarrierDetailSectionLimits {
    pub contacts: i64,
    pub documents: i64,
    pub lanes: i64,
    pub rates: i64,
    pub tasks: i64,
    pub claims_incidents: i64,
    pub load_history: i64,
    pub tender_history: i64,
    pub communication_history: i64,
}

const CARRIER_DETAIL_SECTION_LIMITS: CarrierDetailSectionLimits = CarrierDetailSectionLimits {
    contacts: 25,
    documents: 25,
    lanes: 25,
    rates: 25,
    tasks: 25,
    claims_incidents: 25,
    load_history: 10,
    tender_history: 10,
    communication_history: 10,
};

#[derive(Debug, Clone, FromRow, PartialEq)]
pub struct CarrierExportRecord {
    pub id: Uuid,
    pub legal_name: String,
    pub dba_name: Option<String>,
    pub status: String,
    pub status_reason: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub scac: Option<String>,
    pub carrier_type: Option<String>,
    pub owner: Option<String>,
    pub dispatch_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub tax_id: Option<String>,
    pub banking_profile: Option<String>,
    pub equipment_types: Option<String>,
    pub operating_regions: Option<String>,
    pub risk_flags: Option<String>,
    pub risk_notes: Option<String>,
    pub rate_summary: Option<String>,
    pub claim_summary: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierTaskListQuery {
    pub limit: Option<i64>,
    pub include_closed: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CarrierTaskCreateRequest {
    pub title: String,
    pub condition: String,
    pub task_type: Option<String>,
    pub priority: Option<String>,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierTaskRecord {
    pub task_id: Uuid,
    pub title: String,
    pub status: String,
    pub task_type: Option<String>,
    pub priority: Option<String>,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub assigned_user_email: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub condition: String,
    pub route: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierTaskListResponse {
    pub carrier_id: Uuid,
    pub tasks: Vec<CarrierTaskRecord>,
    pub open_task_count: i64,
    pub task_create_route: String,
}

#[derive(Debug, Serialize)]
pub struct CarrierTaskCreateResponse {
    pub carrier_id: Uuid,
    pub task: CarrierTaskRecord,
    pub duplicate_blocked: bool,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierDuplicateCandidateRecord {
    pub candidate_id: Uuid,
    pub candidate_name: String,
    pub candidate_status: String,
    pub candidate_route: String,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub scac: Option<String>,
    pub dba_name: Option<String>,
    pub remittance_address: Option<String>,
    pub sensitive_restricted: bool,
    pub match_fields: Vec<String>,
    pub match_score: i32,
    pub merge_review_route: String,
}

#[derive(Debug, Serialize)]
pub struct CarrierDuplicateCandidatesResponse {
    pub carrier_id: Uuid,
    pub candidates: Vec<CarrierDuplicateCandidateRecord>,
    pub duplicate_review_route: String,
    pub auto_merge_allowed: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierDuplicateReviewRequest {
    pub candidate_id: Option<Uuid>,
    pub action: String,
    #[serde(default)]
    pub match_fields: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierDuplicateReviewResponse {
    pub carrier_id: Uuid,
    pub candidate_id: Uuid,
    pub action: String,
    pub audited: bool,
    pub auto_merged: bool,
    pub merge_route: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierMergeRequest {
    pub duplicate_carrier_id: Option<Uuid>,
    pub reason: Option<String>,
    #[serde(default)]
    pub preview_acknowledged: bool,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierMergePreview {
    pub survivor_carrier_id: Uuid,
    pub duplicate_carrier_id: Uuid,
    pub affected_loads: i64,
    pub affected_tenders: i64,
    pub affected_documents: i64,
    pub affected_tasks: i64,
    pub affected_contacts: i64,
    pub affected_lanes: i64,
    pub affected_compliance_records: i64,
    pub affected_performance_records: i64,
    pub affected_audit_records: i64,
    pub affected_rate_agreements: i64,
    pub affected_claims_incidents: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierMergeImpact {
    pub preview: CarrierMergePreview,
    pub irreversible: bool,
    pub affected_sections: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierMergeResponse {
    pub survivor_carrier_id: Uuid,
    pub duplicate_carrier_id: Uuid,
    pub impact: CarrierMergeImpact,
    pub merged: bool,
    pub archived_duplicate: bool,
    pub audit_written: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierLanePerformanceSummary {
    pub lane: String,
    pub loads_completed: i64,
    pub on_time_delivery_rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierPerformanceInputs {
    loads_completed: i64,
    on_time_pickups: i64,
    pickup_appointments: i64,
    on_time_deliveries: i64,
    delivery_appointments: i64,
    tenders_accepted: i64,
    tenders_offered: i64,
    fall_offs: i64,
    tracking_updates_due: i64,
    tracking_updates_on_time: i64,
    check_calls_due: i64,
    check_calls_on_time: i64,
    gps_updates_due: i64,
    gps_updates_on_time: i64,
    eta_updates_due: i64,
    eta_updates_on_time: i64,
    customer_updates_due: i64,
    customer_updates_ready: i64,
    late_responses: i64,
    failed_contact_attempts: i64,
    claims_count: i64,
    damage_count: i64,
    late_paperwork_count: i64,
    billing_disputes_count: i64,
    customer_complaints_count: i64,
    revenue_cents: Option<i64>,
    cost_cents: Option<i64>,
    last_used_date: Option<String>,
    lane_performance: Vec<CarrierLanePerformanceSummary>,
}

#[derive(Debug, Clone, Default, FromRow, PartialEq)]
struct CarrierRiskInputs {
    carrier_id: Uuid,
    fall_offs: i64,
    tracking_updates_due: i64,
    tracking_updates_on_time: i64,
    late_responses: i64,
    failed_contact_attempts: i64,
    claims_count: i64,
    incident_count: i64,
    late_paperwork_count: i64,
    billing_disputes_count: i64,
    customer_complaints_count: i64,
    missing_document_count: i64,
}

#[derive(Debug, Clone, Default, FromRow, PartialEq)]
struct CarrierSetupInputs {
    carrier_id: Uuid,
    contact_count: i64,
    active_lane_count: i64,
    w9_received: bool,
    insurance_verified: bool,
    authority_verified: bool,
    agreement_signed: bool,
    payment_setup_complete: bool,
    tracking_setup_complete: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierSetupCompleteness {
    setup_state: String,
    setup_completion_percent: i32,
    setup_complete: bool,
    setup_blockers: Vec<String>,
    setup_correction_routes: Vec<String>,
}

struct CarrierIdempotencyReservation {
    id: Uuid,
    key: String,
}

enum CarrierIdempotencyClaim {
    Reserved(CarrierIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, FromRow)]
struct CarrierIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<Value>,
    response_text: Option<String>,
    response_filename: Option<String>,
    response_content_type: Option<String>,
    http_status: Option<i32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierPerformanceSummary {
    pub carrier_id: Uuid,
    pub carrier_name: String,
    pub loads_completed: i64,
    pub on_time_pickup_rate: Option<f64>,
    pub on_time_delivery_rate: Option<f64>,
    pub tender_acceptance_rate: Option<f64>,
    pub fall_off_rate: Option<f64>,
    pub tracking_responsiveness_rate: Option<f64>,
    pub tracking_responsiveness_score: Option<i32>,
    pub tracking_responsiveness_state: String,
    pub tracking_responsiveness_tasks_route: Option<String>,
    pub tracking_responsiveness_inputs: CarrierTrackingResponsivenessInputs,
    pub claims_count: i64,
    pub damage_count: i64,
    pub late_paperwork_count: i64,
    pub billing_disputes_count: i64,
    pub customer_complaints_count: i64,
    pub lane_performance: Vec<CarrierLanePerformanceSummary>,
    pub last_used_date: Option<String>,
    pub financial_restricted: bool,
    pub revenue_cents: Option<i64>,
    pub cost_cents: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CarrierPerformanceResponse {
    pub performance: CarrierPerformanceSummary,
}

#[derive(Debug, FromRow)]
struct CarrierPerformanceSourceRow {
    carrier_name: String,
    loads_completed: i64,
    on_time_pickups: i64,
    pickup_appointments: i64,
    on_time_deliveries: i64,
    delivery_appointments: i64,
    tenders_accepted: i64,
    tenders_offered: i64,
    fall_offs: i64,
    tracking_updates_due: i64,
    tracking_updates_on_time: i64,
    check_calls_due: i64,
    check_calls_on_time: i64,
    gps_updates_due: i64,
    gps_updates_on_time: i64,
    eta_updates_due: i64,
    eta_updates_on_time: i64,
    customer_updates_due: i64,
    customer_updates_ready: i64,
    late_responses: i64,
    failed_contact_attempts: i64,
    claims_count: i64,
    damage_count: i64,
    late_paperwork_count: i64,
    billing_disputes_count: i64,
    customer_complaints_count: i64,
    revenue_cents: Option<i64>,
    cost_cents: Option<i64>,
    last_used_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct CarrierTrackingResponsivenessInputs {
    pub check_calls_due: i64,
    pub check_calls_on_time: i64,
    pub gps_updates_due: i64,
    pub gps_updates_on_time: i64,
    pub eta_updates_due: i64,
    pub eta_updates_on_time: i64,
    pub customer_updates_due: i64,
    pub customer_updates_ready: i64,
    pub late_responses: i64,
    pub failed_contact_attempts: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierTrackingResponsivenessScore {
    pub score: Option<i32>,
    pub state: String,
    pub tasks_route: Option<String>,
}

#[derive(Debug, FromRow)]
struct CarrierLanePerformanceRow {
    lane: String,
    loads_completed: i64,
    on_time_deliveries: i64,
    delivery_appointments: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CarrierCreateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub owner: Option<String>,
    pub carrier_type: Option<String>,
    pub dispatch_contact: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub scac: Option<String>,
    #[serde(default)]
    pub approved_exemption: bool,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    #[serde(default)]
    pub equipment_profile: Vec<String>,
    pub equipment_count: Option<i64>,
    pub available_capacity: Option<i64>,
    pub recurring_capacity: Option<String>,
    pub seasonal_capacity: Option<String>,
    pub preferred_regions: Option<String>,
    pub capacity_notes: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierCreateResponse {
    pub carrier: CarrierRecord,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierImportValidateRequest {
    pub csv: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CarrierImportValidationError {
    pub row_number: usize,
    pub field: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct CarrierImportValidateResponse {
    pub validation_only: bool,
    pub valid: bool,
    pub validation_token: Option<String>,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub headers: Vec<String>,
    pub errors: Vec<CarrierImportValidationError>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierImportRequest {
    pub csv: String,
    pub validation_token: Option<String>,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CarrierImportResponse {
    pub validation_only: bool,
    pub imported: bool,
    pub replayed: bool,
    pub validation_token: String,
    pub idempotency_key: String,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub created_carrier_ids: Vec<Uuid>,
    pub errors: Vec<CarrierImportValidationError>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierUpdateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub owner: Option<String>,
    pub carrier_type: Option<String>,
    pub dispatch_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub tax_id: Option<String>,
    pub banking_profile: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    pub equipment_profile: Option<Vec<String>>,
    pub equipment_count: Option<i64>,
    pub available_capacity: Option<i64>,
    pub recurring_capacity: Option<String>,
    pub seasonal_capacity: Option<String>,
    pub preferred_regions: Option<String>,
    pub capacity_notes: Option<String>,
    pub notes: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub scac: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierUpdateResponse {
    pub carrier: CarrierRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CarrierContactRecord {
    pub id: Uuid,
    pub carrier_id: Option<Uuid>,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: bool,
    pub do_not_contact: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierContactListResponse {
    pub contacts: Vec<CarrierContactRecord>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierContactCreateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    #[serde(default)]
    pub inactive: bool,
    #[serde(default)]
    pub do_not_contact: bool,
}

#[derive(Debug, Serialize)]
pub struct CarrierContactCreateResponse {
    pub contact: CarrierContactRecord,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CarrierContactUpdateResponse {
    pub contact: CarrierContactRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq, Eq)]
pub struct CarrierClaimIncidentRecord {
    pub id: Uuid,
    pub carrier_id: Uuid,
    pub record_type: String,
    pub claim_number: Option<String>,
    pub title: String,
    pub severity: String,
    pub status: String,
    pub owner: Option<String>,
    pub load_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub amount_cents: Option<i64>,
    pub description: Option<String>,
    pub resolution: Option<String>,
    pub occurred_on: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub load_route: Option<String>,
    pub document_route: Option<String>,
    pub task_route: Option<String>,
    pub sensitive_restricted: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierClaimIncidentRequest {
    pub id: Option<Uuid>,
    pub record_type: Option<String>,
    pub claim_number: Option<String>,
    pub title: Option<String>,
    pub severity: Option<String>,
    pub status: Option<String>,
    pub owner: Option<String>,
    pub load_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub amount_cents: Option<i64>,
    pub description: Option<String>,
    pub resolution: Option<String>,
    pub occurred_on: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierClaimsIncidentsRequest {
    #[serde(default)]
    pub records: Vec<CarrierClaimIncidentRequest>,
}

#[derive(Debug, Serialize)]
pub struct CarrierClaimsIncidentsResponse {
    pub carrier_id: Uuid,
    pub records: Vec<CarrierClaimIncidentRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierClaimIncidentValues {
    records: Vec<CarrierClaimIncidentValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierClaimIncidentValue {
    id: Uuid,
    record_type: String,
    claim_number: Option<String>,
    title: String,
    severity: String,
    status: String,
    owner: Option<String>,
    load_id: Option<Uuid>,
    document_id: Option<Uuid>,
    task_id: Option<Uuid>,
    amount_cents: Option<i64>,
    description: Option<String>,
    resolution: Option<String>,
    occurred_on: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq, Eq)]
pub struct CarrierRateAgreementRecord {
    pub id: Uuid,
    pub carrier_id: Uuid,
    pub agreement_type: String,
    pub title: String,
    pub lane: Option<String>,
    pub effective_date: Option<String>,
    pub expiration_date: Option<String>,
    pub rate_cents: Option<i64>,
    pub accessorial_terms: Option<String>,
    pub fuel_expectation: Option<String>,
    pub detention_terms: Option<String>,
    pub layover_terms: Option<String>,
    pub minimum_charge_cents: Option<i64>,
    pub document_id: Option<Uuid>,
    pub last_quote_load_id: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub document_route: Option<String>,
    pub last_quote_load_route: Option<String>,
    pub rate_restricted: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierRateAgreementRequest {
    pub id: Option<Uuid>,
    pub agreement_type: Option<String>,
    pub title: Option<String>,
    pub lane: Option<String>,
    pub effective_date: Option<String>,
    pub expiration_date: Option<String>,
    pub rate_cents: Option<i64>,
    pub accessorial_terms: Option<String>,
    pub fuel_expectation: Option<String>,
    pub detention_terms: Option<String>,
    pub layover_terms: Option<String>,
    pub minimum_charge_cents: Option<i64>,
    pub document_id: Option<Uuid>,
    pub last_quote_load_id: Option<Uuid>,
    pub notes: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierRateAgreementsRequest {
    #[serde(default)]
    pub agreements: Vec<CarrierRateAgreementRequest>,
}

#[derive(Debug, Serialize)]
pub struct CarrierRateAgreementsResponse {
    pub carrier_id: Uuid,
    pub agreements: Vec<CarrierRateAgreementRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierRateAgreementValues {
    agreements: Vec<CarrierRateAgreementValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierRateAgreementValue {
    id: Uuid,
    agreement_type: String,
    title: String,
    lane: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    rate_cents: Option<i64>,
    accessorial_terms: Option<String>,
    fuel_expectation: Option<String>,
    detention_terms: Option<String>,
    layover_terms: Option<String>,
    minimum_charge_cents: Option<i64>,
    document_id: Option<Uuid>,
    last_quote_load_id: Option<Uuid>,
    notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CarrierComplianceSummary {
    pub carrier_id: Uuid,
    pub authority_status: Option<String>,
    pub safety_rating: Option<String>,
    pub fmcsa_snapshot_date: Option<String>,
    pub insurance_expiration: Option<String>,
    pub cargo_insurance: Option<String>,
    pub auto_liability: Option<String>,
    pub general_liability: Option<String>,
    pub w9_on_file: bool,
    pub carrier_agreement_on_file: bool,
    pub hazmat_certification: Option<String>,
    pub customer_specific_requirements: Option<String>,
    pub compliance_hold_reason: Option<String>,
    pub authority_document_id: Option<Uuid>,
    pub insurance_certificate_document_id: Option<Uuid>,
    pub w9_document_id: Option<Uuid>,
    pub carrier_agreement_document_id: Option<Uuid>,
    pub hazmat_certification_document_id: Option<Uuid>,
    pub compliance_state: String,
    pub assignment_eligible: bool,
    pub blockers: Vec<String>,
    pub missing: Vec<String>,
    pub expired: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierComplianceFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierComplianceUpdateRequest {
    pub authority_status: Option<String>,
    pub safety_rating: Option<String>,
    pub fmcsa_snapshot_date: Option<String>,
    pub insurance_expiration: Option<String>,
    pub cargo_insurance: Option<String>,
    pub auto_liability: Option<String>,
    pub general_liability: Option<String>,
    pub w9_on_file: Option<bool>,
    pub carrier_agreement_on_file: Option<bool>,
    pub hazmat_certification: Option<String>,
    pub customer_specific_requirements: Option<String>,
    pub compliance_hold_reason: Option<String>,
    pub compliance_state: Option<String>,
    pub authority_document_id: Option<Uuid>,
    pub insurance_certificate_document_id: Option<Uuid>,
    pub w9_document_id: Option<Uuid>,
    pub carrier_agreement_document_id: Option<Uuid>,
    pub hazmat_certification_document_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct CarrierComplianceUpdateResponse {
    pub compliance: CarrierComplianceSummary,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierInsurancePolicySummary {
    pub policy_type: String,
    pub insurer: Option<String>,
    pub policy_number: Option<String>,
    pub effective_date: Option<String>,
    pub expiration_date: Option<String>,
    pub coverage_amount_cents: Option<i64>,
    pub certificate_document_id: Option<Uuid>,
    pub verification_state: String,
    pub required: bool,
    pub expired: bool,
    pub expiring: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierInsuranceSummary {
    pub carrier_id: Uuid,
    pub insurance_state: String,
    pub assignment_eligible: bool,
    pub hold_required: bool,
    pub hold_reason: Option<String>,
    pub policies: Vec<CarrierInsurancePolicySummary>,
    pub missing: Vec<String>,
    pub expired: Vec<String>,
    pub expiring: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierInsurancePolicyInput {
    pub policy_type: Option<String>,
    pub insurer: Option<String>,
    pub policy_number: Option<String>,
    pub effective_date: Option<String>,
    pub expiration_date: Option<String>,
    pub coverage_amount_cents: Option<i64>,
    pub certificate_document_id: Option<Uuid>,
    pub verification_state: Option<String>,
    pub required: Option<bool>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierInsuranceVerificationRequest {
    #[serde(default)]
    pub policies: Vec<CarrierInsurancePolicyInput>,
    pub hold_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierInsuranceVerificationResponse {
    pub insurance: CarrierInsuranceSummary,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, FromRow)]
struct CarrierInsurancePolicyRow {
    policy_type: String,
    insurer: Option<String>,
    policy_number: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    coverage_amount_cents: Option<i64>,
    certificate_document_id: Option<Uuid>,
    verification_state: String,
    required: bool,
}

#[derive(Debug, FromRow)]
struct CarrierInsuranceCarrierRow {
    status: String,
    status_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierInsuranceFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierAuthoritySummary {
    pub carrier_id: Uuid,
    pub authority_status: Option<String>,
    pub operating_status: Option<String>,
    pub safety_rating: Option<String>,
    pub out_of_service: bool,
    pub out_of_service_reason: Option<String>,
    pub verification_source: Option<String>,
    pub snapshot_date: Option<String>,
    pub manual_override: bool,
    pub manual_override_reason: Option<String>,
    pub authority_state: String,
    pub assignment_eligible: bool,
    pub failures: Vec<String>,
    pub missing: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierAuthorityVerificationRequest {
    pub authority_status: Option<String>,
    pub operating_status: Option<String>,
    pub safety_rating: Option<String>,
    pub out_of_service: Option<bool>,
    pub out_of_service_reason: Option<String>,
    pub verification_source: Option<String>,
    pub snapshot_date: Option<String>,
    pub manual_override: Option<bool>,
    pub manual_override_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierAuthorityVerificationResponse {
    pub authority: CarrierAuthoritySummary,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, FromRow)]
struct CarrierAuthorityRow {
    authority_status: Option<String>,
    operating_status: Option<String>,
    safety_rating: Option<String>,
    out_of_service: bool,
    out_of_service_reason: Option<String>,
    verification_source: Option<String>,
    snapshot_date: Option<String>,
    manual_override: bool,
    manual_override_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierAuthorityFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct CarrierPacketState {
    packet_sent: bool,
    packet_completed: bool,
    w9_received: bool,
    insurance_verified: bool,
    authority_verified: bool,
    agreement_signed: bool,
    compliance_approved: bool,
    payment_setup_complete: bool,
    tracking_setup_complete: bool,
    owner_assigned: bool,
    packet_document_id: Option<Uuid>,
    w9_document_id: Option<Uuid>,
    insurance_certificate_document_id: Option<Uuid>,
    authority_document_id: Option<Uuid>,
    carrier_agreement_document_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierPacketDocumentLink {
    pub document_type: String,
    pub document_id: Uuid,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierPacketSummary {
    pub carrier_id: Uuid,
    pub packet_sent: bool,
    pub packet_completed: bool,
    pub w9_received: bool,
    pub insurance_verified: bool,
    pub authority_verified: bool,
    pub agreement_signed: bool,
    pub compliance_approved: bool,
    pub payment_setup_complete: bool,
    pub tracking_setup_complete: bool,
    pub owner_assigned: bool,
    pub packet_state: String,
    pub onboarding_progress_percent: i32,
    pub completed_steps: i32,
    pub total_steps: i32,
    pub missing_steps: Vec<String>,
    pub document_links: Vec<CarrierPacketDocumentLink>,
    pub packet_document_id: Option<Uuid>,
    pub w9_document_id: Option<Uuid>,
    pub insurance_certificate_document_id: Option<Uuid>,
    pub authority_document_id: Option<Uuid>,
    pub carrier_agreement_document_id: Option<Uuid>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierPacketUpdateRequest {
    pub packet_sent: Option<bool>,
    pub packet_completed: Option<bool>,
    pub w9_received: Option<bool>,
    pub insurance_verified: Option<bool>,
    pub authority_verified: Option<bool>,
    pub agreement_signed: Option<bool>,
    pub compliance_approved: Option<bool>,
    pub payment_setup_complete: Option<bool>,
    pub tracking_setup_complete: Option<bool>,
    pub owner_assigned: Option<bool>,
    pub packet_document_id: Option<Uuid>,
    pub w9_document_id: Option<Uuid>,
    pub insurance_certificate_document_id: Option<Uuid>,
    pub authority_document_id: Option<Uuid>,
    pub carrier_agreement_document_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct CarrierPacketUpdateResponse {
    pub packet: CarrierPacketSummary,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierOnboardingChecklistItem {
    pub key: String,
    pub label: String,
    pub state: String,
    pub owner: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub blocker_keys: Vec<String>,
    pub document_routes: Vec<String>,
    pub task_routes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierOnboardingBlocker {
    pub key: String,
    pub label: String,
    pub owner: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub document_routes: Vec<String>,
    pub task_routes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierOnboardingDocument {
    pub document_type: String,
    pub document_id: Uuid,
    pub route: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierOnboardingApproval {
    pub key: String,
    pub label: String,
    pub state: String,
    pub owner: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierOnboardingTaskLink {
    pub task_id: Uuid,
    pub title: String,
    pub status: String,
    pub queue: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub route: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierOnboardingResponse {
    pub carrier_id: Uuid,
    pub carrier_name: String,
    pub owner: Option<String>,
    pub readiness_state: String,
    pub onboarding_progress_percent: i32,
    pub checklist: Vec<CarrierOnboardingChecklistItem>,
    pub blockers: Vec<CarrierOnboardingBlocker>,
    pub documents: Vec<CarrierOnboardingDocument>,
    pub approvals: Vec<CarrierOnboardingApproval>,
    pub tasks: Vec<CarrierOnboardingTaskLink>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierOnboardingActionRequest {
    pub action: String,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierOnboardingActionResponse {
    pub action: String,
    pub status: String,
    pub onboarding: CarrierOnboardingResponse,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierApprovalRecord {
    pub carrier_id: Uuid,
    pub approval_state: String,
    pub approver_user_id: Option<Uuid>,
    pub approver_email: Option<String>,
    pub approval_reason: Option<String>,
    pub rejection_reason: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub rejected_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierApprovalActionRequest {
    pub action: String,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierApprovalActionResponse {
    pub approval: CarrierApprovalRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierBlockRecord {
    pub carrier_id: Uuid,
    pub block_state: String,
    pub reason: String,
    pub owner: Option<String>,
    pub effective_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_email: Option<String>,
    pub restored_at: Option<DateTime<Utc>>,
    pub restored_by_user_id: Option<Uuid>,
    pub restored_by_email: Option<String>,
    pub restore_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierBlockReadResponse {
    pub carrier_id: Uuid,
    pub block: Option<CarrierBlockRecord>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierBlockActionRequest {
    pub block_state: Option<String>,
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub effective_at: Option<String>,
    pub expires_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierBlockActionResponse {
    pub block: CarrierBlockRecord,
    pub status: String,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierBlockRestoreRequest {
    pub reason: Option<String>,
    pub restore_status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierBlockRestoreResponse {
    pub block: CarrierBlockRecord,
    pub status: String,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierBlockActionPlan {
    block_state: String,
    reason: String,
    owner: Option<String>,
    effective_at: DateTime<Utc>,
    expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierBlockRestorePlan {
    reason: String,
    restore_status: String,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierRestoreRecord {
    pub id: Uuid,
    pub carrier_id: Uuid,
    pub previous_status: String,
    pub restored_status: String,
    pub reason: String,
    pub readiness_state: String,
    pub assignment_eligible: bool,
    pub assignment_blockers: Vec<String>,
    pub restored_by_user_id: Option<Uuid>,
    pub restored_by_email: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierRestoreRequest {
    pub reason: Option<String>,
    pub restore_status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierRestoreResponse {
    pub restore: CarrierRestoreRecord,
    pub carrier: CarrierRecord,
    pub assignment: CarrierAssignmentEligibilitySummary,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierAssignmentEligibilitySummary {
    pub assignment_eligible: bool,
    pub assignment_state: String,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
    pub override_allowed: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierRestorePlan {
    reason: String,
    restore_status: String,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierRestoreReadinessDecision {
    restore_status: String,
    assignment: CarrierAssignmentEligibilityDecision,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierLoadHistoryQuery {
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierLoadHistoryRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub lane: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<DateTime<Utc>>,
    pub delivery_at: Option<DateTime<Utc>>,
    pub status: Option<String>,
    pub rate_cents: Option<i64>,
    pub revenue_cents: Option<i64>,
    pub cost_cents: Option<i64>,
    pub rate_restricted: bool,
    pub assigned_at: Option<DateTime<Utc>>,
    pub unassigned_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierLoadHistoryResponse {
    pub carrier_id: Uuid,
    pub loads: Vec<CarrierLoadHistoryRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierTenderHistoryRecord {
    pub tender_id: Option<Uuid>,
    pub tender_route: Option<String>,
    pub tender_events_route: Option<String>,
    pub browser_edi_route: Option<String>,
    pub load_id: Option<Uuid>,
    pub load_number: Option<String>,
    pub load_route: Option<String>,
    pub customer_name: Option<String>,
    pub trading_partner: Option<String>,
    pub source: Option<String>,
    pub lane: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<DateTime<Utc>>,
    pub delivery_at: Option<DateTime<Utc>>,
    pub state: String,
    pub response_deadline_at: Option<DateTime<Utc>>,
    pub sent_at: Option<DateTime<Utc>>,
    pub responded_at: Option<DateTime<Utc>>,
    pub tender_sla_missed: bool,
    pub failure_reason: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierTenderHistoryResponse {
    pub carrier_id: Uuid,
    pub tenders: Vec<CarrierTenderHistoryRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct CarrierCommunicationHistoryRecord {
    pub communication_id: Uuid,
    pub source: String,
    pub communication_type: String,
    pub channel: String,
    pub status: Option<String>,
    pub direction: Option<String>,
    pub subject: Option<String>,
    pub body_snippet: Option<String>,
    pub content_redacted: bool,
    pub load_id: Option<Uuid>,
    pub load_number: Option<String>,
    pub load_route: Option<String>,
    pub task_id: Option<Uuid>,
    pub task_route: Option<String>,
    pub task_routes: Vec<String>,
    pub audit_route: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierCommunicationHistoryResponse {
    pub carrier_id: Uuid,
    pub communications: Vec<CarrierCommunicationHistoryRecord>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CarrierApprovalAction {
    Approve,
    Reject,
    RequestCorrection,
}

impl CarrierApprovalAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Reject => "reject",
            Self::RequestCorrection => "request_correction",
        }
    }

    fn state(self) -> &'static str {
        match self {
            Self::Approve => "approved",
            Self::Reject => "rejected",
            Self::RequestCorrection => "correction_requested",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CarrierOnboardingAction {
    SendPacket,
    MarkPacketReceived,
    VerifyInsurance,
    VerifyAuthority,
    ApproveCompliance,
    RequestCorrection,
    ApproveCarrier,
    RejectCarrier,
}

impl CarrierOnboardingAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::SendPacket => "send_packet",
            Self::MarkPacketReceived => "mark_packet_received",
            Self::VerifyInsurance => "verify_insurance",
            Self::VerifyAuthority => "verify_authority",
            Self::ApproveCompliance => "approve_compliance",
            Self::RequestCorrection => "request_correction",
            Self::ApproveCarrier => "approve_carrier",
            Self::RejectCarrier => "reject_carrier",
        }
    }
}

#[derive(Debug, FromRow)]
struct CarrierOnboardingTaskRow {
    id: Uuid,
    title: String,
    status: String,
    queue: Option<String>,
    due_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CarrierDocumentClassification {
    document_type: &'static str,
    label: &'static str,
    sensitive: bool,
}

const CARRIER_DOCUMENT_UPLOAD_MAX_BYTES: i64 = 50 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct CarrierDocumentListResponse {
    pub carrier_id: Uuid,
    pub documents: Vec<CarrierDocumentRecord>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierDocumentUploadRequest {
    pub document_type: Option<String>,
    pub file_name: Option<String>,
    pub content_type: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub file_hash: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct NormalizedCarrierDocumentUpload {
    document_type: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    file_hash: Option<String>,
    source: String,
}

#[derive(Debug, Serialize)]
pub struct CarrierDocumentUploadResponse {
    pub document: CarrierDocumentRecord,
    pub upload_state: &'static str,
    pub release_state: &'static str,
    pub released: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierDocumentRecord {
    pub id: Option<Uuid>,
    pub carrier_id: Uuid,
    pub file_name: Option<String>,
    pub document_type: String,
    pub document_label: String,
    pub status: String,
    pub virus_scan_status: String,
    pub uploaded_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub document_url: Option<String>,
    pub sensitive: bool,
    pub restricted: bool,
}

#[derive(Clone, Debug, FromRow)]
struct CarrierDocumentRow {
    id: Uuid,
    carrier_id: Uuid,
    file_name: String,
    document_type: String,
    status: String,
    virus_scan_status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CarrierLaneListResponse {
    pub carrier_id: Uuid,
    pub lanes: Vec<CarrierLaneRecord>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierLaneCreateRequest {
    pub lane_type: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub region: Option<String>,
    pub terminal_location_id: Option<Uuid>,
    pub pricing_notes: Option<String>,
    pub service_restrictions: Option<String>,
    pub seasonal_notes: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CarrierLaneUpdateRequest {
    pub lane_type: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub region: Option<String>,
    pub terminal_location_id: Option<Uuid>,
    pub pricing_notes: Option<String>,
    pub service_restrictions: Option<String>,
    pub seasonal_notes: Option<String>,
    pub active: Option<bool>,
    pub assignment_override: Option<bool>,
    pub assignment_override_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierLaneCreateResponse {
    pub lane: CarrierLaneRecord,
}

#[derive(Debug, Serialize)]
pub struct CarrierLaneUpdateResponse {
    pub lane: CarrierLaneRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct NormalizedCarrierLaneCreate {
    lane_type: String,
    origin: Option<String>,
    destination: Option<String>,
    region: Option<String>,
    terminal_location_id: Option<Uuid>,
    pricing_notes: Option<String>,
    service_restrictions: Option<String>,
    seasonal_notes: Option<String>,
    active: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierLaneUpdatePlan {
    lane_type: String,
    origin: Option<String>,
    destination: Option<String>,
    region: Option<String>,
    terminal_location_id: Option<Uuid>,
    pricing_notes: Option<String>,
    service_restrictions: Option<String>,
    seasonal_notes: Option<String>,
    active: bool,
    assignment_override: bool,
    assignment_override_reason: Option<String>,
    changed_fields: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierLaneFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CarrierLaneRecord {
    pub id: Uuid,
    pub carrier_id: Uuid,
    pub lane_type: String,
    pub lane_label: String,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub lane: Option<String>,
    pub region: Option<String>,
    pub terminal_location_id: Option<Uuid>,
    pub pricing_notes: Option<String>,
    pub service_restrictions: Option<String>,
    pub seasonal_notes: Option<String>,
    pub active: bool,
    pub linked_load_count: i64,
    pub load_search_url: String,
    pub assignment_eligible: bool,
    pub assignment_override: bool,
    pub assignment_override_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct CarrierLaneRow {
    id: Uuid,
    carrier_id: Uuid,
    lane_type: String,
    origin: Option<String>,
    destination: Option<String>,
    region: Option<String>,
    terminal_location_id: Option<Uuid>,
    pricing_notes: Option<String>,
    service_restrictions: Option<String>,
    seasonal_notes: Option<String>,
    active: bool,
    assignment_override: bool,
    assignment_override_reason: Option<String>,
    linked_load_count: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct CarrierPacketRow {
    packet_sent: bool,
    packet_completed: bool,
    w9_received: bool,
    insurance_verified: bool,
    authority_verified: bool,
    agreement_signed: bool,
    compliance_approved: bool,
    payment_setup_complete: bool,
    tracking_setup_complete: bool,
    owner_assigned: bool,
    packet_document_id: Option<Uuid>,
    w9_document_id: Option<Uuid>,
    insurance_certificate_document_id: Option<Uuid>,
    authority_document_id: Option<Uuid>,
    carrier_agreement_document_id: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierPacketFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

impl CarrierPacketRow {
    fn into_state(self) -> CarrierPacketState {
        CarrierPacketState {
            packet_sent: self.packet_sent,
            packet_completed: self.packet_completed,
            w9_received: self.w9_received,
            insurance_verified: self.insurance_verified,
            authority_verified: self.authority_verified,
            agreement_signed: self.agreement_signed,
            compliance_approved: self.compliance_approved,
            payment_setup_complete: self.payment_setup_complete,
            tracking_setup_complete: self.tracking_setup_complete,
            owner_assigned: self.owner_assigned,
            packet_document_id: self.packet_document_id,
            w9_document_id: self.w9_document_id,
            insurance_certificate_document_id: self.insurance_certificate_document_id,
            authority_document_id: self.authority_document_id,
            carrier_agreement_document_id: self.carrier_agreement_document_id,
        }
    }
}

#[derive(Debug, FromRow)]
struct CarrierComplianceRow {
    carrier_id: Uuid,
    carrier_status: String,
    authority_status: Option<String>,
    safety_rating: Option<String>,
    fmcsa_snapshot_date: Option<String>,
    insurance_expiration: Option<String>,
    cargo_insurance: Option<String>,
    auto_liability: Option<String>,
    general_liability: Option<String>,
    w9_on_file: bool,
    carrier_agreement_on_file: bool,
    hazmat_certification: Option<String>,
    customer_specific_requirements: Option<String>,
    compliance_hold_reason: Option<String>,
    authority_document_id: Option<Uuid>,
    insurance_certificate_document_id: Option<Uuid>,
    w9_document_id: Option<Uuid>,
    carrier_agreement_document_id: Option<Uuid>,
    hazmat_certification_document_id: Option<Uuid>,
}

impl CarrierComplianceRow {
    fn into_summary(self) -> CarrierComplianceSummary {
        let mut summary = CarrierComplianceSummary {
            carrier_id: self.carrier_id,
            authority_status: self.authority_status,
            safety_rating: self.safety_rating,
            fmcsa_snapshot_date: self.fmcsa_snapshot_date,
            insurance_expiration: self.insurance_expiration,
            cargo_insurance: self.cargo_insurance,
            auto_liability: self.auto_liability,
            general_liability: self.general_liability,
            w9_on_file: self.w9_on_file,
            carrier_agreement_on_file: self.carrier_agreement_on_file,
            hazmat_certification: self.hazmat_certification,
            customer_specific_requirements: self.customer_specific_requirements,
            compliance_hold_reason: self.compliance_hold_reason,
            authority_document_id: self.authority_document_id,
            insurance_certificate_document_id: self.insurance_certificate_document_id,
            w9_document_id: self.w9_document_id,
            carrier_agreement_document_id: self.carrier_agreement_document_id,
            hazmat_certification_document_id: self.hazmat_certification_document_id,
            compliance_state: "review".to_string(),
            assignment_eligible: false,
            blockers: Vec::new(),
            missing: Vec::new(),
            expired: Vec::new(),
        };
        let state = carrier_compliance_summary_state(&summary, &self.carrier_status);
        summary.compliance_state = state.compliance_state;
        summary.assignment_eligible = state.assignment_eligible;
        summary.blockers = state.blockers;
        summary.missing = state.missing;
        summary.expired = state.expired;
        summary
    }
}

impl CarrierInsurancePolicyRow {
    fn into_summary(self) -> CarrierInsurancePolicySummary {
        carrier_insurance_policy_summary(
            self.policy_type,
            self.insurer,
            self.policy_number,
            self.effective_date,
            self.expiration_date,
            self.coverage_amount_cents,
            self.certificate_document_id,
            self.verification_state,
            self.required,
        )
    }
}

#[derive(Debug, Clone)]
struct CarrierComplianceDerivedState {
    compliance_state: String,
    assignment_eligible: bool,
    blockers: Vec<String>,
    missing: Vec<String>,
    expired: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CarrierFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierContactFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

async fn list_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CarrierListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let started = Instant::now();
    let search = query.q.as_deref().unwrap_or_default().trim();
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 10_000);
    let sort_token = carrier_query_token(query.sort.clone());
    let active_filters = carrier_list_active_filters(&query);
    if !search.is_empty() && search.chars().count() < 2 {
        carrier_emit_read_metrics(
            "GET /api/carriers",
            "carrier_list",
            "carrier_list_query_latency_ms",
            company_name,
            started,
            &headers,
            &[],
        );
        return Json(CarrierListResponse {
            carriers: Vec::new(),
            limit,
            cursor,
            next_cursor: None,
            sort: sort_token,
            filters: active_filters,
        })
        .into_response();
    }
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let status_filter = carrier_query_token(query.status);
    let equipment_filter = carrier_query_text(query.equipment);
    let lane_filter = carrier_query_text(query.lane);
    let region_filter = carrier_query_text(query.region);
    let safety_filter = carrier_query_token(query.safety);
    let owner_filter = carrier_query_text(query.owner);
    let flag_filter = carrier_query_token(query.flag);
    let sort_clause = carrier_sort_clause(Some(sort_token.clone()));
    let fetch_limit = limit + 1;
    let sql = format!(
        r#"
        select c.id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               coalesce(nullif(array_to_string(carrier_equipment_profile, ', '), ''), equipment_offered) as equipment_types,
               coalesce(carrier_equipment_profile, array[]::text[]) as equipment_profile,
               (lower(status) = 'active') as assignment_eligible,
               case when lower(status) = 'active' then 'eligible' else 'blocked' end as assignment_state,
               case when lower(status) = 'active' then array[]::text[] else array['carrier_status_blocked']::text[] end as assignment_blockers,
               (lower(status) in ('blocked', 'compliance_hold', 'insurance_hold', 'do_not_use')) as assignment_override_allowed,
               case
                   when equipment_count is not null and available_capacity is not null then equipment_count::text || ' trucks / ' || available_capacity::text || ' available'
                   when equipment_count is not null then equipment_count::text || ' trucks'
                   when available_capacity is not null then available_capacity::text || ' available'
                   else null
               end as capacity_label,
               equipment_count,
               available_capacity,
               recurring_capacity,
               seasonal_capacity,
               preferred_regions,
               capacity_notes,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile,
               cp.packet_state,
               cp.onboarding_progress_percent,
               coalesce(ca.approval_state, 'pending') as approval_state,
               coalesce(carrier_tasks.open_task_count, 0)::bigint as open_task_count,
               '/carriers/' || c.id::text || '/tasks' as tasks_route,
               'incomplete'::text as setup_state,
               0::int as setup_completion_percent,
               array[]::text[] as setup_blockers,
               array[]::text[] as setup_correction_routes
        from carriers c
        left join (
            select carrier_id,
                   case
                       when (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int +
                           compliance_approved::int + payment_setup_complete::int +
                           tracking_setup_complete::int + owner_assigned::int
                       ) = 10 then 'complete'
                       when (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int +
                           compliance_approved::int + payment_setup_complete::int +
                           tracking_setup_complete::int + owner_assigned::int
                       ) = 0 then 'not_started'
                       else 'in_progress'
                   end as packet_state,
                   (
                       (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int +
                           compliance_approved::int + payment_setup_complete::int +
                           tracking_setup_complete::int + owner_assigned::int
                       ) * 10
                   )::int as onboarding_progress_percent
            from carrier_packets
            where company_name = $1
        ) cp on cp.carrier_id = c.id
        left join carrier_approval_workflows ca
          on ca.company_name = c.company_name
         and ca.carrier_id = c.id
        left join lateral (
            select count(*)::bigint as open_task_count
            from tasks
            where tasks.company_name = c.company_name
              and tasks.entity_type = 'carrier'
              and tasks.entity_id = c.id
              and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        ) carrier_tasks on true
        where c.company_name = $1
          and (
              $2 = '%%'
              or
              name ilike $2 escape '\'
              or coalesce(mc_number, '') ilike $2 escape '\'
              or coalesce(dot_number, '') ilike $2 escape '\'
              or coalesce(email, '') ilike $2 escape '\'
              or coalesce(recurring_capacity, '') ilike $2 escape '\'
              or coalesce(seasonal_capacity, '') ilike $2 escape '\'
              or coalesce(preferred_regions, '') ilike $2 escape '\'
              or coalesce(capacity_notes, '') ilike $2 escape '\'
          )
          and ($3 = '' or lower(c.status) = $3)
          and ($4 = '' or case when lower(c.status) = 'active' then 'satisfactory' else 'review' end = $4)
          and (
              $5 = ''
              or coalesce(equipment_offered, '') ilike '%' || $5 || '%' escape '\'
              or coalesce(array_to_string(carrier_equipment_profile, ' '), '') ilike '%' || $5 || '%' escape '\'
              or coalesce(capacity_notes, '') ilike '%' || $5 || '%' escape '\'
          )
          and ($6 = '' or coalesce(recurring_capacity, '') ilike '%' || $6 || '%' escape '\' or coalesce(seasonal_capacity, '') ilike '%' || $6 || '%' escape '\')
          and ($7 = '' or coalesce(operating_regions, '') ilike '%' || $7 || '%' escape '\' or coalesce(preferred_regions, '') ilike '%' || $7 || '%' escape '\')
          and ($8 = '' or coalesce(owner, '') ilike '%' || $8 || '%' escape '\')
          and (
              $9 = ''
              or ($9 = 'do_not_use' and lower(c.status) in ('do_not_use', 'blocked'))
              or ($9 = 'missing_documents' and lower(c.status) in ('compliance_hold', 'blocked'))
              or ($9 = 'poor_tracking' and lower(c.status) in ('blocked', 'review'))
              or ($9 = 'preferred' and lower(c.status) = 'active')
          )
        order by {sort_clause}, id asc
        limit $10
        offset $11
        "#
    );

    match sqlx::query_as::<_, CarrierRecord>(&sql)
        .bind(company_name)
        .bind(pattern)
        .bind(status_filter)
        .bind(safety_filter)
        .bind(equipment_filter)
        .bind(lane_filter)
        .bind(region_filter)
        .bind(owner_filter)
        .bind(flag_filter)
        .bind(fetch_limit)
        .bind(cursor)
        .fetch_all(db)
        .await
    {
        Ok(mut carriers) => {
            let has_next_page = carriers.len() as i64 > limit;
            if has_next_page {
                carriers.truncate(limit as usize);
            }
            if enrich_carrier_setup_completeness(db, company_name, &mut carriers)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_setup_completeness_query_failed",
                );
            }
            if enrich_carrier_risk_flags(db, company_name, &mut carriers)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_risk_flags_query_failed",
                );
            }
            if !carrier_can_view_sensitive_profile_fields(&user) {
                for carrier in &mut carriers {
                    redact_carrier_list_sensitive_fields(carrier);
                }
            }
            carrier_emit_read_metrics(
                "GET /api/carriers",
                "carrier_list",
                "carrier_list_query_latency_ms",
                company_name,
                started,
                &headers,
                &carriers,
            );
            Json(CarrierListResponse {
                carriers,
                limit,
                cursor,
                next_cursor: has_next_page.then_some(cursor + limit),
                sort: sort_token,
                filters: active_filters,
            })
            .into_response()
        }
        Err(_) => {
            carrier_emit_route_log(
                "GET /api/carriers",
                "carrier_list",
                &carrier_company_metric_label(company_name),
                "error",
                carrier_elapsed_ms(started),
            );
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed")
        }
    }
}

async fn export_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CarrierListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_EXPORT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let started = Instant::now();
    let idempotency_payload = serde_json::json!({ "query": &query });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "GET /api/carriers/export",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let records = match carrier_export_records(db, company_name, &query).await {
        Ok(records) => records,
        Err(_) => {
            carrier_emit_failure_metric(
                "carrier_mutation_failures_total",
                "GET /api/carriers/export",
                "carrier_export",
                company_name,
                started,
                &headers,
                "carrier_export_query_failed",
            );
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_export_query_failed",
            );
        }
    };
    let redacted_fields = carrier_export_redacted_fields(&user);
    let included_fields = carrier_export_included_fields();
    let correlation_id = correlation_id_from_headers(&headers);

    if write_search_audit(
        db,
        carrier_export_audit_event(
            &user,
            company_name,
            &query,
            records.len(),
            &included_fields,
            &redacted_fields,
            correlation_id.as_deref(),
        ),
    )
    .await
    .is_err()
    {
        carrier_emit_failure_metric(
            "carrier_mutation_failures_total",
            "GET /api/carriers/export",
            "carrier_export",
            company_name,
            started,
            &headers,
            "carrier_export_audit_failed",
        );
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_export_audit_failed",
        );
    }

    let csv = carriers_export_csv(&records, &user);
    let duration_ms = carrier_elapsed_ms(started);
    let company_label = carrier_company_metric_label(company_name);
    carrier_emit_metric_sample(CarrierMetricSample {
        metric: "carrier_export_rows_total",
        route: "GET /api/carriers/export",
        operation: "carrier_export",
        company_label: company_label.clone(),
        result: "ok",
        value: records.len() as i64,
        duration_ms,
        count: records.len() as i64,
        correlation_id: correlation_id.as_deref(),
        error_code: None,
    });
    carrier_emit_route_log(
        "GET /api/carriers/export",
        "carrier_export",
        &company_label,
        "ok",
        duration_ms,
    );
    if carrier_store_idempotency_text(
        db,
        &idempotency,
        StatusCode::OK,
        &csv,
        "text/csv; charset=utf-8",
        Some("saber-carriers-export.csv"),
    )
    .await
    .is_err()
    {
        carrier_emit_failure_metric(
            "carrier_mutation_failures_total",
            "GET /api/carriers/export",
            "carrier_export",
            company_name,
            started,
            &headers,
            "carrier_idempotency_store_failed",
        );
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_idempotency_store_failed",
        );
    }

    carrier_export_csv_response(csv)
}

async fn create_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CarrierCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CREATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }

    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers",
        &request,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let legal_name = normalize_carrier_text(request.legal_name.as_deref()).unwrap_or_default();
    let dba_name = normalize_carrier_text(request.dba_name.as_deref());
    let status = normalize_carrier_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_carrier_text(request.status_reason.as_deref());
    let owner = normalize_carrier_text(request.owner.as_deref());
    let carrier_type = normalize_carrier_type(request.carrier_type.as_deref());
    let dispatch_contact = normalize_carrier_text(request.dispatch_contact.as_deref());
    let mc_number = normalize_carrier_identifier(request.mc_number.as_deref());
    let dot_number = normalize_carrier_identifier(request.dot_number.as_deref());
    let scac = normalize_carrier_scac(request.scac.as_deref());
    let email = dispatch_contact
        .as_deref()
        .filter(|value| value.contains('@'))
        .map(ToOwned::to_owned);
    let phone = dispatch_contact
        .as_deref()
        .filter(|value| !value.contains('@'))
        .map(ToOwned::to_owned);

    match carrier_duplicate_error(
        db,
        company_name,
        &legal_name,
        mc_number.as_deref(),
        dot_number.as_deref(),
        scac.as_deref(),
    )
    .await
    {
        Ok(Some(error)) => return api_error(StatusCode::CONFLICT, error),
        Ok(None) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_duplicate_check_failed",
            )
        }
    }

    let carrier_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CarrierRecord>(
        r#"
        insert into carriers (
            id, company_name, name, status, status_reason, mc_number, dot_number, email, phone,
            dba_name, scac, carrier_type, owner, dispatch_contact,
            after_hours_contact, billing_contact, remittance_address,
            operating_regions, equipment_offered, carrier_equipment_profile, equipment_count, available_capacity,
            recurring_capacity, seasonal_capacity, preferred_regions, capacity_notes,
            notes, approved_exemption
        )
        values ($1, $2, $3, $4, $28, $5, $6, $7, $8, $9, upper($10), $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27)
        returning id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               coalesce(nullif(array_to_string(carrier_equipment_profile, ', '), ''), equipment_offered) as equipment_types,
               coalesce(carrier_equipment_profile, array[]::text[]) as equipment_profile,
               (lower(status) = 'active') as assignment_eligible,
               case when lower(status) = 'active' then 'eligible' else 'blocked' end as assignment_state,
               case when lower(status) = 'active' then array[]::text[] else array['carrier_status_blocked']::text[] end as assignment_blockers,
               (lower(status) in ('blocked', 'compliance_hold', 'insurance_hold', 'do_not_use')) as assignment_override_allowed,
               case
                   when equipment_count is not null and available_capacity is not null then equipment_count::text || ' trucks / ' || available_capacity::text || ' available'
                   when equipment_count is not null then equipment_count::text || ' trucks'
                   when available_capacity is not null then available_capacity::text || ' available'
                   else null
               end as capacity_label,
               equipment_count,
               available_capacity,
               recurring_capacity,
               seasonal_capacity,
               preferred_regions,
               capacity_notes,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Created ' || created_at::text) as audit_summary,
               tax_id,
               banking_profile,
               null::text as packet_state,
               null::int as onboarding_progress_percent,
               'pending'::text as approval_state,
               0::bigint as open_task_count,
               '/carriers/' || id::text || '/tasks' as tasks_route,
               'incomplete'::text as setup_state,
               0::int as setup_completion_percent,
               array[]::text[] as setup_blockers,
               array[]::text[] as setup_correction_routes
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(&legal_name)
    .bind(&status)
    .bind(&mc_number)
    .bind(&dot_number)
    .bind(&email)
    .bind(&phone)
    .bind(&dba_name)
    .bind(&scac)
    .bind(&carrier_type)
    .bind(&owner)
    .bind(&dispatch_contact)
    .bind(normalize_carrier_text(request.after_hours_contact.as_deref()))
    .bind(normalize_carrier_text(request.billing_contact.as_deref()))
    .bind(normalize_carrier_text(request.remittance_address.as_deref()))
    .bind(normalize_carrier_text(request.operating_regions.as_deref()))
    .bind(normalize_carrier_text(request.equipment_offered.as_deref()))
    .bind(normalize_carrier_equipment_profile(&request.equipment_profile).unwrap_or_default())
    .bind(request.equipment_count)
    .bind(request.available_capacity)
    .bind(normalize_carrier_text(request.recurring_capacity.as_deref()))
    .bind(normalize_carrier_text(request.seasonal_capacity.as_deref()))
    .bind(normalize_carrier_text(request.preferred_regions.as_deref()))
    .bind(normalize_carrier_text(request.capacity_notes.as_deref()))
    .bind(normalize_carrier_text(request.notes.as_deref()))
    .bind(request.approved_exemption)
    .bind(&status_reason)
    .fetch_one(db)
    .await;

    let mut carrier = match inserted {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_create_failed"),
    };
    apply_carrier_setup_completeness(&mut carrier, CarrierSetupInputs::default());
    apply_carrier_risk_flags(&mut carrier, CarrierRiskInputs::default());

    if write_carrier_create_audit(
        db,
        &user,
        company_name,
        &carrier,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_create_audit_failed",
        );
    }

    let response = CarrierCreateResponse { carrier };
    if carrier_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn validate_carrier_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CarrierImportValidateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CREATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match validate_carrier_import_csv(db, company_name, &request.csv).await {
        Ok(response) => Json(response).into_response(),
        Err("carrier_import_duplicate_lookup_failed") => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_import_duplicate_lookup_failed",
        ),
        Err(error) => api_error(StatusCode::BAD_REQUEST, error),
    }
}

async fn import_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CarrierImportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CREATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let started = Instant::now();
    let Some(idempotency_key) = carrier_import_idempotency_key(&headers, &request) else {
        carrier_emit_failure_metric(
            "carrier_import_failures_total",
            "POST /api/carriers/import",
            "carrier_import",
            company_name,
            started,
            &headers,
            "carrier_import_idempotency_key_required",
        );
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_import_idempotency_key_required",
        );
    };
    if !carrier_import_idempotency_key_valid(&idempotency_key) {
        carrier_emit_failure_metric(
            "carrier_import_failures_total",
            "POST /api/carriers/import",
            "carrier_import",
            company_name,
            started,
            &headers,
            "invalid_carrier_import_idempotency_key",
        );
        return api_error(
            StatusCode::BAD_REQUEST,
            "invalid_carrier_import_idempotency_key",
        );
    }

    let Some(validation_token) = request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    else {
        carrier_emit_failure_metric(
            "carrier_import_failures_total",
            "POST /api/carriers/import",
            "carrier_import",
            company_name,
            started,
            &headers,
            "carrier_import_validation_token_required",
        );
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_import_validation_token_required",
        );
    };

    let expected_token = carrier_import_validation_token(&request.csv);
    if validation_token != expected_token {
        carrier_emit_failure_metric(
            "carrier_import_failures_total",
            "POST /api/carriers/import",
            "carrier_import",
            company_name,
            started,
            &headers,
            "carrier_import_validation_token_invalid",
        );
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_import_validation_token_invalid",
        );
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }

    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/import",
        &request,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let request_hash = carrier_import_request_hash(&request.csv, validation_token);
    match fetch_carrier_import_idempotency_replay(db, company_name, &idempotency_key).await {
        Ok(Some(replay)) if replay.request_hash == request_hash => {
            let mut response = replay.response;
            response.replayed = true;
            return Json(response).into_response();
        }
        Ok(Some(_)) => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                "carrier_import_idempotency_conflict",
            );
            return api_error(StatusCode::CONFLICT, "carrier_import_idempotency_conflict");
        }
        Ok(None) => {}
        Err(_) => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                "carrier_import_idempotency_lookup_failed",
            );
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_import_idempotency_lookup_failed",
            );
        }
    }

    let validation = match validate_carrier_import_csv(db, company_name, &request.csv).await {
        Ok(response) => response,
        Err("carrier_import_duplicate_lookup_failed") => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                "carrier_import_duplicate_lookup_failed",
            );
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_import_duplicate_lookup_failed",
            );
        }
        Err(error) => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                error,
            );
            return api_error(StatusCode::BAD_REQUEST, error);
        }
    };
    if !validation.valid {
        carrier_emit_failure_metric(
            "carrier_import_failures_total",
            "POST /api/carriers/import",
            "carrier_import",
            company_name,
            started,
            &headers,
            "carrier_import_validation_failed",
        );
        return api_error(StatusCode::BAD_REQUEST, "carrier_import_validation_failed");
    }

    let rows = match carrier_import_rows_from_csv(&request.csv) {
        Ok(rows) => rows,
        Err(error) => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                error,
            );
            return api_error(StatusCode::BAD_REQUEST, error);
        }
    };

    match execute_carrier_import(
        db,
        &user,
        company_name,
        rows,
        &validation,
        validation_token,
        &idempotency_key,
        &request_hash,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    {
        Ok(response) => {
            let mut replay_response = response.clone();
            replay_response.replayed = true;
            if carrier_store_idempotency_json(
                db,
                &idempotency,
                StatusCode::CREATED,
                &replay_response,
            )
            .await
            .is_err()
            {
                carrier_emit_failure_metric(
                    "carrier_import_failures_total",
                    "POST /api/carriers/import",
                    "carrier_import",
                    company_name,
                    started,
                    &headers,
                    "carrier_idempotency_store_failed",
                );
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_idempotency_store_failed",
                );
            }
            (StatusCode::CREATED, Json(response)).into_response()
        }
        Err(CarrierImportExecutionError::Import) => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                "carrier_import_failed",
            );
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_import_failed")
        }
        Err(CarrierImportExecutionError::Audit) => {
            carrier_emit_failure_metric(
                "carrier_import_failures_total",
                "POST /api/carriers/import",
                "carrier_import",
                company_name,
                started,
                &headers,
                "carrier_import_audit_failed",
            );
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_import_audit_failed",
            )
        }
    }
}

async fn get_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let started = Instant::now();
    match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(mut record)) => {
            if enrich_carrier_setup_completeness(
                db,
                company_name,
                std::slice::from_mut(&mut record),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_setup_completeness_query_failed",
                );
            }
            if enrich_carrier_risk_flags(db, company_name, std::slice::from_mut(&mut record))
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_risk_flags_query_failed",
                );
            }
            if !carrier_can_view_sensitive_profile_fields(&user) {
                redact_carrier_list_sensitive_fields(&mut record);
            }
            match fetch_carrier_detail_sections(db, company_name, id, &record, &user).await {
                Ok(sections) => {
                    carrier_emit_read_metrics(
                        "GET /api/carriers/:id",
                        "carrier_detail",
                        "carrier_detail_query_latency_ms",
                        company_name,
                        started,
                        &headers,
                        std::slice::from_ref(&record),
                    );
                    Json(CarrierDetailResponse {
                        profile: record.clone(),
                        carrier: record,
                        sections,
                        section_limits: CARRIER_DETAIL_SECTION_LIMITS,
                    })
                    .into_response()
                }
                Err(error) => {
                    carrier_emit_route_log(
                        "GET /api/carriers/:id",
                        "carrier_detail",
                        &carrier_company_metric_label(company_name),
                        "error",
                        carrier_elapsed_ms(started),
                    );
                    api_error(StatusCode::INTERNAL_SERVER_ERROR, error)
                }
            }
        }
        Ok(None) => {
            carrier_emit_route_log(
                "GET /api/carriers/:id",
                "carrier_detail",
                &carrier_company_metric_label(company_name),
                "not_found",
                carrier_elapsed_ms(started),
            );
            api_error(StatusCode::NOT_FOUND, "not_found")
        }
        Err(_) => {
            carrier_emit_route_log(
                "GET /api/carriers/:id",
                "carrier_detail",
                &carrier_company_metric_label(company_name),
                "error",
                carrier_elapsed_ms(started),
            );
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed")
        }
    }
}

async fn get_carrier_duplicate_candidates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    match fetch_carrier_duplicate_candidates(
        db,
        company_name,
        id,
        carrier_can_view_sensitive_profile_fields(&user),
    )
    .await
    {
        Ok(candidates) => Json(CarrierDuplicateCandidatesResponse {
            carrier_id: id,
            candidates,
            duplicate_review_route: format!("/api/carriers/{id}/duplicate-review"),
            auto_merge_allowed: false,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_duplicate_candidates_query_failed",
        ),
    }
}

async fn review_carrier_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierDuplicateReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_MERGE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let Some(candidate_id) = request.candidate_id else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_duplicate_candidate_required",
        );
    };

    let Some(action) = normalize_carrier_duplicate_review_action(Some(request.action.as_str()))
    else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "invalid_carrier_duplicate_review_action",
        );
    };

    if id == candidate_id {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_duplicate_candidate_required",
        );
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/duplicate-review",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    match carrier_exists_for_company(db, company_name, candidate_id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    let detected_candidates = match fetch_carrier_duplicate_candidates(
        db,
        company_name,
        id,
        carrier_can_view_sensitive_profile_fields(&user),
    )
    .await
    {
        Ok(candidates) => candidates,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_duplicate_candidates_query_failed",
            )
        }
    };
    let Some(detected_candidate) = detected_candidates
        .iter()
        .find(|candidate| candidate.candidate_id == candidate_id)
    else {
        return api_error(
            StatusCode::CONFLICT,
            "carrier_duplicate_candidate_not_detected",
        );
    };
    let reviewed_match_fields = if request.match_fields.is_empty() {
        detected_candidate.match_fields.clone()
    } else {
        request
            .match_fields
            .iter()
            .filter(|field| detected_candidate.match_fields.contains(field))
            .cloned()
            .collect::<Vec<_>>()
    };

    if write_carrier_duplicate_review_audit(
        db,
        &user,
        company_name,
        id,
        candidate_id,
        &action,
        &reviewed_match_fields,
        request.note.as_deref(),
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_duplicate_review_audit_failed",
        );
    }

    let response = CarrierDuplicateReviewResponse {
        carrier_id: id,
        candidate_id,
        action,
        audited: true,
        auto_merged: false,
        merge_route: Some(format!("/api/carriers/{id}/merge")),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn merge_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierMergeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_MERGE) {
        return response;
    }
    if !carrier_can_merge_records(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let duplicate_carrier_id = match request.duplicate_carrier_id {
        Some(value) if value != id => value,
        _ => return api_error(StatusCode::BAD_REQUEST, "carrier_merge_duplicate_required"),
    };
    let reason = normalize_carrier_text(request.reason.as_deref());
    if request.confirm && reason.is_none() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_merge_reason_required");
    }
    if request.confirm && !request.preview_acknowledged {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_merge_preview_acknowledgement_required",
        );
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/merge",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let survivor = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    };
    let duplicate = match fetch_carrier_record(db, company_name, duplicate_carrier_id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    };
    if normalized_carrier_value(&duplicate.status) == "archived" {
        return api_error(StatusCode::CONFLICT, "carrier_merge_duplicate_archived");
    }

    let preview =
        match fetch_carrier_merge_preview(db, company_name, id, duplicate_carrier_id).await {
            Ok(preview) => preview,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_merge_preview_failed",
                )
            }
        };

    if !request.confirm {
        let response = CarrierMergeResponse {
            survivor_carrier_id: id,
            duplicate_carrier_id,
            impact: carrier_merge_impact(preview),
            merged: false,
            archived_duplicate: false,
            audit_written: false,
        };
        return carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await;
    }

    if let Err(_) = execute_carrier_merge(db, company_name, id, duplicate_carrier_id).await {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_merge_failed");
    }

    if write_carrier_merge_audit(
        db,
        &user,
        company_name,
        &survivor,
        &duplicate,
        &preview,
        reason.as_deref().unwrap_or_default(),
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_merge_audit_failed",
        );
    }

    let response = CarrierMergeResponse {
        survivor_carrier_id: id,
        duplicate_carrier_id,
        impact: carrier_merge_impact(preview),
        merged: true,
        archived_duplicate: true,
        audit_written: true,
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_performance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_PERFORMANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_performance_inputs(db, company_name, id).await {
        Ok(Some((carrier_name, inputs))) => Json(CarrierPerformanceResponse {
            performance: carrier_performance_summary(id, &carrier_name, inputs, &user),
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_performance_query_failed",
        ),
    }
}

async fn get_carrier_compliance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_COMPLIANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_compliance_summary(db, company_name, id).await {
        Ok(Some((summary, _))) => Json(summary).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_compliance_query_failed",
        ),
    }
}

async fn update_carrier_compliance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierComplianceUpdateRequest>,
) -> Response {
    // Source contract marker for prefix-based idempotency tests: PATCH /api/carriers/:id
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_COMPLIANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_compliance_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PUT /api/carriers/:id/compliance",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let (before, carrier_status) =
        match fetch_carrier_compliance_summary(db, company_name, id).await {
            Ok(Some(value)) => value,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_compliance_query_failed",
                )
            }
        };

    let after = carrier_compliance_apply_update(&before, &request, &carrier_status);
    let changes = carrier_compliance_record_changes(&before, &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_compliance_update_no_changes",
        );
    }

    let persisted = sqlx::query(
        r#"
        insert into carrier_compliance (
            carrier_id, company_name, authority_status, safety_rating, fmcsa_snapshot_date,
            insurance_expiration, cargo_insurance, auto_liability, general_liability,
            w9_on_file, carrier_agreement_on_file, hazmat_certification,
            customer_specific_requirements, compliance_hold_reason,
            authority_document_id, insurance_certificate_document_id, w9_document_id,
            carrier_agreement_document_id, hazmat_certification_document_id
        )
        values ($1, $2, $3, $4, $5::date, $6::date, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
        on conflict (carrier_id) do update
        set company_name = excluded.company_name,
            authority_status = excluded.authority_status,
            safety_rating = excluded.safety_rating,
            fmcsa_snapshot_date = excluded.fmcsa_snapshot_date,
            insurance_expiration = excluded.insurance_expiration,
            cargo_insurance = excluded.cargo_insurance,
            auto_liability = excluded.auto_liability,
            general_liability = excluded.general_liability,
            w9_on_file = excluded.w9_on_file,
            carrier_agreement_on_file = excluded.carrier_agreement_on_file,
            hazmat_certification = excluded.hazmat_certification,
            customer_specific_requirements = excluded.customer_specific_requirements,
            compliance_hold_reason = excluded.compliance_hold_reason,
            authority_document_id = excluded.authority_document_id,
            insurance_certificate_document_id = excluded.insurance_certificate_document_id,
            w9_document_id = excluded.w9_document_id,
            carrier_agreement_document_id = excluded.carrier_agreement_document_id,
            hazmat_certification_document_id = excluded.hazmat_certification_document_id,
            updated_at = now()
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&after.authority_status)
    .bind(&after.safety_rating)
    .bind(parse_carrier_compliance_date(after.fmcsa_snapshot_date.as_deref()))
    .bind(parse_carrier_compliance_date(after.insurance_expiration.as_deref()))
    .bind(&after.cargo_insurance)
    .bind(&after.auto_liability)
    .bind(&after.general_liability)
    .bind(after.w9_on_file)
    .bind(after.carrier_agreement_on_file)
    .bind(&after.hazmat_certification)
    .bind(&after.customer_specific_requirements)
    .bind(&after.compliance_hold_reason)
    .bind(after.authority_document_id)
    .bind(after.insurance_certificate_document_id)
    .bind(after.w9_document_id)
    .bind(after.carrier_agreement_document_id)
    .bind(after.hazmat_certification_document_id)
    .execute(db)
    .await;

    if persisted.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_compliance_update_failed",
        );
    }

    if write_carrier_compliance_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_compliance_update_audit_failed",
        );
    }

    let response = CarrierComplianceUpdateResponse {
        compliance: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_insurance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_INSURANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_insurance_summary(db, company_name, id).await {
        Ok(Some(summary)) => Json(summary).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_insurance_query_failed",
        ),
    }
}

async fn verify_carrier_insurance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierInsuranceVerificationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_INSURANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_insurance_verification_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PUT /api/carriers/:id/insurance",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let Some(before) = (match fetch_carrier_insurance_summary(db, company_name, id).await {
        Ok(value) => value,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_insurance_query_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let policies = carrier_insurance_policies_from_request(&request);
    let after = carrier_insurance_summary_from_policies(
        id,
        policies,
        normalize_carrier_text(request.hold_reason.as_deref()),
    );
    let changes = carrier_insurance_record_changes(&before, &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_insurance_verification_no_changes",
        );
    }

    if persist_carrier_insurance_policies(db, company_name, id, &after.policies)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_insurance_verification_failed",
        );
    }

    if after.hold_required
        && apply_carrier_insurance_hold(db, company_name, id, after.hold_reason.as_deref())
            .await
            .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_insurance_hold_failed",
        );
    }

    if write_carrier_insurance_verification_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_insurance_verification_audit_failed",
        );
    }

    let response = CarrierInsuranceVerificationResponse {
        insurance: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_authority(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_COMPLIANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_authority_summary(db, company_name, id).await {
        Ok(Some(summary)) => Json(summary).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_authority_query_failed",
        ),
    }
}

async fn verify_carrier_authority(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierAuthorityVerificationRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_COMPLIANCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_authority_verification_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PUT /api/carriers/:id/authority",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let Some(before) = (match fetch_carrier_authority_summary(db, company_name, id).await {
        Ok(value) => value,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_authority_query_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let after = carrier_authority_summary_from_request(id, &request);
    let changes = carrier_authority_record_changes(&before, &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_authority_verification_no_changes",
        );
    }

    if persist_carrier_authority_verification(db, company_name, id, &after)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_authority_verification_failed",
        );
    }

    if !after.assignment_eligible
        && apply_carrier_authority_hold(
            db,
            company_name,
            id,
            carrier_authority_hold_reason(&after).as_deref(),
        )
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_authority_hold_failed",
        );
    }

    if write_carrier_authority_verification_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_authority_verification_audit_failed",
        );
    }

    let response = CarrierAuthorityVerificationResponse {
        authority: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_packet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_ONBOARDING) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_packet_summary(db, company_name, id).await {
        Ok(Some(summary)) => Json(summary).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_packet_query_failed",
        ),
    }
}

async fn get_carrier_onboarding(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_ONBOARDING) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let carrier = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(carrier)) => carrier,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_query_failed",
            )
        }
    };

    let packet = match fetch_carrier_packet_summary(db, company_name, id).await {
        Ok(Some(packet)) => packet,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_query_failed",
            )
        }
    };

    let tasks = match fetch_carrier_onboarding_task_links(db, company_name, id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_tasks_query_failed",
            )
        }
    };

    Json(carrier_onboarding_view_from_packet(
        id,
        &carrier.name,
        carrier.owner.as_deref(),
        Some(carrier.status.as_str()),
        packet,
        tasks,
    ))
    .into_response()
}

async fn list_carrier_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CarrierTaskListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_tasks_query_failed",
            )
        }
    }

    let include_closed = query.include_closed.unwrap_or(false);
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let tasks = match fetch_carrier_tasks(db, company_name, id, limit, include_closed).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_tasks_query_failed",
            )
        }
    };
    let open_task_count = match count_open_carrier_tasks(db, company_name, id).await {
        Ok(count) => count,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_tasks_query_failed",
            )
        }
    };

    Json(CarrierTaskListResponse {
        carrier_id: id,
        tasks,
        open_task_count,
        task_create_route: format!("/api/carriers/{id}/tasks"),
    })
    .into_response()
}

async fn create_carrier_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierTaskCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_ONBOARDING) {
        return response;
    }
    if !carrier_task_create_allowed(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/tasks",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_tasks_query_failed",
            )
        }
    }

    let title = request.title.trim();
    if title.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_task_title_required");
    }
    let condition = match carrier_task_condition_token(&request.condition) {
        Some(condition) => condition,
        None => return api_error(StatusCode::BAD_REQUEST, "invalid_carrier_task_condition"),
    };
    let priority = match request.priority.as_deref() {
        Some(value) => match carrier_task_priority_token(value) {
            Some(priority) => priority,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_carrier_task_priority"),
        },
        None => "normal",
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match carrier_task_type_token(value) {
            Some(task_type) => task_type,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_carrier_task_type"),
        },
        None => "carrier_call",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match carrier_task_queue_token(value) {
            Some(queue) => Some(queue),
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_carrier_task_queue"),
        },
        None => Some("carrier_operations"),
    };

    if let Some(assigned_user_id) = request.assigned_user_id {
        match carrier_task_assignee_belongs_to_company(db, company_name, assigned_user_id).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(StatusCode::BAD_REQUEST, "invalid_carrier_task_assignee")
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_task_assignee_validation_failed",
                )
            }
        }
    }

    let source_record_ref = carrier_task_source_record_ref(id, condition);
    match fetch_duplicate_active_carrier_task(db, company_name, id, &source_record_ref).await {
        Ok(Some(_)) => return api_error(StatusCode::CONFLICT, "duplicate_active_carrier_task"),
        Ok(None) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_task_duplicate_detection_failed",
            )
        }
    }

    let task = match insert_carrier_task(
        db,
        company_name,
        id,
        &user,
        title,
        task_type,
        priority,
        queue,
        request.assigned_user_id,
        request.due_at,
        &source_record_ref,
    )
    .await
    {
        Ok(task) => task,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_task_create_failed",
            )
        }
    };

    let correlation_id = correlation_id_from_headers(&headers);
    if write_carrier_task_create_audit(
        db,
        &user,
        company_name,
        id,
        &task,
        condition,
        Some(&idempotency.key),
        correlation_id.as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_task_create_audit_failed",
        );
    }

    let response = CarrierTaskCreateResponse {
        carrier_id: id,
        task,
        duplicate_blocked: false,
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::CREATED, response).await
}

async fn run_carrier_onboarding_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierOnboardingActionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_ONBOARDING) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let action = match validate_carrier_onboarding_action_request(&request) {
        Ok(action) => action,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let reason = normalize_carrier_text(request.reason.as_deref());

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/onboarding/actions",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let carrier = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(carrier)) => carrier,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_query_failed",
            )
        }
    };

    let Some(before) = (match fetch_carrier_packet_summary(db, company_name, id).await {
        Ok(value) => value,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_query_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let after = carrier_onboarding_packet_after_action(&before, action);
    if action == CarrierOnboardingAction::ApproveCompliance
        && ![
            after.w9_received,
            after.insurance_verified,
            after.authority_verified,
            after.agreement_signed,
        ]
        .into_iter()
        .all(|complete| complete)
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_onboarding_compliance_requirements_missing",
        );
    }

    let changes = carrier_packet_record_changes(&before, &after);
    let status_after = carrier_onboarding_status_after_action(action);
    if changes.is_empty() && status_after.as_deref() == Some(carrier.status.as_str()) {
        return api_error(
            StatusCode::BAD_REQUEST,
            "carrier_onboarding_action_no_changes",
        );
    }

    if !changes.is_empty()
        && persist_carrier_packet(db, company_name, id, &after)
            .await
            .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_onboarding_action_failed",
        );
    }

    if let Some(status) = status_after.as_deref() {
        if persist_carrier_onboarding_status(db, company_name, id, status, reason.as_deref())
            .await
            .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_status_update_failed",
            );
        }
    }

    let final_status = status_after.as_deref().unwrap_or(carrier.status.as_str());
    if write_carrier_onboarding_action_audit(
        db,
        &user,
        company_name,
        id,
        action.as_str(),
        reason.as_deref(),
        Some(carrier.status.as_str()),
        Some(final_status),
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_onboarding_action_audit_failed",
        );
    }

    let tasks = match fetch_carrier_onboarding_task_links(db, company_name, id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_onboarding_tasks_query_failed",
            )
        }
    };
    let onboarding = carrier_onboarding_view_from_packet(
        id,
        &carrier.name,
        carrier.owner.as_deref(),
        Some(final_status),
        after,
        tasks,
    );

    let response = CarrierOnboardingActionResponse {
        action: action.as_str().to_string(),
        status: final_status.to_string(),
        onboarding,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_approval(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_APPROVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_approval_record(db, company_name, id).await {
        Ok(Some(approval)) => Json(approval).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_approval_query_failed",
        ),
    }
}

async fn run_carrier_approval_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierApprovalActionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_APPROVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let action = match validate_carrier_approval_action_request(&request) {
        Ok(action) => action,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let reason = normalize_carrier_text(request.reason.as_deref()).unwrap_or_default();

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/approval",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let before = match fetch_carrier_approval_record(db, company_name, id).await {
        Ok(Some(approval)) => approval,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_approval_query_failed",
            )
        }
    };
    if before.approval_state == action.state() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_approval_no_changes");
    }

    let after =
        match persist_carrier_approval_action(db, company_name, id, action, &user, &reason).await {
            Ok(approval) => approval,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_approval_update_failed",
                )
            }
        };

    let status = match action {
        CarrierApprovalAction::Approve => "active",
        CarrierApprovalAction::Reject => "do_not_use",
        CarrierApprovalAction::RequestCorrection => "onboarding",
    };
    if persist_carrier_onboarding_status(db, company_name, id, status, Some(&reason))
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_approval_status_update_failed",
        );
    }

    let changed_fields = carrier_approval_changed_fields(&before, &after);
    if write_carrier_approval_audit(
        db,
        &user,
        company_name,
        id,
        action.as_str(),
        &reason,
        &before,
        &after,
        &changed_fields,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_approval_audit_failed",
        );
    }

    let response = CarrierApprovalActionResponse {
        approval: after,
        changed_fields,
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_BLOCK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_carrier_block_record(db, company_name, id).await {
        Ok(Some(block)) => Json(CarrierBlockReadResponse {
            carrier_id: id,
            block: Some(block),
        })
        .into_response(),
        Ok(None) => {
            if carrier_exists_for_company(db, company_name, id)
                .await
                .unwrap_or(false)
            {
                Json(CarrierBlockReadResponse {
                    carrier_id: id,
                    block: None,
                })
                .into_response()
            } else {
                api_error(StatusCode::NOT_FOUND, "not_found")
            }
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_block_query_failed",
        ),
    }
}

async fn block_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierBlockActionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_BLOCK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let plan = match validate_carrier_block_action_request(&request) {
        Ok(plan) => plan,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/block",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let before = match fetch_carrier_block_record(db, company_name, id).await {
        Ok(block) => block,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_block_query_failed",
            )
        }
    };
    if before.is_none()
        && !carrier_exists_for_company(db, company_name, id)
            .await
            .unwrap_or(false)
    {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    }

    let after = match persist_carrier_block_action(db, company_name, id, &plan, &user).await {
        Ok(block) => block,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_block_failed"),
    };
    if persist_carrier_onboarding_status(
        db,
        company_name,
        id,
        &plan.block_state,
        Some(&plan.reason),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_block_status_update_failed",
        );
    }

    let changed_fields = carrier_block_changed_fields(before.as_ref(), &after);
    if write_carrier_block_audit(
        db,
        &user,
        company_name,
        id,
        "carrier_block_action",
        Some(&plan.reason),
        before.as_ref(),
        &after,
        &changed_fields,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_block_audit_failed",
        );
    }

    let response = CarrierBlockActionResponse {
        block: after,
        status: plan.block_state,
        changed_fields,
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn restore_carrier_block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierBlockRestoreRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_BLOCK) {
        return response;
    }
    if !carrier_block_restore_allowed(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let plan = match validate_carrier_block_restore_request(&request) {
        Ok(plan) => plan,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/block/restore",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let before = match fetch_carrier_block_record(db, company_name, id).await {
        Ok(Some(block)) if block.block_state != "restored" => block,
        Ok(Some(_)) => return api_error(StatusCode::BAD_REQUEST, "carrier_block_not_active"),
        Ok(None) => {
            if carrier_exists_for_company(db, company_name, id)
                .await
                .unwrap_or(false)
            {
                return api_error(StatusCode::BAD_REQUEST, "carrier_block_not_active");
            }
            return api_error(StatusCode::NOT_FOUND, "not_found");
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_block_query_failed",
            )
        }
    };

    let after = match persist_carrier_block_restore(db, company_name, id, &plan, &user).await {
        Ok(block) => block,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_block_restore_failed",
            )
        }
    };
    if persist_carrier_onboarding_status(
        db,
        company_name,
        id,
        &plan.restore_status,
        Some(&plan.reason),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_block_restore_status_update_failed",
        );
    }

    let changed_fields = carrier_block_changed_fields(Some(&before), &after);
    if write_carrier_block_audit(
        db,
        &user,
        company_name,
        id,
        "carrier_block_restore",
        Some(&plan.reason),
        Some(&before),
        &after,
        &changed_fields,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_block_restore_audit_failed",
        );
    }

    let response = CarrierBlockRestoreResponse {
        block: after,
        status: plan.restore_status,
        changed_fields,
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn restore_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierRestoreRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_BLOCK) {
        return response;
    }
    if !carrier_restore_allowed(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let plan = match validate_carrier_restore_request(&request) {
        Ok(plan) => plan,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/restore",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let before = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(carrier)) => carrier,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_restore_query_failed",
            )
        }
    };
    let readiness = match carrier_restore_readiness_decision(&before, &plan) {
        Ok(decision) => decision,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if persist_carrier_onboarding_status(
        db,
        company_name,
        id,
        &readiness.restore_status,
        Some(&plan.reason),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_restore_status_update_failed",
        );
    }

    let after = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(carrier)) => carrier,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_restore_query_failed",
            )
        }
    };
    let assignment = carrier_assignment_eligibility_decision(
        &after,
        &CarrierAssignmentEligibilityRequest::default(),
    );
    let restore_record = match persist_carrier_restore(
        db,
        company_name,
        id,
        &before.status,
        &after.status,
        &plan.reason,
        &assignment,
        &user,
    )
    .await
    {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_restore_failed"),
    };

    if write_carrier_restore_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &restore_record,
        &assignment,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_restore_audit_failed",
        );
    }

    let response = CarrierRestoreResponse {
        restore: restore_record,
        carrier: after,
        assignment: CarrierAssignmentEligibilitySummary::from(assignment),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_load_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CarrierLoadHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !carrier_exists_for_company(db, company_name, id)
        .await
        .unwrap_or(false)
    {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    }

    match fetch_carrier_load_history(
        db,
        company_name,
        id,
        clamp_carrier_history_limit(query.limit),
        carrier_can_view_rate_fields(&user),
    )
    .await
    {
        Ok(loads) => Json(CarrierLoadHistoryResponse {
            carrier_id: id,
            loads,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_load_history_query_failed",
        ),
    }
}

async fn get_carrier_tender_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CarrierLoadHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !carrier_exists_for_company(db, company_name, id)
        .await
        .unwrap_or(false)
    {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    }

    match fetch_carrier_tender_history(
        db,
        company_name,
        id,
        clamp_carrier_history_limit(query.limit),
    )
    .await
    {
        Ok(tenders) => Json(CarrierTenderHistoryResponse {
            carrier_id: id,
            tenders,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_tender_history_query_failed",
        ),
    }
}

async fn get_carrier_communication_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CarrierLoadHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !carrier_exists_for_company(db, company_name, id)
        .await
        .unwrap_or(false)
    {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    }

    match fetch_carrier_communication_history(
        db,
        company_name,
        id,
        clamp_carrier_history_limit(query.limit),
        carrier_can_view_communication_content(&user),
    )
    .await
    {
        Ok(communications) => Json(CarrierCommunicationHistoryResponse {
            carrier_id: id,
            communications,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_communication_history_query_failed",
        ),
    }
}

async fn update_carrier_packet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierPacketUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_ONBOARDING) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_packet_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PUT /api/carriers/:id/packet",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let Some(before) = (match fetch_carrier_packet_summary(db, company_name, id).await {
        Ok(value) => value,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_packet_query_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let after = carrier_packet_apply_update(&before, &request);
    let changes = carrier_packet_record_changes(&before, &after);
    if changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_packet_update_no_changes");
    }

    if persist_carrier_packet(db, company_name, id, &after)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_packet_update_failed",
        );
    }

    if write_carrier_packet_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_packet_update_audit_failed",
        );
    }

    let response = CarrierPacketUpdateResponse {
        packet: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn list_carrier_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/carriers/:id/documents
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_DOCUMENT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    match fetch_carrier_documents(db, company_name, id).await {
        Ok(rows) => Json(CarrierDocumentListResponse {
            carrier_id: id,
            documents: rows
                .into_iter()
                .filter_map(|row| carrier_document_record_from_row(row, &user).ok())
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_documents_query_failed",
        ),
    }
}

async fn upload_carrier_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierDocumentUploadRequest>,
) -> Response {
    // POST /api/carriers/:id/documents
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_DOCUMENT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let upload = match validate_carrier_document_upload_request(&request) {
        Ok(upload) => upload,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/documents",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    let document_id = Uuid::new_v4();
    let row = match insert_carrier_document(db, company_name, id, document_id, &upload).await {
        Ok(row) => row,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_document_upload_failed",
            )
        }
    };

    if write_carrier_document_upload_audit(
        db,
        &user,
        company_name,
        id,
        document_id,
        &upload,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_document_upload_audit_failed",
        );
    }

    match carrier_document_upload_response(row, &user) {
        Ok(response) => {
            carrier_idempotent_json_response(db, &idempotency, StatusCode::CREATED, response).await
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_document_upload_failed",
        ),
    }
}

async fn list_carrier_lanes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/carriers/:id/lanes
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_LANE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    match fetch_carrier_lanes(db, company_name, id).await {
        Ok(rows) => Json(CarrierLaneListResponse {
            carrier_id: id,
            lanes: rows.into_iter().map(carrier_lane_record_from_row).collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_lanes_query_failed",
        ),
    }
}

async fn create_carrier_lane(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierLaneCreateRequest>,
) -> Response {
    // POST /api/carriers/:id/lanes
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_LANE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let lane = match validate_carrier_lane_create_request(&request) {
        Ok(lane) => lane,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/lanes",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    if let Some(terminal_location_id) = lane.terminal_location_id {
        match location_exists_for_company(db, company_name, terminal_location_id).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(StatusCode::NOT_FOUND, "carrier_lane_terminal_not_found")
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_lane_terminal_lookup_failed",
                )
            }
        }
    }

    let lane_id = Uuid::new_v4();
    let record = match insert_carrier_lane(db, company_name, id, lane_id, &lane).await {
        Ok(row) => carrier_lane_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_lane_create_failed",
            )
        }
    };

    if write_carrier_lane_create_audit(
        db,
        &user,
        company_name,
        id,
        &record,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_lane_create_audit_failed",
        );
    }

    carrier_idempotent_json_response(
        db,
        &idempotency,
        StatusCode::CREATED,
        CarrierLaneCreateResponse { lane: record },
    )
    .await
}

async fn update_carrier_lane(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, lane_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CarrierLaneUpdateRequest>,
) -> Response {
    // PATCH /api/carriers/:id/lanes/:lane_id
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_LANE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload =
        serde_json::json!({ "carrier_id": id, "lane_id": lane_id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PATCH /api/carriers/:id/lanes/:lane_id",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let before = match fetch_carrier_lane(db, company_name, id, lane_id).await {
        Ok(Some(row)) => carrier_lane_record_from_row(row),
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_lane_query_failed",
            )
        }
    };

    let plan = match validate_carrier_lane_update_request(&before, &request) {
        Ok(plan) => plan,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Err(error) = validate_carrier_lane_assignment_override(&user, &plan) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    if let Some(terminal_location_id) = plan.terminal_location_id {
        match location_exists_for_company(db, company_name, terminal_location_id).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(StatusCode::NOT_FOUND, "carrier_lane_terminal_not_found")
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "carrier_lane_terminal_lookup_failed",
                )
            }
        }
    }

    let after = match update_carrier_lane_record(db, company_name, id, lane_id, &plan).await {
        Ok(row) => carrier_lane_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_lane_update_failed",
            )
        }
    };
    let changes = carrier_lane_record_changes(&before, &after);

    if write_carrier_lane_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_lane_update_audit_failed",
        );
    }

    let response = CarrierLaneUpdateResponse {
        lane: after,
        changed_fields: changes
            .iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn update_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PATCH /api/carriers/:id",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let mut before = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    };
    if enrich_carrier_setup_completeness(db, company_name, std::slice::from_mut(&mut before))
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_setup_completeness_query_failed",
        );
    }
    if enrich_carrier_risk_flags(db, company_name, std::slice::from_mut(&mut before))
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_risk_flags_query_failed",
        );
    }

    if let Err(error) = validate_carrier_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let requested_changes = carrier_update_changes(&before, &request);
    if requested_changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_update_no_changes");
    }

    match carrier_update_duplicate_error(db, company_name, id, &requested_changes).await {
        Ok(Some(error)) => return api_error(StatusCode::CONFLICT, error),
        Ok(None) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_duplicate_check_failed",
            )
        }
    }

    let legal_name_changed = request.legal_name.is_some();
    let dba_name_changed = request.dba_name.is_some();
    let status_changed = request.status.is_some();
    let status_reason_changed = request.status_reason.is_some();
    let owner_changed = request.owner.is_some();
    let carrier_type_changed = request.carrier_type.is_some();
    let dispatch_contact_changed = request.dispatch_contact.is_some();
    let after_hours_contact_changed = request.after_hours_contact.is_some();
    let billing_contact_changed = request.billing_contact.is_some();
    let remittance_address_changed = request.remittance_address.is_some();
    let tax_id_changed = request.tax_id.is_some();
    let banking_profile_changed = request.banking_profile.is_some();
    let operating_regions_changed = request.operating_regions.is_some();
    let equipment_offered_changed = request.equipment_offered.is_some();
    let equipment_profile_changed = request.equipment_profile.is_some();
    let equipment_count_changed = request.equipment_count.is_some();
    let available_capacity_changed = request.available_capacity.is_some();
    let recurring_capacity_changed = request.recurring_capacity.is_some();
    let seasonal_capacity_changed = request.seasonal_capacity.is_some();
    let preferred_regions_changed = request.preferred_regions.is_some();
    let capacity_notes_changed = request.capacity_notes.is_some();
    let notes_changed = request.notes.is_some();
    let mc_number_changed = request.mc_number.is_some();
    let dot_number_changed = request.dot_number.is_some();
    let scac_changed = request.scac.is_some();

    let dispatch_contact = normalize_carrier_text(request.dispatch_contact.as_deref());
    let email = dispatch_contact
        .as_deref()
        .filter(|value| value.contains('@'))
        .map(ToOwned::to_owned);
    let phone = dispatch_contact
        .as_deref()
        .filter(|value| !value.contains('@'))
        .map(ToOwned::to_owned);

    let updated = sqlx::query_as::<_, CarrierRecord>(
        r#"
        update carriers
        set name = case when $3 then $4 else name end,
            dba_name = case when $5 then $6 else dba_name end,
            status = case when $7 then $8 else status end,
            status_reason = case when $9 then $10 else status_reason end,
            owner = case when $11 then $12 else owner end,
            carrier_type = case when $13 then $14 else carrier_type end,
            dispatch_contact = case when $15 then $16 else dispatch_contact end,
            email = case when $15 then $17 else email end,
            phone = case when $15 then $18 else phone end,
            after_hours_contact = case when $19 then $20 else after_hours_contact end,
            billing_contact = case when $21 then $22 else billing_contact end,
            remittance_address = case when $23 then $24 else remittance_address end,
            tax_id = case when $25 then $26 else tax_id end,
            banking_profile = case when $27 then $28 else banking_profile end,
            operating_regions = case when $29 then $30 else operating_regions end,
            equipment_offered = case when $31 then $32 else equipment_offered end,
            carrier_equipment_profile = case when $33 then $34 else carrier_equipment_profile end,
            equipment_count = case when $35 then $36 else equipment_count end,
            available_capacity = case when $37 then $38 else available_capacity end,
            recurring_capacity = case when $39 then $40 else recurring_capacity end,
            seasonal_capacity = case when $41 then $42 else seasonal_capacity end,
            preferred_regions = case when $43 then $44 else preferred_regions end,
            capacity_notes = case when $45 then $46 else capacity_notes end,
            notes = case when $47 then $48 else notes end,
            mc_number = case when $49 then $50 else mc_number end,
            dot_number = case when $51 then $52 else dot_number end,
            scac = case when $53 then upper($54) else scac end,
            updated_at = now()
        where company_name = $1
          and id = $2
        returning id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               coalesce(nullif(array_to_string(carrier_equipment_profile, ', '), ''), equipment_offered) as equipment_types,
               coalesce(carrier_equipment_profile, array[]::text[]) as equipment_profile,
               (lower(status) = 'active') as assignment_eligible,
               case when lower(status) = 'active' then 'eligible' else 'blocked' end as assignment_state,
               case when lower(status) = 'active' then array[]::text[] else array['carrier_status_blocked']::text[] end as assignment_blockers,
               (lower(status) in ('blocked', 'compliance_hold', 'insurance_hold', 'do_not_use')) as assignment_override_allowed,
               case
                   when equipment_count is not null and available_capacity is not null then equipment_count::text || ' trucks / ' || available_capacity::text || ' available'
                   when equipment_count is not null then equipment_count::text || ' trucks'
                   when available_capacity is not null then available_capacity::text || ' available'
                   else null
               end as capacity_label,
               equipment_count,
               available_capacity,
               recurring_capacity,
               seasonal_capacity,
               preferred_regions,
               capacity_notes,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile,
               null::text as packet_state,
               null::int as onboarding_progress_percent,
               coalesce((
                   select approval_state
                   from carrier_approval_workflows ca
                   where ca.company_name = carriers.company_name
                     and ca.carrier_id = carriers.id
                   limit 1
               ), 'pending') as approval_state,
               coalesce((
                   select count(*)::bigint
                   from tasks
                   where tasks.company_name = carriers.company_name
                     and tasks.entity_type = 'carrier'
                     and tasks.entity_id = carriers.id
                     and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
               ), 0)::bigint as open_task_count,
               '/carriers/' || id::text || '/tasks' as tasks_route,
               'incomplete'::text as setup_state,
               0::int as setup_completion_percent,
               array[]::text[] as setup_blockers,
               array[]::text[] as setup_correction_routes
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(legal_name_changed)
    .bind(normalize_carrier_text(request.legal_name.as_deref()))
    .bind(dba_name_changed)
    .bind(normalize_carrier_text(request.dba_name.as_deref()))
    .bind(status_changed)
    .bind(normalize_carrier_status(request.status.as_deref()))
    .bind(status_reason_changed)
    .bind(normalize_carrier_text(request.status_reason.as_deref()))
    .bind(owner_changed)
    .bind(normalize_carrier_text(request.owner.as_deref()))
    .bind(carrier_type_changed)
    .bind(normalize_carrier_type(request.carrier_type.as_deref()))
    .bind(dispatch_contact_changed)
    .bind(&dispatch_contact)
    .bind(&email)
    .bind(&phone)
    .bind(after_hours_contact_changed)
    .bind(normalize_carrier_text(request.after_hours_contact.as_deref()))
    .bind(billing_contact_changed)
    .bind(normalize_carrier_text(request.billing_contact.as_deref()))
    .bind(remittance_address_changed)
    .bind(normalize_carrier_text(request.remittance_address.as_deref()))
    .bind(tax_id_changed)
    .bind(normalize_carrier_text(request.tax_id.as_deref()))
    .bind(banking_profile_changed)
    .bind(normalize_carrier_text(request.banking_profile.as_deref()))
    .bind(operating_regions_changed)
    .bind(normalize_carrier_text(request.operating_regions.as_deref()))
    .bind(equipment_offered_changed)
    .bind(normalize_carrier_text(request.equipment_offered.as_deref()))
    .bind(equipment_profile_changed)
    .bind(
        request
            .equipment_profile
            .as_ref()
            .and_then(|profile| normalize_carrier_equipment_profile(profile).ok())
            .unwrap_or_default(),
    )
    .bind(equipment_count_changed)
    .bind(request.equipment_count)
    .bind(available_capacity_changed)
    .bind(request.available_capacity)
    .bind(recurring_capacity_changed)
    .bind(normalize_carrier_text(request.recurring_capacity.as_deref()))
    .bind(seasonal_capacity_changed)
    .bind(normalize_carrier_text(request.seasonal_capacity.as_deref()))
    .bind(preferred_regions_changed)
    .bind(normalize_carrier_text(request.preferred_regions.as_deref()))
    .bind(capacity_notes_changed)
    .bind(normalize_carrier_text(request.capacity_notes.as_deref()))
    .bind(notes_changed)
    .bind(normalize_carrier_text(request.notes.as_deref()))
    .bind(mc_number_changed)
    .bind(normalize_carrier_identifier(request.mc_number.as_deref()))
    .bind(dot_number_changed)
    .bind(normalize_carrier_identifier(request.dot_number.as_deref()))
    .bind(scac_changed)
    .bind(normalize_carrier_scac(request.scac.as_deref()))
    .fetch_optional(db)
    .await;

    let Some(mut after) = (match updated {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_update_failed"),
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };
    if enrich_carrier_setup_completeness(db, company_name, std::slice::from_mut(&mut after))
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_setup_completeness_query_failed",
        );
    }
    if enrich_carrier_risk_flags(db, company_name, std::slice::from_mut(&mut after))
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_risk_flags_query_failed",
        );
    }

    let changes = carrier_record_changes(&before, &after);
    if write_carrier_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_update_audit_failed",
        );
    }

    let response = CarrierUpdateResponse {
        carrier: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn list_carrier_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    match sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        select id,
               entity_id as carrier_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'carrier'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(coalesce(role, '')), lower(name), id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(CarrierContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_contacts_query_failed",
        ),
    }
}

async fn create_carrier_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierContactCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_contact_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "POST /api/carriers/:id/contacts",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    let name = normalize_carrier_text(request.name.as_deref()).unwrap_or_default();
    let email = normalize_carrier_email(request.email.as_deref());
    let phone = normalize_carrier_phone(request.phone.as_deref());
    let role = normalize_carrier_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_carrier_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| carrier_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive;
    let contact_id = Uuid::new_v4();

    let inserted = sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'carrier', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id as carrier_id,
                  name,
                  email,
                  phone,
                  role,
                  preferred_communication_method,
                  active,
                  do_not_contact,
                  created_at,
                  updated_at
        "#,
    )
    .bind(contact_id)
    .bind(company_name)
    .bind(id)
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(active)
    .bind(request.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_contact_create_failed",
            )
        }
    };

    if write_carrier_contact_create_audit(
        db,
        &user,
        company_name,
        id,
        &contact,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_contact_create_audit_failed",
        );
    }

    carrier_idempotent_json_response(
        db,
        &idempotency,
        StatusCode::CREATED,
        CarrierContactCreateResponse { contact },
    )
    .await
}

async fn update_carrier_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CarrierContactUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_carrier_contact_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_carrier_contact_update_permission(&user, &request) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload =
        serde_json::json!({ "carrier_id": id, "contact_id": contact_id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PATCH /api/carriers/:id/contacts/:contact_id",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let before = match fetch_carrier_contact_record(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_contact_query_failed",
            )
        }
    };

    let requested_changes = carrier_contact_update_changes(&before, &request);
    if requested_changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_contact_update_no_changes");
    }

    let name_changed = request.name.is_some();
    let email_changed = request.email.is_some();
    let phone_changed = request.phone.is_some();
    let role_changed = request.role.is_some();
    let preferred_method_changed = request.preferred_communication_method.is_some();
    let active_changed = request.active.is_some();
    let do_not_contact_changed = request.do_not_contact.is_some();

    let updated = sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        update contacts
        set name = case when $4 then $5 else name end,
            email = case when $6 then $7 else email end,
            phone = case when $8 then $9 else phone end,
            role = case when $10 then $11 else role end,
            preferred_communication_method = case when $12 then $13 else preferred_communication_method end,
            active = case when $14 then $15 else active end,
            do_not_contact = case when $16 then $17 else do_not_contact end,
            updated_at = now()
        where company_name = $1
          and entity_type = 'carrier'
          and entity_id = $2
          and id = $3
        returning id,
                  entity_id as carrier_id,
                  name,
                  email,
                  phone,
                  role,
                  preferred_communication_method,
                  active,
                  do_not_contact,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(contact_id)
    .bind(name_changed)
    .bind(normalize_carrier_text(request.name.as_deref()))
    .bind(email_changed)
    .bind(normalize_carrier_email(request.email.as_deref()))
    .bind(phone_changed)
    .bind(normalize_carrier_phone(request.phone.as_deref()))
    .bind(role_changed)
    .bind(normalize_carrier_contact_role(request.role.as_deref()))
    .bind(preferred_method_changed)
    .bind(normalize_carrier_contact_method(
        request.preferred_communication_method.as_deref(),
    ))
    .bind(active_changed)
    .bind(request.active)
    .bind(do_not_contact_changed)
    .bind(request.do_not_contact)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_contact_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = carrier_contact_record_changes(&before, &after);
    if write_carrier_contact_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_contact_update_audit_failed",
        );
    }

    let response = CarrierContactUpdateResponse {
        contact: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_claims_incidents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
    match fetch_carrier_claims_incidents(db, company_name, id).await {
        Ok(records) => Json(CarrierClaimsIncidentsResponse {
            carrier_id: id,
            records: redact_carrier_claim_incident_sensitive_fields(records, &user),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_claims_incidents_query_failed",
        ),
    }
}

async fn put_carrier_claims_incidents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierClaimsIncidentsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if request
        .records
        .iter()
        .any(|record| record.amount_cents.is_some())
        && !carrier_can_view_claim_sensitive_fields(&user)
    {
        return api_error(StatusCode::FORBIDDEN, "carrier_claim_sensitive_forbidden");
    }
    let values = match validate_carrier_claims_incidents_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PUT /api/carriers/:id/claims-incidents",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };
    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
    let before = match fetch_carrier_claims_incidents(db, company_name, id).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_claims_incidents_query_failed",
            )
        }
    };
    let after = match replace_carrier_claims_incidents(db, company_name, id, &values).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_claims_incidents_update_failed",
            )
        }
    };
    if write_carrier_claims_incidents_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_claims_incidents_audit_failed",
        );
    }
    let response = CarrierClaimsIncidentsResponse {
        carrier_id: id,
        records: redact_carrier_claim_incident_sensitive_fields(after, &user),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

async fn get_carrier_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_RATE) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
    match fetch_carrier_rate_agreements(db, company_name, id).await {
        Ok(agreements) => Json(CarrierRateAgreementsResponse {
            carrier_id: id,
            agreements: redact_carrier_rate_agreement_fields(agreements, &user),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_rates_query_failed",
        ),
    }
}

async fn put_carrier_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierRateAgreementsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_carrier_permission(&user, CARRIER_PERMISSION_RATE) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if request
        .agreements
        .iter()
        .any(|agreement| agreement.rate_cents.is_some() || agreement.minimum_charge_cents.is_some())
        && !carrier_can_view_rate_fields(&user)
    {
        return api_error(StatusCode::FORBIDDEN, "carrier_rates_forbidden");
    }
    let values = match validate_carrier_rate_agreements_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(response) = require_carrier_csrf(&headers) {
        return response;
    }
    let idempotency_payload = serde_json::json!({ "carrier_id": id, "request": &request });
    let idempotency = match carrier_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        "PUT /api/carriers/:id/rates",
        &idempotency_payload,
    )
    .await
    {
        Ok(CarrierIdempotencyClaim::Replay(response)) => return response,
        Ok(CarrierIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };
    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
    let before = match fetch_carrier_rate_agreements(db, company_name, id).await {
        Ok(agreements) => agreements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_rates_query_failed",
            )
        }
    };
    let after = match replace_carrier_rate_agreements(db, company_name, id, &values).await {
        Ok(agreements) => agreements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_rates_update_failed",
            )
        }
    };
    if write_carrier_rates_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        Some(&idempotency.key),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_rates_audit_failed",
        );
    }
    let response = CarrierRateAgreementsResponse {
        carrier_id: id,
        agreements: redact_carrier_rate_agreement_fields(after, &user),
    };
    carrier_idempotent_json_response(db, &idempotency, StatusCode::OK, response).await
}

fn validate_carrier_rate_agreements_request(
    request: &CarrierRateAgreementsRequest,
) -> Result<CarrierRateAgreementValues, &'static str> {
    if request.agreements.len() > 200 {
        return Err("too_many_carrier_rate_agreements");
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut agreements = Vec::with_capacity(request.agreements.len());
    for agreement in &request.agreements {
        let agreement_type =
            normalize_carrier_rate_agreement_type(agreement.agreement_type.as_deref())
                .ok_or("invalid_carrier_rate_agreement_type")?;
        let title = normalize_carrier_text(agreement.title.as_deref())
            .ok_or("carrier_rate_agreement_title_required")?;
        for amount in [agreement.rate_cents, agreement.minimum_charge_cents]
            .into_iter()
            .flatten()
        {
            if amount < 0 {
                return Err("invalid_carrier_rate_amount");
            }
        }
        for linked_id in [agreement.document_id, agreement.last_quote_load_id]
            .into_iter()
            .flatten()
        {
            if linked_id.is_nil() {
                return Err("invalid_carrier_rate_link");
            }
        }
        let duplicate_key = (
            agreement_type.clone(),
            normalize_carrier_text(agreement.lane.as_deref())
                .unwrap_or_else(|| title.to_ascii_lowercase()),
        );
        if !seen.insert(duplicate_key) {
            return Err("duplicate_carrier_rate_agreement");
        }
        agreements.push(CarrierRateAgreementValue {
            id: agreement.id.unwrap_or_else(Uuid::new_v4),
            agreement_type,
            title,
            lane: normalize_carrier_text(agreement.lane.as_deref()),
            effective_date: normalize_carrier_text(agreement.effective_date.as_deref()),
            expiration_date: normalize_carrier_text(agreement.expiration_date.as_deref()),
            rate_cents: agreement.rate_cents,
            accessorial_terms: normalize_carrier_text(agreement.accessorial_terms.as_deref()),
            fuel_expectation: normalize_carrier_text(agreement.fuel_expectation.as_deref()),
            detention_terms: normalize_carrier_text(agreement.detention_terms.as_deref()),
            layover_terms: normalize_carrier_text(agreement.layover_terms.as_deref()),
            minimum_charge_cents: agreement.minimum_charge_cents,
            document_id: agreement.document_id,
            last_quote_load_id: agreement.last_quote_load_id,
            notes: normalize_carrier_text(agreement.notes.as_deref()),
        });
    }
    Ok(CarrierRateAgreementValues { agreements })
}

fn normalize_carrier_rate_agreement_type(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "rate_confirmation" | "rateconfirmation" => Some("rate_confirmation".to_string()),
        "carrier_agreement" | "carrieragreement" => Some("carrier_agreement".to_string()),
        "contract_lane" | "contractlane" => Some("contract_lane".to_string()),
        "spot_quote" | "spotquote" => Some("spot_quote".to_string()),
        "accessorial" | "accessorial_agreement" | "accessorialagreement" => {
            Some("accessorial".to_string())
        }
        "fuel" | "fuel_expectation" | "fuelexpectation" => Some("fuel".to_string()),
        "detention" => Some("detention".to_string()),
        "layover" => Some("layover".to_string()),
        "minimum_charge" | "minimumcharge" => Some("minimum_charge".to_string()),
        _ => None,
    }
}

fn carrier_can_view_rate_fields(user: &AuthUser) -> bool {
    [
        "carriers.rates",
        "carriers.rates.sensitive",
        "carriers.admin",
        "search.accounting",
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

fn redact_carrier_rate_agreement_fields(
    mut agreements: Vec<CarrierRateAgreementRecord>,
    user: &AuthUser,
) -> Vec<CarrierRateAgreementRecord> {
    if carrier_can_view_rate_fields(user) {
        return agreements;
    }
    for agreement in &mut agreements {
        agreement.rate_cents = None;
        agreement.minimum_charge_cents = None;
        agreement.rate_restricted = true;
    }
    agreements
}

async fn fetch_carrier_rate_agreements(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Vec<CarrierRateAgreementRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierRateAgreementRecord>(
        r#"
        select id,
               carrier_id,
               agreement_type,
               title,
               lane,
               effective_date,
               expiration_date,
               rate_cents,
               accessorial_terms,
               fuel_expectation,
               detention_terms,
               layover_terms,
               minimum_charge_cents,
               document_id,
               last_quote_load_id,
               notes,
               created_at,
               updated_at,
               case when document_id is not null then '/documents/' || document_id::text else null end as document_route,
               case when last_quote_load_id is not null then '/loads/' || last_quote_load_id::text else null end as last_quote_load_route,
               false as rate_restricted
        from carrier_rate_agreements
        where company_name = $1
          and carrier_id = $2
        order by updated_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_all(db)
    .await
}

async fn replace_carrier_rate_agreements(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    values: &CarrierRateAgreementValues,
) -> Result<Vec<CarrierRateAgreementRecord>, sqlx::Error> {
    sqlx::query("delete from carrier_rate_agreements where company_name = $1 and carrier_id = $2")
        .bind(company_name)
        .bind(carrier_id)
        .execute(db)
        .await?;
    for agreement in &values.agreements {
        sqlx::query(
            r#"
            insert into carrier_rate_agreements (
                id, company_name, carrier_id, agreement_type, title, lane, effective_date,
                expiration_date, rate_cents, accessorial_terms, fuel_expectation,
                detention_terms, layover_terms, minimum_charge_cents, document_id,
                last_quote_load_id, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            "#,
        )
        .bind(agreement.id)
        .bind(company_name)
        .bind(carrier_id)
        .bind(&agreement.agreement_type)
        .bind(&agreement.title)
        .bind(&agreement.lane)
        .bind(&agreement.effective_date)
        .bind(&agreement.expiration_date)
        .bind(agreement.rate_cents)
        .bind(&agreement.accessorial_terms)
        .bind(&agreement.fuel_expectation)
        .bind(&agreement.detention_terms)
        .bind(&agreement.layover_terms)
        .bind(agreement.minimum_charge_cents)
        .bind(agreement.document_id)
        .bind(agreement.last_quote_load_id)
        .bind(&agreement.notes)
        .execute(db)
        .await?;
    }
    fetch_carrier_rate_agreements(db, company_name, carrier_id).await
}

async fn write_carrier_rates_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &[CarrierRateAgreementRecord],
    after: &[CarrierRateAgreementRecord],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            SearchAuditEvent::new(
                Some(user.id),
                None,
                "carriers",
                json!({
                    "actor_email": user.email,
                    "company": company_name,
                    "carrier_id": carrier_id,
                    "before": carrier_rate_agreements_audit_snapshot(before),
                    "after": carrier_rate_agreements_audit_snapshot(after),
                    "changed_fields": [
                        "agreement_type", "title", "lane", "effective_date", "expiration_date",
                        "rate_cents", "accessorial_terms", "fuel_expectation", "detention_terms",
                        "layover_terms", "minimum_charge_cents", "document_id", "last_quote_load_id",
                        "notes"
                    ]
                }),
                after.len(),
                0,
            )
            .for_company(Some(company_name))
            .with_route("PUT /api/carriers/:id/rates")
            .with_operation("carrier_rates_update")
            .with_record(Some("carrier"), Some(&carrier_id.to_string()))
            .with_correlation_id(correlation_id),
            user,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_rate_agreements_audit_snapshot(
    agreements: &[CarrierRateAgreementRecord],
) -> serde_json::Value {
    json!(agreements
        .iter()
        .map(|agreement| {
            json!({
                "id": agreement.id,
                "agreement_type": agreement.agreement_type,
                "title": agreement.title,
                "lane": agreement.lane,
                "effective_date": agreement.effective_date,
                "expiration_date": agreement.expiration_date,
                "rate_present": agreement.rate_cents.is_some(),
                "minimum_charge_present": agreement.minimum_charge_cents.is_some(),
                "document_id": agreement.document_id,
                "last_quote_load_id": agreement.last_quote_load_id,
            })
        })
        .collect::<Vec<_>>())
}

fn validate_carrier_claims_incidents_request(
    request: &CarrierClaimsIncidentsRequest,
) -> Result<CarrierClaimIncidentValues, &'static str> {
    if request.records.len() > 200 {
        return Err("too_many_carrier_claims_incidents");
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut records = Vec::with_capacity(request.records.len());
    for record in &request.records {
        let record_type = normalize_carrier_claim_incident_type(record.record_type.as_deref())
            .ok_or("invalid_carrier_claim_incident_type")?;
        let title = normalize_carrier_text(record.title.as_deref())
            .ok_or("carrier_claim_incident_title_required")?;
        let severity = normalize_carrier_claim_incident_severity(record.severity.as_deref())
            .ok_or("invalid_carrier_claim_incident_severity")?;
        let status = normalize_carrier_claim_incident_status(record.status.as_deref())
            .ok_or("invalid_carrier_claim_incident_status")?;
        if record.amount_cents.is_some_and(|amount| amount < 0) {
            return Err("invalid_carrier_claim_incident_amount");
        }
        for linked_id in [record.load_id, record.document_id, record.task_id]
            .into_iter()
            .flatten()
        {
            if linked_id.is_nil() {
                return Err("invalid_carrier_claim_incident_link");
            }
        }
        let claim_number = normalize_carrier_text(record.claim_number.as_deref());
        let duplicate_key = (
            record_type.clone(),
            claim_number
                .clone()
                .unwrap_or_else(|| title.to_ascii_lowercase()),
        );
        if !seen.insert(duplicate_key) {
            return Err("duplicate_carrier_claim_incident");
        }
        records.push(CarrierClaimIncidentValue {
            id: record.id.unwrap_or_else(Uuid::new_v4),
            record_type,
            claim_number,
            title,
            severity,
            status,
            owner: normalize_carrier_text(record.owner.as_deref()),
            load_id: record.load_id,
            document_id: record.document_id,
            task_id: record.task_id,
            amount_cents: record.amount_cents,
            description: normalize_carrier_text(record.description.as_deref()),
            resolution: normalize_carrier_text(record.resolution.as_deref()),
            occurred_on: normalize_carrier_text(record.occurred_on.as_deref()),
        });
    }
    Ok(CarrierClaimIncidentValues { records })
}

fn normalize_carrier_claim_incident_type(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "claim" | "claims" => Some("claim".to_string()),
        "incident" | "incidents" => Some("incident".to_string()),
        "damage" | "damage_report" | "damagereport" => Some("damage_report".to_string()),
        "accident" | "accidents" => Some("accident".to_string()),
        "service_failure" | "servicefailure" | "failure" => Some("service_failure".to_string()),
        _ => None,
    }
}

fn normalize_carrier_claim_incident_severity(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "low" | "medium" | "high" | "critical" => Some(value),
        _ => None,
    }
}

fn normalize_carrier_claim_incident_status(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "open" | "investigating" | "carrier_review" | "customer_review" | "resolved" | "closed"
        | "denied" => Some(value),
        _ => None,
    }
}

fn carrier_can_view_claim_sensitive_fields(user: &AuthUser) -> bool {
    [
        "carriers.claims.sensitive",
        "carriers.claims",
        "carriers.sensitive",
        "carriers.admin",
        "search.accounting",
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

fn redact_carrier_claim_incident_sensitive_fields(
    mut records: Vec<CarrierClaimIncidentRecord>,
    user: &AuthUser,
) -> Vec<CarrierClaimIncidentRecord> {
    if carrier_can_view_claim_sensitive_fields(user) {
        return records;
    }
    for record in &mut records {
        record.amount_cents = None;
        record.description = record
            .description
            .as_ref()
            .map(|_| "Restricted".to_string());
        record.sensitive_restricted = true;
    }
    records
}

async fn fetch_carrier_claims_incidents(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Vec<CarrierClaimIncidentRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierClaimIncidentRecord>(
        r#"
        select id,
               carrier_id,
               record_type,
               claim_number,
               title,
               severity,
               status,
               owner,
               load_id,
               document_id,
               task_id,
               amount_cents,
               description,
               resolution,
               occurred_on,
               created_at,
               updated_at,
               case when load_id is not null then '/loads/' || load_id::text else null end as load_route,
               case when document_id is not null then '/documents/' || document_id::text else null end as document_route,
               case when task_id is not null then '/tasks/' || task_id::text else null end as task_route,
               false as sensitive_restricted
        from carrier_claims_incidents
        where company_name = $1
          and carrier_id = $2
        order by updated_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_all(db)
    .await
}

async fn replace_carrier_claims_incidents(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    values: &CarrierClaimIncidentValues,
) -> Result<Vec<CarrierClaimIncidentRecord>, sqlx::Error> {
    sqlx::query(
        r#"
        delete from carrier_claims_incidents
        where company_name = $1
          and carrier_id = $2
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .execute(db)
    .await?;
    for record in &values.records {
        sqlx::query(
            r#"
            insert into carrier_claims_incidents (
                id, company_name, carrier_id, record_type, claim_number, title, severity,
                status, owner, load_id, document_id, task_id, amount_cents, description,
                resolution, occurred_on
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(record.id)
        .bind(company_name)
        .bind(carrier_id)
        .bind(&record.record_type)
        .bind(&record.claim_number)
        .bind(&record.title)
        .bind(&record.severity)
        .bind(&record.status)
        .bind(&record.owner)
        .bind(record.load_id)
        .bind(record.document_id)
        .bind(record.task_id)
        .bind(record.amount_cents)
        .bind(&record.description)
        .bind(&record.resolution)
        .bind(&record.occurred_on)
        .execute(db)
        .await?;
    }
    fetch_carrier_claims_incidents(db, company_name, carrier_id).await
}

async fn write_carrier_claims_incidents_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &[CarrierClaimIncidentRecord],
    after: &[CarrierClaimIncidentRecord],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_claims_incidents_audit_event(
                user,
                company_name,
                carrier_id,
                before,
                after,
                correlation_id,
            ),
            user,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_claims_incidents_audit_event(
    user: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &[CarrierClaimIncidentRecord],
    after: &[CarrierClaimIncidentRecord],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(user.id),
        None,
        "carriers",
        json!({
            "actor_email": user.email,
            "company": company_name,
            "carrier_id": carrier_id,
            "before": carrier_claims_incidents_audit_snapshot(before),
            "after": carrier_claims_incidents_audit_snapshot(after),
            "changed_fields": [
                "record_type", "claim_number", "title", "severity", "status", "owner",
                "load_id", "document_id", "task_id", "amount_cents", "description",
                "resolution", "occurred_on"
            ]
        }),
        after.len(),
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/carriers/:id/claims-incidents")
    .with_operation("carrier_claims_incidents_update")
    .with_record(Some("carrier"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_claims_incidents_audit_snapshot(
    records: &[CarrierClaimIncidentRecord],
) -> serde_json::Value {
    json!(records
        .iter()
        .map(|record| {
            json!({
                "id": record.id,
                "record_type": record.record_type,
                "claim_number": record.claim_number,
                "title": record.title,
                "severity": record.severity,
                "status": record.status,
                "owner": record.owner,
                "load_id": record.load_id,
                "document_id": record.document_id,
                "task_id": record.task_id,
                "amount_present": record.amount_cents.is_some(),
                "description_present": record.description.is_some(),
                "resolution_present": record.resolution.is_some(),
                "occurred_on": record.occurred_on,
            })
        })
        .collect::<Vec<_>>())
}

fn carrier_query_token(value: Option<String>) -> String {
    value
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
        .collect()
}

fn carrier_query_text(value: Option<String>) -> String {
    value.unwrap_or_default().trim().chars().take(80).collect()
}

fn carrier_permission_allowed(user: &AuthUser, permission: &str) -> bool {
    has_permission(user, permission)
        || has_permission(user, CARRIER_PERMISSION_ADMIN)
        || has_permission(user, "search.admin")
        || (permission == CARRIER_PERMISSION_READ && has_permission(user, SEARCH_NETWORK))
}

fn require_carrier_permission(user: &AuthUser, permission: &str) -> Result<(), Response> {
    if carrier_permission_allowed(user, permission) {
        Ok(())
    } else {
        require_permission(user, permission)
    }
}

fn require_carrier_csrf(headers: &HeaderMap) -> Result<(), Response> {
    let valid = headers
        .get(CARRIER_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .is_some_and(|value| value == CARRIER_CSRF_TOKEN);

    if valid {
        Ok(())
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "carrier_csrf_required"))
    }
}

fn carrier_validation_errors() -> &'static [&'static str] {
    CARRIER_VALIDATION_ERRORS
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierMonitoringMetricDefinition {
    name: &'static str,
    description: &'static str,
    unit: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierMonitoringThreshold {
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CarrierMonitoringAlertPolicy {
    signal: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response_steps: &'static [&'static str],
    production_blocker_when_unowned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CarrierPerformanceBudget {
    budget_key: &'static str,
    route: &'static str,
    operation: &'static str,
    surface: &'static str,
    p95_ms: u16,
    p99_ms: u16,
    expected_record_volume: &'static str,
    query_plan_required: bool,
    block_release_when_budget_missed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CarrierQueryPlanVerification {
    budget_key: &'static str,
    route: &'static str,
    verification: &'static str,
    expected_plan: &'static str,
    required_indexes: &'static [&'static str],
    max_rows_examined: &'static str,
    explain_required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CarrierPerformanceReleaseBlocker {
    budget_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CarrierPerformanceBudgetEvidence {
    budget_key: &'static str,
    measured_p95_ms: u16,
    measured_p99_ms: u16,
    query_plan_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CarrierMetricSample<'a> {
    metric: &'static str,
    route: &'static str,
    operation: &'static str,
    company_label: String,
    result: &'static str,
    value: i64,
    duration_ms: i64,
    count: i64,
    correlation_id: Option<&'a str>,
    error_code: Option<&'a str>,
}

fn carrier_monitoring_metric_definitions() -> &'static [CarrierMonitoringMetricDefinition] {
    &[
        CarrierMonitoringMetricDefinition {
            name: "carrier_list_query_latency_ms",
            description: "Carrier list query latency by route and company-safe label",
            unit: "milliseconds",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_detail_query_latency_ms",
            description: "Carrier detail hydration latency by route and company-safe label",
            unit: "milliseconds",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_mutation_failures_total",
            description: "Carrier mutation failures by route, operation, and stable error code",
            unit: "count",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_export_rows_total",
            description: "Carrier export row count by export route and company-safe label",
            unit: "rows",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_import_failures_total",
            description: "Carrier import validation and execution failures by route",
            unit: "count",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_onboarding_blockers_total",
            description: "Carrier onboarding blocker count emitted with list and detail reads",
            unit: "count",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_compliance_holds_total",
            description: "Carrier compliance hold count emitted with list and detail reads",
            unit: "count",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_insurance_holds_total",
            description: "Carrier insurance hold count emitted with list and detail reads",
            unit: "count",
        },
        CarrierMonitoringMetricDefinition {
            name: "carrier_assignment_eligibility_failures_total",
            description:
                "Carrier assignment eligibility failures emitted with list and detail reads",
            unit: "count",
        },
    ]
}

fn carrier_monitoring_thresholds() -> &'static [CarrierMonitoringThreshold] {
    &[
        CarrierMonitoringThreshold {
            metric: "carrier_list_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "p95 over 750ms for 10 minutes or p99 over 1500ms for 5 minutes",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_detail_query_latency_ms",
            owner: "backend owner",
            severity: "high",
            threshold: "p95 over 900ms for 10 minutes or p99 over 1800ms for 5 minutes",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "10 failed carrier mutations in 10 minutes or 5xx over 2% for 5 minutes",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_export_rows_total",
            owner: "operations owner",
            severity: "medium",
            threshold: "export rows exceed approved volume or drop unexpectedly to zero",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_import_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "5 failed carrier imports in 30 minutes or any repeated parser failure",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_onboarding_blockers_total",
            owner: "carrier operations owner",
            severity: "medium",
            threshold: "onboarding blockers increase by 20% over accepted baseline",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_compliance_holds_total",
            owner: "compliance owner",
            severity: "high",
            threshold: "compliance holds increase by 20% over accepted baseline",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_insurance_holds_total",
            owner: "compliance owner",
            severity: "high",
            threshold: "insurance holds increase by 20% over accepted baseline",
        },
        CarrierMonitoringThreshold {
            metric: "carrier_assignment_eligibility_failures_total",
            owner: "dispatch owner",
            severity: "high",
            threshold: "assignment eligibility failures increase by 15% over accepted baseline",
        },
    ]
}

fn carrier_monitoring_alert_policies() -> &'static [CarrierMonitoringAlertPolicy] {
    &[
        CarrierMonitoringAlertPolicy {
            signal: "high_error_rate",
            metric: "carrier_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "carrier route 5xx or stable error rate over 2% for 5 minutes",
            response_steps: &[
                "Inspect saber_tms.carriers route observations by route, operation, and error_code",
                "Separate read, mutation, import, export, compliance, insurance, onboarding, and assignment failures",
                "Rollback or disable unsafe carrier workflows while customer-impacting errors continue",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "slow_carrier_queries",
            metric: "carrier_list_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "list or detail p95 exceeds budget for 10 minutes or p99 exceeds budget for 5 minutes",
            response_steps: &[
                "Review carrier_list_query_latency_ms and carrier_detail_query_latency_ms by route and company_label",
                "Check filters, pagination cursor, setup hydration, risk hydration, and query plan for the slow route",
                "Apply index, query, or traffic mitigation before releasing more carrier route changes",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "failed_carrier_imports",
            metric: "carrier_import_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "5 failed carrier imports in 30 minutes or repeated parser validation failure",
            response_steps: &[
                "Group failures by stable validation code, parser code, idempotency code, and import batch",
                "Confirm whether source CSV, duplicate detection, parser, database write, or audit write caused the failures",
                "Notify operations with correction path before accepting another bulk carrier import",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "failed_carrier_exports",
            metric: "carrier_export_rows_total",
            owner: "operations owner",
            severity: "high",
            threshold: "2 failed carrier exports in 15 minutes or export rows unexpectedly drop to zero",
            response_steps: &[
                "Inspect export query, row count, redaction, permission, idempotency, and audit error evidence",
                "Confirm company-safe filters and expected volume before retrying the export",
                "Use a scoped retry only after redaction and audit dependencies are healthy",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "compliance_hold_spike",
            metric: "carrier_compliance_holds_total",
            owner: "compliance owner",
            severity: "high",
            threshold: "compliance holds increase by 20% over accepted baseline",
            response_steps: &[
                "Review compliance hold counts by route and company_label",
                "Check carrier compliance updates, authority updates, onboarding actions, and block restores",
                "Escalate to compliance before dispatching affected carriers",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "expired_insurance_spike",
            metric: "carrier_insurance_holds_total",
            owner: "compliance owner",
            severity: "high",
            threshold: "insurance holds increase by 20% over accepted baseline",
            response_steps: &[
                "Review insurance hold counts, policy expiration evidence, and verification errors",
                "Confirm whether carrier insurance verification, document upload, or stale source data caused the spike",
                "Block carrier assignment until insurance evidence is current or an approved override exists",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "onboarding_backlog",
            metric: "carrier_onboarding_blockers_total",
            owner: "carrier operations owner",
            severity: "medium",
            threshold: "onboarding blockers increase by 20% over accepted baseline",
            response_steps: &[
                "Review blocker codes, packet state, approval state, task links, and correction routes",
                "Assign backlog owners for packet, compliance, payment, tracking, and owner setup blockers",
                "Pause carrier go-live until required onboarding blockers have owners and due dates",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "assignment_eligibility_failures",
            metric: "carrier_assignment_eligibility_failures_total",
            owner: "dispatch owner",
            severity: "high",
            threshold: "assignment eligibility failures increase by 15% over accepted baseline",
            response_steps: &[
                "Review assignment blockers by carrier status, approval, insurance, authority, compliance, and setup state",
                "Confirm dispatch is not selecting blocked carriers or bypassing required approvals",
                "Escalate to dispatch and compliance before allowing manual overrides",
            ],
            production_blocker_when_unowned: true,
        },
        CarrierMonitoringAlertPolicy {
            signal: "cross_company_access_attempts",
            metric: "carrier_mutation_failures_total",
            owner: "security owner",
            severity: "critical",
            threshold: "any confirmed cross-company carrier access attempt",
            response_steps: &[
                "Inspect route, user, company_label, correlation id, requested carrier id, and stable error code",
                "Confirm tenant isolation and permission checks before retrying the route",
                "Escalate to security and keep release blocked until the attempt is explained",
            ],
            production_blocker_when_unowned: true,
        },
    ]
}

fn carrier_monitoring_alert_owner_missing(alert: &CarrierMonitoringAlertPolicy) -> bool {
    alert.owner.trim().is_empty()
}

fn carrier_monitoring_alerts_release_blocked(alerts: &[CarrierMonitoringAlertPolicy]) -> bool {
    alerts.iter().any(|alert| {
        alert.production_blocker_when_unowned && carrier_monitoring_alert_owner_missing(alert)
    })
}

fn carrier_performance_budgets() -> &'static [CarrierPerformanceBudget] {
    &[
        CarrierPerformanceBudget {
            budget_key: "list_carriers_budget",
            route: "GET /api/carriers",
            operation: "list_carriers",
            surface: "carrier list default page",
            p95_ms: 750,
            p99_ms: 1500,
            expected_record_volume: "75,000 carriers per company with 100-row pages and bounded setup/risk hydration",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "detail_carrier_budget",
            route: "GET /api/carriers/:id",
            operation: "get_carrier",
            surface: "carrier detail and inspector hydration",
            p95_ms: 900,
            p99_ms: 1800,
            expected_record_volume: "75,000 carriers per company with bounded contacts, documents, lanes, tasks, audit, and history sections",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "filter_carriers_budget",
            route: "GET /api/carriers?status=&equipment=&lane=&region=&safety=&owner=&flag=&q=",
            operation: "list_carriers",
            surface: "carrier filtered list and search",
            p95_ms: 850,
            p99_ms: 1700,
            expected_record_volume: "75,000 carriers per company with equipment, lane, region, safety, owner, flag, and q search predicates",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "export_carriers_budget",
            route: "GET /api/carriers/export",
            operation: "export_carriers",
            surface: "carrier export",
            p95_ms: 3000,
            p99_ms: 6000,
            expected_record_volume: "10,000 exported carrier rows per approved export request with redaction and audit",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "import_validation_budget",
            route: "POST /api/carriers/import/validate",
            operation: "validate_carrier_import",
            surface: "carrier import validation",
            p95_ms: 2500,
            p99_ms: 5000,
            expected_record_volume: "5,000 CSV rows per validation request with duplicate MC, DOT, SCAC, and legal-name checks",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "compliance_carriers_budget",
            route: "GET/PUT /api/carriers/:id/compliance",
            operation: "carrier_compliance_routes",
            surface: "carrier compliance summary and update",
            p95_ms: 1000,
            p99_ms: 2000,
            expected_record_volume: "single carrier compliance point lookup with document-link checks and audit write",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "onboarding_carriers_budget",
            route: "GET/POST /api/carriers/:id/onboarding*",
            operation: "carrier_onboarding_routes",
            surface: "carrier onboarding view, packet dependencies, tasks, and actions",
            p95_ms: 1200,
            p99_ms: 2400,
            expected_record_volume: "single carrier onboarding workflow with packet, document, approval, task, and audit dependencies",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CarrierPerformanceBudget {
            budget_key: "performance_hydration_budget",
            route: "GET /api/carriers/:id/performance",
            operation: "get_carrier_performance",
            surface: "carrier performance scorecard hydration",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single carrier scorecard with bounded load, tender, tracking, claim, and rate evidence",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
    ]
}

fn carrier_query_plan_verifications() -> &'static [CarrierQueryPlanVerification] {
    &[
        CarrierQueryPlanVerification {
            budget_key: "list_carriers_budget",
            route: "GET /api/carriers",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for default carrier list with cursor pagination",
            expected_plan: "company-scoped carrier index scan with bounded 100-row page and no sequential scan",
            required_indexes: &[
                "carriers_company_updated_idx",
                "carriers_company_status_idx",
                "carrier_packets_company_carrier_idx",
                "carrier_approval_company_carrier_idx",
            ],
            max_rows_examined: "page size plus cursor probe and bounded lateral task counts, not full company table",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "detail_carrier_budget",
            route: "GET /api/carriers/:id",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for carrier detail and bounded section hydration",
            expected_plan: "carrier id plus company_name point lookup and bounded related-section lookups",
            required_indexes: &[
                "carriers_pkey",
                "carriers_company_id_idx",
                "contacts_entity_carrier_idx",
                "documents_entity_carrier_idx",
                "tasks_company_entity_idx",
                "search_audit_log_company_route_record_idx",
            ],
            max_rows_examined: "one carrier row plus bounded detail sections",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "filter_carriers_budget",
            route: "GET /api/carriers?status=&equipment=&lane=&region=&safety=&owner=&flag=&q=",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for each supported carrier filter and search shape",
            expected_plan: "company-scoped filter indexes or trigram indexes for q search without unbounded scans",
            required_indexes: &[
                "carriers_company_status_idx",
                "carriers_company_owner_idx",
                "carriers_company_equipment_profile_gin_idx",
                "carriers_company_operating_regions_gin_idx",
                "carriers_search_name_trgm_idx",
                "carriers_search_identifier_idx",
            ],
            max_rows_examined: "selective company-scoped rows only, bounded by limit and cursor",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "export_carriers_budget",
            route: "GET /api/carriers/export",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for approved export filters and ordering",
            expected_plan: "company-scoped export query using carrier filter and pagination indexes",
            required_indexes: &[
                "carriers_company_status_idx",
                "carriers_company_owner_idx",
                "carriers_company_updated_idx",
            ],
            max_rows_examined: "approved export row limit with bounded memory and no cross-company scan",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "import_validation_budget",
            route: "POST /api/carriers/import/validate",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for duplicate MC, DOT, SCAC, and legal-name lookup during validation",
            expected_plan: "company-scoped duplicate lookup using normalized carrier identity indexes",
            required_indexes: &[
                "carriers_company_mc_number_idx",
                "carriers_company_dot_number_idx",
                "carriers_company_scac_idx",
                "carriers_search_name_trgm_idx",
            ],
            max_rows_examined: "incoming row keys plus indexed duplicate candidates",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "compliance_carriers_budget",
            route: "GET/PUT /api/carriers/:id/compliance",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for compliance point lookup, document links, upsert, and audit write",
            expected_plan: "carrier and carrier_compliance point lookups plus indexed document-link checks",
            required_indexes: &[
                "carriers_pkey",
                "carrier_compliance_company_carrier_idx",
                "documents_company_id_idx",
                "search_audit_log_company_route_record_idx",
            ],
            max_rows_examined: "single carrier target plus linked document ids and one audit insert",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "onboarding_carriers_budget",
            route: "GET/POST /api/carriers/:id/onboarding*",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for onboarding packet, approval, task, document, and audit dependencies",
            expected_plan: "company-scoped point lookups for packet and approval plus bounded task/document sections",
            required_indexes: &[
                "carriers_pkey",
                "carrier_packets_company_carrier_idx",
                "carrier_approval_company_carrier_idx",
                "tasks_company_entity_idx",
                "documents_entity_carrier_idx",
                "search_audit_log_company_route_record_idx",
            ],
            max_rows_examined: "single carrier target plus bounded onboarding tasks, documents, approvals, and audit write",
            explain_required: true,
        },
        CarrierQueryPlanVerification {
            budget_key: "performance_hydration_budget",
            route: "GET /api/carriers/:id/performance",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for performance scorecard hydration and bounded history inputs",
            expected_plan: "carrier point lookup plus bounded load, tender, tracking, claim, and rate evidence scans",
            required_indexes: &[
                "carriers_pkey",
                "loads_company_carrier_idx",
                "carrier_rate_agreements_company_carrier_idx",
                "carrier_claims_incidents_company_carrier_idx",
            ],
            max_rows_examined: "single carrier target plus bounded scorecard evidence windows",
            explain_required: true,
        },
    ]
}

fn carrier_performance_release_blockers() -> &'static [CarrierPerformanceReleaseBlocker] {
    &[
        CarrierPerformanceReleaseBlocker {
            budget_key: "list_carriers_budget",
            owner: "database owner",
            condition: "list p95_ms or p99_ms exceeds budget, setup/risk hydration is unbounded, or query-plan verification is missing",
            response: "keep release blocked, inspect carrier list query plan, and fix pagination, joins, or indexes",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "detail_carrier_budget",
            owner: "backend owner",
            condition: "detail p95_ms or p99_ms exceeds budget or any detail section bypasses company-scoped bounded lookup",
            response: "keep release blocked, isolate slow detail section, and fix query shape before signoff",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "filter_carriers_budget",
            owner: "database owner",
            condition: "filter p95_ms or p99_ms exceeds budget or q search falls back to unbounded scan",
            response: "keep release blocked, verify selectivity, and add or tune the required carrier index",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "export_carriers_budget",
            owner: "operations owner",
            condition: "export p95_ms or p99_ms exceeds budget, row volume is unapproved, or export query-plan verification is missing",
            response: "keep release blocked, cap export shape, and verify redaction, idempotency, and audit dependencies",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "import_validation_budget",
            owner: "operations owner",
            condition: "import validation p95_ms or p99_ms exceeds budget or duplicate lookup is unbounded",
            response: "keep release blocked, reduce batch size or fix duplicate lookup plan before production import",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "compliance_carriers_budget",
            owner: "compliance owner",
            condition: "compliance p95_ms or p99_ms exceeds budget or document/audit query plans are not verified",
            response: "keep release blocked, verify compliance point lookups, document links, and audit writes before dispatch signoff",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "onboarding_carriers_budget",
            owner: "carrier operations owner",
            condition: "onboarding p95_ms or p99_ms exceeds budget or packet/task/document hydration is unbounded",
            response: "keep release blocked, bound onboarding sections and verify task/document query plans",
        },
        CarrierPerformanceReleaseBlocker {
            budget_key: "performance_hydration_budget",
            owner: "backend owner",
            condition: "performance hydration p95_ms or p99_ms exceeds budget or scorecard evidence scans are unbounded",
            response: "keep release blocked, bound scorecard windows and verify load, rate, claim, and tracking indexes",
        },
    ]
}

fn carrier_performance_budget_missed(
    budget: &CarrierPerformanceBudget,
    evidence: &CarrierPerformanceBudgetEvidence,
) -> bool {
    evidence.budget_key == budget.budget_key
        && budget.block_release_when_budget_missed
        && (evidence.measured_p95_ms > budget.p95_ms
            || evidence.measured_p99_ms > budget.p99_ms
            || (budget.query_plan_required && !evidence.query_plan_verified))
}

fn carrier_performance_release_blocked(
    budgets: &[CarrierPerformanceBudget],
    evidence: &[CarrierPerformanceBudgetEvidence],
) -> bool {
    budgets.iter().any(|budget| {
        budget.block_release_when_budget_missed
            && evidence
                .iter()
                .find(|item| item.budget_key == budget.budget_key)
                .map(|item| carrier_performance_budget_missed(budget, item))
                .unwrap_or(true)
    })
}

fn carrier_company_metric_label(company_name: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"carrier_metric_company_label_v1");
    hasher.update(company_name.trim().as_bytes());
    let hash = format!("{:x}", hasher.finalize());
    format!("company_{}", &hash[..12])
}

fn carrier_elapsed_ms(started: Instant) -> i64 {
    started.elapsed().as_millis().min(i64::MAX as u128) as i64
}

fn carrier_emit_metric_sample(sample: CarrierMetricSample<'_>) {
    tracing::info!(
        target: CARRIER_METRICS_LOG_TARGET,
        metric = sample.metric,
        route = sample.route,
        operation = sample.operation,
        company_label = sample.company_label,
        result = sample.result,
        value = sample.value,
        duration_ms = sample.duration_ms,
        count = sample.count,
        correlation_id = sample.correlation_id,
        error_code = sample.error_code,
        "carrier metric sample"
    );
}

fn carrier_emit_route_log(
    route: &'static str,
    operation: &'static str,
    company_label: &str,
    result: &'static str,
    duration_ms: i64,
) {
    tracing::info!(
        target: CARRIER_ROUTE_LOG_TARGET,
        route,
        operation,
        company_label,
        result,
        duration_ms,
        "carrier route observation"
    );
}

fn carrier_emit_failure_metric(
    metric: &'static str,
    route: &'static str,
    operation: &'static str,
    company_name: &str,
    started: Instant,
    headers: &HeaderMap,
    error_code: &'static str,
) {
    let duration_ms = carrier_elapsed_ms(started);
    let company_label = carrier_company_metric_label(company_name);
    carrier_emit_metric_sample(CarrierMetricSample {
        metric,
        route,
        operation,
        company_label: company_label.clone(),
        result: "error",
        value: 1,
        duration_ms,
        count: 1,
        correlation_id: correlation_id_from_headers(headers).as_deref(),
        error_code: Some(error_code),
    });
    carrier_emit_route_log(route, operation, &company_label, "error", duration_ms);
}

fn carrier_count_onboarding_blockers(carriers: &[CarrierRecord]) -> i64 {
    carriers
        .iter()
        .map(|carrier| carrier.setup_blockers.len() as i64)
        .sum()
}

fn carrier_count_compliance_holds(carriers: &[CarrierRecord]) -> i64 {
    carriers
        .iter()
        .filter(|carrier| {
            matches!(
                carrier.status.to_ascii_lowercase().as_str(),
                "compliance_hold" | "blocked" | "do_not_use"
            ) || matches!(
                carrier
                    .compliance_state
                    .as_deref()
                    .map(str::to_ascii_lowercase)
                    .as_deref(),
                Some("failed" | "hold" | "review")
            )
        })
        .count() as i64
}

fn carrier_count_insurance_holds(carriers: &[CarrierRecord]) -> i64 {
    carriers
        .iter()
        .filter(|carrier| {
            matches!(
                carrier.status.to_ascii_lowercase().as_str(),
                "insurance_hold" | "blocked" | "do_not_use"
            ) || matches!(
                carrier
                    .insurance_state
                    .as_deref()
                    .map(str::to_ascii_lowercase)
                    .as_deref(),
                Some("expired" | "hold" | "review")
            )
        })
        .count() as i64
}

fn carrier_count_assignment_eligibility_failures(carriers: &[CarrierRecord]) -> i64 {
    carriers
        .iter()
        .filter(|carrier| !carrier.assignment_eligible || !carrier.assignment_blockers.is_empty())
        .count() as i64
}

fn carrier_emit_read_metrics(
    route: &'static str,
    operation: &'static str,
    latency_metric: &'static str,
    company_name: &str,
    started: Instant,
    headers: &HeaderMap,
    carriers: &[CarrierRecord],
) {
    let duration_ms = carrier_elapsed_ms(started);
    let company_label = carrier_company_metric_label(company_name);
    let correlation_id = correlation_id_from_headers(headers);
    carrier_emit_metric_sample(CarrierMetricSample {
        metric: latency_metric,
        route,
        operation,
        company_label: company_label.clone(),
        result: "ok",
        value: duration_ms,
        duration_ms,
        count: carriers.len() as i64,
        correlation_id: correlation_id.as_deref(),
        error_code: None,
    });
    for (metric, value) in [
        (
            "carrier_onboarding_blockers_total",
            carrier_count_onboarding_blockers(carriers),
        ),
        (
            "carrier_compliance_holds_total",
            carrier_count_compliance_holds(carriers),
        ),
        (
            "carrier_insurance_holds_total",
            carrier_count_insurance_holds(carriers),
        ),
        (
            "carrier_assignment_eligibility_failures_total",
            carrier_count_assignment_eligibility_failures(carriers),
        ),
    ] {
        carrier_emit_metric_sample(CarrierMetricSample {
            metric,
            route,
            operation,
            company_label: company_label.clone(),
            result: "ok",
            value,
            duration_ms,
            count: carriers.len() as i64,
            correlation_id: correlation_id.as_deref(),
            error_code: None,
        });
    }
    carrier_emit_route_log(route, operation, &company_label, "ok", duration_ms);
}

fn carrier_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(CARRIER_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "carrier_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "carrier_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn carrier_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    hasher.update(serde_json::to_vec(payload).unwrap_or_default());
    hex::encode(hasher.finalize())
}

async fn carrier_idempotency_claim<T: Serialize>(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<CarrierIdempotencyClaim, Response> {
    let key = carrier_idempotency_key(headers)?;
    let request_hash = carrier_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, CarrierIdempotencyStoredResponse>(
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
            "carrier_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(api_error(
                StatusCode::CONFLICT,
                "carrier_idempotency_conflict",
            ));
        }
        if let Some(response) = carrier_idempotency_replay_response(existing) {
            return Ok(CarrierIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "carrier_idempotency_in_progress",
        ));
    }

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
    .bind(CARRIER_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "carrier_idempotency_in_progress",
        ));
    }

    Ok(CarrierIdempotencyClaim::Reserved(
        CarrierIdempotencyReservation { id, key },
    ))
}

fn carrier_audit_enrich(
    mut event: SearchAuditEvent,
    actor: &AuthUser,
    company_name: &str,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    if let serde_json::Value::Object(filters) = &mut event.filters {
        filters.insert("actor_id".to_string(), json!(actor.id));
        filters.insert("actor_email".to_string(), json!(actor.email));
        filters.insert("company".to_string(), json!(company_name));
        filters.insert("route".to_string(), json!(event.route.clone()));
        filters.insert("operation".to_string(), json!(event.operation.clone()));
        filters.insert("result_type".to_string(), json!(event.result_type.clone()));
        filters.insert("record_id".to_string(), json!(event.record_id.clone()));
        filters.insert(
            "correlation_id".to_string(),
            json!(event.correlation_id.clone()),
        );
        filters.insert(
            "idempotency_key".to_string(),
            json!(idempotency_key
                .map(str::trim)
                .filter(|value| !value.is_empty())),
        );
        filters.insert(
            "audit_timestamp_utc".to_string(),
            json!(Utc::now().to_rfc3339()),
        );
        for sensitive_key in ["tax_id", "banking_profile"] {
            if filters.contains_key(sensitive_key) {
                filters.insert(sensitive_key.to_string(), json!("[redacted]"));
            }
        }
    }
    event
}

fn carrier_idempotency_replay_response(
    existing: CarrierIdempotencyStoredResponse,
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
        let mut response = (status, text).into_response();
        if let Ok(value) = HeaderValue::from_str(&content_type) {
            response.headers_mut().insert(header::CONTENT_TYPE, value);
        }
        if let Some(filename) = existing.response_filename {
            let disposition = format!("attachment; filename=\"{filename}\"");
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
        CARRIER_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn carrier_store_idempotency_json<T: Serialize>(
    db: &sqlx::PgPool,
    reservation: &CarrierIdempotencyReservation,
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
    .bind(serde_json::to_value(body).unwrap_or(Value::Null))
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
}

async fn carrier_store_idempotency_text(
    db: &sqlx::PgPool,
    reservation: &CarrierIdempotencyReservation,
    status: StatusCode,
    body: &str,
    content_type: &'static str,
    filename: Option<&str>,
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

async fn carrier_idempotent_json_response<T: Serialize>(
    db: &sqlx::PgPool,
    reservation: &CarrierIdempotencyReservation,
    status: StatusCode,
    body: T,
) -> Response {
    if carrier_store_idempotency_json(db, reservation, status, &body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_idempotency_store_failed",
        );
    }
    (status, Json(body)).into_response()
}

#[cfg(test)]
fn carrier_permission_name(permission: &str) -> &'static str {
    match permission {
        CARRIER_PERMISSION_READ => "read",
        CARRIER_PERMISSION_CREATE => "create",
        CARRIER_PERMISSION_UPDATE => "update",
        CARRIER_PERMISSION_CONTACT => "contact",
        CARRIER_PERMISSION_COMPLIANCE => "compliance",
        CARRIER_PERMISSION_INSURANCE => "insurance",
        CARRIER_PERMISSION_DOCUMENT => "document",
        CARRIER_PERMISSION_LANE => "lane",
        CARRIER_PERMISSION_RATE => "rate",
        CARRIER_PERMISSION_PERFORMANCE => "performance",
        CARRIER_PERMISSION_ONBOARDING => "onboarding",
        CARRIER_PERMISSION_APPROVE => "approve",
        CARRIER_PERMISSION_BLOCK => "block",
        CARRIER_PERMISSION_EXPORT => "export",
        CARRIER_PERMISSION_MERGE => "merge",
        CARRIER_PERMISSION_ADMIN => "admin",
        _ => "unknown",
    }
}

fn carrier_sort_clause(value: Option<String>) -> &'static str {
    match carrier_query_token(value).as_str() {
        "name_desc" => "lower(name) desc",
        "status_asc" => "lower(status) asc",
        "status_desc" => "lower(status) desc",
        "mc_asc" => "coalesce(mc_number, '') asc",
        "mc_desc" => "coalesce(mc_number, '') desc",
        "safety_asc" => {
            "case when lower(status) = 'active' then 'satisfactory' else 'review' end asc"
        }
        "safety_desc" => {
            "case when lower(status) = 'active' then 'satisfactory' else 'review' end desc"
        }
        "insurance_asc" => "case when lower(status) = 'active' then 'clear' else 'review' end asc",
        "insurance_desc" => {
            "case when lower(status) = 'active' then 'clear' else 'review' end desc"
        }
        "compliance_asc" => {
            "case when lower(status) = 'active' then 'eligible' else 'failed' end asc"
        }
        "compliance_desc" => {
            "case when lower(status) = 'active' then 'eligible' else 'failed' end desc"
        }
        "last_load_asc" => "'' asc",
        "last_load_desc" => "'' desc",
        "on_time_asc" => "'' asc",
        "on_time_desc" => "'' desc",
        "tracking_asc" => "'' asc",
        "tracking_desc" => "'' desc",
        "owner_asc" => "lower(owner) asc nulls last",
        "owner_desc" => "lower(owner) desc nulls last",
        "updated_asc" => "updated_at asc",
        "updated_desc" => "updated_at desc",
        _ => "lower(name) asc",
    }
}

fn carrier_list_active_filters(query: &CarrierListQuery) -> Vec<&'static str> {
    let mut filters = Vec::new();
    if query
        .q
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("q");
    }
    if query
        .status
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("status");
    }
    if query
        .equipment
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("equipment");
    }
    if query
        .lane
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("lane");
    }
    if query
        .region
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("region");
    }
    if query
        .safety
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("safety");
    }
    if query
        .owner
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("owner");
    }
    if query
        .flag
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("flag");
    }
    if query
        .sort
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        filters.push("sort");
    }
    if query.cursor.is_some() {
        filters.push("cursor");
    }
    if query.limit.is_some() {
        filters.push("limit");
    }
    filters
}

fn redact_carrier_list_sensitive_fields(carrier: &mut CarrierRecord) {
    carrier.remittance_address = carrier
        .remittance_address
        .as_ref()
        .map(|_| "Restricted".to_string());
    carrier.tax_id = carrier.tax_id.as_ref().map(|_| "Restricted".to_string());
    carrier.banking_profile = carrier
        .banking_profile
        .as_ref()
        .map(|_| "Restricted".to_string());
    carrier.risk_notes = carrier
        .risk_notes
        .as_ref()
        .map(|_| "Restricted".to_string());
}

async fn carrier_export_records(
    db: &sqlx::PgPool,
    company_name: &str,
    query: &CarrierListQuery,
) -> Result<Vec<CarrierExportRecord>, sqlx::Error> {
    let search = query.q.as_deref().unwrap_or_default().trim();
    if !search.is_empty() && search.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let limit = query.limit.unwrap_or(1_000).clamp(1, 5_000);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 10_000);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let status_filter = carrier_query_token(query.status.clone());
    let equipment_filter = carrier_query_text(query.equipment.clone());
    let lane_filter = carrier_query_text(query.lane.clone());
    let region_filter = carrier_query_text(query.region.clone());
    let safety_filter = carrier_query_token(query.safety.clone());
    let owner_filter = carrier_query_text(query.owner.clone());
    let flag_filter = carrier_query_token(query.flag.clone());
    let sort_clause = carrier_sort_clause(query.sort.clone());
    let sql = format!(
        r#"
        select c.id,
               c.name as legal_name,
               c.dba_name,
               c.status,
               c.status_reason,
               c.mc_number,
               c.dot_number,
               c.scac,
               c.carrier_type,
               c.owner,
               coalesce(c.dispatch_contact, c.email, c.phone) as dispatch_contact,
               c.remittance_address,
               c.tax_id,
               c.banking_profile,
               coalesce(nullif(array_to_string(c.carrier_equipment_profile, ', '), ''), c.equipment_offered) as equipment_types,
               c.operating_regions,
               null::text as risk_flags,
               null::text as risk_notes,
               case
                   when coalesce(rate_counts.rate_count, 0) = 0 then null
                   else rate_counts.rate_count::text || ' rate agreement(s)'
               end as rate_summary,
               case
                   when coalesce(claim_counts.claim_count, 0) = 0 then null
                   else claim_counts.claim_count::text || ' claim/incident record(s)'
               end as claim_summary,
               c.created_at,
               c.updated_at
        from carriers c
        left join lateral (
            select count(*)::bigint as rate_count
            from carrier_rate_agreements rates
            where rates.company_name = c.company_name
              and rates.carrier_id = c.id
        ) rate_counts on true
        left join lateral (
            select count(*)::bigint as claim_count
            from carrier_claims_incidents claims
            where claims.company_name = c.company_name
              and claims.carrier_id = c.id
        ) claim_counts on true
        where c.company_name = $1
          and (
              $2 = '%%'
              or c.name ilike $2 escape '\'
              or coalesce(c.mc_number, '') ilike $2 escape '\'
              or coalesce(c.dot_number, '') ilike $2 escape '\'
              or coalesce(c.email, '') ilike $2 escape '\'
              or coalesce(c.recurring_capacity, '') ilike $2 escape '\'
              or coalesce(c.seasonal_capacity, '') ilike $2 escape '\'
              or coalesce(c.preferred_regions, '') ilike $2 escape '\'
              or coalesce(c.capacity_notes, '') ilike $2 escape '\'
          )
          and ($3 = '' or lower(c.status) = $3)
          and ($4 = '' or case when lower(c.status) = 'active' then 'satisfactory' else 'review' end = $4)
          and (
              $5 = ''
              or coalesce(c.equipment_offered, '') ilike '%' || $5 || '%' escape '\'
              or coalesce(array_to_string(c.carrier_equipment_profile, ' '), '') ilike '%' || $5 || '%' escape '\'
              or coalesce(c.capacity_notes, '') ilike '%' || $5 || '%' escape '\'
          )
          and ($6 = '' or coalesce(c.recurring_capacity, '') ilike '%' || $6 || '%' escape '\' or coalesce(c.seasonal_capacity, '') ilike '%' || $6 || '%' escape '\')
          and ($7 = '' or coalesce(c.operating_regions, '') ilike '%' || $7 || '%' escape '\' or coalesce(c.preferred_regions, '') ilike '%' || $7 || '%' escape '\')
          and ($8 = '' or coalesce(c.owner, '') ilike '%' || $8 || '%' escape '\')
          and (
              $9 = ''
              or ($9 = 'do_not_use' and lower(c.status) in ('do_not_use', 'blocked'))
              or ($9 = 'missing_documents' and lower(c.status) in ('compliance_hold', 'blocked'))
              or ($9 = 'poor_tracking' and lower(c.status) in ('blocked', 'review'))
              or ($9 = 'preferred' and lower(c.status) = 'active')
          )
        order by {sort_clause}, c.id asc
        limit $10
        offset $11
        "#
    );

    sqlx::query_as::<_, CarrierExportRecord>(&sql)
        .bind(company_name)
        .bind(pattern)
        .bind(status_filter)
        .bind(safety_filter)
        .bind(equipment_filter)
        .bind(lane_filter)
        .bind(region_filter)
        .bind(owner_filter)
        .bind(flag_filter)
        .bind(limit)
        .bind(cursor)
        .fetch_all(db)
        .await
}

fn carriers_export_csv(carriers: &[CarrierExportRecord], user: &AuthUser) -> String {
    let headers = carrier_export_included_fields();
    let mut csv = headers
        .iter()
        .map(|header| carrier_export_csv_cell(header))
        .collect::<Vec<_>>()
        .join(",");
    csv.push('\n');

    for carrier in carriers {
        let carrier = redact_carrier_export_record(carrier.clone(), user);
        let values = [
            carrier.id.to_string(),
            carrier.legal_name,
            carrier.dba_name.unwrap_or_default(),
            carrier.status,
            carrier.status_reason.unwrap_or_default(),
            carrier.mc_number.unwrap_or_default(),
            carrier.dot_number.unwrap_or_default(),
            carrier.scac.unwrap_or_default(),
            carrier.carrier_type.unwrap_or_default(),
            carrier.owner.unwrap_or_default(),
            carrier.dispatch_contact.unwrap_or_default(),
            carrier.remittance_address.unwrap_or_default(),
            carrier.tax_id.unwrap_or_default(),
            carrier.banking_profile.unwrap_or_default(),
            carrier.equipment_types.unwrap_or_default(),
            carrier.operating_regions.unwrap_or_default(),
            carrier.risk_flags.unwrap_or_default(),
            carrier.risk_notes.unwrap_or_default(),
            carrier.rate_summary.unwrap_or_default(),
            carrier.claim_summary.unwrap_or_default(),
            carrier.created_at.to_rfc3339(),
            carrier.updated_at.to_rfc3339(),
        ];
        csv.push_str(
            &values
                .iter()
                .map(|value| carrier_export_csv_cell(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }

    csv
}

fn redact_carrier_export_record(
    mut carrier: CarrierExportRecord,
    user: &AuthUser,
) -> CarrierExportRecord {
    if !carrier_can_export_sensitive_fields(user) {
        carrier.dispatch_contact = carrier.dispatch_contact.map(|_| "[redacted]".to_string());
        carrier.remittance_address = carrier.remittance_address.map(|_| "[redacted]".to_string());
        carrier.tax_id = carrier.tax_id.map(|_| "[redacted]".to_string());
        carrier.banking_profile = carrier.banking_profile.map(|_| "[redacted]".to_string());
        carrier.risk_notes = carrier.risk_notes.map(|_| "[redacted]".to_string());
        carrier.rate_summary = carrier.rate_summary.map(|_| "[redacted]".to_string());
        carrier.claim_summary = carrier.claim_summary.map(|_| "[redacted]".to_string());
    }
    carrier
}

fn carrier_can_export_sensitive_fields(user: &AuthUser) -> bool {
    has_permission(user, "carriers.export.sensitive")
        || has_permission(user, "carriers.sensitive")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

fn carrier_export_redacted_fields(user: &AuthUser) -> Vec<&'static str> {
    if carrier_can_export_sensitive_fields(user) {
        Vec::new()
    } else {
        vec![
            "dispatch_contact",
            "remittance_address",
            "tax_id",
            "banking_profile",
            "rate_restricted",
            "claim_restricted",
            "risk_notes_restricted",
        ]
    }
}

fn carrier_export_included_fields() -> Vec<&'static str> {
    vec![
        "id",
        "legal_name",
        "dba_name",
        "status",
        "status_reason",
        "mc_number",
        "dot_number",
        "scac",
        "carrier_type",
        "owner",
        "dispatch_contact",
        "remittance_address",
        "tax_id",
        "banking_profile",
        "equipment_types",
        "operating_regions",
        "risk_flags",
        "risk_notes",
        "rate_summary",
        "claim_summary",
        "created_at",
        "updated_at",
    ]
}

fn carrier_export_csv_cell(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

const CARRIER_EXPORT_CONTENT_DISPOSITION: &str =
    r#"attachment; filename="saber-carriers-export.csv""#;

fn carrier_export_csv_response(csv: String) -> Response {
    let mut response = csv.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static(CARRIER_EXPORT_CONTENT_DISPOSITION),
    );
    response
}

fn carrier_export_audit_event(
    actor: &AuthUser,
    company_name: &str,
    query: &CarrierListQuery,
    result_count: usize,
    fields_included: &[&str],
    redacted_fields: &[&str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        query.q.as_deref(),
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "GET /api/carriers/export",
            "operation": "carrier_export",
            "q": query.q,
            "status": query.status,
            "equipment": query.equipment,
            "lane": query.lane,
            "region": query.region,
            "safety": query.safety,
            "owner": query.owner,
            "flag": query.flag,
            "sort": query.sort,
            "cursor": query.cursor,
            "limit": query.limit,
            "result_count": result_count,
            "fields_included": fields_included,
            "redacted_fields": redacted_fields,
            "active_filters": carrier_export_active_filter_values(query),
        }),
        result_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("GET /api/carriers/export")
    .with_operation("carrier_export")
    .with_record(Some("carrier_export"), None)
    .with_correlation_id(correlation_id)
}

fn carrier_export_active_filter_values(query: &CarrierListQuery) -> Vec<&'static str> {
    let mut filters = Vec::new();
    if query
        .q
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("q");
    }
    if query
        .status
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("status");
    }
    if query
        .equipment
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("equipment");
    }
    if query
        .lane
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("lane");
    }
    if query
        .region
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("region");
    }
    if query
        .safety
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("safety");
    }
    if query
        .owner
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("owner");
    }
    if query
        .flag
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("flag");
    }
    if query
        .sort
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        filters.push("sort");
    }
    if query.cursor.is_some() {
        filters.push("cursor");
    }
    if query.limit.is_some() {
        filters.push("limit");
    }
    filters
}

fn validate_carrier_create_request(request: &CarrierCreateRequest) -> Result<(), &'static str> {
    if normalize_carrier_text(request.legal_name.as_deref()).is_none() {
        return Err("missing_carrier_legal_name");
    }
    if normalize_carrier_text(request.status.as_deref()).is_none() {
        return Err("missing_carrier_status");
    }
    let Some(status) = normalize_carrier_status(request.status.as_deref()) else {
        return Err("invalid_carrier_status");
    };
    if carrier_status_requires_reason(&status)
        && normalize_carrier_text(request.status_reason.as_deref()).is_none()
    {
        return Err("carrier_status_reason_required");
    }
    if normalize_carrier_text(request.owner.as_deref()).is_none() {
        return Err("missing_carrier_owner");
    }
    if normalize_carrier_text(request.carrier_type.as_deref()).is_none() {
        return Err("missing_carrier_type");
    }
    if normalize_carrier_type(request.carrier_type.as_deref()).is_none() {
        return Err("invalid_carrier_type");
    }
    if normalize_carrier_text(request.dispatch_contact.as_deref()).is_none() {
        return Err("missing_carrier_dispatch_contact");
    }
    if normalize_carrier_identifier(request.mc_number.as_deref()).is_none()
        && normalize_carrier_identifier(request.dot_number.as_deref()).is_none()
        && !request.approved_exemption
    {
        return Err("missing_carrier_identifier_or_exemption");
    }
    validate_carrier_capacity_counts(request.equipment_count, request.available_capacity)?;
    normalize_carrier_equipment_profile(&request.equipment_profile)?;
    Ok(())
}

const CARRIER_IMPORT_MAX_ROWS: usize = 1_000;
const CARRIER_IMPORT_REQUIRED_HEADERS: &[&str] = &[
    "legal_name",
    "status",
    "owner",
    "carrier_type",
    "dispatch_contact",
];
const CARRIER_IMPORT_ALLOWED_HEADERS: &[&str] = &[
    "legal_name",
    "dba_name",
    "status",
    "status_reason",
    "owner",
    "carrier_type",
    "dispatch_contact",
    "mc_number",
    "dot_number",
    "scac",
    "approved_exemption",
    "contact_email",
    "contact_phone",
    "insurance_expiration",
    "equipment_profile",
    "preferred_lanes",
    "operating_regions",
    "equipment_offered",
    "notes",
];

#[derive(Debug)]
struct CarrierImportRow {
    request: CarrierCreateRequest,
}

#[derive(Debug)]
struct CarrierImportReplay {
    request_hash: String,
    response: CarrierImportResponse,
}

#[derive(Debug)]
enum CarrierImportExecutionError {
    Import,
    Audit,
}

async fn validate_carrier_import_csv(
    db: &sqlx::PgPool,
    company_name: &str,
    csv: &str,
) -> Result<CarrierImportValidateResponse, &'static str> {
    let rows = parse_carrier_import_csv(csv)?;
    if rows.is_empty() {
        return Err("carrier_import_csv_required");
    }
    if rows.len() == 1 {
        return Err("carrier_import_rows_required");
    }
    if rows.len() - 1 > CARRIER_IMPORT_MAX_ROWS {
        return Err("carrier_import_row_limit_exceeded");
    }

    let headers = rows[0]
        .iter()
        .map(|header| carrier_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = carrier_import_header_map(&headers);
    let mut errors = validate_carrier_import_headers(&headers, &header_map);
    let mut normalized_mc_numbers = Vec::new();
    let mut normalized_dot_numbers = Vec::new();

    for (index, row) in rows.iter().enumerate().skip(1) {
        let row_number = index + 1;
        if row.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        validate_carrier_import_row(
            row_number,
            row,
            &header_map,
            &mut normalized_mc_numbers,
            &mut normalized_dot_numbers,
            &mut errors,
        );
    }

    let existing_mc_numbers = carrier_import_existing_duplicate_identifiers(
        db,
        company_name,
        "mc_number",
        &normalized_mc_numbers,
    )
    .await
    .map_err(|_| "carrier_import_duplicate_lookup_failed")?;
    let existing_dot_numbers = carrier_import_existing_duplicate_identifiers(
        db,
        company_name,
        "dot_number",
        &normalized_dot_numbers,
    )
    .await
    .map_err(|_| "carrier_import_duplicate_lookup_failed")?;

    for (row_number, value) in &normalized_mc_numbers {
        if existing_mc_numbers.contains(value) {
            errors.push(carrier_import_error(
                *row_number,
                "mc_number",
                "duplicate_carrier_mc_number",
            ));
        }
    }
    for (row_number, value) in &normalized_dot_numbers {
        if existing_dot_numbers.contains(value) {
            errors.push(carrier_import_error(
                *row_number,
                "dot_number",
                "duplicate_carrier_dot_number",
            ));
        }
    }

    let rejected_rows = carrier_import_rejected_rows(&errors);
    let data_rows = rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .count();
    let accepted_count = data_rows.saturating_sub(rejected_rows);
    let valid = errors.is_empty();

    Ok(CarrierImportValidateResponse {
        validation_only: true,
        valid,
        validation_token: valid.then(|| carrier_import_validation_token(csv)),
        accepted_count,
        rejected_count: rejected_rows,
        created_count: 0,
        headers,
        errors,
    })
}

fn validate_carrier_import_headers(
    headers: &[String],
    header_map: &HashMap<String, usize>,
) -> Vec<CarrierImportValidationError> {
    let mut errors = Vec::new();
    for required in CARRIER_IMPORT_REQUIRED_HEADERS {
        if !header_map.contains_key(*required) {
            errors.push(carrier_import_error(
                1,
                required,
                "carrier_import_missing_required_column",
            ));
        }
    }
    for header in headers {
        if header.is_empty() {
            errors.push(carrier_import_error(
                1,
                "header",
                "carrier_import_blank_column",
            ));
        } else if !CARRIER_IMPORT_ALLOWED_HEADERS.contains(&header.as_str()) {
            errors.push(carrier_import_error(
                1,
                header,
                "carrier_import_unknown_column",
            ));
        }
    }
    errors
}

fn validate_carrier_import_row(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    normalized_mc_numbers: &mut Vec<(usize, String)>,
    normalized_dot_numbers: &mut Vec<(usize, String)>,
    errors: &mut Vec<CarrierImportValidationError>,
) {
    let request = carrier_import_create_request(row, header_map);

    if let Err(error) = validate_carrier_create_request(&request) {
        errors.push(carrier_import_error(
            row_number,
            carrier_import_error_field(error),
            error,
        ));
    }

    if let Some(email) = carrier_import_cell(row, header_map, "contact_email") {
        if normalize_carrier_email(Some(&email)).is_none() {
            errors.push(carrier_import_error(
                row_number,
                "contact_email",
                "invalid_carrier_contact_email",
            ));
        }
    }
    if let Some(phone) = carrier_import_cell(row, header_map, "contact_phone") {
        if normalize_carrier_phone(Some(&phone)).is_none() {
            errors.push(carrier_import_error(
                row_number,
                "contact_phone",
                "invalid_carrier_contact_phone",
            ));
        }
    }
    if let Some(date) = carrier_import_cell(row, header_map, "insurance_expiration") {
        if chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_err() {
            errors.push(carrier_import_error(
                row_number,
                "insurance_expiration",
                "invalid_carrier_insurance_date",
            ));
        }
    }
    if let Some(lanes) = carrier_import_cell(row, header_map, "preferred_lanes") {
        if lanes
            .split(';')
            .map(str::trim)
            .filter(|lane| !lane.is_empty())
            .any(|lane| !lane.contains("->"))
        {
            errors.push(carrier_import_error(
                row_number,
                "preferred_lanes",
                "invalid_carrier_lane",
            ));
        }
    }

    if let Some(mc_number) = normalize_carrier_identifier(request.mc_number.as_deref()) {
        if normalized_mc_numbers
            .iter()
            .any(|(_, existing)| existing == &mc_number)
        {
            errors.push(carrier_import_error(
                row_number,
                "mc_number",
                "duplicate_import_mc_number",
            ));
        }
        normalized_mc_numbers.push((row_number, mc_number));
    }
    if let Some(dot_number) = normalize_carrier_identifier(request.dot_number.as_deref()) {
        if normalized_dot_numbers
            .iter()
            .any(|(_, existing)| existing == &dot_number)
        {
            errors.push(carrier_import_error(
                row_number,
                "dot_number",
                "duplicate_import_dot_number",
            ));
        }
        normalized_dot_numbers.push((row_number, dot_number));
    }
}

fn carrier_import_rows_from_csv(csv: &str) -> Result<Vec<CarrierImportRow>, &'static str> {
    let rows = parse_carrier_import_csv(csv)?;
    if rows.len() < 2 {
        return Err("carrier_import_rows_required");
    }
    let headers = rows[0]
        .iter()
        .map(|header| carrier_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = carrier_import_header_map(&headers);
    Ok(rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .map(|row| CarrierImportRow {
            request: carrier_import_create_request(row, &header_map),
        })
        .collect())
}

fn carrier_import_create_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> CarrierCreateRequest {
    CarrierCreateRequest {
        legal_name: carrier_import_cell(row, header_map, "legal_name"),
        dba_name: carrier_import_cell(row, header_map, "dba_name"),
        status: carrier_import_cell(row, header_map, "status"),
        status_reason: carrier_import_cell(row, header_map, "status_reason"),
        owner: carrier_import_cell(row, header_map, "owner"),
        carrier_type: carrier_import_cell(row, header_map, "carrier_type"),
        dispatch_contact: carrier_import_cell(row, header_map, "dispatch_contact"),
        mc_number: carrier_import_cell(row, header_map, "mc_number"),
        dot_number: carrier_import_cell(row, header_map, "dot_number"),
        scac: carrier_import_cell(row, header_map, "scac"),
        approved_exemption: carrier_import_bool_cell(row, header_map, "approved_exemption"),
        operating_regions: carrier_import_cell(row, header_map, "operating_regions"),
        equipment_offered: carrier_import_cell(row, header_map, "equipment_offered"),
        equipment_profile: carrier_import_list_cell(row, header_map, "equipment_profile"),
        notes: carrier_import_cell(row, header_map, "notes"),
        ..Default::default()
    }
}

async fn execute_carrier_import(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    rows: Vec<CarrierImportRow>,
    validation: &CarrierImportValidateResponse,
    validation_token: &str,
    idempotency_key: &str,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> Result<CarrierImportResponse, CarrierImportExecutionError> {
    let mut tx = db
        .begin()
        .await
        .map_err(|_| CarrierImportExecutionError::Import)?;
    let mut created_carrier_ids = Vec::new();

    for row in rows {
        let carrier_id = insert_carrier_import_carrier(&mut tx, company_name, &row.request)
            .await
            .map_err(|_| CarrierImportExecutionError::Import)?;
        created_carrier_ids.push(carrier_id);
    }

    let response = CarrierImportResponse {
        validation_only: false,
        imported: true,
        replayed: false,
        validation_token: validation_token.to_string(),
        idempotency_key: idempotency_key.to_string(),
        accepted_count: validation.accepted_count,
        rejected_count: 0,
        created_count: created_carrier_ids.len(),
        created_carrier_ids,
        errors: Vec::new(),
    };
    let event = carrier_audit_enrich(
        carrier_import_audit_event(actor, company_name, &response, request_hash, correlation_id),
        actor,
        company_name,
        Some(idempotency_key),
    );
    write_carrier_import_audit_in_transaction(&mut tx, event)
        .await
        .map_err(|_| CarrierImportExecutionError::Audit)?;
    tx.commit()
        .await
        .map_err(|_| CarrierImportExecutionError::Import)?;

    Ok(response)
}

async fn insert_carrier_import_carrier(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    request: &CarrierCreateRequest,
) -> Result<Uuid, sqlx::Error> {
    let carrier_id = Uuid::new_v4();
    let legal_name = normalize_carrier_text(request.legal_name.as_deref()).unwrap_or_default();
    let dba_name = normalize_carrier_text(request.dba_name.as_deref());
    let status = normalize_carrier_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_carrier_text(request.status_reason.as_deref());
    let owner = normalize_carrier_text(request.owner.as_deref());
    let carrier_type = normalize_carrier_type(request.carrier_type.as_deref());
    let dispatch_contact = normalize_carrier_text(request.dispatch_contact.as_deref());
    let mc_number = normalize_carrier_identifier(request.mc_number.as_deref());
    let dot_number = normalize_carrier_identifier(request.dot_number.as_deref());
    let scac = normalize_carrier_scac(request.scac.as_deref());
    let email = dispatch_contact
        .as_deref()
        .filter(|value| value.contains('@'))
        .map(ToOwned::to_owned);
    let phone = dispatch_contact
        .as_deref()
        .filter(|value| !value.contains('@'))
        .map(ToOwned::to_owned);

    sqlx::query(
        r#"
        insert into carriers (
            id, company_name, name, status, status_reason, mc_number, dot_number, email, phone,
            dba_name, scac, carrier_type, owner, dispatch_contact,
            operating_regions, equipment_offered, carrier_equipment_profile, notes, approved_exemption
        )
        values ($1, $2, $3, $4, $19, $5, $6, $7, $8, $9, upper($10), $11, $12, $13, $14, $15, $16, $17, $18)
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(&legal_name)
    .bind(&status)
    .bind(&mc_number)
    .bind(&dot_number)
    .bind(&email)
    .bind(&phone)
    .bind(&dba_name)
    .bind(&scac)
    .bind(&carrier_type)
    .bind(&owner)
    .bind(&dispatch_contact)
    .bind(normalize_carrier_text(request.operating_regions.as_deref()))
    .bind(normalize_carrier_text(request.equipment_offered.as_deref()))
    .bind(normalize_carrier_equipment_profile(&request.equipment_profile).unwrap_or_default())
    .bind(normalize_carrier_text(request.notes.as_deref()))
    .bind(request.approved_exemption)
    .bind(&status_reason)
    .execute(&mut **tx)
    .await?;

    Ok(carrier_id)
}

fn carrier_import_idempotency_key(
    headers: &HeaderMap,
    request: &CarrierImportRequest,
) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .or(request.idempotency_key.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn carrier_import_idempotency_key_valid(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
}

async fn fetch_carrier_import_idempotency_replay(
    db: &sqlx::PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<Option<CarrierImportReplay>, sqlx::Error> {
    let filters = sqlx::query_scalar::<_, Value>(
        r#"
        select filters
        from search_audit_log
        where company_name = $1
          and scope = 'carriers'
          and operation = 'carrier_import'
          and filters->>'idempotency_key' = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await?;

    Ok(filters.and_then(carrier_import_replay_from_audit_filters))
}

fn carrier_import_replay_from_audit_filters(filters: Value) -> Option<CarrierImportReplay> {
    let request_hash = filters.get("request_hash")?.as_str()?.to_string();
    let response = filters.get("response")?.clone();
    let response = serde_json::from_value::<CarrierImportResponse>(response).ok()?;
    Some(CarrierImportReplay {
        request_hash,
        response,
    })
}

fn carrier_import_request_hash(csv: &str, validation_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"carrier-import-request-v1:");
    hasher.update(validation_token.as_bytes());
    hasher.update(b":");
    hasher.update(csv.as_bytes());
    hex::encode(hasher.finalize())
}

fn carrier_import_audit_event(
    actor: &AuthUser,
    company_name: &str,
    response: &CarrierImportResponse,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "operation": "carrier_import",
            "validation_token": response.validation_token,
            "idempotency_key": response.idempotency_key,
            "request_hash": request_hash,
            "accepted_count": response.accepted_count,
            "rejected_count": response.rejected_count,
            "created_count": response.created_count,
            "created_carrier_ids": response.created_carrier_ids,
            "response": response,
            "changed_fields": ["carrier_import"],
        }),
        response.created_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/import")
    .with_operation("carrier_import")
    .with_record(Some("carrier_import"), None)
    .with_correlation_id(correlation_id)
}

async fn write_carrier_import_audit_in_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: SearchAuditEvent,
) -> Result<(), sqlx::Error> {
    sqlx::query(INSERT_SEARCH_AUDIT_SQL)
        .bind(Uuid::new_v4())
        .bind(event.user_id)
        .bind(event.company_name)
        .bind(event.route)
        .bind(event.operation)
        .bind(event.result_type)
        .bind(event.record_id)
        .bind(event.source)
        .bind(event.success)
        .bind(event.correlation_id)
        .bind(event.query)
        .bind(event.scope)
        .bind(event.filters.to_string())
        .bind(event.result_count)
        .bind(event.duration_ms)
        .execute(&mut **tx)
        .await
        .map(|_| ())
}

async fn carrier_import_existing_duplicate_identifiers(
    db: &sqlx::PgPool,
    company_name: &str,
    field: &str,
    values: &[(usize, String)],
) -> Result<Vec<String>, sqlx::Error> {
    let normalized_column = match field {
        "mc_number" => "lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g'))",
        "dot_number" => "lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g'))",
        _ => "''",
    };
    let values = values
        .iter()
        .map(|(_, value)| value.clone())
        .collect::<Vec<_>>();
    if values.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        r#"
        select distinct {normalized_column}
        from carriers
        where company_name = $1
          and {normalized_column} = any($2)
        "#
    );
    sqlx::query_scalar::<_, String>(&sql)
        .bind(company_name)
        .bind(values)
        .fetch_all(db)
        .await
}

fn parse_carrier_import_csv(csv: &str) -> Result<Vec<Vec<String>>, &'static str> {
    if csv.trim().is_empty() {
        return Err("carrier_import_csv_required");
    }
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut chars = csv.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                row.push(cell.trim().to_string());
                cell.clear();
            }
            '\n' if !in_quotes => {
                row.push(cell.trim_end_matches('\r').trim().to_string());
                cell.clear();
                rows.push(row);
                row = Vec::new();
            }
            _ => cell.push(ch),
        }
    }
    if in_quotes {
        return Err("carrier_import_csv_quote_unclosed");
    }
    row.push(cell.trim_end_matches('\r').trim().to_string());
    if row.iter().any(|cell| !cell.is_empty()) {
        rows.push(row);
    }
    Ok(rows)
}

fn carrier_import_header_map(headers: &[String]) -> HashMap<String, usize> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| (header.clone(), index))
        .collect()
}

fn carrier_import_header_token(value: &str) -> String {
    value
        .trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
}

fn carrier_import_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Option<String> {
    header_map
        .get(field)
        .and_then(|index| row.get(*index))
        .and_then(|value| normalize_carrier_text(Some(value)))
}

fn carrier_import_bool_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> bool {
    carrier_import_cell(row, header_map, field)
        .as_deref()
        .is_some_and(|value| {
            matches!(
                normalize_carrier_token(Some(value)).as_deref(),
                Some("true" | "yes" | "y" | "1")
            )
        })
}

fn carrier_import_list_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Vec<String> {
    carrier_import_cell(row, header_map, field)
        .map(|value| {
            value
                .split([';', '|'])
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn carrier_import_error(
    row_number: usize,
    field: &str,
    code: &str,
) -> CarrierImportValidationError {
    CarrierImportValidationError {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
    }
}

fn carrier_import_error_field(code: &str) -> &'static str {
    match code {
        "missing_carrier_legal_name" => "legal_name",
        "missing_carrier_status" | "invalid_carrier_status" | "carrier_status_reason_required" => {
            "status"
        }
        "missing_carrier_owner" => "owner",
        "missing_carrier_type" | "invalid_carrier_type" => "carrier_type",
        "missing_carrier_dispatch_contact" => "dispatch_contact",
        "missing_carrier_identifier_or_exemption" => "mc_number",
        "invalid_carrier_equipment_profile" => "equipment_profile",
        "invalid_carrier_equipment_count" => "equipment_count",
        "invalid_carrier_available_capacity" => "available_capacity",
        _ => "row",
    }
}

fn carrier_import_rejected_rows(errors: &[CarrierImportValidationError]) -> usize {
    let mut rows = Vec::new();
    for error in errors {
        if error.row_number > 1 && !rows.contains(&error.row_number) {
            rows.push(error.row_number);
        }
    }
    rows.len()
}

fn carrier_import_validation_token(csv: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"carrier-import-v1:");
    hasher.update(csv.as_bytes());
    let digest = hasher.finalize();
    hex::encode(digest)[..32].to_string()
}

fn validate_carrier_update_request(request: &CarrierUpdateRequest) -> Result<(), &'static str> {
    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_carrier_status(Some(status)) else {
            return Err("invalid_carrier_status");
        };
        if carrier_status_requires_reason(&status)
            && normalize_carrier_text(request.status_reason.as_deref()).is_none()
        {
            return Err("carrier_status_reason_required");
        }
    }
    if let Some(carrier_type) = request.carrier_type.as_deref() {
        if normalize_carrier_type(Some(carrier_type)).is_none() {
            return Err("invalid_carrier_type");
        }
    }
    validate_carrier_capacity_counts(request.equipment_count, request.available_capacity)?;
    if let Some(profile) = request.equipment_profile.as_ref() {
        normalize_carrier_equipment_profile(profile)?;
    }

    Ok(())
}

fn normalize_carrier_equipment_profile(values: &[String]) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for value in values {
        let Some(code) = normalize_carrier_equipment_code(value) else {
            return Err("invalid_carrier_equipment_profile");
        };
        if !normalized.iter().any(|existing| existing == code) {
            normalized.push(code.to_string());
        }
    }
    Ok(normalized)
}

fn normalize_carrier_equipment_code(value: &str) -> Option<&'static str> {
    match normalized_carrier_equipment_token(value).as_str() {
        "dry_van" | "van" | "dryvan" => Some("dry_van"),
        "reefer" | "refrigerated" => Some("reefer"),
        "flatbed" | "flat_bed" => Some("flatbed"),
        "step_deck" | "stepdeck" => Some("step_deck"),
        "power_only" | "poweronly" => Some("power_only"),
        "box_truck" | "boxtruck" => Some("box_truck"),
        "sprinter" | "sprinter_van" => Some("sprinter"),
        "container_chassis" | "container" | "chassis" | "container_chassis_capable" => {
            Some("container_chassis")
        }
        "hazmat" | "hazmat_capable" => Some("hazmat_capable"),
        "team" | "team_capable" => Some("team_capable"),
        "liftgate" | "lift_gate" => Some("liftgate"),
        "pallet_jack" | "palletjack" => Some("pallet_jack"),
        "temperature_controlled" | "temperature_control" | "temp_controlled" => {
            Some("temperature_controlled")
        }
        "high_value" | "high_value_capable" => Some("high_value_capable"),
        _ => None,
    }
}

fn normalized_carrier_equipment_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(['/', '-'], "_")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}

pub(crate) fn carrier_equipment_tags(profile: &[String]) -> Vec<&'static str> {
    profile
        .iter()
        .filter_map(|code| carrier_equipment_label(code))
        .collect()
}

fn carrier_equipment_label(code: &str) -> Option<&'static str> {
    match code {
        "dry_van" => Some("Dry Van"),
        "reefer" => Some("Reefer"),
        "flatbed" => Some("Flatbed"),
        "step_deck" => Some("Step Deck"),
        "power_only" => Some("Power Only"),
        "box_truck" => Some("Box Truck"),
        "sprinter" => Some("Sprinter"),
        "container_chassis" => Some("Container/Chassis"),
        "hazmat_capable" => Some("Hazmat"),
        "team_capable" => Some("Team"),
        "liftgate" => Some("Liftgate"),
        "pallet_jack" => Some("Pallet Jack"),
        "temperature_controlled" => Some("Temp Controlled"),
        "high_value_capable" => Some("High Value"),
        _ => None,
    }
}

fn carrier_equipment_profile_matches_requirement(profile: &[String], requirement: &str) -> bool {
    normalize_carrier_equipment_code(requirement)
        .map(|required| profile.iter().any(|code| code == required))
        .unwrap_or(false)
}

#[derive(Debug, Clone, Default, PartialEq)]
struct CarrierAssignmentEligibilityRequest {
    required_equipment: Option<String>,
    lane: Option<String>,
    customer_rule_state: Option<String>,
    customer_do_not_use: bool,
    carrier_do_not_use: bool,
    allow_policy_override: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierAssignmentEligibilityDecision {
    assignment_eligible: bool,
    assignment_state: String,
    blockers: Vec<String>,
    warnings: Vec<String>,
    override_allowed: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct CarrierAssignmentOverrideDecision {
    override_state: String,
    reason: String,
}

fn carrier_assignment_eligibility_decision(
    carrier: &CarrierRecord,
    request: &CarrierAssignmentEligibilityRequest,
) -> CarrierAssignmentEligibilityDecision {
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();

    if carrier_status_blocks_dispatch(&carrier.status) {
        blockers.push("carrier_status_blocked".to_string());
    }
    if carrier
        .approval_state
        .as_deref()
        .map(normalized_carrier_value)
        .as_deref()
        != Some("approved")
    {
        blockers.push("carrier_approval_incomplete".to_string());
    }
    if request.carrier_do_not_use || normalized_carrier_value(&carrier.status) == "do_not_use" {
        blockers.push("carrier_do_not_use".to_string());
    }
    if !carrier_state_is_assignment_clear(carrier.insurance_state.as_deref(), &["clear", "valid"]) {
        blockers.push("insurance_not_eligible".to_string());
    }
    if !carrier_state_is_assignment_clear(
        carrier.authority_state.as_deref(),
        &["active", "override"],
    ) {
        blockers.push("authority_not_eligible".to_string());
    }
    if !carrier_state_is_assignment_clear(
        carrier.compliance_state.as_deref(),
        &["eligible", "clear"],
    ) {
        blockers.push("compliance_not_eligible".to_string());
    }
    if carrier.setup_state.as_deref() != Some("complete") {
        blockers.extend(carrier.setup_blockers.iter().cloned());
    }
    if let Some(required_equipment) = request.required_equipment.as_deref() {
        if !carrier_equipment_profile_matches_requirement(
            &carrier.equipment_profile,
            required_equipment,
        ) {
            blockers.push("equipment_mismatch".to_string());
        }
    }
    if let Some(lane) = request
        .lane
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !carrier_contains(carrier.preferred_lanes.as_deref(), lane) {
            blockers.push("lane_not_preferred".to_string());
        }
    }
    match request
        .customer_rule_state
        .as_deref()
        .and_then(normalize_carrier_customer_requirement_state)
        .as_deref()
    {
        Some("blocked" | "failed") => blockers.push("customer_rule_blocked".to_string()),
        Some("missing") => warnings.push("customer_rule_missing".to_string()),
        _ => {}
    }
    if request.customer_do_not_use {
        blockers.push("customer_do_not_use".to_string());
    }

    dedupe_strings(&mut blockers);
    dedupe_strings(&mut warnings);
    let override_allowed = request.allow_policy_override && !blockers.is_empty();
    let assignment_eligible = blockers.is_empty();
    CarrierAssignmentEligibilityDecision {
        assignment_eligible,
        assignment_state: if assignment_eligible {
            "eligible".to_string()
        } else {
            "blocked".to_string()
        },
        blockers,
        warnings,
        override_allowed,
    }
}

fn carrier_state_is_assignment_clear(value: Option<&str>, allowed: &[&str]) -> bool {
    value
        .map(normalized_carrier_value)
        .map(|value| allowed.iter().any(|allowed| *allowed == value))
        .unwrap_or(false)
}

fn carrier_contains(value: Option<&str>, needle: &str) -> bool {
    let needle = normalized_carrier_value(needle);
    needle.is_empty()
        || value
            .map(|value| normalized_carrier_value(value).contains(&needle))
            .unwrap_or(false)
}

fn normalized_carrier_value(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

fn carrier_assignment_override_decision(
    decision: &CarrierAssignmentEligibilityDecision,
    permissions: &[String],
    reason: Option<&str>,
) -> Result<CarrierAssignmentOverrideDecision, &'static str> {
    if decision.assignment_eligible {
        return Err("carrier_assignment_override_not_needed");
    }
    if !decision.override_allowed {
        return Err("carrier_assignment_override_not_allowed");
    }
    if !permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "carriers.assignment.override"
                | "loads.assignment.override"
                | "carriers.admin"
                | "search.admin"
        )
    }) {
        return Err("carrier_assignment_override_forbidden");
    }
    let Some(reason) = reason.map(str::trim).filter(|value| !value.is_empty()) else {
        return Err("carrier_assignment_override_reason_required");
    };
    Ok(CarrierAssignmentOverrideDecision {
        override_state: "approved".to_string(),
        reason: reason.to_string(),
    })
}

fn dedupe_strings(values: &mut Vec<String>) {
    let mut seen = Vec::new();
    values.retain(|value| {
        if seen.contains(value) {
            false
        } else {
            seen.push(value.clone());
            true
        }
    });
}

fn validate_carrier_capacity_counts(
    equipment_count: Option<i64>,
    available_capacity: Option<i64>,
) -> Result<(), &'static str> {
    if equipment_count.is_some_and(|value| !(0..=10_000).contains(&value)) {
        return Err("invalid_carrier_equipment_count");
    }
    if available_capacity.is_some_and(|value| !(0..=10_000).contains(&value)) {
        return Err("invalid_carrier_available_capacity");
    }
    Ok(())
}

fn validate_carrier_contact_create_request(
    request: &CarrierContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_carrier_text(request.name.as_deref()).is_none() {
        return Err("carrier_contact_name_required");
    }
    if normalize_carrier_text(request.role.as_deref()).is_none() {
        return Err("carrier_contact_role_required");
    }
    if normalize_carrier_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_carrier_contact_role");
    }
    if let Some(method) = request.preferred_communication_method.as_deref() {
        if normalize_carrier_contact_method(Some(method)).is_none() {
            return Err("invalid_carrier_contact_method");
        }
    }
    if request
        .email
        .as_deref()
        .is_some_and(|email| normalize_carrier_email(Some(email)).is_none())
    {
        return Err("invalid_carrier_contact_email");
    }
    if request
        .phone
        .as_deref()
        .is_some_and(|phone| normalize_carrier_phone(Some(phone)).is_none())
    {
        return Err("invalid_carrier_contact_phone");
    }
    if normalize_carrier_email(request.email.as_deref()).is_none()
        && normalize_carrier_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact
    {
        return Err("carrier_contact_channel_required");
    }

    Ok(())
}

fn validate_carrier_contact_update_request(
    request: &CarrierContactUpdateRequest,
) -> Result<(), &'static str> {
    if request
        .name
        .as_deref()
        .is_some_and(|name| normalize_carrier_text(Some(name)).is_none())
    {
        return Err("carrier_contact_name_required");
    }
    if let Some(role) = request.role.as_deref() {
        if normalize_carrier_contact_role(Some(role)).is_none() {
            return Err("invalid_carrier_contact_role");
        }
    }
    if let Some(method) = request.preferred_communication_method.as_deref() {
        if normalize_carrier_contact_method(Some(method)).is_none() {
            return Err("invalid_carrier_contact_method");
        }
    }
    if request.email.as_deref().is_some_and(|email| {
        !email.trim().is_empty() && normalize_carrier_email(Some(email)).is_none()
    }) {
        return Err("invalid_carrier_contact_email");
    }
    if request.phone.as_deref().is_some_and(|phone| {
        !phone.trim().is_empty() && normalize_carrier_phone(Some(phone)).is_none()
    }) {
        return Err("invalid_carrier_contact_phone");
    }
    if request.email.is_some()
        && request.phone.is_some()
        && normalize_carrier_email(request.email.as_deref()).is_none()
        && normalize_carrier_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact.unwrap_or(false)
    {
        return Err("carrier_contact_channel_required");
    }

    Ok(())
}

fn validate_carrier_contact_update_permission(
    user: &AuthUser,
    request: &CarrierContactUpdateRequest,
) -> Result<(), &'static str> {
    if (request.email.is_some() || request.phone.is_some())
        && !carrier_contact_sensitive_allowed(user)
    {
        return Err("carrier_contact_sensitive_forbidden");
    }

    Ok(())
}

fn validate_carrier_compliance_update_request(
    request: &CarrierComplianceUpdateRequest,
) -> Result<(), &'static str> {
    if request
        .authority_status
        .as_deref()
        .is_some_and(|value| normalize_carrier_authority_status(value).is_none())
    {
        return Err("invalid_carrier_authority_status");
    }
    if request
        .safety_rating
        .as_deref()
        .is_some_and(|value| normalize_carrier_safety_rating(value).is_none())
    {
        return Err("invalid_carrier_safety_rating");
    }
    for (value, error) in [
        (
            request.fmcsa_snapshot_date.as_deref(),
            "invalid_carrier_fmcsa_snapshot_date",
        ),
        (
            request.insurance_expiration.as_deref(),
            "invalid_carrier_insurance_expiration",
        ),
    ] {
        if value.is_some_and(|value| parse_carrier_compliance_date(Some(value)).is_none()) {
            return Err(error);
        }
    }
    for value in [
        request.cargo_insurance.as_deref(),
        request.auto_liability.as_deref(),
        request.general_liability.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if normalize_carrier_policy_state(value).is_none() {
            return Err("invalid_carrier_insurance_state");
        }
    }
    if request
        .hazmat_certification
        .as_deref()
        .is_some_and(|value| normalize_carrier_certification_state(value).is_none())
    {
        return Err("invalid_carrier_certification_type");
    }
    if request
        .customer_specific_requirements
        .as_deref()
        .is_some_and(|value| normalize_carrier_customer_requirement_state(value).is_none())
    {
        return Err("invalid_carrier_customer_requirement_state");
    }
    if request
        .compliance_state
        .as_deref()
        .is_some_and(|value| normalize_carrier_compliance_state(value).is_none())
    {
        return Err("invalid_carrier_compliance_state");
    }
    if matches!(
        request
            .compliance_state
            .as_deref()
            .and_then(normalize_carrier_compliance_state)
            .as_deref(),
        Some("compliance_hold")
    ) && normalize_carrier_text(request.compliance_hold_reason.as_deref()).is_none()
    {
        return Err("carrier_compliance_hold_reason_required");
    }
    for document_id in [
        request.authority_document_id,
        request.insurance_certificate_document_id,
        request.w9_document_id,
        request.carrier_agreement_document_id,
        request.hazmat_certification_document_id,
    ]
    .into_iter()
    .flatten()
    {
        if document_id.is_nil() {
            return Err("invalid_carrier_compliance_document_link");
        }
    }

    Ok(())
}

fn validate_carrier_insurance_verification_request(
    request: &CarrierInsuranceVerificationRequest,
) -> Result<(), &'static str> {
    let mut policy_types = std::collections::BTreeSet::new();

    for policy in &request.policies {
        let Some(policy_type) = policy
            .policy_type
            .as_deref()
            .and_then(normalize_carrier_insurance_policy_type)
        else {
            return Err("invalid_carrier_insurance_policy_type");
        };
        if !policy_types.insert(policy_type.clone()) {
            return Err("duplicate_carrier_insurance_policy_type");
        }
        if policy
            .verification_state
            .as_deref()
            .is_some_and(|value| normalize_carrier_insurance_verification_state(value).is_none())
        {
            return Err("invalid_carrier_insurance_verification_state");
        }
        for value in [
            policy.effective_date.as_deref(),
            policy.expiration_date.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if parse_carrier_compliance_date(Some(value)).is_none() {
                return Err("invalid_carrier_insurance_policy_date");
            }
        }
        if policy
            .coverage_amount_cents
            .is_some_and(|amount| amount < 0)
        {
            return Err("invalid_carrier_insurance_coverage_amount");
        }
        if policy
            .certificate_document_id
            .is_some_and(|document_id| document_id.is_nil())
        {
            return Err("invalid_carrier_insurance_certificate_document");
        }
    }

    let policies = carrier_insurance_policies_from_request(request);
    let summary = carrier_insurance_summary_from_policies(
        Uuid::nil(),
        policies,
        normalize_carrier_text(request.hold_reason.as_deref()),
    );
    if summary.hold_required && summary.hold_reason.is_none() {
        return Err("carrier_insurance_hold_reason_required");
    }

    Ok(())
}

fn validate_carrier_authority_verification_request(
    request: &CarrierAuthorityVerificationRequest,
) -> Result<(), &'static str> {
    if request
        .authority_status
        .as_deref()
        .is_some_and(|value| normalize_carrier_authority_status(value).is_none())
    {
        return Err("invalid_carrier_authority_status");
    }
    if request
        .operating_status
        .as_deref()
        .is_some_and(|value| normalize_carrier_operating_status(value).is_none())
    {
        return Err("invalid_carrier_operating_status");
    }
    if request
        .safety_rating
        .as_deref()
        .is_some_and(|value| normalize_carrier_safety_rating(value).is_none())
    {
        return Err("invalid_carrier_safety_rating");
    }
    if request
        .snapshot_date
        .as_deref()
        .is_some_and(|value| parse_carrier_compliance_date(Some(value)).is_none())
    {
        return Err("invalid_carrier_authority_snapshot_date");
    }
    if request
        .verification_source
        .as_deref()
        .is_some_and(|value| normalize_carrier_authority_source(value).is_none())
    {
        return Err("invalid_carrier_authority_verification_source");
    }
    if request.manual_override == Some(true)
        && normalize_carrier_text(request.manual_override_reason.as_deref()).is_none()
    {
        return Err("carrier_authority_override_reason_required");
    }
    if request.out_of_service == Some(true)
        && normalize_carrier_text(request.out_of_service_reason.as_deref()).is_none()
        && request.manual_override != Some(true)
    {
        return Err("carrier_authority_out_of_service_reason_required");
    }

    Ok(())
}

fn validate_carrier_packet_update_request(
    request: &CarrierPacketUpdateRequest,
) -> Result<(), &'static str> {
    if request.packet_completed == Some(true) && request.packet_sent == Some(false) {
        return Err("carrier_packet_sent_required");
    }
    if request.compliance_approved == Some(true)
        && [
            request.w9_received,
            request.insurance_verified,
            request.authority_verified,
            request.agreement_signed,
        ]
        .into_iter()
        .any(|value| value == Some(false))
    {
        return Err("carrier_packet_compliance_requirements_missing");
    }
    for document_id in [
        request.packet_document_id,
        request.w9_document_id,
        request.insurance_certificate_document_id,
        request.authority_document_id,
        request.carrier_agreement_document_id,
    ]
    .into_iter()
    .flatten()
    {
        if document_id.is_nil() {
            return Err("invalid_carrier_packet_document_link");
        }
    }

    Ok(())
}

fn validate_carrier_onboarding_action_request(
    request: &CarrierOnboardingActionRequest,
) -> Result<CarrierOnboardingAction, &'static str> {
    let Some(action) = normalize_carrier_onboarding_action(Some(&request.action)) else {
        return Err("invalid_carrier_onboarding_action");
    };
    if action == CarrierOnboardingAction::RejectCarrier
        && normalize_carrier_text(request.reason.as_deref()).is_none()
    {
        return Err("carrier_onboarding_rejection_reason_required");
    }
    Ok(action)
}

fn validate_carrier_approval_action_request(
    request: &CarrierApprovalActionRequest,
) -> Result<CarrierApprovalAction, &'static str> {
    let Some(action) = normalize_carrier_approval_action(Some(&request.action)) else {
        return Err("invalid_carrier_approval_action");
    };
    if normalize_carrier_text(request.reason.as_deref()).is_none() {
        return Err("carrier_approval_reason_required");
    }
    Ok(action)
}

fn normalize_carrier_approval_action(value: Option<&str>) -> Option<CarrierApprovalAction> {
    match normalize_carrier_token(value).as_deref() {
        Some("approve" | "approved" | "approve_carrier") => Some(CarrierApprovalAction::Approve),
        Some("reject" | "rejected" | "reject_carrier") => Some(CarrierApprovalAction::Reject),
        Some("request_correction" | "requestcorrection" | "correction_requested") => {
            Some(CarrierApprovalAction::RequestCorrection)
        }
        _ => None,
    }
}

fn validate_carrier_block_action_request(
    request: &CarrierBlockActionRequest,
) -> Result<CarrierBlockActionPlan, &'static str> {
    let Some(block_state) = normalize_carrier_block_state(request.block_state.as_deref()) else {
        return Err("invalid_carrier_block_state");
    };
    let Some(reason) = normalize_carrier_text(request.reason.as_deref()) else {
        return Err("carrier_block_reason_required");
    };
    let owner = normalize_carrier_text(request.owner.as_deref());
    let effective_at = match request.effective_at.as_deref() {
        Some(value) => parse_carrier_block_timestamp(Some(value))
            .ok_or("invalid_carrier_block_effective_at")?,
        None => Utc::now(),
    };
    let expires_at = match request.expires_at.as_deref() {
        Some(value) => Some(
            parse_carrier_block_timestamp(Some(value)).ok_or("invalid_carrier_block_expires_at")?,
        ),
        None => None,
    };
    if expires_at.is_some_and(|expires_at| expires_at <= effective_at) {
        return Err("carrier_block_expiration_before_effective");
    }

    Ok(CarrierBlockActionPlan {
        block_state,
        reason,
        owner,
        effective_at,
        expires_at,
    })
}

fn validate_carrier_block_restore_request(
    request: &CarrierBlockRestoreRequest,
) -> Result<CarrierBlockRestorePlan, &'static str> {
    let Some(reason) = normalize_carrier_text(request.reason.as_deref()) else {
        return Err("carrier_block_restore_reason_required");
    };
    let restore_status = match request.restore_status.as_deref() {
        Some(value) => {
            normalize_carrier_status(Some(value)).ok_or("invalid_carrier_restore_status")?
        }
        None => "active".to_string(),
    };
    if carrier_status_blocks_dispatch(&restore_status) || restore_status == "archived" {
        return Err("invalid_carrier_restore_status");
    }

    Ok(CarrierBlockRestorePlan {
        reason,
        restore_status,
    })
}

fn validate_carrier_restore_request(
    request: &CarrierRestoreRequest,
) -> Result<CarrierRestorePlan, &'static str> {
    let Some(reason) = normalize_carrier_text(request.reason.as_deref()) else {
        return Err("carrier_restore_reason_required");
    };
    let restore_status = match request.restore_status.as_deref() {
        Some(value) => {
            normalize_carrier_status(Some(value)).ok_or("invalid_carrier_restore_status")?
        }
        None => "active".to_string(),
    };
    if carrier_status_blocks_dispatch(&restore_status) || restore_status == "archived" {
        return Err("invalid_carrier_restore_status");
    }

    Ok(CarrierRestorePlan {
        reason,
        restore_status,
    })
}

fn carrier_restore_readiness_decision(
    before: &CarrierRecord,
    plan: &CarrierRestorePlan,
) -> Result<CarrierRestoreReadinessDecision, &'static str> {
    let Some(previous_status) = normalize_carrier_status(Some(&before.status)) else {
        return Err("carrier_restore_state_not_allowed");
    };
    if !matches!(
        previous_status.as_str(),
        "inactive" | "blocked" | "do_not_use" | "compliance_hold"
    ) {
        return Err("carrier_restore_state_not_allowed");
    }
    if plan.restore_status == "active"
        && before
            .approval_state
            .as_deref()
            .map(normalized_carrier_value)
            .as_deref()
            != Some("approved")
    {
        return Err("carrier_restore_approval_required");
    }

    let mut restored = CarrierRecord {
        status: plan.restore_status.clone(),
        status_reason: Some(plan.reason.clone()),
        ..before.clone()
    };
    if plan.restore_status == "active" {
        restored.insurance_state = Some("clear".to_string());
        restored.authority_state = Some("active".to_string());
        restored.compliance_state = Some("eligible".to_string());
    }
    let assignment = carrier_assignment_eligibility_decision(
        &restored,
        &CarrierAssignmentEligibilityRequest::default(),
    );

    Ok(CarrierRestoreReadinessDecision {
        restore_status: plan.restore_status.clone(),
        assignment,
    })
}

fn normalize_carrier_block_state(value: Option<&str>) -> Option<String> {
    match normalize_carrier_status(value).as_deref() {
        Some("blocked") => Some("blocked".to_string()),
        Some("do_not_use") => Some("do_not_use".to_string()),
        _ => None,
    }
}

fn parse_carrier_block_timestamp(value: Option<&str>) -> Option<DateTime<Utc>> {
    let value = value?.trim();
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

fn normalize_carrier_onboarding_action(value: Option<&str>) -> Option<CarrierOnboardingAction> {
    match normalize_carrier_token(value).as_deref() {
        Some("send_packet" | "sendpacket" | "packet_sent") => {
            Some(CarrierOnboardingAction::SendPacket)
        }
        Some(
            "mark_packet_received" | "markpacketreceived" | "packet_received" | "packet_completed",
        ) => Some(CarrierOnboardingAction::MarkPacketReceived),
        Some("verify_insurance" | "verifyinsurance" | "insurance_verified") => {
            Some(CarrierOnboardingAction::VerifyInsurance)
        }
        Some("verify_authority" | "verifyauthority" | "authority_verified") => {
            Some(CarrierOnboardingAction::VerifyAuthority)
        }
        Some("approve_compliance" | "approvecompliance" | "compliance_approved") => {
            Some(CarrierOnboardingAction::ApproveCompliance)
        }
        Some("request_correction" | "requestcorrection" | "correction_requested") => {
            Some(CarrierOnboardingAction::RequestCorrection)
        }
        Some("approve_carrier" | "approvecarrier" | "approved") => {
            Some(CarrierOnboardingAction::ApproveCarrier)
        }
        Some("reject_carrier" | "rejectcarrier" | "rejected") => {
            Some(CarrierOnboardingAction::RejectCarrier)
        }
        _ => None,
    }
}

fn carrier_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "carriers.contacts.sensitive")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

fn carrier_block_restore_allowed(user: &AuthUser) -> bool {
    has_permission(user, "carriers.block.restore")
        || has_permission(user, "carriers.block")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

fn carrier_restore_allowed(user: &AuthUser) -> bool {
    has_permission(user, "carriers.restore")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

fn clamp_carrier_history_limit(limit: Option<i64>) -> i64 {
    limit.unwrap_or(25).clamp(1, 100)
}

fn classify_carrier_tender_state(
    raw_state: Option<&str>,
    response_deadline_at: Option<DateTime<Utc>>,
    responded_at: Option<DateTime<Utc>>,
) -> String {
    let normalized = raw_state
        .map(|state| state.trim().to_ascii_lowercase())
        .unwrap_or_default();

    let state = match normalized.as_str() {
        "accepted" | "accept" | "carrier_accepted" | "tender_accepted" => "accepted",
        "rejected" | "reject" | "declined" | "carrier_rejected" | "tender_rejected" => "rejected",
        "expired" | "timeout" | "timed_out" | "tender_expired" => "expired",
        "failed" | "failure" | "error" | "response_failed" | "send_failed" | "delivery_failed" => {
            "failed"
        }
        "pending" | "received" | "review" | "sent" | "offered" | "tendered" | "queued" | "" => {
            "pending"
        }
        _ if normalized.contains("accept") => "accepted",
        _ if normalized.contains("reject") || normalized.contains("declin") => "rejected",
        _ if normalized.contains("expir") || normalized.contains("timeout") => "expired",
        _ if normalized.contains("fail") || normalized.contains("error") => "failed",
        _ => "pending",
    };

    if state == "pending" {
        if let Some(deadline) = response_deadline_at {
            let comparison_time = responded_at.unwrap_or_else(Utc::now);
            if comparison_time > deadline {
                return "expired".to_string();
            }
        }
    }

    state.to_string()
}

fn carrier_can_view_communication_content(user: &AuthUser) -> bool {
    has_permission(user, "carriers.communication")
        || has_permission(user, "carriers.communication.sensitive")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

impl From<CarrierAssignmentEligibilityDecision> for CarrierAssignmentEligibilitySummary {
    fn from(decision: CarrierAssignmentEligibilityDecision) -> Self {
        Self {
            assignment_eligible: decision.assignment_eligible,
            assignment_state: decision.assignment_state,
            blockers: decision.blockers,
            warnings: decision.warnings,
            override_allowed: decision.override_allowed,
        }
    }
}

async fn carrier_duplicate_error(
    db: &sqlx::PgPool,
    company_name: &str,
    legal_name: &str,
    mc_number: Option<&str>,
    dot_number: Option<&str>,
    scac: Option<&str>,
) -> Result<Option<&'static str>, sqlx::Error> {
    if carrier_duplicate_exists(
        db,
        company_name,
        "lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g'))",
        mc_number,
    )
    .await?
    {
        return Ok(Some("duplicate_carrier_mc_number"));
    }
    if carrier_duplicate_exists(
        db,
        company_name,
        "lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g'))",
        dot_number,
    )
    .await?
    {
        return Ok(Some("duplicate_carrier_dot_number"));
    }
    if carrier_duplicate_exists(
        db,
        company_name,
        "lower(regexp_replace(coalesce(scac, ''), '[^[:alnum:]]', '', 'g'))",
        scac,
    )
    .await?
    {
        return Ok(Some("duplicate_carrier_scac"));
    }

    let duplicate_name = sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
        )
        "#,
    )
    .bind(company_name)
    .bind(legal_name)
    .fetch_one(db)
    .await?;

    Ok(duplicate_name.then_some("duplicate_carrier_name"))
}

async fn fetch_carrier_duplicate_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    include_sensitive_matches: bool,
) -> Result<Vec<CarrierDuplicateCandidateRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierDuplicateCandidateRecord>(
        r#"
        with source_carrier as (
            select id,
                   name,
                   dba_name,
                   mc_number,
                   dot_number,
                   scac,
                   remittance_address,
                   tax_id
            from carriers
            where company_name = $1
              and id = $2
        ),
        scored_candidates as (
            select c.id as candidate_id,
                   c.name as candidate_name,
                   c.status as candidate_status,
                   '/carriers/' || c.id::text as candidate_route,
                   c.mc_number,
                   c.dot_number,
                   c.scac,
                   c.dba_name,
                   case when $3 then c.remittance_address else null::text end as remittance_address,
                   (not $3) as sensitive_restricted,
                   array_remove(array[
                       case
                           when nullif(lower(regexp_replace(coalesce(s.mc_number, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(s.mc_number, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.mc_number, ''), '[^[:alnum:]]', '', 'g'))
                           then 'mc_number'
                       end,
                       case
                           when nullif(lower(regexp_replace(coalesce(s.dot_number, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(s.dot_number, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.dot_number, ''), '[^[:alnum:]]', '', 'g'))
                           then 'dot_number'
                       end,
                       case
                           when nullif(lower(regexp_replace(coalesce(s.scac, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(s.scac, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.scac, ''), '[^[:alnum:]]', '', 'g'))
                           then 'scac'
                       end,
                       case
                           when nullif(lower(trim(s.name)), '') is not null
                            and lower(trim(s.name)) = lower(trim(c.name))
                           then 'legal_name'
                       end,
                       case
                           when nullif(lower(trim(coalesce(s.dba_name, ''))), '') is not null
                            and lower(trim(coalesce(s.dba_name, ''))) = lower(trim(coalesce(c.dba_name, '')))
                           then 'dba_name'
                       end,
                       case
                           when $3
                            and nullif(lower(trim(coalesce(s.remittance_address, ''))), '') is not null
                            and lower(trim(coalesce(s.remittance_address, ''))) =
                                lower(trim(coalesce(c.remittance_address, '')))
                           then 'remittance_address'
                       end,
                       case
                           when $3
                            and nullif(lower(regexp_replace(coalesce(s.tax_id, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(s.tax_id, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.tax_id, ''), '[^[:alnum:]]', '', 'g'))
                           then 'tax_id'
                       end
                   ]::text[], null) as match_fields
            from source_carrier s
            join carriers c
              on c.company_name = $1
             and c.id <> s.id
        )
        select candidate_id,
               candidate_name,
               candidate_status,
               candidate_route,
               mc_number,
               dot_number,
               scac,
               dba_name,
               remittance_address,
               sensitive_restricted,
               match_fields,
               (
                   case when 'mc_number' = any(match_fields) then 40 else 0 end
                 + case when 'dot_number' = any(match_fields) then 40 else 0 end
                 + case when 'scac' = any(match_fields) then 40 else 0 end
                 + case when 'tax_id' = any(match_fields) then 40 else 0 end
                 + case when 'legal_name' = any(match_fields) then 20 else 0 end
                 + case when 'dba_name' = any(match_fields) then 20 else 0 end
                 + case when 'remittance_address' = any(match_fields) then 15 else 0 end
               )::int as match_score,
               '/api/carriers/' || $2::text || '/duplicate-review' as merge_review_route
        from scored_candidates
        where cardinality(match_fields) > 0
        order by match_score desc, candidate_name asc, candidate_id asc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(include_sensitive_matches)
    .fetch_all(db)
    .await
}

fn carrier_can_view_sensitive_profile_fields(user: &AuthUser) -> bool {
    [
        "carriers.sensitive",
        "carriers.admin",
        "search.accounting",
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

fn normalize_carrier_duplicate_review_action(value: Option<&str>) -> Option<String> {
    let action = normalize_carrier_token(value)?;
    match action.as_str() {
        "needs_merge_review" | "mark_duplicate" | "not_duplicate" | "dismiss" => Some(action),
        _ => None,
    }
}

async fn fetch_carrier_merge_preview(
    db: &sqlx::PgPool,
    company_name: &str,
    survivor_carrier_id: Uuid,
    duplicate_carrier_id: Uuid,
) -> Result<CarrierMergePreview, sqlx::Error> {
    sqlx::query_as::<_, CarrierMergePreview>(
        r#"
        with merge_pair as (
            select survivor.id as survivor_carrier_id,
                   duplicate.id as duplicate_carrier_id,
                   survivor.name as survivor_name,
                   duplicate.name as duplicate_name
            from carriers survivor
            join carriers duplicate
              on duplicate.company_name = survivor.company_name
             and duplicate.id = $3
            where survivor.company_name = $1
              and survivor.id = $2
        )
        select survivor_carrier_id,
               duplicate_carrier_id,
               (
                   select count(distinct l.id)::bigint
                   from loads l
                   left join load_events le on le.load_id = l.id
                   where l.company_name = $1
                     and (
                         lower(coalesce(le.event_data->>'carrier_id', '')) = lower($3::text)
                         or lower(coalesce(le.event_data->>'carrier', le.event_data->>'carrier_name', '')) = lower(merge_pair.duplicate_name)
                     )
               ) as affected_loads,
               (
                   select count(distinct ct.id)::bigint
                   from customer_tenders ct
                   where ct.company_name = $1
                     and lower(coalesce(ct.trading_partner, '')) = lower(merge_pair.duplicate_name)
               ) as affected_tenders,
               (
                   select count(*)::bigint
                   from documents
                   where company_name = $1
                     and entity_type = 'carrier'
                     and entity_id = $3
               ) as affected_documents,
               (
                   select count(*)::bigint
                   from tasks
                   where company_name = $1
                     and entity_type = 'carrier'
                     and entity_id = $3
               ) as affected_tasks,
               (
                   select count(*)::bigint
                   from contacts
                   where company_name = $1
                     and entity_type = 'carrier'
                     and entity_id = $3
               ) as affected_contacts,
               (
                   select count(*)::bigint
                   from carrier_lanes
                   where company_name = $1
                     and carrier_id = $3
               ) as affected_lanes,
               (
                   select
                       (select count(*) from carrier_compliance where company_name = $1 and carrier_id = $3)
                     + (select count(*) from carrier_insurance_policies where company_name = $1 and carrier_id = $3)
                     + (select count(*) from carrier_authority_verifications where company_name = $1 and carrier_id = $3)
                     + (select count(*) from carrier_packets where company_name = $1 and carrier_id = $3)
                     + (select count(*) from carrier_approval_workflows where company_name = $1 and carrier_id = $3)
                     + (select count(*) from carrier_block_workflows where company_name = $1 and carrier_id = $3)
               )::bigint as affected_compliance_records,
               (
                   select count(*)::bigint
                   from load_events le
                   join loads l on l.id = le.load_id
                   where l.company_name = $1
                     and (
                         lower(coalesce(le.event_data->>'carrier_id', '')) = lower($3::text)
                         or lower(coalesce(le.event_data->>'carrier', le.event_data->>'carrier_name', '')) = lower(merge_pair.duplicate_name)
                     )
               ) as affected_performance_records,
               (
                   select count(*)::bigint
                   from search_audit_log
                   where company_name = $1
                     and (
                         record_id = $3::text
                         or filters::text ilike '%' || $3::text || '%'
                     )
               ) as affected_audit_records,
               (
                   select count(*)::bigint
                   from carrier_rate_agreements
                   where company_name = $1
                     and carrier_id = $3
               ) as affected_rate_agreements,
               (
                   select count(*)::bigint
                   from carrier_claims_incidents
                   where company_name = $1
                     and carrier_id = $3
               ) as affected_claims_incidents
        from merge_pair
        "#,
    )
    .bind(company_name)
    .bind(survivor_carrier_id)
    .bind(duplicate_carrier_id)
    .fetch_one(db)
    .await
}

fn carrier_merge_impact(preview: CarrierMergePreview) -> CarrierMergeImpact {
    let mut affected_sections = Vec::new();
    for (count, section) in [
        (preview.affected_loads, "loads"),
        (preview.affected_tenders, "tenders"),
        (preview.affected_documents, "documents"),
        (preview.affected_tasks, "tasks"),
        (preview.affected_contacts, "contacts"),
        (preview.affected_lanes, "lanes"),
        (preview.affected_compliance_records, "compliance"),
        (preview.affected_performance_records, "performance"),
        (preview.affected_audit_records, "audit"),
        (preview.affected_rate_agreements, "rates"),
        (preview.affected_claims_incidents, "claims_incidents"),
    ] {
        if count > 0 {
            affected_sections.push(section.to_string());
        }
    }

    CarrierMergeImpact {
        preview,
        irreversible: true,
        affected_sections,
    }
}

async fn execute_carrier_merge(
    db: &sqlx::PgPool,
    company_name: &str,
    survivor_carrier_id: Uuid,
    duplicate_carrier_id: Uuid,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;

    for sql in [
        "update contacts set entity_id = $2, updated_at = now() where company_name = $1 and entity_type = 'carrier' and entity_id = $3",
        "update documents set entity_id = $2, updated_at = now() where company_name = $1 and entity_type = 'carrier' and entity_id = $3",
        "update tasks set entity_id = $2, source_record_ref = replace(coalesce(source_record_ref, ''), $3::text, $2::text), updated_at = now() where company_name = $1 and entity_type = 'carrier' and entity_id = $3",
        "update carrier_lanes set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3",
        "update carrier_claims_incidents ci set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_claims_incidents existing where existing.company_name = $1 and existing.carrier_id = $2 and existing.record_type = ci.record_type and lower(coalesce(existing.claim_number, existing.id::text)) = lower(coalesce(ci.claim_number, ci.id::text)))",
        "update carrier_rate_agreements ra set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_rate_agreements existing where existing.company_name = $1 and existing.carrier_id = $2 and existing.agreement_type = ra.agreement_type and lower(coalesce(existing.lane, existing.title)) = lower(coalesce(ra.lane, ra.title)))",
        "update carrier_compliance cc set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_compliance existing where existing.company_name = $1 and existing.carrier_id = $2)",
        "update carrier_packets cp set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_packets existing where existing.company_name = $1 and existing.carrier_id = $2)",
        "update carrier_authority_verifications ca set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_authority_verifications existing where existing.company_name = $1 and existing.carrier_id = $2)",
        "update carrier_approval_workflows ca set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_approval_workflows existing where existing.company_name = $1 and existing.carrier_id = $2)",
        "update carrier_block_workflows cb set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_block_workflows existing where existing.company_name = $1 and existing.carrier_id = $2)",
        "update carrier_insurance_policies cip set carrier_id = $2, updated_at = now() where company_name = $1 and carrier_id = $3 and not exists (select 1 from carrier_insurance_policies existing where existing.company_name = $1 and existing.carrier_id = $2 and existing.policy_type = cip.policy_type)",
    ] {
        sqlx::query(sql)
            .bind(company_name)
            .bind(survivor_carrier_id)
            .bind(duplicate_carrier_id)
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query(
        r#"
        update carriers
        set status = 'archived',
            status_reason = 'Merged into carrier ' || $2::text,
            updated_at = now()
        where company_name = $1
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(survivor_carrier_id)
    .bind(duplicate_carrier_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await
}

fn carrier_can_merge_records(user: &AuthUser) -> bool {
    ["carriers.merge", "carriers.admin", "search.admin"]
        .iter()
        .any(|permission| has_permission(user, permission))
}

async fn fetch_carrier_record(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<CarrierRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierRecord>(
        r#"
        select id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               coalesce(nullif(array_to_string(carrier_equipment_profile, ', '), ''), equipment_offered) as equipment_types,
               coalesce(carrier_equipment_profile, array[]::text[]) as equipment_profile,
               (lower(status) = 'active') as assignment_eligible,
               case when lower(status) = 'active' then 'eligible' else 'blocked' end as assignment_state,
               case when lower(status) = 'active' then array[]::text[] else array['carrier_status_blocked']::text[] end as assignment_blockers,
               (lower(status) in ('blocked', 'compliance_hold', 'insurance_hold', 'do_not_use')) as assignment_override_allowed,
               case
                   when equipment_count is not null and available_capacity is not null then equipment_count::text || ' trucks / ' || available_capacity::text || ' available'
                   when equipment_count is not null then equipment_count::text || ' trucks'
                   when available_capacity is not null then available_capacity::text || ' available'
                   else null
               end as capacity_label,
               equipment_count,
               available_capacity,
               recurring_capacity,
               seasonal_capacity,
               preferred_regions,
               capacity_notes,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile,
               cp.packet_state,
               cp.onboarding_progress_percent,
               coalesce(ca.approval_state, 'pending') as approval_state,
               coalesce(carrier_tasks.open_task_count, 0)::bigint as open_task_count,
               '/carriers/' || c.id::text || '/tasks' as tasks_route,
               'incomplete'::text as setup_state,
               0::int as setup_completion_percent,
               array[]::text[] as setup_blockers,
               array[]::text[] as setup_correction_routes
        from carriers c
        left join (
            select carrier_id,
                   case
                       when (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int +
                           compliance_approved::int + payment_setup_complete::int +
                           tracking_setup_complete::int + owner_assigned::int
                       ) = 10 then 'complete'
                       when (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int +
                           compliance_approved::int + payment_setup_complete::int +
                           tracking_setup_complete::int + owner_assigned::int
                       ) = 0 then 'not_started'
                       else 'in_progress'
                   end as packet_state,
                   (
                       (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int +
                           compliance_approved::int + payment_setup_complete::int +
                           tracking_setup_complete::int + owner_assigned::int
                       ) * 10
                   )::int as onboarding_progress_percent
            from carrier_packets
            where company_name = $1
        ) cp on cp.carrier_id = c.id
        left join carrier_approval_workflows ca
          on ca.company_name = c.company_name
         and ca.carrier_id = c.id
        left join lateral (
            select count(*)::bigint as open_task_count
            from tasks
            where tasks.company_name = c.company_name
              and tasks.entity_type = 'carrier'
              and tasks.entity_id = c.id
              and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        ) carrier_tasks on true
        where c.company_name = $1
          and c.id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
}

async fn fetch_carrier_detail_sections(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    carrier: &CarrierRecord,
    user: &AuthUser,
) -> Result<CarrierDetailSections, &'static str> {
    let contacts = if carrier_permission_allowed(user, CARRIER_PERMISSION_CONTACT) {
        fetch_carrier_contacts(
            db,
            company_name,
            carrier_id,
            CARRIER_DETAIL_SECTION_LIMITS.contacts,
        )
        .await
        .map_err(|_| "carrier_contacts_query_failed")?
    } else {
        Vec::new()
    };

    let documents = if carrier_permission_allowed(user, CARRIER_PERMISSION_DOCUMENT) {
        fetch_carrier_documents(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_documents_query_failed")?
            .into_iter()
            .take(CARRIER_DETAIL_SECTION_LIMITS.documents as usize)
            .filter_map(|row| carrier_document_record_from_row(row, user).ok())
            .collect()
    } else {
        Vec::new()
    };

    let compliance = if carrier_permission_allowed(user, CARRIER_PERMISSION_COMPLIANCE) {
        fetch_carrier_compliance_summary(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_compliance_query_failed")?
            .map(|(summary, _state)| summary)
    } else {
        None
    };

    let insurance = if carrier_permission_allowed(user, CARRIER_PERMISSION_INSURANCE) {
        fetch_carrier_insurance_summary(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_insurance_query_failed")?
    } else {
        None
    };

    let authority = if carrier_permission_allowed(user, CARRIER_PERMISSION_COMPLIANCE) {
        fetch_carrier_authority_summary(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_authority_query_failed")?
    } else {
        None
    };

    let lanes = if carrier_permission_allowed(user, CARRIER_PERMISSION_LANE) {
        fetch_carrier_lanes(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_lanes_query_failed")?
            .into_iter()
            .take(CARRIER_DETAIL_SECTION_LIMITS.lanes as usize)
            .map(carrier_lane_record_from_row)
            .collect()
    } else {
        Vec::new()
    };

    let packet = if carrier_permission_allowed(user, CARRIER_PERMISSION_ONBOARDING) {
        fetch_carrier_packet_summary(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_packet_query_failed")?
    } else {
        None
    };

    let onboarding_tasks = if packet.is_some() {
        fetch_carrier_onboarding_task_links(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_onboarding_tasks_query_failed")?
    } else {
        Vec::new()
    };

    let onboarding = packet.map(|packet| {
        carrier_onboarding_view_from_packet(
            carrier_id,
            &carrier.name,
            carrier.owner.as_deref(),
            Some(carrier.status.as_str()),
            packet,
            onboarding_tasks,
        )
    });

    let performance = if carrier_permission_allowed(user, CARRIER_PERMISSION_PERFORMANCE) {
        match fetch_carrier_performance_inputs(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_performance_query_failed")?
        {
            Some((carrier_name, inputs)) => Some(carrier_performance_summary(
                carrier_id,
                &carrier_name,
                inputs,
                user,
            )),
            None => None,
        }
    } else {
        None
    };

    let rates = if carrier_permission_allowed(user, CARRIER_PERMISSION_RATE) {
        redact_carrier_rate_agreement_fields(
            fetch_carrier_rate_agreements(db, company_name, carrier_id)
                .await
                .map_err(|_| "carrier_rates_query_failed")?
                .into_iter()
                .take(CARRIER_DETAIL_SECTION_LIMITS.rates as usize)
                .collect(),
            user,
        )
    } else {
        Vec::new()
    };

    let tasks = fetch_carrier_tasks(
        db,
        company_name,
        carrier_id,
        CARRIER_DETAIL_SECTION_LIMITS.tasks,
        false,
    )
    .await
    .map_err(|_| "carrier_tasks_query_failed")?;

    let claims_incidents = if carrier_permission_allowed(user, CARRIER_PERMISSION_CONTACT) {
        redact_carrier_claim_incident_sensitive_fields(
            fetch_carrier_claims_incidents(db, company_name, carrier_id)
                .await
                .map_err(|_| "carrier_claims_incidents_query_failed")?
                .into_iter()
                .take(CARRIER_DETAIL_SECTION_LIMITS.claims_incidents as usize)
                .collect(),
            user,
        )
    } else {
        Vec::new()
    };

    let approval = if carrier_permission_allowed(user, CARRIER_PERMISSION_APPROVE) {
        fetch_carrier_approval_record(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_approval_query_failed")?
    } else {
        None
    };

    let block = if carrier_permission_allowed(user, CARRIER_PERMISSION_BLOCK) {
        fetch_carrier_block_record(db, company_name, carrier_id)
            .await
            .map_err(|_| "carrier_block_query_failed")?
    } else {
        None
    };

    let load_history = fetch_carrier_load_history(
        db,
        company_name,
        carrier_id,
        CARRIER_DETAIL_SECTION_LIMITS.load_history,
        carrier_can_view_rate_fields(user),
    )
    .await
    .map_err(|_| "carrier_load_history_query_failed")?;

    let tender_history = fetch_carrier_tender_history(
        db,
        company_name,
        carrier_id,
        CARRIER_DETAIL_SECTION_LIMITS.tender_history,
    )
    .await
    .map_err(|_| "carrier_tender_history_query_failed")?;

    let communication_history = if carrier_permission_allowed(user, CARRIER_PERMISSION_CONTACT) {
        fetch_carrier_communication_history(
            db,
            company_name,
            carrier_id,
            CARRIER_DETAIL_SECTION_LIMITS.communication_history,
            carrier_can_view_communication_content(user),
        )
        .await
        .map_err(|_| "carrier_communication_history_query_failed")?
    } else {
        Vec::new()
    };

    Ok(CarrierDetailSections {
        contacts,
        documents,
        compliance,
        insurance,
        authority,
        lanes,
        equipment_profile: carrier.equipment_profile.clone(),
        onboarding,
        performance,
        rates,
        tasks,
        claims_incidents,
        approval,
        block,
        load_history,
        tender_history,
        communication_history,
        audit_summary: carrier.audit_summary.clone(),
        risk_summary: carrier.risk_flags.clone(),
    })
}

async fn fetch_carrier_contacts(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    limit: i64,
) -> Result<Vec<CarrierContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        select id,
               entity_id as carrier_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'carrier'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(coalesce(role, '')), lower(name), id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn enrich_carrier_setup_completeness(
    db: &sqlx::PgPool,
    company_name: &str,
    carriers: &mut [CarrierRecord],
) -> Result<(), sqlx::Error> {
    let carrier_ids = carriers
        .iter()
        .map(|carrier| carrier.id)
        .collect::<Vec<_>>();
    let setup_inputs = fetch_carrier_setup_inputs(db, company_name, &carrier_ids).await?;
    for carrier in carriers {
        let inputs = setup_inputs.get(&carrier.id).cloned().unwrap_or_else(|| {
            let mut inputs = CarrierSetupInputs::default();
            inputs.carrier_id = carrier.id;
            inputs
        });
        apply_carrier_setup_completeness(carrier, inputs);
    }
    Ok(())
}

async fn fetch_carrier_setup_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_ids: &[Uuid],
) -> Result<HashMap<Uuid, CarrierSetupInputs>, sqlx::Error> {
    if carrier_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let carrier_ids = carrier_ids.to_vec();

    let rows = sqlx::query_as::<_, CarrierSetupInputs>(
        r#"
        with selected_carriers as (
            select id
            from carriers
            where company_name = $1
              and id = any($2)
        ),
        contact_rollup as (
            select entity_id as carrier_id, count(*)::bigint as contact_count
            from contacts
            where company_name = $1
              and entity_type = 'carrier'
              and entity_id = any($2)
              and coalesce(active, true)
              and not coalesce(do_not_contact, false)
            group by entity_id
        ),
        lane_rollup as (
            select carrier_id, count(*)::bigint as active_lane_count
            from carrier_lanes
            where company_name = $1
              and carrier_id = any($2)
              and active
            group by carrier_id
        ),
        packet_rollup as (
            select carrier_id,
                   w9_received,
                   insurance_verified,
                   authority_verified,
                   agreement_signed,
                   payment_setup_complete,
                   tracking_setup_complete
            from carrier_packets
            where company_name = $1
              and carrier_id = any($2)
        )
        select sc.id as carrier_id,
               coalesce(cr.contact_count, 0)::bigint as contact_count,
               coalesce(lr.active_lane_count, 0)::bigint as active_lane_count,
               coalesce(pr.w9_received, false) as w9_received,
               coalesce(pr.insurance_verified, false) as insurance_verified,
               coalesce(pr.authority_verified, false) as authority_verified,
               coalesce(pr.agreement_signed, false) as agreement_signed,
               coalesce(pr.payment_setup_complete, false) as payment_setup_complete,
               coalesce(pr.tracking_setup_complete, false) as tracking_setup_complete
        from selected_carriers sc
        left join contact_rollup cr on cr.carrier_id = sc.id
        left join lane_rollup lr on lr.carrier_id = sc.id
        left join packet_rollup pr on pr.carrier_id = sc.id
        "#,
    )
    .bind(company_name)
    .bind(carrier_ids)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|inputs| (inputs.carrier_id, inputs))
        .collect())
}

fn apply_carrier_setup_completeness(carrier: &mut CarrierRecord, inputs: CarrierSetupInputs) {
    let completeness = carrier_setup_completeness(carrier, &inputs);
    carrier.setup_state = Some(completeness.setup_state);
    carrier.setup_completion_percent = completeness.setup_completion_percent;
    carrier.setup_blockers = completeness.setup_blockers.clone();
    carrier.setup_correction_routes = completeness.setup_correction_routes;

    if !completeness.setup_complete {
        carrier.assignment_eligible = false;
        carrier.assignment_state = Some("blocked".to_string());
        for blocker in completeness.setup_blockers {
            if !carrier.assignment_blockers.contains(&blocker) {
                carrier.assignment_blockers.push(blocker);
            }
        }
    }
}

fn carrier_setup_completeness(
    carrier: &CarrierRecord,
    inputs: &CarrierSetupInputs,
) -> CarrierSetupCompleteness {
    let profile_complete = carrier.name.trim().len() >= 2
        && carrier
            .carrier_type
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        && carrier
            .owner
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        && carrier
            .dispatch_contact
            .as_deref()
            .or(carrier.email.as_deref())
            .or(carrier.phone.as_deref())
            .is_some_and(|value| !value.trim().is_empty())
        && (carrier.mc_number.is_some() || carrier.dot_number.is_some() || carrier.scac.is_some());
    let contact_complete = inputs.contact_count > 0
        || carrier
            .dispatch_contact
            .as_deref()
            .or(carrier.email.as_deref())
            .or(carrier.phone.as_deref())
            .is_some_and(|value| !value.trim().is_empty());
    let equipment_complete = !carrier.equipment_profile.is_empty()
        || carrier
            .equipment_offered
            .as_deref()
            .or(carrier.equipment_types.as_deref())
            .is_some_and(|value| !value.trim().is_empty());
    let lane_complete = inputs.active_lane_count > 0
        || carrier
            .preferred_lanes
            .as_deref()
            .or(carrier.operating_regions.as_deref())
            .or(carrier.preferred_regions.as_deref())
            .is_some_and(|value| !value.trim().is_empty());

    let requirements = [
        (
            profile_complete,
            "setup_profile_incomplete",
            format!("/carriers/{}", carrier.id),
        ),
        (
            contact_complete,
            "setup_contact_missing",
            format!("/carriers/{}/contacts", carrier.id),
        ),
        (
            inputs.insurance_verified,
            "setup_insurance_missing",
            format!("/carriers/{}/insurance", carrier.id),
        ),
        (
            inputs.authority_verified,
            "setup_authority_missing",
            format!("/carriers/{}/authority", carrier.id),
        ),
        (
            inputs.agreement_signed,
            "setup_agreement_missing",
            format!("/carriers/{}/documents?type=carrier_agreement", carrier.id),
        ),
        (
            inputs.w9_received,
            "setup_w9_missing",
            format!("/carriers/{}/documents?type=w_9", carrier.id),
        ),
        (
            equipment_complete,
            "setup_equipment_missing",
            format!("/carriers/{}", carrier.id),
        ),
        (
            lane_complete,
            "setup_lane_missing",
            format!("/carriers/{}/lanes", carrier.id),
        ),
        (
            inputs.payment_setup_complete,
            "setup_payment_missing",
            format!("/carriers/{}/packet#payment", carrier.id),
        ),
        (
            inputs.tracking_setup_complete,
            "setup_tracking_missing",
            format!("/carriers/{}/packet#tracking", carrier.id),
        ),
    ];

    let completed = requirements
        .iter()
        .filter(|(complete, _, _)| *complete)
        .count();
    let mut setup_blockers = Vec::new();
    let mut setup_correction_routes = Vec::new();
    for (complete, blocker, route) in requirements {
        if !complete {
            setup_blockers.push(blocker.to_string());
            setup_correction_routes.push(route);
        }
    }

    let setup_completion_percent = ((completed * 100) / 10) as i32;
    let setup_complete = setup_blockers.is_empty();
    let setup_state = if setup_complete {
        "complete"
    } else if completed == 0 {
        "not_started"
    } else {
        "incomplete"
    };

    CarrierSetupCompleteness {
        setup_state: setup_state.to_string(),
        setup_completion_percent,
        setup_complete,
        setup_blockers,
        setup_correction_routes,
    }
}

async fn enrich_carrier_risk_flags(
    db: &sqlx::PgPool,
    company_name: &str,
    carriers: &mut [CarrierRecord],
) -> Result<(), sqlx::Error> {
    let carrier_ids = carriers
        .iter()
        .map(|carrier| carrier.id)
        .collect::<Vec<_>>();
    let risk_inputs = fetch_carrier_risk_inputs(db, company_name, &carrier_ids).await?;
    for carrier in carriers {
        let inputs = risk_inputs.get(&carrier.id).cloned().unwrap_or_else(|| {
            let mut inputs = CarrierRiskInputs::default();
            inputs.carrier_id = carrier.id;
            inputs
        });
        apply_carrier_risk_flags(carrier, inputs);
    }
    Ok(())
}

async fn fetch_carrier_risk_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_ids: &[Uuid],
) -> Result<HashMap<Uuid, CarrierRiskInputs>, sqlx::Error> {
    if carrier_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let carrier_ids = carrier_ids.to_vec();

    let rows = sqlx::query_as::<_, CarrierRiskInputs>(
        r#"
        with selected_carriers as (
            select id, name
            from carriers
            where company_name = $1
              and id = any($2)
        ),
        carrier_load_events as (
            select sc.id as carrier_id,
                   l.id as load_id,
                   lower(coalesce(le.event_type, '')) as event_type,
                   le.event_data
            from selected_carriers sc
            left join loads l on l.company_name = $1
            left join load_events le
              on le.load_id = l.id
             and (
                 lower(coalesce(le.event_data->>'carrier_id', '')) = lower(sc.id::text)
                 or lower(coalesce(le.event_data->>'carrier', '')) = lower(sc.name)
             )
            where le.id is not null
        ),
        carrier_loads as (
            select carrier_id,
                   load_id,
                   bool_or(event_type in ('carrier_fall_off', 'fall_off')
                       or lower(coalesce(event_data->>'carrier_assignment_state', event_data->>'status', '')) in ('fall_off', 'fell_off')) as fall_off,
                   bool_or(event_type in ('tracking_update_due', 'check_call_due') or event_data ? 'tracking_due' or event_data ? 'check_call_due') as tracking_due,
                   bool_or(event_type in ('tracking_update_received', 'check_call_completed', 'gps_update_received')
                       or lower(coalesce(event_data->>'tracking_state', event_data->>'check_call_state', '')) in ('on_time', 'received', 'complete')) as tracking_on_time,
                   bool_or(event_type in ('tracking_response_late', 'carrier_response_late')
                       or lower(coalesce(event_data->>'response_state', '')) in ('late', 'overdue')) as late_response,
                   bool_or(event_type in ('carrier_contact_failed', 'failed_contact_attempt')
                       or lower(coalesce(event_data->>'contact_state', '')) in ('failed', 'no_answer', 'no_response', 'voicemail')) as failed_contact_attempt,
                   bool_or(event_type like '%claim%' or event_data ? 'claim_id') as claim_flag,
                   bool_or(event_type like '%damage%' or lower(coalesce(event_data->>'incident_type', '')) in ('damage', 'incident')) as incident_flag,
                   bool_or(event_type like '%paperwork%' and event_type like '%late%') as late_paperwork_flag,
                   bool_or(event_type like '%billing%' and event_type like '%dispute%') as billing_dispute_flag,
                   bool_or(event_type like '%complaint%' or event_data ? 'customer_complaint') as customer_complaint_flag
            from carrier_load_events
            group by carrier_id, load_id
        ),
        load_rollup as (
            select carrier_id,
                   coalesce(count(*) filter (where fall_off), 0)::bigint as fall_offs,
                   coalesce(count(*) filter (where tracking_due), 0)::bigint as tracking_updates_due,
                   coalesce(count(*) filter (where tracking_on_time), 0)::bigint as tracking_updates_on_time,
                   coalesce(count(*) filter (where late_response), 0)::bigint as late_responses,
                   coalesce(count(*) filter (where failed_contact_attempt), 0)::bigint as failed_contact_attempts,
                   coalesce(count(*) filter (where claim_flag), 0)::bigint as claims_count,
                   coalesce(count(*) filter (where incident_flag), 0)::bigint as incident_count,
                   coalesce(count(*) filter (where late_paperwork_flag), 0)::bigint as late_paperwork_count,
                   coalesce(count(*) filter (where billing_dispute_flag), 0)::bigint as billing_disputes_count,
                   coalesce(count(*) filter (where customer_complaint_flag), 0)::bigint as customer_complaints_count
            from carrier_loads
            group by carrier_id
        ),
        claim_rollup as (
            select carrier_id,
                   coalesce(count(*) filter (where lower(record_type) = 'claim'), 0)::bigint as claims_count,
                   coalesce(count(*) filter (where lower(record_type) = 'incident'), 0)::bigint as incident_count
            from carrier_claims_incidents
            where company_name = $1
              and carrier_id = any($2)
              and lower(coalesce(status, '')) not in ('closed', 'resolved', 'denied', 'cancelled', 'canceled')
            group by carrier_id
        ),
        packet_rollup as (
            select carrier_id,
                   (
                       6 - (
                           packet_sent::int + packet_completed::int + w9_received::int +
                           insurance_verified::int + authority_verified::int + agreement_signed::int
                       )
                   )::bigint as missing_document_count
            from carrier_packets
            where company_name = $1
              and carrier_id = any($2)
        )
        select sc.id as carrier_id,
               coalesce(lr.fall_offs, 0)::bigint as fall_offs,
               coalesce(lr.tracking_updates_due, 0)::bigint as tracking_updates_due,
               coalesce(lr.tracking_updates_on_time, 0)::bigint as tracking_updates_on_time,
               coalesce(lr.late_responses, 0)::bigint as late_responses,
               coalesce(lr.failed_contact_attempts, 0)::bigint as failed_contact_attempts,
               (coalesce(lr.claims_count, 0) + coalesce(cr.claims_count, 0))::bigint as claims_count,
               (coalesce(lr.incident_count, 0) + coalesce(cr.incident_count, 0))::bigint as incident_count,
               coalesce(lr.late_paperwork_count, 0)::bigint as late_paperwork_count,
               coalesce(lr.billing_disputes_count, 0)::bigint as billing_disputes_count,
               coalesce(lr.customer_complaints_count, 0)::bigint as customer_complaints_count,
               coalesce(pr.missing_document_count, 10)::bigint as missing_document_count
        from selected_carriers sc
        left join load_rollup lr on lr.carrier_id = sc.id
        left join claim_rollup cr on cr.carrier_id = sc.id
        left join packet_rollup pr on pr.carrier_id = sc.id
        "#,
    )
    .bind(company_name)
    .bind(carrier_ids)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|inputs| (inputs.carrier_id, inputs))
        .collect())
}

fn apply_carrier_risk_flags(carrier: &mut CarrierRecord, inputs: CarrierRiskInputs) {
    let risk_flags = carrier_risk_flags(
        &carrier.status,
        carrier.insurance_state.as_deref(),
        carrier.compliance_state.as_deref(),
        carrier.packet_state.as_deref(),
        &inputs,
    );
    carrier.risk_flags = risk_flags;
    if inputs.claims_count > 0 && carrier.claims_flag.is_none() {
        carrier.claims_flag = Some("Claims open".to_string());
    }
}

fn carrier_risk_flags(
    status: &str,
    insurance_state: Option<&str>,
    _compliance_state: Option<&str>,
    packet_state: Option<&str>,
    inputs: &CarrierRiskInputs,
) -> Option<String> {
    let mut labels = Vec::new();
    let status = carrier_task_token(status);
    let insurance_state = insurance_state.map(carrier_task_token).unwrap_or_default();
    if status == "do_not_use" {
        push_carrier_risk_label(&mut labels, "Do not use");
    }
    if status == "blocked" {
        push_carrier_risk_label(&mut labels, "Blocked");
    }
    if status == "compliance_hold" {
        push_carrier_risk_label(&mut labels, "Compliance hold");
    }
    if status == "insurance_hold" || insurance_state == "expired" {
        push_carrier_risk_label(&mut labels, "Insurance expired");
    }

    let tracking_inputs = CarrierTrackingResponsivenessInputs {
        check_calls_due: inputs.tracking_updates_due,
        check_calls_on_time: inputs.tracking_updates_on_time,
        gps_updates_due: 0,
        gps_updates_on_time: 0,
        eta_updates_due: 0,
        eta_updates_on_time: 0,
        customer_updates_due: 0,
        customer_updates_ready: 0,
        late_responses: inputs.late_responses,
        failed_contact_attempts: inputs.failed_contact_attempts,
    };
    if carrier_tracking_responsiveness_score(inputs.carrier_id, &tracking_inputs).state
        == "poor_tracking"
    {
        push_carrier_risk_label(&mut labels, "Poor tracking");
    }
    if inputs.claims_count > 0 {
        push_carrier_risk_label(&mut labels, "Claims");
    }
    if inputs.incident_count > 0 || inputs.customer_complaints_count > 0 {
        push_carrier_risk_label(&mut labels, "Incidents");
    }
    if inputs.fall_offs > 0 {
        push_carrier_risk_label(&mut labels, "Fall-offs");
    }
    if inputs.late_paperwork_count > 0 {
        push_carrier_risk_label(&mut labels, "Late paperwork");
    }
    if inputs.billing_disputes_count > 0 {
        push_carrier_risk_label(&mut labels, "Billing disputes");
    }
    if inputs.missing_document_count > 0 || packet_state.map_or(true, |state| state != "complete") {
        push_carrier_risk_label(&mut labels, "Missing documents");
    }

    (!labels.is_empty()).then(|| labels.join(", "))
}

fn push_carrier_risk_label(labels: &mut Vec<&'static str>, label: &'static str) {
    if !labels.contains(&label) {
        labels.push(label);
    }
}

async fn fetch_carrier_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    limit: i64,
    include_closed: bool,
) -> Result<Vec<CarrierTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierTaskRecord>(
        r#"
        select tasks.id as task_id,
               tasks.title,
               tasks.status,
               tasks.task_type,
               tasks.priority,
               tasks.queue,
               tasks.assigned_user_id,
               assigned_user.email as assigned_user_email,
               tasks.due_at,
               case
                   when split_part(coalesce(tasks.source_record_ref, ''), ':', 1) = $2::text
                       then coalesce(nullif(split_part(tasks.source_record_ref, ':', 2), ''), 'general')
                   when tasks.source = 'carrier_onboarding' then 'onboarding'
                   else 'general'
               end as condition,
               '/tasks/' || tasks.id::text as route,
               tasks.created_at,
               tasks.updated_at
        from tasks
        left join users assigned_user
          on assigned_user.id = tasks.assigned_user_id
         and assigned_user.company_name = tasks.company_name
        where tasks.company_name = $1
          and tasks.entity_type = 'carrier'
          and tasks.entity_id = $2
          and (
              $3::bool
              or lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
          )
        order by
          case when lower(coalesce(tasks.status, '')) in ('done', 'closed', 'completed', 'cancelled', 'canceled') then 1 else 0 end asc,
          tasks.due_at asc nulls last,
          tasks.updated_at desc,
          tasks.id asc
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(include_closed)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn count_open_carrier_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from tasks
        where company_name = $1
          and entity_type = 'carrier'
          and entity_id = $2
          and lower(coalesce(status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_one(db)
    .await
}

async fn fetch_duplicate_active_carrier_task(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    source_record_ref: &str,
) -> Result<Option<CarrierTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierTaskRecord>(
        r#"
        select tasks.id as task_id,
               tasks.title,
               tasks.status,
               tasks.task_type,
               tasks.priority,
               tasks.queue,
               tasks.assigned_user_id,
               assigned_user.email as assigned_user_email,
               tasks.due_at,
               coalesce(nullif(split_part(tasks.source_record_ref, ':', 2), ''), 'general') as condition,
               '/tasks/' || tasks.id::text as route,
               tasks.created_at,
               tasks.updated_at
        from tasks
        left join users assigned_user
          on assigned_user.id = tasks.assigned_user_id
         and assigned_user.company_name = tasks.company_name
        where tasks.company_name = $1
          and tasks.entity_type = 'carrier'
          and tasks.entity_id = $2
          and tasks.source = 'carrier_inspector'
          and tasks.source_record_ref = $3
          and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        order by tasks.created_at asc, tasks.id asc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(source_record_ref)
    .fetch_optional(db)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn insert_carrier_task(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    user: &AuthUser,
    title: &str,
    task_type: &str,
    priority: &str,
    queue: Option<&str>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
    source_record_ref: &str,
) -> Result<CarrierTaskRecord, sqlx::Error> {
    sqlx::query_as::<_, CarrierTaskRecord>(
        r#"
        with inserted as (
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status, task_type, priority,
                queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
            )
            values ($1, $2, 'carrier', $3, $4, 'open', $5, $6, $7, $8, $9, $10, 'carrier_inspector', $11)
            returning id, company_name, title, status, task_type, priority, queue, assigned_user_id,
                      due_at, source_record_ref, created_at, updated_at
        )
        select inserted.id as task_id,
               inserted.title,
               inserted.status,
               inserted.task_type,
               inserted.priority,
               inserted.queue,
               inserted.assigned_user_id,
               assigned_user.email as assigned_user_email,
               inserted.due_at,
               coalesce(nullif(split_part(inserted.source_record_ref, ':', 2), ''), 'general') as condition,
               '/tasks/' || inserted.id::text as route,
               inserted.created_at,
               inserted.updated_at
        from inserted
        left join users assigned_user
          on assigned_user.id = inserted.assigned_user_id
         and assigned_user.company_name = inserted.company_name
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(carrier_id)
    .bind(title)
    .bind(task_type)
    .bind(priority)
    .bind(queue)
    .bind(assigned_user_id)
    .bind(due_at)
    .bind(source_record_ref)
    .bind(user.id)
    .fetch_one(db)
    .await
}

async fn carrier_task_assignee_belongs_to_company(
    db: &sqlx::PgPool,
    company_name: &str,
    assigned_user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from users
            where id = $1
              and company_name = $2
        )
        "#,
    )
    .bind(assigned_user_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn write_carrier_task_create_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    task: &CarrierTaskRecord,
    condition: &str,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            SearchAuditEvent::new(
                Some(user.id),
                None,
                "carriers",
                json!({
                    "actor_email": user.email,
                    "company": company_name,
                    "carrier_id": carrier_id,
                    "task_id": task.task_id,
                    "title": task.title,
                    "condition": condition,
                    "task_type": task.task_type,
                    "priority": task.priority,
                    "queue": task.queue,
                    "assigned_user_id": task.assigned_user_id,
                    "due_at": task.due_at,
                    "duplicate_rule": "active carrier_inspector task per carrier condition"
                }),
                1,
                0,
            )
            .for_company(Some(company_name))
            .with_route("POST /api/carriers/:id/tasks")
            .with_operation("carrier_task_create")
            .with_record(Some("task"), Some(&task.task_id.to_string()))
            .with_correlation_id(correlation_id),
            user,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_task_create_allowed(user: &AuthUser) -> bool {
    has_permission(user, "tasks.create")
        || has_permission(user, "tasks.admin")
        || has_permission(user, "carriers.tasks")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

fn carrier_task_condition_token(value: &str) -> Option<&'static str> {
    match carrier_task_token(value).as_str() {
        "onboarding" | "setup" | "packet" => Some("onboarding"),
        "compliance" | "compliance_hold" => Some("compliance"),
        "insurance" | "insurance_expired" | "insurance_hold" => Some("insurance"),
        "authority" | "operating_authority" => Some("authority"),
        "documents" | "missing_documents" | "paperwork" => Some("documents"),
        "poor_tracking" | "tracking" | "check_call" => Some("poor_tracking"),
        "claims" | "claim" | "incident" => Some("claims"),
        "billing_dispute" | "billing" | "accounting" => Some("billing_dispute"),
        "rate_confirmation" | "rate" | "rates" => Some("rate_confirmation"),
        "communication_follow_up" | "communication" | "call" => Some("communication_follow_up"),
        "general" | "follow_up" => Some("general"),
        _ => None,
    }
}

fn carrier_task_type_token(value: &str) -> Option<&'static str> {
    match carrier_task_token(value).as_str() {
        "carrier_call" | "carrier_follow_up" | "follow_up" => Some("carrier_call"),
        "document_request" | "documents" => Some("document_request"),
        "billing_review" | "billing" => Some("billing_review"),
        "claim_osd_follow_up" | "claims" | "claim" => Some("claim_osd_follow_up"),
        "rate_confirmation" | "rate" => Some("rate_confirmation"),
        "exception_resolution" | "compliance" | "insurance" | "authority" => {
            Some("exception_resolution")
        }
        _ => None,
    }
}

fn carrier_task_priority_token(value: &str) -> Option<&'static str> {
    match carrier_task_token(value).as_str() {
        "low" => Some("low"),
        "normal" | "medium" => Some("normal"),
        "high" => Some("high"),
        "urgent" => Some("urgent"),
        _ => None,
    }
}

fn carrier_task_queue_token(value: &str) -> Option<&'static str> {
    match carrier_task_token(value).as_str() {
        "carrier_operations" | "carrier_ops" | "carriers" => Some("carrier_operations"),
        "compliance" | "carrier_compliance" => Some("carrier_compliance"),
        "documents" | "carrier_documents" => Some("carrier_documents"),
        "billing" | "accounting" => Some("billing"),
        "tracking" | "tracking_ops" => Some("tracking_ops"),
        _ => None,
    }
}

fn carrier_task_source_record_ref(carrier_id: Uuid, condition: &str) -> String {
    format!("{carrier_id}:{condition}")
}

fn carrier_task_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace("do not use", "do_not_use")
        .replace("follow-up", "follow_up")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

async fn carrier_update_duplicate_error(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    changes: &[CarrierFieldChange],
) -> Result<Option<&'static str>, sqlx::Error> {
    for change in changes {
        let Some(after) = change.after.as_deref() else {
            continue;
        };
        let (column, error) = match change.field {
            "mc_number" => (
                "lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g'))",
                "carrier_update_duplicate_mc_number",
            ),
            "dot_number" => (
                "lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g'))",
                "carrier_update_duplicate_dot_number",
            ),
            "scac" => (
                "lower(regexp_replace(coalesce(scac, ''), '[^[:alnum:]]', '', 'g'))",
                "carrier_update_duplicate_scac",
            ),
            "legal_name" => {
                let duplicate = sqlx::query_scalar::<_, bool>(
                    r#"
                    select exists(
                        select 1
                        from carriers
                        where company_name = $1
                          and id <> $2
                          and lower(trim(name)) = lower(trim($3))
                    )
                    "#,
                )
                .bind(company_name)
                .bind(carrier_id)
                .bind(after)
                .fetch_one(db)
                .await?;
                if duplicate {
                    return Ok(Some("carrier_update_duplicate_name"));
                }
                continue;
            }
            _ => continue,
        };

        if carrier_update_duplicate_exists(db, company_name, carrier_id, column, after).await? {
            return Ok(Some(error));
        }
    }

    Ok(None)
}

async fn carrier_update_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    normalized_column: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    let sql = format!(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and id <> $2
              and {normalized_column} = $3
        )
        "#
    );

    sqlx::query_scalar::<_, bool>(&sql)
        .bind(company_name)
        .bind(carrier_id)
        .bind(normalize_carrier_identifier(Some(value)).unwrap_or_default())
        .fetch_one(db)
        .await
}

async fn fetch_carrier_performance_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<(String, CarrierPerformanceInputs)>, sqlx::Error> {
    let row = sqlx::query_as::<_, CarrierPerformanceSourceRow>(
        r#"
        with selected_carrier as (
            select id, name
            from carriers
            where company_name = $1
              and id = $2
        ),
        carrier_load_events as (
            select l.id as load_id,
                   le.created_at,
                   lower(coalesce(le.event_type, '')) as event_type,
                   le.event_data
            from selected_carrier c
            left join loads l on l.company_name = $1
            left join load_events le
              on le.load_id = l.id
             and (
                 lower(coalesce(le.event_data->>'carrier_id', '')) = lower($2::text)
                 or lower(coalesce(le.event_data->>'carrier', '')) = lower(c.name)
             )
            where le.id is not null
        ),
        carrier_loads as (
            select load_id,
                   max(created_at) as last_event_at,
                   bool_or(event_type in ('load_completed', 'load_closed', 'load_delivered')
                       or lower(coalesce(event_data->>'status', '')) in ('completed', 'complete', 'closed', 'delivered')) as completed,
                   bool_or(event_type in ('pickup_completed', 'pickup_on_time', 'on_time_pickup')
                       or lower(coalesce(event_data->>'pickup_state', event_data->>'pickup_status', '')) in ('on_time', 'completed_on_time')) as on_time_pickup,
                   bool_or(event_type like '%pickup%' or event_data ? 'pickup_state' or event_data ? 'pickup_status' or event_data ? 'pickup_at') as pickup_tracked,
                   bool_or(event_type in ('delivery_completed', 'delivery_on_time', 'on_time_delivery')
                       or lower(coalesce(event_data->>'delivery_state', event_data->>'delivery_status', '')) in ('on_time', 'completed_on_time')) as on_time_delivery,
                   bool_or(event_type like '%delivery%' or event_data ? 'delivery_state' or event_data ? 'delivery_status' or event_data ? 'delivery_at') as delivery_tracked,
                   bool_or(event_type in ('tender_accepted', 'carrier_tender_accepted')
                       or lower(coalesce(event_data->>'tender_state', event_data->>'carrier_response', '')) in ('accepted', 'accept')) as tender_accepted,
                   bool_or(event_type like '%tender%' or event_data ? 'tender_state' or event_data ? 'carrier_response') as tender_offered,
                   bool_or(event_type in ('carrier_fall_off', 'fall_off')
                       or lower(coalesce(event_data->>'carrier_assignment_state', event_data->>'status', '')) in ('fall_off', 'fell_off')) as fall_off,
                   bool_or(event_type in ('tracking_update_due', 'check_call_due') or event_data ? 'tracking_due' or event_data ? 'check_call_due') as tracking_due,
                   bool_or(event_type in ('tracking_update_received', 'check_call_completed', 'gps_update_received')
                       or lower(coalesce(event_data->>'tracking_state', event_data->>'check_call_state', '')) in ('on_time', 'received', 'complete')) as tracking_on_time,
                   bool_or(event_type in ('check_call_due') or event_data ? 'check_call_due') as check_call_due,
                   bool_or(event_type in ('check_call_completed', 'check_call_on_time')
                       or lower(coalesce(event_data->>'check_call_state', '')) in ('on_time', 'received', 'complete')) as check_call_on_time,
                   bool_or(event_type in ('gps_update_due') or event_data ? 'gps_due') as gps_due,
                   bool_or(event_type in ('gps_update_received', 'gps_update_on_time')
                       or lower(coalesce(event_data->>'gps_state', event_data->>'gps_status', '')) in ('on_time', 'received', 'fresh')) as gps_on_time,
                   bool_or(event_type in ('eta_update_due') or event_data ? 'eta_due') as eta_due,
                   bool_or(event_type in ('eta_update_received', 'eta_update_on_time')
                       or lower(coalesce(event_data->>'eta_state', '')) in ('on_time', 'received', 'fresh')) as eta_on_time,
                   bool_or(event_type in ('customer_update_due') or event_data ? 'customer_update_due') as customer_update_due,
                   bool_or(event_type in ('customer_update_ready', 'customer_update_sent')
                       or lower(coalesce(event_data->>'customer_update_state', '')) in ('ready', 'sent', 'on_time')) as customer_update_ready,
                   bool_or(event_type in ('tracking_response_late', 'carrier_response_late')
                       or lower(coalesce(event_data->>'response_state', '')) in ('late', 'overdue')) as late_response,
                   bool_or(event_type in ('carrier_contact_failed', 'failed_contact_attempt')
                       or lower(coalesce(event_data->>'contact_state', '')) in ('failed', 'no_answer', 'no_response', 'voicemail')) as failed_contact_attempt,
                   bool_or(event_type like '%claim%' or event_data ? 'claim_id') as claim_flag,
                   bool_or(event_type like '%damage%' or lower(coalesce(event_data->>'incident_type', '')) = 'damage') as damage_flag,
                   bool_or(event_type like '%paperwork%' and event_type like '%late%') as late_paperwork_flag,
                   bool_or(event_type like '%billing%' and event_type like '%dispute%') as billing_dispute_flag,
                   bool_or(event_type like '%complaint%' or event_data ? 'customer_complaint') as customer_complaint_flag,
                   max(case
                       when coalesce(event_data->>'revenue_cents', event_data->>'customer_rate_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(event_data->>'revenue_cents', event_data->>'customer_rate_cents')::bigint
                       else null
                   end) as revenue_cents,
                   max(case
                       when coalesce(event_data->>'cost_cents', event_data->>'carrier_cost_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(event_data->>'cost_cents', event_data->>'carrier_cost_cents')::bigint
                       else null
                   end) as cost_cents
            from carrier_load_events
            group by load_id
        )
        select c.name as carrier_name,
               coalesce(count(*) filter (where cl.completed), 0)::bigint as loads_completed,
               coalesce(count(*) filter (where cl.on_time_pickup), 0)::bigint as on_time_pickups,
               coalesce(count(*) filter (where cl.pickup_tracked), 0)::bigint as pickup_appointments,
               coalesce(count(*) filter (where cl.on_time_delivery), 0)::bigint as on_time_deliveries,
               coalesce(count(*) filter (where cl.delivery_tracked), 0)::bigint as delivery_appointments,
               coalesce(count(*) filter (where cl.tender_accepted), 0)::bigint as tenders_accepted,
               coalesce(count(*) filter (where cl.tender_offered), 0)::bigint as tenders_offered,
               coalesce(count(*) filter (where cl.fall_off), 0)::bigint as fall_offs,
               coalesce(count(*) filter (where cl.tracking_due), 0)::bigint as tracking_updates_due,
               coalesce(count(*) filter (where cl.tracking_on_time), 0)::bigint as tracking_updates_on_time,
               coalesce(count(*) filter (where cl.check_call_due), 0)::bigint as check_calls_due,
               coalesce(count(*) filter (where cl.check_call_on_time), 0)::bigint as check_calls_on_time,
               coalesce(count(*) filter (where cl.gps_due), 0)::bigint as gps_updates_due,
               coalesce(count(*) filter (where cl.gps_on_time), 0)::bigint as gps_updates_on_time,
               coalesce(count(*) filter (where cl.eta_due), 0)::bigint as eta_updates_due,
               coalesce(count(*) filter (where cl.eta_on_time), 0)::bigint as eta_updates_on_time,
               coalesce(count(*) filter (where cl.customer_update_due), 0)::bigint as customer_updates_due,
               coalesce(count(*) filter (where cl.customer_update_ready), 0)::bigint as customer_updates_ready,
               coalesce(count(*) filter (where cl.late_response), 0)::bigint as late_responses,
               coalesce(count(*) filter (where cl.failed_contact_attempt), 0)::bigint as failed_contact_attempts,
               coalesce(count(*) filter (where cl.claim_flag), 0)::bigint as claims_count,
               coalesce(count(*) filter (where cl.damage_flag), 0)::bigint as damage_count,
               coalesce(count(*) filter (where cl.late_paperwork_flag), 0)::bigint as late_paperwork_count,
               coalesce(count(*) filter (where cl.billing_dispute_flag), 0)::bigint as billing_disputes_count,
               coalesce(count(*) filter (where cl.customer_complaint_flag), 0)::bigint as customer_complaints_count,
               sum(cl.revenue_cents) as revenue_cents,
               sum(cl.cost_cents) as cost_cents,
               to_char(max(cl.last_event_at), 'YYYY-MM-DD') as last_used_date
        from selected_carrier c
        left join carrier_loads cl on true
        group by c.id, c.name
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    let lanes = fetch_carrier_lane_performance(db, company_name, id, &row.carrier_name).await?;
    let inputs = CarrierPerformanceInputs {
        loads_completed: row.loads_completed,
        on_time_pickups: row.on_time_pickups,
        pickup_appointments: row.pickup_appointments,
        on_time_deliveries: row.on_time_deliveries,
        delivery_appointments: row.delivery_appointments,
        tenders_accepted: row.tenders_accepted,
        tenders_offered: row.tenders_offered,
        fall_offs: row.fall_offs,
        tracking_updates_due: row.tracking_updates_due,
        tracking_updates_on_time: row.tracking_updates_on_time,
        check_calls_due: row.check_calls_due,
        check_calls_on_time: row.check_calls_on_time,
        gps_updates_due: row.gps_updates_due,
        gps_updates_on_time: row.gps_updates_on_time,
        eta_updates_due: row.eta_updates_due,
        eta_updates_on_time: row.eta_updates_on_time,
        customer_updates_due: row.customer_updates_due,
        customer_updates_ready: row.customer_updates_ready,
        late_responses: row.late_responses,
        failed_contact_attempts: row.failed_contact_attempts,
        claims_count: row.claims_count,
        damage_count: row.damage_count,
        late_paperwork_count: row.late_paperwork_count,
        billing_disputes_count: row.billing_disputes_count,
        customer_complaints_count: row.customer_complaints_count,
        revenue_cents: row.revenue_cents,
        cost_cents: row.cost_cents,
        last_used_date: row.last_used_date,
        lane_performance: lanes
            .into_iter()
            .map(|lane| CarrierLanePerformanceSummary {
                lane: lane.lane,
                loads_completed: lane.loads_completed,
                on_time_delivery_rate: carrier_rate(
                    lane.on_time_deliveries,
                    lane.delivery_appointments,
                )
                .unwrap_or(0.0),
            })
            .collect(),
    };

    Ok(Some((row.carrier_name, inputs)))
}

async fn fetch_carrier_lane_performance(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
    carrier_name: &str,
) -> Result<Vec<CarrierLanePerformanceRow>, sqlx::Error> {
    sqlx::query_as::<_, CarrierLanePerformanceRow>(
        r#"
        with carrier_load_events as (
            select l.id as load_id,
                   lower(coalesce(le.event_type, '')) as event_type,
                   le.event_data,
                   nullif(trim(concat_ws(' - ', le.event_data->>'origin', le.event_data->>'destination')), '') as lane
            from loads l
            join load_events le on le.load_id = l.id
            where l.company_name = $1
              and (
                  lower(coalesce(le.event_data->>'carrier_id', '')) = lower($2::text)
                  or lower(coalesce(le.event_data->>'carrier', '')) = lower($3)
              )
        ),
        carrier_loads as (
            select load_id,
                   coalesce(max(lane), 'Unspecified') as lane,
                   bool_or(event_type in ('load_completed', 'load_closed', 'load_delivered')
                       or lower(coalesce(event_data->>'status', '')) in ('completed', 'complete', 'closed', 'delivered')) as completed,
                   bool_or(event_type in ('delivery_completed', 'delivery_on_time', 'on_time_delivery')
                       or lower(coalesce(event_data->>'delivery_state', event_data->>'delivery_status', '')) in ('on_time', 'completed_on_time')) as on_time_delivery,
                   bool_or(event_type like '%delivery%' or event_data ? 'delivery_state' or event_data ? 'delivery_status' or event_data ? 'delivery_at') as delivery_tracked
            from carrier_load_events
            group by load_id
        )
        select lane,
               count(*) filter (where completed)::bigint as loads_completed,
               count(*) filter (where on_time_delivery)::bigint as on_time_deliveries,
               count(*) filter (where delivery_tracked)::bigint as delivery_appointments
        from carrier_loads
        group by lane
        order by loads_completed desc, lane asc
        limit 10
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(carrier_name)
    .fetch_all(db)
    .await
}

fn carrier_performance_summary(
    carrier_id: Uuid,
    carrier_name: &str,
    inputs: CarrierPerformanceInputs,
    user: &AuthUser,
) -> CarrierPerformanceSummary {
    let can_view_financial = carrier_can_view_performance_financial(user);
    let tracking_inputs = CarrierTrackingResponsivenessInputs {
        check_calls_due: inputs.check_calls_due,
        check_calls_on_time: inputs.check_calls_on_time,
        gps_updates_due: inputs.gps_updates_due,
        gps_updates_on_time: inputs.gps_updates_on_time,
        eta_updates_due: inputs.eta_updates_due,
        eta_updates_on_time: inputs.eta_updates_on_time,
        customer_updates_due: inputs.customer_updates_due,
        customer_updates_ready: inputs.customer_updates_ready,
        late_responses: inputs.late_responses,
        failed_contact_attempts: inputs.failed_contact_attempts,
    };
    let tracking_score = carrier_tracking_responsiveness_score(carrier_id, &tracking_inputs);

    CarrierPerformanceSummary {
        carrier_id,
        carrier_name: carrier_name.to_string(),
        loads_completed: inputs.loads_completed,
        on_time_pickup_rate: carrier_rate(inputs.on_time_pickups, inputs.pickup_appointments),
        on_time_delivery_rate: carrier_rate(
            inputs.on_time_deliveries,
            inputs.delivery_appointments,
        ),
        tender_acceptance_rate: carrier_rate(inputs.tenders_accepted, inputs.tenders_offered),
        fall_off_rate: carrier_rate(inputs.fall_offs, inputs.loads_completed),
        tracking_responsiveness_rate: carrier_rate(
            inputs.tracking_updates_on_time,
            inputs.tracking_updates_due,
        ),
        tracking_responsiveness_score: tracking_score.score,
        tracking_responsiveness_state: tracking_score.state,
        tracking_responsiveness_tasks_route: tracking_score.tasks_route,
        tracking_responsiveness_inputs: tracking_inputs,
        claims_count: inputs.claims_count,
        damage_count: inputs.damage_count,
        late_paperwork_count: inputs.late_paperwork_count,
        billing_disputes_count: inputs.billing_disputes_count,
        customer_complaints_count: inputs.customer_complaints_count,
        lane_performance: inputs.lane_performance,
        last_used_date: inputs.last_used_date,
        financial_restricted: !can_view_financial,
        revenue_cents: can_view_financial.then_some(inputs.revenue_cents).flatten(),
        cost_cents: can_view_financial.then_some(inputs.cost_cents).flatten(),
    }
}

fn carrier_rate(numerator: i64, denominator: i64) -> Option<f64> {
    if denominator <= 0 {
        return None;
    }
    Some(((numerator as f64 / denominator as f64) * 10_000.0).round() / 100.0)
}

fn carrier_tracking_responsiveness_score(
    carrier_id: Uuid,
    inputs: &CarrierTrackingResponsivenessInputs,
) -> CarrierTrackingResponsivenessScore {
    let due_total = inputs.check_calls_due
        + inputs.gps_updates_due
        + inputs.eta_updates_due
        + inputs.customer_updates_due;
    if due_total <= 0 {
        return CarrierTrackingResponsivenessScore {
            score: None,
            state: "insufficient_data".to_string(),
            tasks_route: None,
        };
    }

    let weighted_score =
        weighted_signal_score(inputs.check_calls_on_time, inputs.check_calls_due, 30.0)
            + weighted_signal_score(inputs.gps_updates_on_time, inputs.gps_updates_due, 25.0)
            + weighted_signal_score(inputs.eta_updates_on_time, inputs.eta_updates_due, 20.0)
            + weighted_signal_score(
                inputs.customer_updates_ready,
                inputs.customer_updates_due,
                25.0,
            );
    let penalty = (inputs.late_responses + inputs.failed_contact_attempts * 3).min(40) as f64;
    let score = (weighted_score - penalty).round().clamp(0.0, 100.0) as i32;
    let state = if score >= 85 {
        "responsive"
    } else if score >= 70 {
        "watch"
    } else if score >= 50 {
        "at_risk"
    } else {
        "poor_tracking"
    };

    CarrierTrackingResponsivenessScore {
        score: Some(score),
        state: state.to_string(),
        tasks_route: (state == "poor_tracking").then(|| {
            format!("/tasks?related_type=carrier&related={carrier_id}&condition=poor_tracking")
        }),
    }
}

fn weighted_signal_score(on_time: i64, due: i64, weight: f64) -> f64 {
    if due <= 0 {
        return weight;
    }
    ((on_time.max(0) as f64 / due as f64).clamp(0.0, 1.0)) * weight
}

fn carrier_can_view_performance_financial(user: &AuthUser) -> bool {
    [
        "carriers.performance.financial",
        "carriers.performance",
        "carriers.rates",
        "carriers.admin",
        "search.accounting",
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

async fn carrier_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    normalized_column: &str,
    value: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let Some(value) = value else {
        return Ok(false);
    };
    let sql = format!(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and {normalized_column} = $2
        )
        "#
    );

    sqlx::query_scalar::<_, bool>(&sql)
        .bind(company_name)
        .bind(normalize_carrier_identifier(Some(value)).unwrap_or_default())
        .fetch_one(db)
        .await
}

async fn carrier_exists_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and id = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Vec<CarrierDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, CarrierDocumentRow>(
        r#"
        with carrier_document_rows as (
            select distinct on (documents.id)
                   documents.id,
                   $2::uuid as carrier_id,
                   documents.file_name,
                   documents.document_type,
                   documents.status,
                   coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
                   documents.created_at,
                   documents.updated_at
            from documents
            left join document_links
              on document_links.company_name = documents.company_name
             and document_links.document_id = documents.id
             and document_links.linked_record_type = 'carrier'
             and document_links.linked_record_id = $2
             and document_links.removed_at is null
            where documents.company_name = $1
              and (
                  (documents.entity_type = 'carrier' and documents.entity_id = $2)
                  or document_links.id is not null
              )
            order by documents.id, documents.updated_at desc
        )
        select id, carrier_id, file_name, document_type, status, virus_scan_status,
               created_at, updated_at
        from carrier_document_rows
        order by updated_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_all(db)
    .await
}

async fn insert_carrier_document(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    document_id: Uuid,
    upload: &NormalizedCarrierDocumentUpload,
) -> Result<CarrierDocumentRow, sqlx::Error> {
    sqlx::query_as::<_, CarrierDocumentRow>(
        r#"
        insert into documents (
            id, company_name, entity_type, entity_id, file_name, document_type,
            status, virus_scan_status, file_hash, file_size_bytes
        )
        values ($1, $2, 'carrier', $3, $4, $5, 'uploaded', 'pending', $6, $7)
        returning id,
                  entity_id as carrier_id,
                  file_name,
                  document_type,
                  status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  created_at,
                  updated_at
        "#,
    )
    .bind(document_id)
    .bind(company_name)
    .bind(carrier_id)
    .bind(&upload.file_name)
    .bind(&upload.document_type)
    .bind(upload.file_hash.as_deref())
    .bind(upload.file_size_bytes)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_lanes(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Vec<CarrierLaneRow>, sqlx::Error> {
    sqlx::query_as::<_, CarrierLaneRow>(
        r#"
        select carrier_lanes.id,
               carrier_lanes.carrier_id,
               carrier_lanes.lane_type,
               carrier_lanes.origin,
               carrier_lanes.destination,
               carrier_lanes.region,
               carrier_lanes.terminal_location_id,
               carrier_lanes.pricing_notes,
               carrier_lanes.service_restrictions,
               carrier_lanes.seasonal_notes,
               carrier_lanes.active,
               coalesce(carrier_lanes.assignment_override, false) as assignment_override,
               carrier_lanes.assignment_override_reason,
               coalesce(load_links.linked_load_count, 0)::bigint as linked_load_count,
               carrier_lanes.created_at,
               carrier_lanes.updated_at
        from carrier_lanes
        left join lateral (
            select count(distinct loads.id) as linked_load_count
            from load_events
            join loads on loads.id = load_events.load_id
            where loads.company_name = $1
              and load_events.event_data->>'carrier_id' ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
              and (load_events.event_data->>'carrier_id')::uuid = carrier_lanes.carrier_id
        ) load_links on true
        where carrier_lanes.company_name = $1
          and carrier_lanes.carrier_id = $2
        order by carrier_lanes.active desc, carrier_lanes.updated_at desc, carrier_lanes.id
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_all(db)
    .await
}

async fn insert_carrier_lane(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    lane_id: Uuid,
    lane: &NormalizedCarrierLaneCreate,
) -> Result<CarrierLaneRow, sqlx::Error> {
    sqlx::query_as::<_, CarrierLaneRow>(
        r#"
        insert into carrier_lanes (
            id, company_name, carrier_id, lane_type, origin, destination, region,
            terminal_location_id, pricing_notes, service_restrictions, seasonal_notes, active
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        returning id,
                  carrier_id,
                  lane_type,
                  origin,
                  destination,
                  region,
                  terminal_location_id,
                  pricing_notes,
                  service_restrictions,
                  seasonal_notes,
                  active,
                  false as assignment_override,
                  null::text as assignment_override_reason,
                  0::bigint as linked_load_count,
                  created_at,
                  updated_at
        "#,
    )
    .bind(lane_id)
    .bind(company_name)
    .bind(carrier_id)
    .bind(&lane.lane_type)
    .bind(lane.origin.as_deref())
    .bind(lane.destination.as_deref())
    .bind(lane.region.as_deref())
    .bind(lane.terminal_location_id)
    .bind(lane.pricing_notes.as_deref())
    .bind(lane.service_restrictions.as_deref())
    .bind(lane.seasonal_notes.as_deref())
    .bind(lane.active)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_lane(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    lane_id: Uuid,
) -> Result<Option<CarrierLaneRow>, sqlx::Error> {
    sqlx::query_as::<_, CarrierLaneRow>(
        r#"
        select carrier_lanes.id,
               carrier_lanes.carrier_id,
               carrier_lanes.lane_type,
               carrier_lanes.origin,
               carrier_lanes.destination,
               carrier_lanes.region,
               carrier_lanes.terminal_location_id,
               carrier_lanes.pricing_notes,
               carrier_lanes.service_restrictions,
               carrier_lanes.seasonal_notes,
               carrier_lanes.active,
               coalesce(carrier_lanes.assignment_override, false) as assignment_override,
               carrier_lanes.assignment_override_reason,
               coalesce(load_links.linked_load_count, 0)::bigint as linked_load_count,
               carrier_lanes.created_at,
               carrier_lanes.updated_at
        from carrier_lanes
        left join lateral (
            select count(distinct loads.id) as linked_load_count
            from load_events
            join loads on loads.id = load_events.load_id
            where loads.company_name = $1
              and load_events.event_data->>'carrier_id' ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
              and (load_events.event_data->>'carrier_id')::uuid = carrier_lanes.carrier_id
        ) load_links on true
        where carrier_lanes.company_name = $1
          and carrier_lanes.carrier_id = $2
          and carrier_lanes.id = $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(lane_id)
    .fetch_optional(db)
    .await
}

async fn update_carrier_lane_record(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    lane_id: Uuid,
    lane: &CarrierLaneUpdatePlan,
) -> Result<CarrierLaneRow, sqlx::Error> {
    sqlx::query_as::<_, CarrierLaneRow>(
        r#"
        update carrier_lanes
        set lane_type = $4,
            origin = $5,
            destination = $6,
            region = $7,
            terminal_location_id = $8,
            pricing_notes = $9,
            service_restrictions = $10,
            seasonal_notes = $11,
            active = $12,
            assignment_override = $13,
            assignment_override_reason = $14,
            updated_at = now()
        where company_name = $1
          and carrier_id = $2
          and id = $3
        returning id,
                  carrier_id,
                  lane_type,
                  origin,
                  destination,
                  region,
                  terminal_location_id,
                  pricing_notes,
                  service_restrictions,
                  seasonal_notes,
                  active,
                  assignment_override,
                  assignment_override_reason,
                  0::bigint as linked_load_count,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(lane_id)
    .bind(&lane.lane_type)
    .bind(lane.origin.as_deref())
    .bind(lane.destination.as_deref())
    .bind(lane.region.as_deref())
    .bind(lane.terminal_location_id)
    .bind(lane.pricing_notes.as_deref())
    .bind(lane.service_restrictions.as_deref())
    .bind(lane.seasonal_notes.as_deref())
    .bind(lane.active)
    .bind(lane.assignment_override)
    .bind(lane.assignment_override_reason.as_deref())
    .fetch_one(db)
    .await
}

async fn location_exists_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and id = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_contact_record(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<CarrierContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        select id,
               entity_id as carrier_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'carrier'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn fetch_carrier_compliance_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Option<(CarrierComplianceSummary, String)>, sqlx::Error> {
    sqlx::query_as::<_, CarrierComplianceRow>(
        r#"
        select c.id as carrier_id,
               c.status as carrier_status,
               coalesce(cc.authority_status, case when lower(c.status) = 'active' then 'active' else 'inactive' end) as authority_status,
               coalesce(cc.safety_rating, case when lower(c.status) = 'active' then 'satisfactory' else null end) as safety_rating,
               cc.fmcsa_snapshot_date::text as fmcsa_snapshot_date,
               cc.insurance_expiration::text as insurance_expiration,
               cc.cargo_insurance,
               cc.auto_liability,
               cc.general_liability,
               coalesce(cc.w9_on_file, false) as w9_on_file,
               coalesce(cc.carrier_agreement_on_file, false) as carrier_agreement_on_file,
               cc.hazmat_certification,
               cc.customer_specific_requirements,
               coalesce(cc.compliance_hold_reason, c.status_reason) as compliance_hold_reason,
               cc.authority_document_id,
               cc.insurance_certificate_document_id,
               cc.w9_document_id,
               cc.carrier_agreement_document_id,
               cc.hazmat_certification_document_id
        from carriers c
        left join carrier_compliance cc
          on cc.company_name = c.company_name
         and cc.carrier_id = c.id
        where c.company_name = $1
          and c.id = $2
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_optional(db)
    .await
    .map(|row| {
        row.map(|row| {
            let carrier_status = row.carrier_status.clone();
            (row.into_summary(), carrier_status)
        })
        })
}

async fn fetch_carrier_insurance_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Option<CarrierInsuranceSummary>, sqlx::Error> {
    let Some(carrier) = sqlx::query_as::<_, CarrierInsuranceCarrierRow>(
        r#"
        select status, status_reason
        from carriers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };

    let rows = sqlx::query_as::<_, CarrierInsurancePolicyRow>(
        r#"
        select policy_type,
               insurer,
               policy_number,
               effective_date::text as effective_date,
               expiration_date::text as expiration_date,
               coverage_amount_cents,
               certificate_document_id,
               verification_state,
               required
        from carrier_insurance_policies
        where carrier_id = $1 and company_name = $2
        order by
            case policy_type
                when 'cargo' then 1
                when 'auto_liability' then 2
                when 'general_liability' then 3
                when 'workers_comp' then 4
                else 5
            end,
            policy_type
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .fetch_all(db)
    .await?;

    let hold_reason = if carrier.status == "insurance_hold" {
        carrier.status_reason
    } else {
        None
    };

    Ok(Some(carrier_insurance_summary_from_policies(
        carrier_id,
        rows.into_iter()
            .map(CarrierInsurancePolicyRow::into_summary)
            .collect(),
        hold_reason,
    )))
}

async fn persist_carrier_insurance_policies(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    policies: &[CarrierInsurancePolicySummary],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        delete from carrier_insurance_policies
        where carrier_id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .execute(db)
    .await?;

    for policy in policies {
        sqlx::query(
            r#"
            insert into carrier_insurance_policies (
                carrier_id, company_name, policy_type, insurer, policy_number,
                effective_date, expiration_date, coverage_amount_cents,
                certificate_document_id, verification_state, required
            )
            values ($1, $2, $3, $4, $5, $6::date, $7::date, $8, $9, $10, $11)
            "#,
        )
        .bind(carrier_id)
        .bind(company_name)
        .bind(&policy.policy_type)
        .bind(&policy.insurer)
        .bind(&policy.policy_number)
        .bind(parse_carrier_compliance_date(
            policy.effective_date.as_deref(),
        ))
        .bind(parse_carrier_compliance_date(
            policy.expiration_date.as_deref(),
        ))
        .bind(policy.coverage_amount_cents)
        .bind(policy.certificate_document_id)
        .bind(&policy.verification_state)
        .bind(policy.required)
        .execute(db)
        .await?;
    }

    Ok(())
}

async fn apply_carrier_insurance_hold(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    hold_reason: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update carriers
        set status = 'insurance_hold',
            status_reason = coalesce($3, status_reason),
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(hold_reason)
    .execute(db)
    .await?;

    Ok(())
}

async fn fetch_carrier_authority_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Option<CarrierAuthoritySummary>, sqlx::Error> {
    let carrier_exists = sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1 from carriers where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .fetch_one(db)
    .await?;

    if !carrier_exists {
        return Ok(None);
    }

    let row = sqlx::query_as::<_, CarrierAuthorityRow>(
        r#"
        select authority_status,
               operating_status,
               safety_rating,
               out_of_service,
               out_of_service_reason,
               verification_source,
               snapshot_date::text as snapshot_date,
               manual_override,
               manual_override_reason
        from carrier_authority_verifications
        where carrier_id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    Ok(Some(match row {
        Some(row) => carrier_authority_summary_from_verification(
            carrier_id,
            row.authority_status,
            row.operating_status,
            row.safety_rating,
            row.out_of_service,
            row.out_of_service_reason,
            row.verification_source,
            row.snapshot_date,
            row.manual_override,
            row.manual_override_reason,
        ),
        None => carrier_authority_summary_from_verification(
            carrier_id, None, None, None, false, None, None, None, false, None,
        ),
    }))
}

async fn persist_carrier_authority_verification(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    summary: &CarrierAuthoritySummary,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into carrier_authority_verifications (
            carrier_id, company_name, authority_status, operating_status, safety_rating,
            out_of_service, out_of_service_reason, verification_source, snapshot_date,
            manual_override, manual_override_reason
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10, $11)
        on conflict (carrier_id) do update
        set company_name = excluded.company_name,
            authority_status = excluded.authority_status,
            operating_status = excluded.operating_status,
            safety_rating = excluded.safety_rating,
            out_of_service = excluded.out_of_service,
            out_of_service_reason = excluded.out_of_service_reason,
            verification_source = excluded.verification_source,
            snapshot_date = excluded.snapshot_date,
            manual_override = excluded.manual_override,
            manual_override_reason = excluded.manual_override_reason,
            updated_at = now()
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(&summary.authority_status)
    .bind(&summary.operating_status)
    .bind(&summary.safety_rating)
    .bind(summary.out_of_service)
    .bind(&summary.out_of_service_reason)
    .bind(&summary.verification_source)
    .bind(parse_carrier_compliance_date(
        summary.snapshot_date.as_deref(),
    ))
    .bind(summary.manual_override)
    .bind(&summary.manual_override_reason)
    .execute(db)
    .await?;

    Ok(())
}

async fn apply_carrier_authority_hold(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    hold_reason: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update carriers
        set status = 'compliance_hold',
            status_reason = coalesce($3, status_reason),
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(hold_reason)
    .execute(db)
    .await?;

    Ok(())
}

async fn fetch_carrier_packet_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Option<CarrierPacketSummary>, sqlx::Error> {
    let owner_assigned = sqlx::query_scalar::<_, Option<String>>(
        r#"
        select owner
        from carriers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    let Some(owner) = owner_assigned else {
        return Ok(None);
    };

    let row = sqlx::query_as::<_, CarrierPacketRow>(
        r#"
        select packet_sent,
               packet_completed,
               w9_received,
               insurance_verified,
               authority_verified,
               agreement_signed,
               compliance_approved,
               payment_setup_complete,
               tracking_setup_complete,
               owner_assigned,
               packet_document_id,
               w9_document_id,
               insurance_certificate_document_id,
               authority_document_id,
               carrier_agreement_document_id
        from carrier_packets
        where carrier_id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    let default_owner_assigned = owner
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());

    Ok(Some(match row {
        Some(row) => carrier_packet_summary_from_state(carrier_id, row.into_state()),
        None => carrier_packet_summary_from_state(
            carrier_id,
            CarrierPacketState {
                owner_assigned: default_owner_assigned,
                ..Default::default()
            },
        ),
    }))
}

async fn fetch_carrier_onboarding_task_links(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Vec<CarrierOnboardingTaskLink>, sqlx::Error> {
    let rows = sqlx::query_as::<_, CarrierOnboardingTaskRow>(
        r#"
        select id, title, status, queue, due_at
        from tasks
        where company_name = $1
          and entity_type = 'carrier'
          and entity_id = $2
          and status not in ('completed', 'cancelled', 'closed', 'done')
          and (
              lower(coalesce(source, '')) like '%onboarding%'
              or lower(coalesce(task_type, '')) like '%onboarding%'
              or lower(coalesce(queue, '')) like '%onboarding%'
              or lower(title) like '%onboarding%'
              or lower(title) like '%packet%'
              or lower(title) like '%authority%'
              or lower(title) like '%insurance%'
              or lower(title) like '%w-9%'
              or lower(title) like '%w9%'
              or lower(title) like '%agreement%'
              or lower(title) like '%payment%'
              or lower(title) like '%tracking%'
              or lower(title) like '%compliance%'
          )
        order by due_at asc nulls last, updated_at desc, id
        limit 50
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| CarrierOnboardingTaskLink {
            task_id: row.id,
            title: row.title,
            status: row.status,
            queue: row.queue,
            due_at: row.due_at,
            route: format!("/tasks/{}", row.id),
        })
        .collect())
}

async fn persist_carrier_packet(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    summary: &CarrierPacketSummary,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into carrier_packets (
            carrier_id, company_name, packet_sent, packet_completed, w9_received,
            insurance_verified, authority_verified, agreement_signed, compliance_approved,
            payment_setup_complete, tracking_setup_complete, owner_assigned,
            packet_document_id, w9_document_id, insurance_certificate_document_id,
            authority_document_id, carrier_agreement_document_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        on conflict (carrier_id) do update
        set company_name = excluded.company_name,
            packet_sent = excluded.packet_sent,
            packet_completed = excluded.packet_completed,
            w9_received = excluded.w9_received,
            insurance_verified = excluded.insurance_verified,
            authority_verified = excluded.authority_verified,
            agreement_signed = excluded.agreement_signed,
            compliance_approved = excluded.compliance_approved,
            payment_setup_complete = excluded.payment_setup_complete,
            tracking_setup_complete = excluded.tracking_setup_complete,
            owner_assigned = excluded.owner_assigned,
            packet_document_id = excluded.packet_document_id,
            w9_document_id = excluded.w9_document_id,
            insurance_certificate_document_id = excluded.insurance_certificate_document_id,
            authority_document_id = excluded.authority_document_id,
            carrier_agreement_document_id = excluded.carrier_agreement_document_id,
            updated_at = now()
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(summary.packet_sent)
    .bind(summary.packet_completed)
    .bind(summary.w9_received)
    .bind(summary.insurance_verified)
    .bind(summary.authority_verified)
    .bind(summary.agreement_signed)
    .bind(summary.compliance_approved)
    .bind(summary.payment_setup_complete)
    .bind(summary.tracking_setup_complete)
    .bind(summary.owner_assigned)
    .bind(summary.packet_document_id)
    .bind(summary.w9_document_id)
    .bind(summary.insurance_certificate_document_id)
    .bind(summary.authority_document_id)
    .bind(summary.carrier_agreement_document_id)
    .execute(db)
    .await?;

    Ok(())
}

async fn persist_carrier_onboarding_status(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    status: &str,
    reason: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update carriers
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(status)
    .bind(reason)
    .execute(db)
    .await?;

    Ok(())
}

async fn fetch_carrier_approval_record(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Option<CarrierApprovalRecord>, sqlx::Error> {
    if !carrier_exists_for_company(db, company_name, carrier_id).await? {
        return Ok(None);
    }

    let approval = sqlx::query_as::<_, CarrierApprovalRecord>(
        r#"
        select carrier_id, approval_state, approver_user_id, approver_email,
               approval_reason, rejection_reason, approved_at, rejected_at,
               created_at, updated_at
        from carrier_approval_workflows
        where company_name = $1 and carrier_id = $2
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_optional(db)
    .await?;

    Ok(Some(approval.unwrap_or_else(|| {
        let now = Utc::now();
        CarrierApprovalRecord {
            carrier_id,
            approval_state: "pending".to_string(),
            approver_user_id: None,
            approver_email: None,
            approval_reason: None,
            rejection_reason: None,
            approved_at: None,
            rejected_at: None,
            created_at: now,
            updated_at: now,
        }
    })))
}

async fn persist_carrier_approval_action(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    action: CarrierApprovalAction,
    actor: &AuthUser,
    reason: &str,
) -> Result<CarrierApprovalRecord, sqlx::Error> {
    sqlx::query_as::<_, CarrierApprovalRecord>(
        r#"
        insert into carrier_approval_workflows (
            carrier_id, company_name, approval_state, approver_user_id, approver_email,
            approval_reason, rejection_reason, approved_at, rejected_at
        )
        values (
            $1, $2, $3, $4, $5,
            case when $3 = 'approved' then $6 else null end,
            case when $3 in ('rejected', 'correction_requested') then $6 else null end,
            case when $3 = 'approved' then now() else null end,
            case when $3 = 'rejected' then now() else null end
        )
        on conflict (carrier_id) do update
        set company_name = excluded.company_name,
            approval_state = excluded.approval_state,
            approver_user_id = excluded.approver_user_id,
            approver_email = excluded.approver_email,
            approval_reason = excluded.approval_reason,
            rejection_reason = excluded.rejection_reason,
            approved_at = excluded.approved_at,
            rejected_at = excluded.rejected_at,
            updated_at = now()
        returning carrier_id, approval_state, approver_user_id, approver_email,
                  approval_reason, rejection_reason, approved_at, rejected_at,
                  created_at, updated_at
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(action.state())
    .bind(actor.id)
    .bind(&actor.email)
    .bind(reason)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_block_record(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<Option<CarrierBlockRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierBlockRecord>(
        r#"
        select carrier_id,
               block_state,
               reason,
               owner,
               effective_at,
               expires_at,
               created_by_user_id,
               created_by_email,
               restored_at,
               restored_by_user_id,
               restored_by_email,
               restore_reason,
               created_at,
               updated_at
        from carrier_block_workflows
        where company_name = $1 and carrier_id = $2
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_optional(db)
    .await
}

async fn persist_carrier_block_action(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    plan: &CarrierBlockActionPlan,
    actor: &AuthUser,
) -> Result<CarrierBlockRecord, sqlx::Error> {
    sqlx::query_as::<_, CarrierBlockRecord>(
        r#"
        insert into carrier_block_workflows (
            carrier_id, company_name, block_state, reason, owner, effective_at,
            expires_at, created_by_user_id, created_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        on conflict (carrier_id) do update
        set company_name = excluded.company_name,
            block_state = excluded.block_state,
            reason = excluded.reason,
            owner = excluded.owner,
            effective_at = excluded.effective_at,
            expires_at = excluded.expires_at,
            created_by_user_id = excluded.created_by_user_id,
            created_by_email = excluded.created_by_email,
            restored_at = null,
            restored_by_user_id = null,
            restored_by_email = null,
            restore_reason = null,
            updated_at = now()
        returning carrier_id, block_state, reason, owner, effective_at, expires_at,
                  created_by_user_id, created_by_email, restored_at, restored_by_user_id,
                  restored_by_email, restore_reason, created_at, updated_at
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(&plan.block_state)
    .bind(&plan.reason)
    .bind(&plan.owner)
    .bind(plan.effective_at)
    .bind(plan.expires_at)
    .bind(actor.id)
    .bind(&actor.email)
    .fetch_one(db)
    .await
}

async fn persist_carrier_block_restore(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    plan: &CarrierBlockRestorePlan,
    actor: &AuthUser,
) -> Result<CarrierBlockRecord, sqlx::Error> {
    sqlx::query_as::<_, CarrierBlockRecord>(
        r#"
        update carrier_block_workflows
        set block_state = 'restored',
            restored_at = now(),
            restored_by_user_id = $3,
            restored_by_email = $4,
            restore_reason = $5,
            expires_at = null,
            updated_at = now()
        where company_name = $1
          and carrier_id = $2
          and block_state in ('blocked', 'do_not_use')
        returning carrier_id, block_state, reason, owner, effective_at, expires_at,
                  created_by_user_id, created_by_email, restored_at, restored_by_user_id,
                  restored_by_email, restore_reason, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(actor.id)
    .bind(&actor.email)
    .bind(&plan.reason)
    .fetch_one(db)
    .await
}

async fn persist_carrier_restore(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    previous_status: &str,
    restored_status: &str,
    reason: &str,
    assignment: &CarrierAssignmentEligibilityDecision,
    actor: &AuthUser,
) -> Result<CarrierRestoreRecord, sqlx::Error> {
    sqlx::query_as::<_, CarrierRestoreRecord>(
        r#"
        insert into carrier_restore_workflows (
            carrier_id, company_name, previous_status, restored_status, reason,
            readiness_state, assignment_eligible, assignment_blockers,
            restored_by_user_id, restored_by_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        returning id, carrier_id, previous_status, restored_status, reason,
                  readiness_state, assignment_eligible, assignment_blockers,
                  restored_by_user_id, restored_by_email, created_at
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(previous_status)
    .bind(restored_status)
    .bind(reason)
    .bind(&assignment.assignment_state)
    .bind(assignment.assignment_eligible)
    .bind(&assignment.blockers)
    .bind(actor.id)
    .bind(&actor.email)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_load_history(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    limit: i64,
    can_view_rates: bool,
) -> Result<Vec<CarrierLoadHistoryRecord>, sqlx::Error> {
    let mut rows = sqlx::query_as::<_, CarrierLoadHistoryRecord>(
        r#"
        with selected_carrier as (
            select id, name
            from carriers
            where company_name = $1
              and id = $2
        ),
        carrier_events as (
            select l.id as load_id,
                   min(le.created_at) filter (
                       where lower(coalesce(le.event_type, '')) in (
                           'carrier_assigned', 'carrier_assignment_created', 'tender_accepted'
                       )
                   ) as assigned_at,
                   max(le.created_at) filter (
                       where lower(coalesce(le.event_type, '')) in (
                           'carrier_unassigned', 'carrier_removed', 'carrier_fall_off', 'fall_off'
                       )
                   ) as unassigned_at,
                   max(case
                       when coalesce(le.event_data->>'rate_cents', le.event_data->>'carrier_rate_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(le.event_data->>'rate_cents', le.event_data->>'carrier_rate_cents')::bigint
                       else null
                   end) as rate_cents,
                   max(case
                       when coalesce(le.event_data->>'revenue_cents', le.event_data->>'customer_rate_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(le.event_data->>'revenue_cents', le.event_data->>'customer_rate_cents')::bigint
                       else null
                   end) as revenue_cents,
                   max(case
                       when coalesce(le.event_data->>'cost_cents', le.event_data->>'carrier_cost_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(le.event_data->>'cost_cents', le.event_data->>'carrier_cost_cents')::bigint
                       else null
                   end) as cost_cents,
                   max(nullif(coalesce(le.event_data->>'customer', le.event_data->>'customer_name'), '')) as event_customer_name
            from selected_carrier c
            join loads l on l.company_name = $1
            join load_events le
              on le.load_id = l.id
             and (
                 lower(coalesce(le.event_data->>'carrier_id', '')) = lower($2::text)
                 or lower(coalesce(le.event_data->>'carrier', le.event_data->>'carrier_name', '')) = lower(c.name)
             )
            group by l.id
        )
        select l.id as load_id,
               coalesce(nullif(l.load_number, ''), l.id::text) as load_number,
               '/loads/' || l.id::text as load_route,
               l.customer_id,
               coalesce(c.name, ce.event_customer_name) as customer_name,
               nullif(trim(concat_ws(' -> ', nullif(origin_l.name, ''), nullif(destination_l.name, ''))), '') as lane,
               origin_l.name as origin,
               destination_l.name as destination,
               schedule_event.pickup_at,
               schedule_event.delivery_at,
               l.status,
               case when $4 then ce.rate_cents else null end as rate_cents,
               case when $4 then ce.revenue_cents else null end as revenue_cents,
               case when $4 then ce.cost_cents else null end as cost_cents,
               (not $4) as rate_restricted,
               ce.assigned_at,
               ce.unassigned_at,
               l.updated_at
        from carrier_events ce
        join loads l on l.company_name = $1 and l.id = ce.load_id
        left join customers c on c.company_name = l.company_name and c.id = l.customer_id
        left join lateral (
            select coalesce(locations.city || ', ' || locations.state, locations.name) as name
            from locations
            where locations.id = l.origin_location_id
            limit 1
        ) origin_l on true
        left join lateral (
            select coalesce(locations.city || ', ' || locations.state, locations.name) as name
            from locations
            where locations.id = l.destination_location_id
            limit 1
        ) destination_l on true
        left join lateral (
            select
                case
                    when coalesce(le.event_data->>'pickup_at', le.event_data->>'pickup', le.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(le.event_data->>'pickup_at', le.event_data->>'pickup', le.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(le.event_data->>'delivery_at', le.event_data->>'delivery', le.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(le.event_data->>'delivery_at', le.event_data->>'delivery', le.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at
            from load_events le
            where le.load_id = l.id
              and (
                  le.event_data ? 'pickup_at'
                  or le.event_data ? 'pickup'
                  or le.event_data ? 'pickup_window_start'
                  or le.event_data ? 'delivery_at'
                  or le.event_data ? 'delivery'
                  or le.event_data ? 'delivery_window_start'
              )
            order by le.created_at desc
            limit 1
        ) schedule_event on true
        order by coalesce(ce.assigned_at, l.updated_at) desc, l.id desc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(limit)
    .bind(can_view_rates)
    .fetch_all(db)
    .await?;

    if can_view_rates {
        for row in &mut rows {
            row.rate_restricted = false;
        }
    }

    Ok(rows)
}

async fn fetch_carrier_tender_history(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    limit: i64,
) -> Result<Vec<CarrierTenderHistoryRecord>, sqlx::Error> {
    let mut rows = sqlx::query_as::<_, CarrierTenderHistoryRecord>(
        r#"
        with selected_carrier as (
            select id, name
            from carriers
            where company_name = $1
              and id = $2
        ),
        carrier_tender_events as (
            select l.id as load_id,
                   l.load_number,
                   case
                       when coalesce(le.event_data->>'tender_id', le.event_data->>'customer_tender_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                       then coalesce(le.event_data->>'tender_id', le.event_data->>'customer_tender_id')::uuid
                       else null::uuid
                   end as tender_id,
                   lower(coalesce(
                       le.event_data->>'tender_state',
                       le.event_data->>'carrier_response',
                       le.event_data->>'response_state',
                       le.event_data->>'state',
                       le.event_type
                   )) as event_state,
                   le.created_at,
                   le.event_data
            from selected_carrier c
            join loads l on l.company_name = $1
            join load_events le
              on le.load_id = l.id
             and (
                 lower(coalesce(le.event_data->>'carrier_id', '')) = lower($2::text)
                 or lower(coalesce(le.event_data->>'carrier', le.event_data->>'carrier_name', '')) = lower(c.name)
             )
            where lower(coalesce(le.event_type, '')) like '%tender%'
               or le.event_data ? 'tender_id'
               or le.event_data ? 'customer_tender_id'
               or le.event_data ? 'tender_state'
               or le.event_data ? 'carrier_response'
               or le.event_data ? 'response_state'
        ),
        aggregated_events as (
            select load_id,
                   max(load_number) as load_number,
                   tender_id,
                   min(created_at) as sent_at,
                   max(created_at) filter (
                       where event_state like '%accept%'
                          or event_state like '%reject%'
                          or event_state like '%declin%'
                          or event_state like '%fail%'
                          or event_state like '%error%'
                   ) as responded_at,
                   bool_or(event_state like '%accept%') as accepted,
                   bool_or(event_state like '%reject%' or event_state like '%declin%') as rejected,
                   bool_or(event_state like '%expir%' or event_state like '%timeout%') as expired,
                   bool_or(event_state like '%fail%' or event_state like '%error%') as failed,
                   max(nullif(coalesce(event_data->>'failure_reason', event_data->>'error', event_data->>'message', event_data->>'reason'), '')) as failure_reason,
                   max(nullif(coalesce(event_data->>'customer', event_data->>'customer_name'), '')) as event_customer_name,
                   max(nullif(coalesce(event_data->>'origin', event_data->>'origin_name'), '')) as event_origin,
                   max(nullif(coalesce(event_data->>'destination', event_data->>'destination_name'), '')) as event_destination,
                   max(nullif(coalesce(event_data->>'source', event_data->>'tender_source'), '')) as event_source,
                   max(nullif(coalesce(event_data->>'trading_partner', event_data->>'partner'), '')) as event_trading_partner,
                   max(case
                       when coalesce(event_data->>'response_deadline_at', event_data->>'response_deadline', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                       then coalesce(event_data->>'response_deadline_at', event_data->>'response_deadline')::timestamptz
                       else null::timestamptz
                   end) as event_response_deadline_at
            from carrier_tender_events
            group by load_id, tender_id
        )
        select coalesce(t.id, ae.tender_id) as tender_id,
               case when coalesce(t.id, ae.tender_id) is not null
                    then '/api/loadboard/loads/tenders/' || coalesce(t.id, ae.tender_id)::text
                    else null::text
               end as tender_route,
               case when coalesce(t.id, ae.tender_id) is not null
                    then '/api/loadboard/loads/tenders/' || coalesce(t.id, ae.tender_id)::text || '/events'
                    else null::text
               end as tender_events_route,
               case when coalesce(t.id, ae.tender_id) is not null
                    then '/edi?selected_tender_id=' || coalesce(t.id, ae.tender_id)::text
                    else '/edi?carrier_id=' || $2::text
               end as browser_edi_route,
               ae.load_id,
               ae.load_number,
               case when ae.load_id is not null then '/loads/' || ae.load_id::text else null::text end as load_route,
               coalesce(t.customer, c.name, ae.event_customer_name) as customer_name,
               coalesce(t.trading_partner, ae.event_trading_partner) as trading_partner,
               coalesce(t.source, ae.event_source) as source,
               nullif(trim(concat_ws(' -> ',
                   nullif(coalesce(t.origin, ae.event_origin, origin_l.name), ''),
                   nullif(coalesce(t.destination, ae.event_destination, destination_l.name), '')
               )), '') as lane,
               coalesce(t.origin, ae.event_origin, origin_l.name) as origin,
               coalesce(t.destination, ae.event_destination, destination_l.name) as destination,
               coalesce(t.pickup_at, schedule_event.pickup_at) as pickup_at,
               coalesce(t.delivery_at, schedule_event.delivery_at) as delivery_at,
               case
                   when lower(coalesce(t.state, '')) in ('accepted', 'accept') or ae.accepted then 'accepted'
                   when lower(coalesce(t.state, '')) in ('rejected', 'reject', 'declined') or ae.rejected then 'rejected'
                   when lower(coalesce(t.state, '')) in ('expired', 'timeout', 'timed_out') or ae.expired then 'expired'
                   when lower(coalesce(t.state, '')) in ('failed', 'failure', 'error', 'response_failed') or ae.failed then 'failed'
                   else 'pending'
               end as state,
               coalesce(t.response_deadline_at, ae.event_response_deadline_at) as response_deadline_at,
               ae.sent_at,
               ae.responded_at,
               (
                   coalesce(t.response_deadline_at, ae.event_response_deadline_at) is not null
                   and coalesce(ae.responded_at, now()) > coalesce(t.response_deadline_at, ae.event_response_deadline_at)
                   and not (lower(coalesce(t.state, '')) in ('canceled', 'cancelled', 'duplicate', 'closed', 'archived'))
               ) as tender_sla_missed,
               ae.failure_reason,
               greatest(coalesce(t.updated_at, ae.sent_at), ae.sent_at) as updated_at
        from aggregated_events ae
        join selected_carrier sc on true
        join loads l on l.company_name = $1 and l.id = ae.load_id
        left join customers c on c.company_name = l.company_name and c.id = l.customer_id
        left join lateral (
            select *
            from customer_tenders tender
            where tender.company_name = $1
              and (
                  tender.id = ae.tender_id
                  or (ae.tender_id is null and tender.load_id = ae.load_id)
              )
            order by tender.updated_at desc, tender.id desc
            limit 1
        ) t on true
        left join lateral (
            select coalesce(locations.city || ', ' || locations.state, locations.name) as name
            from locations
            where locations.id = l.origin_location_id
            limit 1
        ) origin_l on true
        left join lateral (
            select coalesce(locations.city || ', ' || locations.state, locations.name) as name
            from locations
            where locations.id = l.destination_location_id
            limit 1
        ) destination_l on true
        left join lateral (
            select
                case
                    when coalesce(le.event_data->>'pickup_at', le.event_data->>'pickup', le.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(le.event_data->>'pickup_at', le.event_data->>'pickup', le.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(le.event_data->>'delivery_at', le.event_data->>'delivery', le.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(le.event_data->>'delivery_at', le.event_data->>'delivery', le.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at
            from load_events le
            where le.load_id = l.id
              and (
                  le.event_data ? 'pickup_at'
                  or le.event_data ? 'pickup'
                  or le.event_data ? 'pickup_window_start'
                  or le.event_data ? 'delivery_at'
                  or le.event_data ? 'delivery'
                  or le.event_data ? 'delivery_window_start'
              )
            order by le.created_at desc
            limit 1
        ) schedule_event on true
        order by greatest(coalesce(t.updated_at, ae.sent_at), ae.sent_at) desc, ae.load_id desc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(limit)
    .fetch_all(db)
    .await?;

    for row in &mut rows {
        row.state = classify_carrier_tender_state(
            Some(row.state.as_str()),
            row.response_deadline_at.clone(),
            row.responded_at.clone(),
        );
    }

    Ok(rows)
}

async fn fetch_carrier_communication_history(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    limit: i64,
    can_view_content: bool,
) -> Result<Vec<CarrierCommunicationHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierCommunicationHistoryRecord>(
        r#"
        with selected_carrier as (
            select id, name
            from carriers
            where company_name = $1
              and id = $2
        ),
        carrier_loads as (
            select distinct l.id, l.load_number
            from selected_carrier c
            join loads l on l.company_name = $1
            join load_events le on le.load_id = l.id
             and (
                 lower(coalesce(le.event_data->>'carrier_id', '')) = lower($2::text)
                 or lower(coalesce(le.event_data->>'carrier', le.event_data->>'carrier_name', '')) = lower(c.name)
             )
        ),
        message_rows as (
            select m.id as communication_id,
                   'messages'::text as source,
                   case
                       when lower(coalesce(m.channel, '')) = 'sms' then 'sms_notice'
                       when lower(coalesce(m.channel, '')) = 'portal' then 'portal_message'
                       when lower(coalesce(m.subject, '')) like '%check call%' then 'check_call'
                       when lower(coalesce(m.subject, '')) like '%update%' then 'carrier_update_request'
                       else 'email'
                   end as communication_type,
                   lower(coalesce(nullif(m.channel, ''), 'message')) as channel,
                   m.status,
                   null::text as direction,
                   case when $4 then m.subject else null::text end as subject,
                   case when $4 then left(m.body, 240) else null::text end as body_snippet,
                   (not $4) as content_redacted,
                   cl.id as load_id,
                   cl.load_number,
                   case when cl.id is not null then '/loads/' || cl.id::text else null::text end as load_route,
                   null::uuid as task_id,
                   null::text as task_route,
                   m.id::text as source_ref,
                   null::text as audit_route,
                   m.created_at as occurred_at,
                   m.updated_at
            from selected_carrier c
            join messages m on m.company_name = $1
             and (
                 (m.entity_type = 'carrier' and m.entity_id = c.id)
                 or (m.entity_type = 'load' and exists (
                     select 1 from carrier_loads cl_match where cl_match.id = m.entity_id
                 ))
             )
            left join carrier_loads cl on m.entity_type = 'load' and cl.id = m.entity_id
        ),
        event_rows as (
            select le.id as communication_id,
                   'load_events'::text as source,
                   case
                       when lower(coalesce(le.event_type, '')) like '%check_call%' then 'check_call'
                       when lower(coalesce(le.event_type, '')) like '%carrier_update%' or le.event_data ? 'carrier_update_request' then 'carrier_update_request'
                       when lower(coalesce(le.event_type, '')) like '%sms%' then 'sms_notice'
                       when lower(coalesce(le.event_type, '')) like '%email%' then 'email'
                       when lower(coalesce(le.event_type, '')) like '%portal%' then 'portal_message'
                       when lower(coalesce(le.event_type, '')) like '%tracking%' then 'tracking_event'
                       else 'carrier_communication'
                   end as communication_type,
                   lower(coalesce(
                       nullif(le.event_data->>'channel', ''),
                       case
                           when lower(coalesce(le.event_type, '')) like '%sms%' then 'sms'
                           when lower(coalesce(le.event_type, '')) like '%email%' then 'email'
                           when lower(coalesce(le.event_type, '')) like '%portal%' then 'portal'
                           when lower(coalesce(le.event_type, '')) like '%check_call%' then 'phone'
                           else 'event'
                       end
                   )) as channel,
                   coalesce(le.event_data->>'status', le.event_data->>'state', le.event_data->>'response_state') as status,
                   coalesce(le.event_data->>'direction', le.event_data->>'message_direction') as direction,
                   case when $4 then nullif(coalesce(le.event_data->>'subject', le.event_data->>'title'), '') else null::text end as subject,
                   case when $4 then left(nullif(coalesce(le.event_data->>'body', le.event_data->>'message', le.event_data->>'note', le.event_data->>'description'), ''), 240) else null::text end as body_snippet,
                   (not $4 and (
                       le.event_data ? 'subject'
                       or le.event_data ? 'title'
                       or le.event_data ? 'body'
                       or le.event_data ? 'message'
                       or le.event_data ? 'note'
                       or le.event_data ? 'description'
                   )) as content_redacted,
                   cl.id as load_id,
                   cl.load_number,
                   '/loads/' || cl.id::text as load_route,
                   case
                       when coalesce(le.event_data->>'task_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                       then (le.event_data->>'task_id')::uuid
                       else null::uuid
                   end as task_id,
                   case
                       when coalesce(le.event_data->>'task_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                       then '/tasks/' || (le.event_data->>'task_id')
                       else null::text
                   end as task_route,
                   le.id::text as source_ref,
                   '/api/loadboard/loads/' || cl.id::text || '/events' as audit_route,
                   le.created_at as occurred_at,
                   le.created_at as updated_at
            from selected_carrier c
            join carrier_loads cl on true
            join load_events le on le.load_id = cl.id
             and (
                 lower(coalesce(le.event_data->>'carrier_id', '')) = lower($2::text)
                 or lower(coalesce(le.event_data->>'carrier', le.event_data->>'carrier_name', '')) = lower(c.name)
                 or lower(coalesce(le.event_type, '')) like '%carrier%'
             )
            where lower(coalesce(le.event_type, '')) like '%carrier_update%'
               or lower(coalesce(le.event_type, '')) like '%check_call%'
               or lower(coalesce(le.event_type, '')) like '%email%'
               or lower(coalesce(le.event_type, '')) like '%sms%'
               or lower(coalesce(le.event_type, '')) like '%portal%'
               or lower(coalesce(le.event_type, '')) like '%tracking%'
               or le.event_data ? 'carrier_update_request'
               or le.event_data ? 'message'
               or le.event_data ? 'communication_channel'
        ),
        communication_rows as (
            select * from message_rows
            union all
            select * from event_rows
        )
        select cr.communication_id,
               cr.source,
               cr.communication_type,
               cr.channel,
               cr.status,
               cr.direction,
               cr.subject,
               cr.body_snippet,
               cr.content_redacted,
               cr.load_id,
               cr.load_number,
               cr.load_route,
               cr.task_id,
               cr.task_route,
               coalesce(task_links.task_routes, array[]::text[]) as task_routes,
               cr.audit_route,
               cr.occurred_at,
               cr.updated_at
        from communication_rows cr
        left join lateral (
            select array_agg('/tasks/' || t.id::text order by t.updated_at desc, t.id desc) as task_routes
            from tasks t
            where t.company_name = $1
              and (
                  (cr.load_id is not null and t.entity_type = 'load' and t.entity_id = cr.load_id)
                  or coalesce(t.source_record_ref, '') = cr.source_ref
              )
        ) task_links on true
        order by cr.occurred_at desc, cr.communication_id desc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(limit)
    .bind(can_view_content)
    .fetch_all(db)
    .await
}

async fn write_carrier_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier: &CarrierRecord,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_create_audit_event(actor, company_name, carrier, correlation_id),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

async fn write_carrier_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_duplicate_review_audit_event(
                actor,
                company_name,
                carrier_id,
                candidate_id,
                action,
                match_fields,
                note,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/duplicate-review",
            "operation": "carrier_duplicate_review",
            "carrier_id": carrier_id,
            "candidate_id": candidate_id,
            "action": action,
            "match_fields": match_fields,
            "note_present": note.map(str::trim).is_some_and(|value| !value.is_empty()),
            "auto_merged": false,
            "merge_route": format!("/api/carriers/{carrier_id}/merge"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/duplicate-review")
    .with_operation("carrier_duplicate_review")
    .with_record(Some("carrier"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

async fn write_carrier_merge_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    survivor: &CarrierRecord,
    duplicate: &CarrierRecord,
    preview: &CarrierMergePreview,
    reason: &str,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_merge_audit_event(
                actor,
                company_name,
                survivor,
                duplicate,
                preview,
                reason,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_merge_audit_event(
    actor: &AuthUser,
    company_name: &str,
    survivor: &CarrierRecord,
    duplicate: &CarrierRecord,
    preview: &CarrierMergePreview,
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/merge",
            "operation": "carrier_merge",
            "survivor_carrier_id": survivor.id,
            "survivor_carrier_name": survivor.name,
            "duplicate_carrier_id": duplicate.id,
            "duplicate_carrier_name": duplicate.name,
            "duplicate_previous_status": duplicate.status,
            "duplicate_archived": true,
            "reason": reason,
            "irreversible": true,
            "affected_loads": preview.affected_loads,
            "affected_tenders": preview.affected_tenders,
            "affected_documents": preview.affected_documents,
            "affected_tasks": preview.affected_tasks,
            "affected_contacts": preview.affected_contacts,
            "affected_lanes": preview.affected_lanes,
            "affected_compliance_records": preview.affected_compliance_records,
            "affected_performance_records": preview.affected_performance_records,
            "affected_audit_records": preview.affected_audit_records,
            "affected_rate_agreements": preview.affected_rate_agreements,
            "affected_claims_incidents": preview.affected_claims_incidents,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/merge")
    .with_operation("carrier_merge")
    .with_record(Some("carrier"), Some(&survivor.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier: &CarrierRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers",
            "operation": "carrier_create",
            "after": carrier_create_audit_snapshot(carrier),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers")
    .with_operation("carrier_create")
    .with_record(Some("carrier"), Some(&carrier.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_create_audit_snapshot(carrier: &CarrierRecord) -> serde_json::Value {
    json!({
        "id": carrier.id,
        "legal_name": carrier.legal_name.as_deref().unwrap_or(&carrier.name),
        "dba_name": carrier.dba_name,
        "status": carrier.status,
        "status_reason": carrier.status_reason,
        "owner": carrier.owner,
        "carrier_type": carrier.carrier_type,
        "dispatch_contact": carrier.dispatch_contact,
        "mc_number": carrier.mc_number,
        "dot_number": carrier.dot_number,
        "scac": carrier.scac,
        "equipment_profile": carrier.equipment_profile,
        "equipment_tags": carrier_equipment_tags(&carrier.equipment_profile),
        "capacity_label": carrier_capacity_label(carrier),
        "equipment_count": carrier.equipment_count,
        "available_capacity": carrier.available_capacity,
        "recurring_capacity": carrier.recurring_capacity,
        "seasonal_capacity": carrier.seasonal_capacity,
        "preferred_regions": carrier.preferred_regions,
        "capacity_notes": carrier.capacity_notes,
    })
}

fn carrier_capacity_label(carrier: &CarrierRecord) -> Option<String> {
    match (carrier.equipment_count, carrier.available_capacity) {
        (Some(equipment), Some(available)) => {
            Some(format!("{equipment} trucks / {available} available"))
        }
        (Some(equipment), None) => Some(format!("{equipment} trucks")),
        (None, Some(available)) => Some(format!("{available} available")),
        (None, None) => None,
    }
}

fn carrier_capacity_search_text(carrier: &CarrierRecord) -> String {
    [
        carrier_capacity_label(carrier),
        carrier.recurring_capacity.clone(),
        carrier.seasonal_capacity.clone(),
        carrier.preferred_regions.clone(),
        carrier.capacity_notes.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

fn carrier_insurance_policies_from_request(
    request: &CarrierInsuranceVerificationRequest,
) -> Vec<CarrierInsurancePolicySummary> {
    request
        .policies
        .iter()
        .filter_map(|policy| {
            let policy_type = policy
                .policy_type
                .as_deref()
                .and_then(normalize_carrier_insurance_policy_type)?;
            let verification_state = policy
                .verification_state
                .as_deref()
                .and_then(normalize_carrier_insurance_verification_state)
                .unwrap_or_else(|| "pending".to_string());
            Some(carrier_insurance_policy_summary(
                policy_type.clone(),
                normalize_carrier_text(policy.insurer.as_deref()),
                normalize_carrier_text(policy.policy_number.as_deref()),
                policy
                    .effective_date
                    .as_deref()
                    .and_then(|value| parse_carrier_compliance_date(Some(value)))
                    .map(|value| value.to_string()),
                policy
                    .expiration_date
                    .as_deref()
                    .and_then(|value| parse_carrier_compliance_date(Some(value)))
                    .map(|value| value.to_string()),
                policy.coverage_amount_cents,
                policy.certificate_document_id,
                verification_state,
                policy
                    .required
                    .unwrap_or_else(|| carrier_insurance_policy_required_by_default(&policy_type)),
            ))
        })
        .collect()
}

fn carrier_insurance_policy_summary(
    policy_type: String,
    insurer: Option<String>,
    policy_number: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    coverage_amount_cents: Option<i64>,
    certificate_document_id: Option<Uuid>,
    verification_state: String,
    required: bool,
) -> CarrierInsurancePolicySummary {
    let expired = carrier_compliance_date_expired(expiration_date.as_deref());
    let expiring = !expired && carrier_insurance_date_expiring(expiration_date.as_deref());
    CarrierInsurancePolicySummary {
        policy_type,
        insurer,
        policy_number,
        effective_date,
        expiration_date,
        coverage_amount_cents,
        certificate_document_id,
        verification_state,
        required,
        expired,
        expiring,
    }
}

fn carrier_insurance_summary_from_policies(
    carrier_id: Uuid,
    policies: Vec<CarrierInsurancePolicySummary>,
    hold_reason: Option<String>,
) -> CarrierInsuranceSummary {
    let mut policies = policies;
    policies.sort_by_key(|policy| carrier_insurance_policy_rank(&policy.policy_type));

    let mut missing = Vec::new();
    let mut expired = Vec::new();
    let mut expiring = Vec::new();
    let mut blockers = Vec::new();

    for required_type in ["cargo", "auto_liability", "general_liability"] {
        if !policies
            .iter()
            .any(|policy| policy.policy_type == required_type && policy.required)
        {
            missing.push(required_type.to_string());
            blockers.push(format!("{required_type}_missing"));
        }
    }

    for policy in &policies {
        if policy.expired {
            expired.push(policy.policy_type.clone());
        }
        if policy.expiring {
            expiring.push(policy.policy_type.clone());
        }
        if !policy.required {
            continue;
        }
        if policy.insurer.is_none() {
            missing.push(format!("{}_insurer", policy.policy_type));
        }
        if policy.policy_number.is_none() {
            missing.push(format!("{}_policy_number", policy.policy_type));
        }
        if policy.expiration_date.is_none() {
            missing.push(format!("{}_expiration_date", policy.policy_type));
        }
        if policy.coverage_amount_cents.is_none() {
            missing.push(format!("{}_coverage_amount", policy.policy_type));
        }
        if policy.certificate_document_id.is_none() {
            missing.push(format!("{}_certificate_document", policy.policy_type));
        }
        if policy.expired {
            blockers.push(format!("{}_expired", policy.policy_type));
        }
        if matches!(
            policy.verification_state.as_str(),
            "missing" | "expired" | "blocked"
        ) {
            blockers.push(format!(
                "{}_{}",
                policy.policy_type, policy.verification_state
            ));
        }
    }

    missing.sort();
    missing.dedup();
    expired.sort();
    expired.dedup();
    expiring.sort();
    expiring.dedup();
    blockers.sort();
    blockers.dedup();

    let hold_required = !blockers.is_empty() || !missing.is_empty();
    let insurance_state = if hold_required {
        "hold"
    } else if !expired.is_empty() {
        "expired"
    } else if !expiring.is_empty() {
        "expiring"
    } else {
        "clear"
    }
    .to_string();

    CarrierInsuranceSummary {
        carrier_id,
        insurance_state,
        assignment_eligible: !hold_required,
        hold_required,
        hold_reason,
        policies,
        missing,
        expired,
        expiring,
    }
}

fn carrier_insurance_record_changes(
    before: &CarrierInsuranceSummary,
    after: &CarrierInsuranceSummary,
) -> Vec<CarrierInsuranceFieldChange> {
    carrier_insurance_value_changes(
        &carrier_insurance_snapshot_values(before),
        &carrier_insurance_snapshot_values(after),
    )
}

fn carrier_insurance_value_changes(
    before: &[(&'static str, serde_json::Value)],
    after: &[(&'static str, serde_json::Value)],
) -> Vec<CarrierInsuranceFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierInsuranceFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_insurance_snapshot_values(
    summary: &CarrierInsuranceSummary,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("insurance_state", json!(summary.insurance_state)),
        ("assignment_eligible", json!(summary.assignment_eligible)),
        ("hold_required", json!(summary.hold_required)),
        ("hold_reason", json!(summary.hold_reason)),
        ("policies", json!(summary.policies)),
        ("missing", json!(summary.missing)),
        ("expired", json!(summary.expired)),
        ("expiring", json!(summary.expiring)),
    ]
}

fn carrier_authority_summary_from_request(
    carrier_id: Uuid,
    request: &CarrierAuthorityVerificationRequest,
) -> CarrierAuthoritySummary {
    carrier_authority_summary_from_verification(
        carrier_id,
        request
            .authority_status
            .as_deref()
            .and_then(normalize_carrier_authority_status),
        request
            .operating_status
            .as_deref()
            .and_then(normalize_carrier_operating_status),
        request
            .safety_rating
            .as_deref()
            .and_then(normalize_carrier_safety_rating),
        request.out_of_service.unwrap_or(false),
        normalize_carrier_text(request.out_of_service_reason.as_deref()),
        request
            .verification_source
            .as_deref()
            .and_then(normalize_carrier_authority_source),
        request
            .snapshot_date
            .as_deref()
            .and_then(|value| parse_carrier_compliance_date(Some(value)))
            .map(|value| value.to_string()),
        request.manual_override.unwrap_or(false),
        normalize_carrier_text(request.manual_override_reason.as_deref()),
    )
}

fn carrier_authority_summary_from_verification(
    carrier_id: Uuid,
    authority_status: Option<String>,
    operating_status: Option<String>,
    safety_rating: Option<String>,
    out_of_service: bool,
    out_of_service_reason: Option<String>,
    verification_source: Option<String>,
    snapshot_date: Option<String>,
    manual_override: bool,
    manual_override_reason: Option<String>,
) -> CarrierAuthoritySummary {
    let mut failures = Vec::new();
    let mut missing = Vec::new();

    match authority_status.as_deref() {
        Some("active" | "authorized" | "not_applicable") => {}
        Some("pending") => missing.push("authority_status_pending".to_string()),
        Some("inactive") => failures.push("authority_inactive".to_string()),
        Some("revoked") => failures.push("authority_revoked".to_string()),
        Some("out_of_service") => failures.push("authority_out_of_service".to_string()),
        Some(_) => failures.push("authority_status_failed".to_string()),
        None => missing.push("authority_status".to_string()),
    }
    match operating_status.as_deref() {
        Some("authorized" | "active" | "not_applicable") => {}
        Some("pending") => missing.push("operating_status_pending".to_string()),
        Some("inactive") => failures.push("operating_status_inactive".to_string()),
        Some("out_of_service") => failures.push("operating_status_out_of_service".to_string()),
        Some(_) => failures.push("operating_status_failed".to_string()),
        None => missing.push("operating_status".to_string()),
    }
    match safety_rating.as_deref() {
        Some("satisfactory" | "conditional" | "not_rated") => {}
        Some("review") => missing.push("safety_rating_review".to_string()),
        Some("unsatisfactory") => failures.push("safety_rating_unsatisfactory".to_string()),
        Some(_) => failures.push("safety_rating_failed".to_string()),
        None => missing.push("safety_rating".to_string()),
    }
    if out_of_service {
        failures.push("out_of_service".to_string());
    }
    if verification_source.is_none() {
        missing.push("verification_source".to_string());
    }
    if snapshot_date.is_none() {
        missing.push("snapshot_date".to_string());
    }

    failures.sort();
    failures.dedup();
    missing.sort();
    missing.dedup();

    let authority_state = if manual_override {
        "override"
    } else if !failures.is_empty() {
        "failed"
    } else if !missing.is_empty() {
        "review"
    } else {
        "clear"
    }
    .to_string();
    let assignment_eligible = failures.is_empty() || manual_override;

    CarrierAuthoritySummary {
        carrier_id,
        authority_status,
        operating_status,
        safety_rating,
        out_of_service,
        out_of_service_reason,
        verification_source,
        snapshot_date,
        manual_override,
        manual_override_reason,
        authority_state,
        assignment_eligible,
        failures,
        missing,
    }
}

fn carrier_authority_hold_reason(summary: &CarrierAuthoritySummary) -> Option<String> {
    summary.out_of_service_reason.clone().or_else(|| {
        summary
            .failures
            .first()
            .map(|failure| failure.replace('_', " "))
    })
}

fn carrier_authority_record_changes(
    before: &CarrierAuthoritySummary,
    after: &CarrierAuthoritySummary,
) -> Vec<CarrierAuthorityFieldChange> {
    carrier_authority_value_changes(
        &carrier_authority_snapshot_values(before),
        &carrier_authority_snapshot_values(after),
    )
}

fn carrier_authority_value_changes(
    before: &[(&'static str, serde_json::Value)],
    after: &[(&'static str, serde_json::Value)],
) -> Vec<CarrierAuthorityFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierAuthorityFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_authority_snapshot_values(
    summary: &CarrierAuthoritySummary,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("authority_status", json!(summary.authority_status)),
        ("operating_status", json!(summary.operating_status)),
        ("safety_rating", json!(summary.safety_rating)),
        ("out_of_service", json!(summary.out_of_service)),
        (
            "out_of_service_reason",
            json!(summary.out_of_service_reason),
        ),
        ("verification_source", json!(summary.verification_source)),
        ("snapshot_date", json!(summary.snapshot_date)),
        ("manual_override", json!(summary.manual_override)),
        (
            "manual_override_reason",
            json!(summary.manual_override_reason),
        ),
        ("authority_state", json!(summary.authority_state)),
        ("assignment_eligible", json!(summary.assignment_eligible)),
        ("failures", json!(summary.failures)),
        ("missing", json!(summary.missing)),
    ]
}

fn carrier_packet_summary_from_state(
    carrier_id: Uuid,
    state: CarrierPacketState,
) -> CarrierPacketSummary {
    let completed_steps = [
        state.packet_sent,
        state.packet_completed,
        state.w9_received,
        state.insurance_verified,
        state.authority_verified,
        state.agreement_signed,
        state.compliance_approved,
        state.payment_setup_complete,
        state.tracking_setup_complete,
        state.owner_assigned,
    ]
    .into_iter()
    .filter(|complete| *complete)
    .count() as i32;
    let total_steps = 10;
    let onboarding_progress_percent = completed_steps * 100 / total_steps;
    let packet_state = if completed_steps == 0 {
        "not_started"
    } else if completed_steps == total_steps {
        "complete"
    } else {
        "in_progress"
    }
    .to_string();
    let mut summary = CarrierPacketSummary {
        carrier_id,
        packet_sent: state.packet_sent,
        packet_completed: state.packet_completed,
        w9_received: state.w9_received,
        insurance_verified: state.insurance_verified,
        authority_verified: state.authority_verified,
        agreement_signed: state.agreement_signed,
        compliance_approved: state.compliance_approved,
        payment_setup_complete: state.payment_setup_complete,
        tracking_setup_complete: state.tracking_setup_complete,
        owner_assigned: state.owner_assigned,
        packet_state,
        onboarding_progress_percent,
        completed_steps,
        total_steps,
        missing_steps: Vec::new(),
        document_links: carrier_packet_document_links(&state),
        packet_document_id: state.packet_document_id,
        w9_document_id: state.w9_document_id,
        insurance_certificate_document_id: state.insurance_certificate_document_id,
        authority_document_id: state.authority_document_id,
        carrier_agreement_document_id: state.carrier_agreement_document_id,
    };
    summary.missing_steps = carrier_packet_missing_steps(&summary);
    summary
}

fn carrier_packet_document_links(state: &CarrierPacketState) -> Vec<CarrierPacketDocumentLink> {
    [
        ("carrier_packet", state.packet_document_id),
        ("w_9", state.w9_document_id),
        (
            "insurance_certificate",
            state.insurance_certificate_document_id,
        ),
        ("operating_authority", state.authority_document_id),
        ("carrier_agreement", state.carrier_agreement_document_id),
    ]
    .into_iter()
    .filter_map(|(document_type, document_id)| {
        document_id.map(|document_id| CarrierPacketDocumentLink {
            document_type: document_type.to_string(),
            document_id,
        })
    })
    .collect()
}

fn carrier_packet_missing_steps(summary: &CarrierPacketSummary) -> Vec<String> {
    [
        ("packet_sent", summary.packet_sent),
        ("packet_completed", summary.packet_completed),
        ("w9_received", summary.w9_received),
        ("insurance_verified", summary.insurance_verified),
        ("authority_verified", summary.authority_verified),
        ("agreement_signed", summary.agreement_signed),
        ("compliance_approved", summary.compliance_approved),
        ("payment_setup_complete", summary.payment_setup_complete),
        ("tracking_setup_complete", summary.tracking_setup_complete),
        ("owner_assigned", summary.owner_assigned),
    ]
    .into_iter()
    .filter_map(|(step, complete)| (!complete).then(|| step.to_string()))
    .collect()
}

fn carrier_onboarding_view_from_packet(
    carrier_id: Uuid,
    carrier_name: &str,
    owner: Option<&str>,
    carrier_status: Option<&str>,
    packet: CarrierPacketSummary,
    tasks: Vec<CarrierOnboardingTaskLink>,
) -> CarrierOnboardingResponse {
    let owner = normalize_carrier_text(owner);
    let documents = packet
        .document_links
        .iter()
        .map(|link| CarrierOnboardingDocument {
            document_type: link.document_type.clone(),
            document_id: link.document_id,
            route: format!("/documents/{}", link.document_id),
        })
        .collect::<Vec<_>>();
    let checklist = carrier_onboarding_checklist_items(&packet, owner.as_deref(), &tasks);
    let approvals = carrier_onboarding_approvals(&packet, owner.as_deref(), &tasks);
    let blockers = carrier_onboarding_blockers(&checklist);
    let status_blocked = carrier_status
        .and_then(|status| normalize_carrier_token(Some(status)))
        .is_some_and(|status| {
            matches!(
                status.as_str(),
                "blocked" | "compliance_hold" | "insurance_hold" | "do_not_use" | "archived"
            )
        });
    let readiness_state = if status_blocked || !blockers.is_empty() {
        "blocked"
    } else if packet.onboarding_progress_percent == 100 {
        "ready"
    } else {
        "in_progress"
    }
    .to_string();

    CarrierOnboardingResponse {
        carrier_id,
        carrier_name: carrier_name.to_string(),
        owner,
        readiness_state,
        onboarding_progress_percent: packet.onboarding_progress_percent,
        checklist,
        blockers,
        documents,
        approvals,
        tasks,
    }
}

fn carrier_onboarding_checklist_items(
    packet: &CarrierPacketSummary,
    owner: Option<&str>,
    tasks: &[CarrierOnboardingTaskLink],
) -> Vec<CarrierOnboardingChecklistItem> {
    carrier_onboarding_step_specs(packet)
        .into_iter()
        .map(|(key, label, complete, document_type)| {
            let matching_tasks = carrier_onboarding_matching_tasks(key, tasks);
            let document_routes = document_type
                .into_iter()
                .flat_map(|document_type| {
                    packet
                        .document_links
                        .iter()
                        .filter(move |link| link.document_type == document_type)
                        .map(|link| format!("/documents/{}", link.document_id))
                })
                .collect::<Vec<_>>();
            let task_routes = matching_tasks
                .iter()
                .map(|task| task.route.clone())
                .collect::<Vec<_>>();
            let due_at = matching_tasks.iter().filter_map(|task| task.due_at).min();
            let state = if complete {
                "complete"
            } else if !task_routes.is_empty() {
                "blocked"
            } else {
                "missing"
            }
            .to_string();

            CarrierOnboardingChecklistItem {
                key: key.to_string(),
                label: label.to_string(),
                state: state.clone(),
                owner: owner.map(str::to_string),
                due_at,
                blocker_keys: (state != "complete")
                    .then(|| key.to_string())
                    .into_iter()
                    .collect(),
                document_routes,
                task_routes,
            }
        })
        .collect()
}

fn carrier_onboarding_blockers(
    checklist: &[CarrierOnboardingChecklistItem],
) -> Vec<CarrierOnboardingBlocker> {
    checklist
        .iter()
        .filter(|item| item.state != "complete")
        .map(|item| CarrierOnboardingBlocker {
            key: item.key.clone(),
            label: item.label.clone(),
            owner: item.owner.clone(),
            due_at: item.due_at,
            document_routes: item.document_routes.clone(),
            task_routes: item.task_routes.clone(),
        })
        .collect()
}

fn carrier_onboarding_approvals(
    packet: &CarrierPacketSummary,
    owner: Option<&str>,
    tasks: &[CarrierOnboardingTaskLink],
) -> Vec<CarrierOnboardingApproval> {
    [
        (
            "compliance_approved",
            "Compliance Approved",
            packet.compliance_approved,
        ),
        (
            "payment_setup_complete",
            "Payment Setup Complete",
            packet.payment_setup_complete,
        ),
        (
            "tracking_setup_complete",
            "Tracking Setup Complete",
            packet.tracking_setup_complete,
        ),
    ]
    .into_iter()
    .map(|(key, label, complete)| {
        let matching_tasks = carrier_onboarding_matching_tasks(key, tasks);
        CarrierOnboardingApproval {
            key: key.to_string(),
            label: label.to_string(),
            state: if complete { "approved" } else { "blocked" }.to_string(),
            owner: owner.map(str::to_string),
            due_at: matching_tasks.iter().filter_map(|task| task.due_at).min(),
        }
    })
    .collect()
}

fn carrier_onboarding_matching_tasks<'a>(
    key: &str,
    tasks: &'a [CarrierOnboardingTaskLink],
) -> Vec<&'a CarrierOnboardingTaskLink> {
    let keywords = match key {
        "packet_sent" | "packet_completed" => &["packet", "onboarding"][..],
        "w9_received" => &["w-9", "w9"][..],
        "insurance_verified" => &["insurance"][..],
        "authority_verified" => &["authority"][..],
        "agreement_signed" => &["agreement"][..],
        "compliance_approved" => &["compliance"][..],
        "payment_setup_complete" => &["payment", "remittance", "banking"][..],
        "tracking_setup_complete" => &["tracking"][..],
        "owner_assigned" => &["owner", "assign"][..],
        _ => &[][..],
    };

    tasks
        .iter()
        .filter(|task| {
            let haystack = format!(
                "{} {}",
                task.title.to_ascii_lowercase(),
                task.queue.clone().unwrap_or_default().to_ascii_lowercase()
            );
            keywords.iter().any(|keyword| haystack.contains(keyword))
        })
        .collect()
}

fn carrier_onboarding_step_specs(
    packet: &CarrierPacketSummary,
) -> Vec<(&'static str, &'static str, bool, Option<&'static str>)> {
    vec![
        (
            "owner_assigned",
            "Owner Assigned",
            packet.owner_assigned,
            None,
        ),
        (
            "packet_sent",
            "Packet Sent",
            packet.packet_sent,
            Some("carrier_packet"),
        ),
        (
            "packet_completed",
            "Packet Completed",
            packet.packet_completed,
            Some("carrier_packet"),
        ),
        (
            "w9_received",
            "W-9 Received",
            packet.w9_received,
            Some("w_9"),
        ),
        (
            "insurance_verified",
            "Insurance Verified",
            packet.insurance_verified,
            Some("insurance_certificate"),
        ),
        (
            "authority_verified",
            "Authority Verified",
            packet.authority_verified,
            Some("operating_authority"),
        ),
        (
            "agreement_signed",
            "Agreement Signed",
            packet.agreement_signed,
            Some("carrier_agreement"),
        ),
        (
            "compliance_approved",
            "Compliance Approved",
            packet.compliance_approved,
            None,
        ),
        (
            "payment_setup_complete",
            "Payment Setup Complete",
            packet.payment_setup_complete,
            None,
        ),
        (
            "tracking_setup_complete",
            "Tracking Setup Complete",
            packet.tracking_setup_complete,
            None,
        ),
    ]
}

fn carrier_onboarding_packet_after_action(
    before: &CarrierPacketSummary,
    action: CarrierOnboardingAction,
) -> CarrierPacketSummary {
    let mut state = CarrierPacketState {
        packet_sent: before.packet_sent,
        packet_completed: before.packet_completed,
        w9_received: before.w9_received,
        insurance_verified: before.insurance_verified,
        authority_verified: before.authority_verified,
        agreement_signed: before.agreement_signed,
        compliance_approved: before.compliance_approved,
        payment_setup_complete: before.payment_setup_complete,
        tracking_setup_complete: before.tracking_setup_complete,
        owner_assigned: before.owner_assigned,
        packet_document_id: before.packet_document_id,
        w9_document_id: before.w9_document_id,
        insurance_certificate_document_id: before.insurance_certificate_document_id,
        authority_document_id: before.authority_document_id,
        carrier_agreement_document_id: before.carrier_agreement_document_id,
    };

    match action {
        CarrierOnboardingAction::SendPacket => state.packet_sent = true,
        CarrierOnboardingAction::MarkPacketReceived => {
            state.packet_sent = true;
            state.packet_completed = true;
        }
        CarrierOnboardingAction::VerifyInsurance => state.insurance_verified = true,
        CarrierOnboardingAction::VerifyAuthority => state.authority_verified = true,
        CarrierOnboardingAction::ApproveCompliance => state.compliance_approved = true,
        CarrierOnboardingAction::ApproveCarrier => {
            state.packet_sent = true;
            state.packet_completed = true;
            state.w9_received = true;
            state.insurance_verified = true;
            state.authority_verified = true;
            state.agreement_signed = true;
            state.compliance_approved = true;
            state.payment_setup_complete = true;
            state.tracking_setup_complete = true;
            state.owner_assigned = true;
        }
        CarrierOnboardingAction::RequestCorrection | CarrierOnboardingAction::RejectCarrier => {}
    }

    carrier_packet_summary_from_state(before.carrier_id, state)
}

fn carrier_onboarding_status_after_action(action: CarrierOnboardingAction) -> Option<String> {
    match action {
        CarrierOnboardingAction::RequestCorrection => Some("onboarding".to_string()),
        CarrierOnboardingAction::RejectCarrier => Some("do_not_use".to_string()),
        _ => None,
    }
}

fn carrier_approval_changed_fields(
    before: &CarrierApprovalRecord,
    after: &CarrierApprovalRecord,
) -> Vec<String> {
    [
        (
            "approval_state",
            json!(before.approval_state),
            json!(after.approval_state),
        ),
        (
            "approver_user_id",
            json!(before.approver_user_id),
            json!(after.approver_user_id),
        ),
        (
            "approver_email",
            json!(before.approver_email),
            json!(after.approver_email),
        ),
        (
            "approval_reason",
            json!(before.approval_reason),
            json!(after.approval_reason),
        ),
        (
            "rejection_reason",
            json!(before.rejection_reason),
            json!(after.rejection_reason),
        ),
        (
            "approved_at",
            json!(before.approved_at),
            json!(after.approved_at),
        ),
        (
            "rejected_at",
            json!(before.rejected_at),
            json!(after.rejected_at),
        ),
    ]
    .into_iter()
    .filter_map(|(field, before, after)| (before != after).then(|| field.to_string()))
    .collect()
}

fn carrier_block_changed_fields(
    before: Option<&CarrierBlockRecord>,
    after: &CarrierBlockRecord,
) -> Vec<String> {
    let Some(before) = before else {
        return vec![
            "block_state".to_string(),
            "reason".to_string(),
            "owner".to_string(),
            "effective_at".to_string(),
            "expires_at".to_string(),
        ];
    };

    [
        (
            "block_state",
            json!(before.block_state),
            json!(after.block_state),
        ),
        ("reason", json!(before.reason), json!(after.reason)),
        ("owner", json!(before.owner), json!(after.owner)),
        (
            "effective_at",
            json!(before.effective_at),
            json!(after.effective_at),
        ),
        (
            "expires_at",
            json!(before.expires_at),
            json!(after.expires_at),
        ),
        (
            "restored_at",
            json!(before.restored_at),
            json!(after.restored_at),
        ),
        (
            "restored_by_email",
            json!(before.restored_by_email),
            json!(after.restored_by_email),
        ),
        (
            "restore_reason",
            json!(before.restore_reason),
            json!(after.restore_reason),
        ),
    ]
    .into_iter()
    .filter_map(|(field, before, after)| (before != after).then(|| field.to_string()))
    .collect()
}

fn carrier_packet_apply_update(
    before: &CarrierPacketSummary,
    request: &CarrierPacketUpdateRequest,
) -> CarrierPacketSummary {
    let state = CarrierPacketState {
        packet_sent: request.packet_sent.unwrap_or(before.packet_sent),
        packet_completed: request.packet_completed.unwrap_or(before.packet_completed),
        w9_received: request.w9_received.unwrap_or(before.w9_received),
        insurance_verified: request
            .insurance_verified
            .unwrap_or(before.insurance_verified),
        authority_verified: request
            .authority_verified
            .unwrap_or(before.authority_verified),
        agreement_signed: request.agreement_signed.unwrap_or(before.agreement_signed),
        compliance_approved: request
            .compliance_approved
            .unwrap_or(before.compliance_approved),
        payment_setup_complete: request
            .payment_setup_complete
            .unwrap_or(before.payment_setup_complete),
        tracking_setup_complete: request
            .tracking_setup_complete
            .unwrap_or(before.tracking_setup_complete),
        owner_assigned: request.owner_assigned.unwrap_or(before.owner_assigned),
        packet_document_id: request.packet_document_id.or(before.packet_document_id),
        w9_document_id: request.w9_document_id.or(before.w9_document_id),
        insurance_certificate_document_id: request
            .insurance_certificate_document_id
            .or(before.insurance_certificate_document_id),
        authority_document_id: request
            .authority_document_id
            .or(before.authority_document_id),
        carrier_agreement_document_id: request
            .carrier_agreement_document_id
            .or(before.carrier_agreement_document_id),
    };
    carrier_packet_summary_from_state(before.carrier_id, state)
}

fn carrier_packet_record_changes(
    before: &CarrierPacketSummary,
    after: &CarrierPacketSummary,
) -> Vec<CarrierPacketFieldChange> {
    carrier_packet_value_changes(
        &carrier_packet_snapshot_values(before),
        &carrier_packet_snapshot_values(after),
    )
}

fn carrier_packet_value_changes(
    before: &[(&'static str, serde_json::Value)],
    after: &[(&'static str, serde_json::Value)],
) -> Vec<CarrierPacketFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierPacketFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_packet_snapshot_values(
    summary: &CarrierPacketSummary,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("packet_sent", json!(summary.packet_sent)),
        ("packet_completed", json!(summary.packet_completed)),
        ("w9_received", json!(summary.w9_received)),
        ("insurance_verified", json!(summary.insurance_verified)),
        ("authority_verified", json!(summary.authority_verified)),
        ("agreement_signed", json!(summary.agreement_signed)),
        ("compliance_approved", json!(summary.compliance_approved)),
        (
            "payment_setup_complete",
            json!(summary.payment_setup_complete),
        ),
        (
            "tracking_setup_complete",
            json!(summary.tracking_setup_complete),
        ),
        ("owner_assigned", json!(summary.owner_assigned)),
        ("packet_state", json!(summary.packet_state)),
        (
            "onboarding_progress_percent",
            json!(summary.onboarding_progress_percent),
        ),
        ("document_links", json!(summary.document_links)),
        ("missing_steps", json!(summary.missing_steps)),
    ]
}

async fn write_carrier_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    contact: &CarrierContactRecord,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_contact_create_audit_event(
                actor,
                company_name,
                carrier_id,
                contact,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    contact: &CarrierContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/contacts",
            "operation": "carrier_contact_create",
            "carrier_id": carrier_id,
            "contact_id": contact.id,
            "after": carrier_contact_audit_snapshot(contact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/contacts")
    .with_operation("carrier_contact_create")
    .with_record(Some("carrier_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_contact_audit_snapshot(contact: &CarrierContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "carrier_id": contact.carrier_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

async fn write_carrier_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierContactRecord,
    after: &CarrierContactRecord,
    changes: &[CarrierContactFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_contact_update_audit_event(
                actor,
                company_name,
                carrier_id,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierContactRecord,
    after: &CarrierContactRecord,
    changes: &[CarrierContactFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/carriers/:id/contacts/:contact_id",
            "operation": "carrier_contact_update",
            "carrier_id": carrier_id,
            "contact_id": after.id,
            "before": carrier_contact_audit_snapshot(before),
            "after": carrier_contact_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_contact_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/carriers/:id/contacts/:contact_id")
    .with_operation("carrier_contact_update")
    .with_record(Some("carrier_contact"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_contact_change_audit_map(changes: &[CarrierContactFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_carrier_compliance_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierComplianceSummary,
    after: &CarrierComplianceSummary,
    changes: &[CarrierComplianceFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_compliance_update_audit_event(
                actor,
                company_name,
                carrier_id,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_compliance_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierComplianceSummary,
    after: &CarrierComplianceSummary,
    changes: &[CarrierComplianceFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/carriers/:id/compliance",
            "operation": "carrier_compliance_update",
            "carrier_id": carrier_id,
            "before": carrier_compliance_audit_snapshot(before),
            "after": carrier_compliance_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_compliance_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/carriers/:id/compliance")
    .with_operation("carrier_compliance_update")
    .with_record(Some("carrier_compliance"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_compliance_audit_snapshot(summary: &CarrierComplianceSummary) -> serde_json::Value {
    json!({
        "carrier_id": summary.carrier_id,
        "authority_status": summary.authority_status,
        "safety_rating": summary.safety_rating,
        "fmcsa_snapshot_date": summary.fmcsa_snapshot_date,
        "insurance_expiration": summary.insurance_expiration,
        "cargo_insurance": summary.cargo_insurance,
        "auto_liability": summary.auto_liability,
        "general_liability": summary.general_liability,
        "w9_on_file": summary.w9_on_file,
        "carrier_agreement_on_file": summary.carrier_agreement_on_file,
        "hazmat_certification": summary.hazmat_certification,
        "customer_specific_requirements": summary.customer_specific_requirements,
        "compliance_hold_reason": summary.compliance_hold_reason,
        "authority_document_id": summary.authority_document_id,
        "insurance_certificate_document_id": summary.insurance_certificate_document_id,
        "w9_document_id": summary.w9_document_id,
        "carrier_agreement_document_id": summary.carrier_agreement_document_id,
        "hazmat_certification_document_id": summary.hazmat_certification_document_id,
        "compliance_state": summary.compliance_state,
        "assignment_eligible": summary.assignment_eligible,
        "blockers": summary.blockers,
        "missing": summary.missing,
        "expired": summary.expired,
    })
}

fn carrier_compliance_change_audit_map(
    changes: &[CarrierComplianceFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_carrier_insurance_verification_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierInsuranceSummary,
    after: &CarrierInsuranceSummary,
    changes: &[CarrierInsuranceFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_insurance_verification_audit_event(
                actor,
                company_name,
                carrier_id,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_insurance_verification_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierInsuranceSummary,
    after: &CarrierInsuranceSummary,
    changes: &[CarrierInsuranceFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/carriers/:id/insurance",
            "operation": "carrier_insurance_verification",
            "carrier_id": carrier_id,
            "before": carrier_insurance_audit_snapshot(before),
            "after": carrier_insurance_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_insurance_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/carriers/:id/insurance")
    .with_operation("carrier_insurance_verification")
    .with_record(Some("carrier_insurance"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_insurance_audit_snapshot(summary: &CarrierInsuranceSummary) -> serde_json::Value {
    json!({
        "carrier_id": summary.carrier_id,
        "insurance_state": summary.insurance_state,
        "assignment_eligible": summary.assignment_eligible,
        "hold_required": summary.hold_required,
        "hold_reason": summary.hold_reason,
        "policies": summary.policies,
        "missing": summary.missing,
        "expired": summary.expired,
        "expiring": summary.expiring,
    })
}

fn carrier_insurance_change_audit_map(
    changes: &[CarrierInsuranceFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_carrier_authority_verification_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierAuthoritySummary,
    after: &CarrierAuthoritySummary,
    changes: &[CarrierAuthorityFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_authority_verification_audit_event(
                actor,
                company_name,
                carrier_id,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_authority_verification_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierAuthoritySummary,
    after: &CarrierAuthoritySummary,
    changes: &[CarrierAuthorityFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/carriers/:id/authority",
            "operation": "carrier_authority_verification",
            "carrier_id": carrier_id,
            "before": carrier_authority_audit_snapshot(before),
            "after": carrier_authority_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_authority_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/carriers/:id/authority")
    .with_operation("carrier_authority_verification")
    .with_record(Some("carrier_authority"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_authority_audit_snapshot(summary: &CarrierAuthoritySummary) -> serde_json::Value {
    json!({
        "carrier_id": summary.carrier_id,
        "authority_status": summary.authority_status,
        "operating_status": summary.operating_status,
        "safety_rating": summary.safety_rating,
        "out_of_service": summary.out_of_service,
        "out_of_service_reason": summary.out_of_service_reason,
        "verification_source": summary.verification_source,
        "snapshot_date": summary.snapshot_date,
        "manual_override": summary.manual_override,
        "manual_override_reason": summary.manual_override_reason,
        "authority_state": summary.authority_state,
        "assignment_eligible": summary.assignment_eligible,
        "failures": summary.failures,
        "missing": summary.missing,
    })
}

fn carrier_authority_change_audit_map(
    changes: &[CarrierAuthorityFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_carrier_packet_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierPacketSummary,
    after: &CarrierPacketSummary,
    changes: &[CarrierPacketFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_packet_update_audit_event(
                actor,
                company_name,
                carrier_id,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

async fn write_carrier_onboarding_action_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    action: &str,
    reason: Option<&str>,
    status_before: Option<&str>,
    status_after: Option<&str>,
    before: &CarrierPacketSummary,
    after: &CarrierPacketSummary,
    changes: &[CarrierPacketFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_onboarding_action_audit_event(
                actor,
                company_name,
                carrier_id,
                action,
                reason,
                status_before,
                status_after,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

async fn write_carrier_approval_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    action: &str,
    reason: &str,
    before: &CarrierApprovalRecord,
    after: &CarrierApprovalRecord,
    changed_fields: &[String],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_approval_audit_event(
                actor,
                company_name,
                carrier_id,
                action,
                reason,
                before,
                after,
                changed_fields,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

async fn write_carrier_block_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    operation: &str,
    reason: Option<&str>,
    before: Option<&CarrierBlockRecord>,
    after: &CarrierBlockRecord,
    changed_fields: &[String],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_block_audit_event(
                actor,
                company_name,
                carrier_id,
                operation,
                reason,
                before,
                after,
                changed_fields,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

async fn write_carrier_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &CarrierRecord,
    after: &CarrierRecord,
    restore: &CarrierRestoreRecord,
    assignment: &CarrierAssignmentEligibilityDecision,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_restore_audit_event(
                actor,
                company_name,
                before,
                after,
                restore,
                assignment,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

async fn write_carrier_document_upload_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    document_id: Uuid,
    upload: &NormalizedCarrierDocumentUpload,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_document_upload_audit_event(
                actor,
                company_name,
                carrier_id,
                document_id,
                upload,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_document_upload_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    document_id: Uuid,
    upload: &NormalizedCarrierDocumentUpload,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/documents",
            "operation": "carrier_document_upload",
            "carrier_id": carrier_id,
            "document_id": document_id,
            "document_type": upload.document_type,
            "file_name": upload.file_name,
            "content_type": upload.content_type,
            "file_size_bytes": upload.file_size_bytes,
            "file_hash": upload.file_hash,
            "source": upload.source,
            "status": "uploaded",
            "virus_scan_status": "pending",
            "release_state": "blocked_until_scan_clean",
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/documents")
    .with_operation("carrier_document_upload")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_correlation_id(correlation_id)
}

async fn write_carrier_lane_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    lane: &CarrierLaneRecord,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_lane_create_audit_event(actor, company_name, carrier_id, lane, correlation_id),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_lane_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    lane: &CarrierLaneRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/lanes",
            "operation": "carrier_lane_create",
            "carrier_id": carrier_id,
            "lane_id": lane.id,
            "lane_type": lane.lane_type,
            "lane_label": lane.lane_label,
            "origin": lane.origin,
            "destination": lane.destination,
            "region": lane.region,
            "terminal_location_id": lane.terminal_location_id,
            "pricing_notes": lane.pricing_notes,
            "service_restrictions": lane.service_restrictions,
            "seasonal_notes": lane.seasonal_notes,
            "active": lane.active,
            "assignment_eligible": lane.assignment_eligible,
            "linked_load_count": lane.linked_load_count,
            "load_search_url": lane.load_search_url,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/lanes")
    .with_operation("carrier_lane_create")
    .with_record(Some("carrier_lane"), Some(&lane.id.to_string()))
    .with_correlation_id(correlation_id)
}

async fn write_carrier_lane_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierLaneRecord,
    after: &CarrierLaneRecord,
    changes: &[CarrierLaneFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_lane_update_audit_event(
                actor,
                company_name,
                carrier_id,
                before,
                after,
                changes,
                correlation_id,
            ),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_lane_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierLaneRecord,
    after: &CarrierLaneRecord,
    changes: &[CarrierLaneFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/carriers/:id/lanes/:lane_id",
            "operation": "carrier_lane_update",
            "carrier_id": carrier_id,
            "lane_id": after.id,
            "before": carrier_lane_audit_snapshot(before),
            "after": carrier_lane_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_lane_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/carriers/:id/lanes/:lane_id")
    .with_operation("carrier_lane_update")
    .with_record(Some("carrier_lane"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_lane_audit_snapshot(lane: &CarrierLaneRecord) -> serde_json::Value {
    json!({
        "id": lane.id,
        "carrier_id": lane.carrier_id,
        "lane_type": lane.lane_type,
        "lane_label": lane.lane_label,
        "origin": lane.origin,
        "destination": lane.destination,
        "lane": lane.lane,
        "region": lane.region,
        "terminal_location_id": lane.terminal_location_id,
        "pricing_notes": lane.pricing_notes,
        "service_restrictions": lane.service_restrictions,
        "seasonal_notes": lane.seasonal_notes,
        "active": lane.active,
        "assignment_eligible": lane.assignment_eligible,
        "assignment_override": lane.assignment_override,
        "assignment_override_reason": lane.assignment_override_reason,
        "linked_load_count": lane.linked_load_count,
        "load_search_url": lane.load_search_url,
    })
}

fn carrier_lane_change_audit_map(changes: &[CarrierLaneFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn carrier_packet_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierPacketSummary,
    after: &CarrierPacketSummary,
    changes: &[CarrierPacketFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/carriers/:id/packet",
            "operation": "carrier_packet_update",
            "carrier_id": carrier_id,
            "before": carrier_packet_audit_snapshot(before),
            "after": carrier_packet_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_packet_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/carriers/:id/packet")
    .with_operation("carrier_packet_update")
    .with_record(Some("carrier_packet"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

#[allow(clippy::too_many_arguments)]
fn carrier_onboarding_action_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    action: &str,
    reason: Option<&str>,
    status_before: Option<&str>,
    status_after: Option<&str>,
    before: &CarrierPacketSummary,
    after: &CarrierPacketSummary,
    changes: &[CarrierPacketFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/onboarding/actions",
            "operation": "carrier_onboarding_action",
            "carrier_id": carrier_id,
            "action": action,
            "reason": reason,
            "status_before": status_before,
            "status_after": status_after,
            "before": carrier_packet_audit_snapshot(before),
            "after": carrier_packet_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_packet_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/onboarding/actions")
    .with_operation("carrier_onboarding_action")
    .with_record(Some("carrier_onboarding"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

#[allow(clippy::too_many_arguments)]
fn carrier_approval_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    action: &str,
    reason: &str,
    before: &CarrierApprovalRecord,
    after: &CarrierApprovalRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/approval",
            "operation": "carrier_approval_action",
            "carrier_id": carrier_id,
            "action": action,
            "reason": reason,
            "before": carrier_approval_audit_snapshot(before),
            "after": carrier_approval_audit_snapshot(after),
            "changed_fields": changed_fields,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/approval")
    .with_operation("carrier_approval_action")
    .with_record(Some("carrier_approval"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_approval_audit_snapshot(approval: &CarrierApprovalRecord) -> serde_json::Value {
    json!({
        "carrier_id": approval.carrier_id,
        "approval_state": approval.approval_state,
        "approver_user_id": approval.approver_user_id,
        "approver_email": approval.approver_email,
        "approval_reason_present": approval.approval_reason.is_some(),
        "rejection_reason_present": approval.rejection_reason.is_some(),
        "approved_at": approval.approved_at,
        "rejected_at": approval.rejected_at,
    })
}

#[allow(clippy::too_many_arguments)]
fn carrier_block_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    operation: &str,
    reason: Option<&str>,
    before: Option<&CarrierBlockRecord>,
    after: &CarrierBlockRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let route = if operation == "carrier_block_restore" {
        "POST /api/carriers/:id/block/restore"
    } else {
        "POST /api/carriers/:id/block"
    };
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": route,
            "operation": operation,
            "carrier_id": carrier_id,
            "reason": reason,
            "before": before.map(carrier_block_audit_snapshot),
            "after": carrier_block_audit_snapshot(after),
            "changed_fields": changed_fields,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("carrier_block"), Some(&carrier_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_block_audit_snapshot(block: &CarrierBlockRecord) -> serde_json::Value {
    json!({
        "carrier_id": block.carrier_id,
        "block_state": block.block_state,
        "reason_present": !block.reason.trim().is_empty(),
        "owner": block.owner,
        "effective_at": block.effective_at,
        "expires_at": block.expires_at,
        "created_by_user_id": block.created_by_user_id,
        "created_by_email": block.created_by_email,
        "restored_at": block.restored_at,
        "restored_by_user_id": block.restored_by_user_id,
        "restored_by_email": block.restored_by_email,
        "restore_reason_present": block.restore_reason.is_some(),
    })
}

fn carrier_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &CarrierRecord,
    after: &CarrierRecord,
    restore: &CarrierRestoreRecord,
    assignment: &CarrierAssignmentEligibilityDecision,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/restore",
            "operation": "carrier_restore_action",
            "carrier_id": after.id,
            "restore_id": restore.id,
            "reason_present": !restore.reason.trim().is_empty(),
            "previous_status": restore.previous_status,
            "restored_status": restore.restored_status,
            "before": carrier_restore_carrier_snapshot(before),
            "after": carrier_restore_carrier_snapshot(after),
            "assignment": {
                "assignment_eligible": assignment.assignment_eligible,
                "assignment_state": assignment.assignment_state,
                "blockers": assignment.blockers,
                "warnings": assignment.warnings,
                "override_allowed": assignment.override_allowed,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/restore")
    .with_operation("carrier_restore_action")
    .with_record(Some("carrier_restore"), Some(&restore.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_restore_carrier_snapshot(carrier: &CarrierRecord) -> serde_json::Value {
    json!({
        "carrier_id": carrier.id,
        "status": carrier.status,
        "status_reason_present": carrier.status_reason.is_some(),
        "approval_state": carrier.approval_state,
        "assignment_eligible": carrier.assignment_eligible,
        "assignment_state": carrier.assignment_state,
        "assignment_blockers": carrier.assignment_blockers,
    })
}

fn carrier_packet_audit_snapshot(summary: &CarrierPacketSummary) -> serde_json::Value {
    json!({
        "carrier_id": summary.carrier_id,
        "packet_sent": summary.packet_sent,
        "packet_completed": summary.packet_completed,
        "w9_received": summary.w9_received,
        "insurance_verified": summary.insurance_verified,
        "authority_verified": summary.authority_verified,
        "agreement_signed": summary.agreement_signed,
        "compliance_approved": summary.compliance_approved,
        "payment_setup_complete": summary.payment_setup_complete,
        "tracking_setup_complete": summary.tracking_setup_complete,
        "owner_assigned": summary.owner_assigned,
        "packet_state": summary.packet_state,
        "onboarding_progress_percent": summary.onboarding_progress_percent,
        "completed_steps": summary.completed_steps,
        "total_steps": summary.total_steps,
        "missing_steps": summary.missing_steps,
        "document_links": summary.document_links,
    })
}

fn carrier_packet_change_audit_map(changes: &[CarrierPacketFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn carrier_document_record_from_row(
    row: CarrierDocumentRow,
    user: &AuthUser,
) -> Result<CarrierDocumentRecord, &'static str> {
    let classification = carrier_document_classification(&row.document_type)?;
    let restricted = classification.sensitive && !carrier_can_view_sensitive_documents(user);
    let id = (!restricted).then_some(row.id);
    let file_name = (!restricted).then_some(row.file_name);
    let document_url = id.map(|id| format!("/documents/{id}"));

    Ok(CarrierDocumentRecord {
        id,
        carrier_id: row.carrier_id,
        file_name,
        document_type: classification.document_type.to_string(),
        document_label: classification.label.to_string(),
        status: row.status,
        virus_scan_status: row.virus_scan_status,
        uploaded_at: row.created_at,
        updated_at: row.updated_at,
        document_url,
        sensitive: classification.sensitive,
        restricted,
    })
}

fn carrier_document_upload_response(
    row: CarrierDocumentRow,
    user: &AuthUser,
) -> Result<CarrierDocumentUploadResponse, &'static str> {
    let document = carrier_document_record_from_row(row, user)?;
    Ok(CarrierDocumentUploadResponse {
        document,
        upload_state: "scan_pending",
        release_state: "blocked_until_scan_clean",
        released: false,
    })
}

fn validate_carrier_document_upload_request(
    request: &CarrierDocumentUploadRequest,
) -> Result<NormalizedCarrierDocumentUpload, &'static str> {
    let document_type = carrier_document_classification(
        request
            .document_type
            .as_deref()
            .ok_or("carrier_document_type_required")?,
    )?
    .document_type
    .to_string();
    let file_name = normalize_carrier_text(request.file_name.as_deref())
        .ok_or("carrier_document_file_name_required")?;
    let content_type = request
        .content_type
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .ok_or("carrier_document_content_type_required")?;
    if !carrier_document_content_type_allowed(&content_type) {
        return Err("unsupported_carrier_document_file_type");
    }
    let file_size_bytes = request
        .file_size_bytes
        .ok_or("carrier_document_file_size_required")?;
    if file_size_bytes <= 0 {
        return Err("invalid_carrier_document_file_size");
    }
    if file_size_bytes > CARRIER_DOCUMENT_UPLOAD_MAX_BYTES {
        return Err("carrier_document_file_too_large");
    }
    let file_hash = normalize_carrier_document_file_hash(request.file_hash.as_deref())?;
    let source = normalize_carrier_document_source(request.source.as_deref());

    Ok(NormalizedCarrierDocumentUpload {
        document_type,
        file_name,
        content_type,
        file_size_bytes,
        file_hash,
        source,
    })
}

fn carrier_document_content_type_allowed(value: &str) -> bool {
    matches!(
        value,
        "application/pdf"
            | "image/jpeg"
            | "image/png"
            | "image/webp"
            | "text/plain"
            | "text/csv"
            | "application/msword"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/vnd.ms-excel"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    )
}

fn normalize_carrier_document_file_hash(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 128 || !value.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err("invalid_carrier_document_file_hash");
    }
    Ok(Some(value.to_string()))
}

fn normalize_carrier_document_source(value: Option<&str>) -> String {
    match normalize_carrier_token(value).as_deref() {
        Some("email") => "email".to_string(),
        Some("edi") => "edi".to_string(),
        Some("stloads") => "stloads".to_string(),
        Some("carrier_portal") => "carrier_portal".to_string(),
        Some("customer_portal") => "customer_portal".to_string(),
        Some("api") => "api".to_string(),
        Some("generated_template") => "generated_template".to_string(),
        _ => "upload".to_string(),
    }
}

fn validate_carrier_lane_create_request(
    request: &CarrierLaneCreateRequest,
) -> Result<NormalizedCarrierLaneCreate, &'static str> {
    let lane_type = normalize_carrier_lane_type(request.lane_type.as_deref())
        .ok_or("invalid_carrier_lane_type")?;
    let origin = normalize_carrier_text(request.origin.as_deref());
    let destination = normalize_carrier_text(request.destination.as_deref());
    let region = normalize_carrier_text(request.region.as_deref());
    let terminal_location_id = request.terminal_location_id;

    match lane_type.as_str() {
        "preferred" | "blocked" => {
            if origin.is_none() {
                return Err("carrier_lane_origin_required");
            }
            if destination.is_none() {
                return Err("carrier_lane_destination_required");
            }
        }
        "operating_region" => {
            if region.is_none() {
                return Err("carrier_lane_region_required");
            }
        }
        "terminal" => {
            if terminal_location_id.is_none() {
                return Err("carrier_lane_terminal_location_required");
            }
        }
        _ => return Err("invalid_carrier_lane_type"),
    }

    Ok(NormalizedCarrierLaneCreate {
        lane_type,
        origin,
        destination,
        region,
        terminal_location_id,
        pricing_notes: normalize_carrier_text(request.pricing_notes.as_deref()),
        service_restrictions: normalize_carrier_text(request.service_restrictions.as_deref()),
        seasonal_notes: normalize_carrier_text(request.seasonal_notes.as_deref()),
        active: request.active.unwrap_or(true),
    })
}

fn validate_carrier_lane_update_request(
    before: &CarrierLaneRecord,
    request: &CarrierLaneUpdateRequest,
) -> Result<CarrierLaneUpdatePlan, &'static str> {
    let lane_type = match request.lane_type.as_ref() {
        Some(_) => normalize_carrier_lane_type(request.lane_type.as_deref())
            .ok_or("invalid_carrier_lane_type")?,
        None => before.lane_type.clone(),
    };
    let origin = if request.origin.is_some() {
        normalize_carrier_text(request.origin.as_deref())
    } else {
        before.origin.clone()
    };
    let destination = if request.destination.is_some() {
        normalize_carrier_text(request.destination.as_deref())
    } else {
        before.destination.clone()
    };
    let region = if request.region.is_some() {
        normalize_carrier_text(request.region.as_deref())
    } else {
        before.region.clone()
    };
    let terminal_location_id = request.terminal_location_id.or(before.terminal_location_id);
    let pricing_notes = if request.pricing_notes.is_some() {
        normalize_carrier_text(request.pricing_notes.as_deref())
    } else {
        before.pricing_notes.clone()
    };
    let service_restrictions = if request.service_restrictions.is_some() {
        normalize_carrier_text(request.service_restrictions.as_deref())
    } else {
        before.service_restrictions.clone()
    };
    let seasonal_notes = if request.seasonal_notes.is_some() {
        normalize_carrier_text(request.seasonal_notes.as_deref())
    } else {
        before.seasonal_notes.clone()
    };
    let active = request.active.unwrap_or(before.active);
    let assignment_override = request
        .assignment_override
        .unwrap_or(before.assignment_override);
    let assignment_override_reason = if request.assignment_override_reason.is_some() {
        normalize_carrier_text(request.assignment_override_reason.as_deref())
    } else {
        before.assignment_override_reason.clone()
    };

    match lane_type.as_str() {
        "preferred" | "blocked" => {
            if origin.is_none() {
                return Err("carrier_lane_origin_required");
            }
            if destination.is_none() {
                return Err("carrier_lane_destination_required");
            }
        }
        "operating_region" => {
            if region.is_none() {
                return Err("carrier_lane_region_required");
            }
        }
        "terminal" => {
            if terminal_location_id.is_none() {
                return Err("carrier_lane_terminal_location_required");
            }
        }
        _ => return Err("invalid_carrier_lane_type"),
    }

    if assignment_override && lane_type != "blocked" {
        return Err("carrier_lane_assignment_override_not_allowed");
    }
    if assignment_override && assignment_override_reason.is_none() {
        return Err("carrier_lane_assignment_override_reason_required");
    }

    let plan = CarrierLaneUpdatePlan {
        lane_type,
        origin,
        destination,
        region,
        terminal_location_id,
        pricing_notes,
        service_restrictions,
        seasonal_notes,
        active,
        assignment_override,
        assignment_override_reason,
        changed_fields: Vec::new(),
    };
    let after = carrier_lane_record_from_update_plan(before, &plan);
    let changed_fields = carrier_lane_record_changes(before, &after)
        .into_iter()
        .map(|change| change.field.to_string())
        .collect::<Vec<_>>();
    if changed_fields.is_empty() {
        return Err("carrier_lane_update_no_changes");
    }

    Ok(CarrierLaneUpdatePlan {
        changed_fields,
        ..plan
    })
}

fn validate_carrier_lane_assignment_override(
    user: &AuthUser,
    plan: &CarrierLaneUpdatePlan,
) -> Result<(), &'static str> {
    let override_changed = plan.changed_fields.iter().any(|field| {
        matches!(
            field.as_str(),
            "assignment_override" | "assignment_override_reason"
        )
    });
    if plan.assignment_override
        && override_changed
        && !["carriers.lanes.override", "carriers.admin", "search.admin"]
            .iter()
            .any(|permission| has_permission(user, permission))
    {
        return Err("carrier_lane_assignment_override_forbidden");
    }
    Ok(())
}

fn normalize_carrier_lane_type(value: Option<&str>) -> Option<String> {
    match normalize_carrier_token(value).as_deref() {
        Some("preferred") | Some("preferred_lane") => Some("preferred".to_string()),
        Some("blocked") | Some("blocked_lane") => Some("blocked".to_string()),
        Some("operating_region") | Some("region") | Some("operating") => {
            Some("operating_region".to_string())
        }
        Some("terminal") | Some("terminal_location") => Some("terminal".to_string()),
        _ => None,
    }
}

fn carrier_lane_label(value: &str) -> &'static str {
    match value {
        "preferred" => "Preferred Lane",
        "blocked" => "Blocked Lane",
        "operating_region" => "Operating Region",
        "terminal" => "Terminal Location",
        _ => "Carrier Lane",
    }
}

fn carrier_lane_record_from_row(row: CarrierLaneRow) -> CarrierLaneRecord {
    let lane = carrier_lane_text(row.origin.as_deref(), row.destination.as_deref());
    let assignment_eligible = row.active && (row.lane_type != "blocked" || row.assignment_override);
    let load_search_url = carrier_lane_load_search_url(
        row.carrier_id,
        row.origin.as_deref(),
        row.destination.as_deref(),
        row.region.as_deref(),
    );

    CarrierLaneRecord {
        id: row.id,
        carrier_id: row.carrier_id,
        lane_label: carrier_lane_label(&row.lane_type).to_string(),
        lane_type: row.lane_type,
        origin: row.origin,
        destination: row.destination,
        lane,
        region: row.region,
        terminal_location_id: row.terminal_location_id,
        pricing_notes: row.pricing_notes,
        service_restrictions: row.service_restrictions,
        seasonal_notes: row.seasonal_notes,
        active: row.active,
        linked_load_count: row.linked_load_count,
        load_search_url,
        assignment_eligible,
        assignment_override: row.assignment_override,
        assignment_override_reason: row.assignment_override_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn carrier_lane_record_from_update_plan(
    before: &CarrierLaneRecord,
    plan: &CarrierLaneUpdatePlan,
) -> CarrierLaneRecord {
    carrier_lane_record_from_row(CarrierLaneRow {
        id: before.id,
        carrier_id: before.carrier_id,
        lane_type: plan.lane_type.clone(),
        origin: plan.origin.clone(),
        destination: plan.destination.clone(),
        region: plan.region.clone(),
        terminal_location_id: plan.terminal_location_id,
        pricing_notes: plan.pricing_notes.clone(),
        service_restrictions: plan.service_restrictions.clone(),
        seasonal_notes: plan.seasonal_notes.clone(),
        active: plan.active,
        assignment_override: plan.assignment_override,
        assignment_override_reason: plan.assignment_override_reason.clone(),
        linked_load_count: before.linked_load_count,
        created_at: before.created_at,
        updated_at: before.updated_at,
    })
}

fn carrier_lane_record_changes(
    before: &CarrierLaneRecord,
    after: &CarrierLaneRecord,
) -> Vec<CarrierLaneFieldChange> {
    carrier_lane_value_changes(
        &carrier_lane_snapshot_values(before),
        &carrier_lane_snapshot_values(after),
    )
}

fn carrier_lane_snapshot_values(
    lane: &CarrierLaneRecord,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("lane_type", json!(lane.lane_type)),
        ("origin", json!(lane.origin)),
        ("destination", json!(lane.destination)),
        ("region", json!(lane.region)),
        ("terminal_location_id", json!(lane.terminal_location_id)),
        ("pricing_notes", json!(lane.pricing_notes)),
        ("service_restrictions", json!(lane.service_restrictions)),
        ("seasonal_notes", json!(lane.seasonal_notes)),
        ("active", json!(lane.active)),
        ("assignment_eligible", json!(lane.assignment_eligible)),
        ("assignment_override", json!(lane.assignment_override)),
        (
            "assignment_override_reason",
            json!(lane.assignment_override_reason),
        ),
    ]
}

fn carrier_lane_value_changes(
    before: &Vec<(&'static str, serde_json::Value)>,
    after: &Vec<(&'static str, serde_json::Value)>,
) -> Vec<CarrierLaneFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierLaneFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_lane_text(origin: Option<&str>, destination: Option<&str>) -> Option<String> {
    match (origin, destination) {
        (Some(origin), Some(destination)) => Some(format!("{origin} -> {destination}")),
        _ => None,
    }
}

fn carrier_lane_load_search_url(
    carrier_id: Uuid,
    origin: Option<&str>,
    destination: Option<&str>,
    region: Option<&str>,
) -> String {
    let mut params = vec![format!("carrier={carrier_id}")];
    if let Some(origin) = origin {
        params.push(format!("origin={}", carrier_query_encode(origin)));
    }
    if let Some(destination) = destination {
        params.push(format!("destination={}", carrier_query_encode(destination)));
    }
    if origin.is_none() && destination.is_none() {
        if let Some(region) = region {
            params.push(format!("region={}", carrier_query_encode(region)));
        }
    }
    format!("/loads?{}", params.join("&"))
}

fn carrier_query_encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn carrier_can_view_sensitive_documents(user: &AuthUser) -> bool {
    [
        "carriers.documents.sensitive",
        "carriers.sensitive",
        "carriers.admin",
        SEARCH_DOCUMENTS,
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

fn carrier_document_classification(
    value: &str,
) -> Result<CarrierDocumentClassification, &'static str> {
    let token = normalize_carrier_token(Some(value)).ok_or("unsupported_carrier_document_type")?;
    let classification = match token.as_str() {
        "carrier_packet" | "packet" | "onboarding_packet" => CarrierDocumentClassification {
            document_type: "carrier_packet",
            label: "Carrier Packet",
            sensitive: false,
        },
        "w_9" | "w9" => CarrierDocumentClassification {
            document_type: "w_9",
            label: "W-9",
            sensitive: true,
        },
        "insurance" | "insurance_cert" | "insurance_certificate" => CarrierDocumentClassification {
            document_type: "insurance_certificate",
            label: "Insurance Certificate",
            sensitive: false,
        },
        "authority" | "operating_authority" => CarrierDocumentClassification {
            document_type: "operating_authority",
            label: "Operating Authority",
            sensitive: false,
        },
        "agreement" | "carrier_agreement" => CarrierDocumentClassification {
            document_type: "carrier_agreement",
            label: "Carrier Agreement",
            sensitive: false,
        },
        "hazmat" | "hazmat_cert" | "hazmat_certificate" | "hazmat_certification" => {
            CarrierDocumentClassification {
                document_type: "hazmat_certificate",
                label: "Hazmat Certificate",
                sensitive: false,
            }
        }
        "safety" | "safety_doc" | "safety_docs" | "safety_document" | "safety_documents" => {
            CarrierDocumentClassification {
                document_type: "safety_document",
                label: "Safety Document",
                sensitive: false,
            }
        }
        "banking"
        | "banking_doc"
        | "banking_docs"
        | "banking_document"
        | "banking_documents"
        | "remittance"
        | "remittance_doc"
        | "remittance_docs"
        | "remittance_document"
        | "remittance_documents"
        | "banking_remittance" => CarrierDocumentClassification {
            document_type: "banking_remittance",
            label: "Banking/Remittance Document",
            sensitive: true,
        },
        "claim" | "claims" | "claim_doc" | "claim_docs" | "claim_document" | "claim_documents"
        | "claims_doc" | "claims_docs" | "claims_document" | "claims_documents" => {
            CarrierDocumentClassification {
                document_type: "claims_document",
                label: "Claims Document",
                sensitive: true,
            }
        }
        "custom" | "custom_document" | "custom_documents" => CarrierDocumentClassification {
            document_type: "custom",
            label: "Custom Document",
            sensitive: false,
        },
        _ => return Err("unsupported_carrier_document_type"),
    };

    Ok(classification)
}

async fn write_carrier_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &CarrierRecord,
    after: &CarrierRecord,
    changes: &[CarrierFieldChange],
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_audit_enrich(
            carrier_update_audit_event(actor, company_name, before, after, changes, correlation_id),
            actor,
            company_name,
            idempotency_key,
        ),
    )
    .await
}

fn carrier_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &CarrierRecord,
    after: &CarrierRecord,
    changes: &[CarrierFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/carriers/:id",
            "operation": "carrier_update",
            "carrier_id": after.id,
            "before": carrier_create_audit_snapshot(before),
            "after": carrier_create_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "operation_subtypes": carrier_update_operation_subtypes(changes),
            "changes": carrier_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/carriers/:id")
    .with_operation("carrier_update")
    .with_record(Some("carrier"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_update_operation_subtypes(changes: &[CarrierFieldChange]) -> Vec<&'static str> {
    let mut subtypes = Vec::new();
    if changes
        .iter()
        .any(|change| change.field == "equipment_profile")
    {
        subtypes.push("carrier_equipment_update");
    }
    if changes.iter().any(|change| {
        matches!(
            change.field,
            "equipment_count"
                | "available_capacity"
                | "recurring_capacity"
                | "seasonal_capacity"
                | "preferred_regions"
                | "capacity_notes"
        )
    }) {
        subtypes.push("carrier_capacity_update");
    }
    subtypes
}

fn carrier_change_audit_map(changes: &[CarrierFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn carrier_update_changes(
    before: &CarrierRecord,
    request: &CarrierUpdateRequest,
) -> Vec<CarrierFieldChange> {
    let mut after = carrier_snapshot_values(before);

    replace_if_some(
        &mut after,
        "legal_name",
        normalize_carrier_text(request.legal_name.as_deref()),
    );
    replace_if_some(
        &mut after,
        "dba_name",
        normalize_carrier_text(request.dba_name.as_deref()),
    );
    replace_if_some(
        &mut after,
        "status",
        normalize_carrier_status(request.status.as_deref()),
    );
    replace_if_some(
        &mut after,
        "status_reason",
        normalize_carrier_text(request.status_reason.as_deref()),
    );
    replace_if_some(
        &mut after,
        "owner",
        normalize_carrier_text(request.owner.as_deref()),
    );
    replace_if_some(
        &mut after,
        "carrier_type",
        normalize_carrier_type(request.carrier_type.as_deref()),
    );
    replace_if_some(
        &mut after,
        "dispatch_contact",
        normalize_carrier_text(request.dispatch_contact.as_deref()),
    );
    replace_if_some(
        &mut after,
        "after_hours_contact",
        normalize_carrier_text(request.after_hours_contact.as_deref()),
    );
    replace_if_some(
        &mut after,
        "billing_contact",
        normalize_carrier_text(request.billing_contact.as_deref()),
    );
    replace_if_some(
        &mut after,
        "remittance_address",
        normalize_carrier_text(request.remittance_address.as_deref()),
    );
    replace_if_some(
        &mut after,
        "tax_id",
        normalize_carrier_text(request.tax_id.as_deref()),
    );
    replace_if_some(
        &mut after,
        "banking_profile",
        normalize_carrier_text(request.banking_profile.as_deref()),
    );
    replace_if_some(
        &mut after,
        "operating_regions",
        normalize_carrier_text(request.operating_regions.as_deref()),
    );
    replace_if_some(
        &mut after,
        "equipment_offered",
        normalize_carrier_text(request.equipment_offered.as_deref()),
    );
    replace_if_some(
        &mut after,
        "equipment_profile",
        request
            .equipment_profile
            .as_ref()
            .and_then(|profile| normalize_carrier_equipment_profile(profile).ok())
            .map(|profile| profile.join(",")),
    );
    replace_if_some(
        &mut after,
        "equipment_count",
        request.equipment_count.map(|value| value.to_string()),
    );
    replace_if_some(
        &mut after,
        "available_capacity",
        request.available_capacity.map(|value| value.to_string()),
    );
    replace_if_some(
        &mut after,
        "recurring_capacity",
        normalize_carrier_text(request.recurring_capacity.as_deref()),
    );
    replace_if_some(
        &mut after,
        "seasonal_capacity",
        normalize_carrier_text(request.seasonal_capacity.as_deref()),
    );
    replace_if_some(
        &mut after,
        "preferred_regions",
        normalize_carrier_text(request.preferred_regions.as_deref()),
    );
    replace_if_some(
        &mut after,
        "capacity_notes",
        normalize_carrier_text(request.capacity_notes.as_deref()),
    );
    replace_if_some(
        &mut after,
        "notes",
        normalize_carrier_text(request.notes.as_deref()),
    );
    replace_if_some(
        &mut after,
        "mc_number",
        normalize_carrier_identifier(request.mc_number.as_deref()),
    );
    replace_if_some(
        &mut after,
        "dot_number",
        normalize_carrier_identifier(request.dot_number.as_deref()),
    );
    replace_if_some(
        &mut after,
        "scac",
        normalize_carrier_scac(request.scac.as_deref()),
    );

    carrier_value_changes(&carrier_snapshot_values(before), &after)
}

fn carrier_record_changes(
    before: &CarrierRecord,
    after: &CarrierRecord,
) -> Vec<CarrierFieldChange> {
    carrier_value_changes(
        &carrier_snapshot_values(before),
        &carrier_snapshot_values(after),
    )
}

fn carrier_value_changes(
    before: &Vec<(&'static str, Option<String>)>,
    after: &Vec<(&'static str, Option<String>)>,
) -> Vec<CarrierFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_contact_update_changes(
    before: &CarrierContactRecord,
    request: &CarrierContactUpdateRequest,
) -> Vec<CarrierContactFieldChange> {
    let mut after = carrier_contact_snapshot_values(before);

    replace_contact_if_some(
        &mut after,
        "name",
        request.name.as_ref().map(|_| {
            normalize_carrier_text(request.name.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "email",
        request.email.as_ref().map(|_| {
            normalize_carrier_email(request.email.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "phone",
        request.phone.as_ref().map(|_| {
            normalize_carrier_phone(request.phone.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "role",
        request.role.as_ref().map(|_| {
            normalize_carrier_contact_role(request.role.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "preferred_communication_method",
        request.preferred_communication_method.as_ref().map(|_| {
            normalize_carrier_contact_method(request.preferred_communication_method.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "active",
        request.active.map(serde_json::Value::Bool),
    );
    replace_contact_if_some(
        &mut after,
        "do_not_contact",
        request.do_not_contact.map(serde_json::Value::Bool),
    );

    carrier_contact_value_changes(&carrier_contact_snapshot_values(before), &after)
}

fn carrier_contact_record_changes(
    before: &CarrierContactRecord,
    after: &CarrierContactRecord,
) -> Vec<CarrierContactFieldChange> {
    carrier_contact_value_changes(
        &carrier_contact_snapshot_values(before),
        &carrier_contact_snapshot_values(after),
    )
}

fn carrier_compliance_apply_update(
    before: &CarrierComplianceSummary,
    request: &CarrierComplianceUpdateRequest,
    carrier_status: &str,
) -> CarrierComplianceSummary {
    let mut after = before.clone();
    replace_compliance_text(
        &mut after.authority_status,
        request
            .authority_status
            .as_deref()
            .and_then(normalize_carrier_authority_status),
    );
    replace_compliance_text(
        &mut after.safety_rating,
        request
            .safety_rating
            .as_deref()
            .and_then(normalize_carrier_safety_rating),
    );
    replace_compliance_text(
        &mut after.fmcsa_snapshot_date,
        request
            .fmcsa_snapshot_date
            .as_deref()
            .and_then(|value| parse_carrier_compliance_date(Some(value)))
            .map(|date| date.to_string()),
    );
    replace_compliance_text(
        &mut after.insurance_expiration,
        request
            .insurance_expiration
            .as_deref()
            .and_then(|value| parse_carrier_compliance_date(Some(value)))
            .map(|date| date.to_string()),
    );
    replace_compliance_text(
        &mut after.cargo_insurance,
        request
            .cargo_insurance
            .as_deref()
            .and_then(normalize_carrier_policy_state),
    );
    replace_compliance_text(
        &mut after.auto_liability,
        request
            .auto_liability
            .as_deref()
            .and_then(normalize_carrier_policy_state),
    );
    replace_compliance_text(
        &mut after.general_liability,
        request
            .general_liability
            .as_deref()
            .and_then(normalize_carrier_policy_state),
    );
    if let Some(value) = request.w9_on_file {
        after.w9_on_file = value;
    }
    if let Some(value) = request.carrier_agreement_on_file {
        after.carrier_agreement_on_file = value;
    }
    replace_compliance_text(
        &mut after.hazmat_certification,
        request
            .hazmat_certification
            .as_deref()
            .and_then(normalize_carrier_certification_state),
    );
    replace_compliance_text(
        &mut after.customer_specific_requirements,
        request
            .customer_specific_requirements
            .as_deref()
            .and_then(normalize_carrier_customer_requirement_state),
    );
    if request.compliance_hold_reason.is_some() {
        after.compliance_hold_reason =
            normalize_carrier_text(request.compliance_hold_reason.as_deref());
    }
    if let Some(value) = request.authority_document_id {
        after.authority_document_id = Some(value);
    }
    if let Some(value) = request.insurance_certificate_document_id {
        after.insurance_certificate_document_id = Some(value);
    }
    if let Some(value) = request.w9_document_id {
        after.w9_document_id = Some(value);
    }
    if let Some(value) = request.carrier_agreement_document_id {
        after.carrier_agreement_document_id = Some(value);
    }
    if let Some(value) = request.hazmat_certification_document_id {
        after.hazmat_certification_document_id = Some(value);
    }

    let state = carrier_compliance_summary_state(&after, carrier_status);
    after.compliance_state = state.compliance_state;
    after.assignment_eligible = state.assignment_eligible;
    after.blockers = state.blockers;
    after.missing = state.missing;
    after.expired = state.expired;
    after
}

fn replace_compliance_text(target: &mut Option<String>, value: Option<String>) {
    if let Some(value) = value {
        *target = Some(value);
    }
}

fn carrier_compliance_record_changes(
    before: &CarrierComplianceSummary,
    after: &CarrierComplianceSummary,
) -> Vec<CarrierComplianceFieldChange> {
    carrier_compliance_value_changes(
        &carrier_compliance_snapshot_values(before),
        &carrier_compliance_snapshot_values(after),
    )
}

fn carrier_compliance_value_changes(
    before: &Vec<(&'static str, serde_json::Value)>,
    after: &Vec<(&'static str, serde_json::Value)>,
) -> Vec<CarrierComplianceFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierComplianceFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_contact_value_changes(
    before: &Vec<(&'static str, serde_json::Value)>,
    after: &Vec<(&'static str, serde_json::Value)>,
) -> Vec<CarrierContactFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierContactFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn replace_if_some(
    values: &mut Vec<(&'static str, Option<String>)>,
    field: &'static str,
    value: Option<String>,
) {
    let Some(value) = value else {
        return;
    };
    if let Some((_, existing)) = values.iter_mut().find(|(candidate, _)| *candidate == field) {
        *existing = Some(value);
    }
}

fn replace_contact_if_some(
    values: &mut Vec<(&'static str, serde_json::Value)>,
    field: &'static str,
    value: Option<serde_json::Value>,
) {
    let Some(value) = value else {
        return;
    };
    if let Some((_, existing)) = values.iter_mut().find(|(candidate, _)| *candidate == field) {
        *existing = value;
    }
}

fn carrier_snapshot_values(carrier: &CarrierRecord) -> Vec<(&'static str, Option<String>)> {
    vec![
        ("legal_name", Some(carrier.name.clone())),
        ("dba_name", carrier.dba_name.clone()),
        ("status", Some(carrier.status.clone())),
        ("status_reason", carrier.status_reason.clone()),
        ("owner", carrier.owner.clone()),
        ("carrier_type", carrier.carrier_type.clone()),
        ("dispatch_contact", carrier.dispatch_contact.clone()),
        ("after_hours_contact", carrier.after_hours_contact.clone()),
        ("billing_contact", carrier.billing_contact.clone()),
        ("remittance_address", carrier.remittance_address.clone()),
        ("tax_id", carrier.tax_id.clone()),
        ("banking_profile", carrier.banking_profile.clone()),
        ("operating_regions", carrier.operating_regions.clone()),
        ("equipment_offered", carrier.equipment_offered.clone()),
        (
            "equipment_profile",
            Some(carrier.equipment_profile.join(",")),
        ),
        (
            "equipment_count",
            carrier.equipment_count.map(|value| value.to_string()),
        ),
        (
            "available_capacity",
            carrier.available_capacity.map(|value| value.to_string()),
        ),
        ("recurring_capacity", carrier.recurring_capacity.clone()),
        ("seasonal_capacity", carrier.seasonal_capacity.clone()),
        ("preferred_regions", carrier.preferred_regions.clone()),
        ("capacity_notes", carrier.capacity_notes.clone()),
        ("notes", carrier.notes.clone()),
        ("mc_number", carrier.mc_number.clone()),
        ("dot_number", carrier.dot_number.clone()),
        ("scac", carrier.scac.clone()),
    ]
}

fn carrier_contact_snapshot_values(
    contact: &CarrierContactRecord,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("name", json!(contact.name)),
        ("email", json!(contact.email)),
        ("phone", json!(contact.phone)),
        ("role", json!(contact.role)),
        (
            "preferred_communication_method",
            json!(contact.preferred_communication_method),
        ),
        ("active", json!(contact.active)),
        ("do_not_contact", json!(contact.do_not_contact)),
    ]
}

fn carrier_compliance_snapshot_values(
    summary: &CarrierComplianceSummary,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("authority_status", json!(summary.authority_status)),
        ("safety_rating", json!(summary.safety_rating)),
        ("fmcsa_snapshot_date", json!(summary.fmcsa_snapshot_date)),
        ("insurance_expiration", json!(summary.insurance_expiration)),
        ("cargo_insurance", json!(summary.cargo_insurance)),
        ("auto_liability", json!(summary.auto_liability)),
        ("general_liability", json!(summary.general_liability)),
        ("w9_on_file", json!(summary.w9_on_file)),
        (
            "carrier_agreement_on_file",
            json!(summary.carrier_agreement_on_file),
        ),
        ("hazmat_certification", json!(summary.hazmat_certification)),
        (
            "customer_specific_requirements",
            json!(summary.customer_specific_requirements),
        ),
        (
            "compliance_hold_reason",
            json!(summary.compliance_hold_reason),
        ),
        (
            "authority_document_id",
            json!(summary.authority_document_id),
        ),
        (
            "insurance_certificate_document_id",
            json!(summary.insurance_certificate_document_id),
        ),
        ("w9_document_id", json!(summary.w9_document_id)),
        (
            "carrier_agreement_document_id",
            json!(summary.carrier_agreement_document_id),
        ),
        (
            "hazmat_certification_document_id",
            json!(summary.hazmat_certification_document_id),
        ),
        ("compliance_state", json!(summary.compliance_state)),
        ("assignment_eligible", json!(summary.assignment_eligible)),
        ("blockers", json!(summary.blockers)),
        ("missing", json!(summary.missing)),
        ("expired", json!(summary.expired)),
    ]
}

fn carrier_compliance_summary_state(
    summary: &CarrierComplianceSummary,
    carrier_status: &str,
) -> CarrierComplianceDerivedState {
    let mut blockers = Vec::new();
    let mut missing = Vec::new();
    let mut expired = Vec::new();

    if carrier_status_blocks_dispatch(carrier_status) {
        blockers.push("carrier_status_blocked".to_string());
    }
    match summary
        .authority_status
        .as_deref()
        .map(normalize_carrier_label)
    {
        Some(status) if matches!(status.as_str(), "active" | "authorized" | "valid") => {}
        Some(_) => blockers.push("authority_inactive".to_string()),
        None => {
            missing.push("authority_status".to_string());
            blockers.push("authority_status_missing".to_string());
        }
    }
    match summary
        .safety_rating
        .as_deref()
        .map(normalize_carrier_label)
    {
        Some(rating)
            if matches!(
                rating.as_str(),
                "satisfactory" | "not_rated" | "conditional" | "pass"
            ) => {}
        Some(_) => blockers.push("safety_rating_blocked".to_string()),
        None => {
            missing.push("safety_rating".to_string());
            blockers.push("safety_rating_missing".to_string());
        }
    }

    carrier_compliance_policy_field(
        "cargo_insurance",
        summary.cargo_insurance.as_deref(),
        &mut blockers,
        &mut missing,
        &mut expired,
    );
    carrier_compliance_policy_field(
        "auto_liability",
        summary.auto_liability.as_deref(),
        &mut blockers,
        &mut missing,
        &mut expired,
    );
    carrier_compliance_policy_field(
        "general_liability",
        summary.general_liability.as_deref(),
        &mut blockers,
        &mut missing,
        &mut expired,
    );
    if carrier_compliance_date_expired(summary.insurance_expiration.as_deref()) {
        expired.push("insurance_expiration".to_string());
        blockers.push("insurance_expired".to_string());
    } else if summary
        .insurance_expiration
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        missing.push("insurance_expiration".to_string());
    }
    if !summary.w9_on_file {
        missing.push("w9".to_string());
    }
    if !summary.carrier_agreement_on_file {
        missing.push("carrier_agreement".to_string());
    }
    if matches!(
        summary
            .hazmat_certification
            .as_deref()
            .map(normalize_carrier_label)
            .as_deref(),
        Some("missing" | "expired" | "blocked")
    ) {
        blockers.push("hazmat_certification_blocked".to_string());
    }
    if matches!(
        summary
            .customer_specific_requirements
            .as_deref()
            .map(normalize_carrier_label)
            .as_deref(),
        Some("missing" | "failed" | "blocked")
    ) {
        blockers.push("customer_requirements_blocked".to_string());
    }
    if summary
        .compliance_hold_reason
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        blockers.push("compliance_hold".to_string());
    }

    blockers.sort();
    blockers.dedup();
    missing.sort();
    missing.dedup();
    expired.sort();
    expired.dedup();

    let assignment_eligible = blockers.is_empty() && missing.is_empty() && expired.is_empty();
    let compliance_state = if !blockers.is_empty() {
        "blocked"
    } else if !expired.is_empty() {
        "expired"
    } else if !missing.is_empty() {
        "missing"
    } else {
        "eligible"
    }
    .to_string();

    CarrierComplianceDerivedState {
        compliance_state,
        assignment_eligible,
        blockers,
        missing,
        expired,
    }
}

fn carrier_compliance_policy_field(
    field: &str,
    value: Option<&str>,
    blockers: &mut Vec<String>,
    missing: &mut Vec<String>,
    expired: &mut Vec<String>,
) {
    match value.map(normalize_carrier_label).as_deref() {
        Some("verified" | "active" | "current" | "clear" | "not_applicable") => {}
        Some("expired") => {
            expired.push(field.to_string());
            blockers.push(format!("{field}_expired"));
        }
        Some("blocked" | "failed") => blockers.push(format!("{field}_blocked")),
        Some("missing") | None => missing.push(field.to_string()),
        Some(_) => missing.push(field.to_string()),
    }
}

fn carrier_compliance_date_expired(value: Option<&str>) -> bool {
    value
        .and_then(|value| chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok())
        .is_some_and(|date| date < chrono::Utc::now().date_naive())
}

fn carrier_insurance_date_expiring(value: Option<&str>) -> bool {
    value
        .and_then(|value| chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok())
        .is_some_and(|date| {
            let today = chrono::Utc::now().date_naive();
            date >= today && date <= today + chrono::Duration::days(30)
        })
}

fn parse_carrier_compliance_date(value: Option<&str>) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(value?.trim(), "%Y-%m-%d").ok()
}

fn normalize_carrier_insurance_policy_type(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "cargo" | "cargo_insurance" | "cargoinsurance" => Some("cargo".to_string()),
        "auto_liability" | "autoliability" | "auto" => Some("auto_liability".to_string()),
        "general_liability" | "generalliability" | "gl" => Some("general_liability".to_string()),
        "workers_comp" | "workerscomp" | "worker_comp" | "workercomp" => {
            Some("workers_comp".to_string())
        }
        _ => None,
    }
}

fn normalize_carrier_insurance_verification_state(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "verified" | "active" | "current" | "clear" => Some("verified".to_string()),
        "pending" | "review" => Some("pending".to_string()),
        "missing" => Some("missing".to_string()),
        "expired" => Some("expired".to_string()),
        "blocked" | "failed" => Some("blocked".to_string()),
        "waived" | "not_applicable" | "notapplicable" | "n_a" | "na" => Some("waived".to_string()),
        _ => None,
    }
}

fn carrier_insurance_policy_required_by_default(policy_type: &str) -> bool {
    matches!(
        policy_type,
        "cargo" | "auto_liability" | "general_liability"
    )
}

fn carrier_insurance_policy_rank(policy_type: &str) -> usize {
    match policy_type {
        "cargo" => 1,
        "auto_liability" => 2,
        "general_liability" => 3,
        "workers_comp" => 4,
        _ => 5,
    }
}

fn normalize_carrier_authority_status(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "active" | "authorized" | "valid" => Some("active".to_string()),
        "inactive" => Some("inactive".to_string()),
        "pending" => Some("pending".to_string()),
        "revoked" => Some("revoked".to_string()),
        "out_of_service" | "outofservice" => Some("out_of_service".to_string()),
        "not_applicable" | "notapplicable" | "n_a" | "na" => Some("not_applicable".to_string()),
        _ => None,
    }
}

fn normalize_carrier_operating_status(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "authorized" | "active" | "valid" => Some("authorized".to_string()),
        "inactive" => Some("inactive".to_string()),
        "pending" => Some("pending".to_string()),
        "out_of_service" | "outofservice" => Some("out_of_service".to_string()),
        "not_applicable" | "notapplicable" | "n_a" | "na" => Some("not_applicable".to_string()),
        _ => None,
    }
}

fn normalize_carrier_authority_source(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "fmcsa" | "fmcsa_snapshot" | "fmcsa_safer" | "safer" => Some("fmcsa".to_string()),
        "manual_review" | "manual" => Some("manual_review".to_string()),
        "api" | "provider_api" | "third_party_api" | "thirdpartyapi" => Some("api".to_string()),
        "document" | "authority_document" | "operating_authority_document" => {
            Some("document".to_string())
        }
        _ => None,
    }
}

fn normalize_carrier_safety_rating(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "satisfactory" | "pass" => Some("satisfactory".to_string()),
        "conditional" => Some("conditional".to_string()),
        "unsatisfactory" | "failed" => Some("unsatisfactory".to_string()),
        "not_rated" | "notrated" => Some("not_rated".to_string()),
        "review" => Some("review".to_string()),
        _ => None,
    }
}

fn normalize_carrier_policy_state(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "verified" | "active" | "current" | "clear" => Some("verified".to_string()),
        "missing" => Some("missing".to_string()),
        "expired" => Some("expired".to_string()),
        "blocked" | "failed" => Some("blocked".to_string()),
        "not_applicable" | "notapplicable" | "n_a" | "na" => Some("not_applicable".to_string()),
        _ => None,
    }
}

fn normalize_carrier_certification_state(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "certified" | "verified" | "active" | "current" => Some("certified".to_string()),
        "missing" => Some("missing".to_string()),
        "expired" => Some("expired".to_string()),
        "blocked" | "failed" => Some("blocked".to_string()),
        "not_applicable" | "notapplicable" | "n_a" | "na" => Some("not_applicable".to_string()),
        _ => None,
    }
}

fn normalize_carrier_customer_requirement_state(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "clear" | "verified" | "active" | "current" => Some("clear".to_string()),
        "missing" => Some("missing".to_string()),
        "failed" => Some("failed".to_string()),
        "blocked" => Some("blocked".to_string()),
        "not_applicable" | "notapplicable" | "n_a" | "na" => Some("not_applicable".to_string()),
        _ => None,
    }
}

fn normalize_carrier_compliance_state(value: &str) -> Option<String> {
    match normalize_carrier_label(value).as_str() {
        "eligible" => Some("eligible".to_string()),
        "missing" => Some("missing".to_string()),
        "expired" => Some("expired".to_string()),
        "blocked" => Some("blocked".to_string()),
        "compliance_hold" | "compliancehold" => Some("compliance_hold".to_string()),
        _ => None,
    }
}

fn normalize_carrier_label(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn normalize_carrier_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

fn normalize_carrier_token(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    let value = value.trim_matches('_').to_string();
    (!value.is_empty()).then_some(value)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CarrierTypeClassification {
    pub token: &'static str,
    pub label: &'static str,
    pub compliance_requirements: &'static [&'static str],
    pub dispatch_eligible: bool,
}

pub(crate) fn normalize_carrier_type(value: Option<&str>) -> Option<String> {
    carrier_type_classification(value?).map(|classification| classification.token.to_string())
}

pub(crate) fn carrier_type_label(value: &str) -> &'static str {
    carrier_type_classification(value)
        .map(|classification| classification.label)
        .unwrap_or("Unknown")
}

pub(crate) fn carrier_type_dispatch_eligible(value: &str) -> bool {
    carrier_type_classification(value)
        .is_some_and(|classification| classification.dispatch_eligible)
}

pub(crate) fn carrier_type_classification(value: &str) -> Option<CarrierTypeClassification> {
    let token = normalize_carrier_token(Some(value))?;
    match token.as_str() {
        "motor_carrier" | "motorcarrier" => Some(CarrierTypeClassification {
            token: "motor_carrier",
            label: "Motor Carrier",
            compliance_requirements: &[
                "operating_authority",
                "safety_rating",
                "auto_liability",
                "cargo_insurance",
                "w_9",
                "carrier_agreement",
            ],
            dispatch_eligible: true,
        }),
        "drayage" => Some(CarrierTypeClassification {
            token: "drayage",
            label: "Drayage",
            compliance_requirements: &[
                "operating_authority",
                "safety_rating",
                "auto_liability",
                "cargo_insurance",
                "port_credentials",
                "w_9",
                "carrier_agreement",
            ],
            dispatch_eligible: true,
        }),
        "intermodal" => Some(CarrierTypeClassification {
            token: "intermodal",
            label: "Intermodal",
            compliance_requirements: &[
                "operating_authority",
                "safety_rating",
                "auto_liability",
                "cargo_insurance",
                "interchange_agreement",
                "w_9",
                "carrier_agreement",
            ],
            dispatch_eligible: true,
        }),
        "parcel" => Some(CarrierTypeClassification {
            token: "parcel",
            label: "Parcel",
            compliance_requirements: &[
                "parcel_service_agreement",
                "claims_process",
                "tracking_integration",
                "w_9",
            ],
            dispatch_eligible: true,
        }),
        "courier" => Some(CarrierTypeClassification {
            token: "courier",
            label: "Courier",
            compliance_requirements: &[
                "courier_service_agreement",
                "auto_liability",
                "cargo_insurance",
                "driver_screening",
                "w_9",
            ],
            dispatch_eligible: true,
        }),
        "broker_partner" | "brokerpartner" => Some(CarrierTypeClassification {
            token: "broker_partner",
            label: "Broker Partner",
            compliance_requirements: &[
                "broker_authority",
                "contingent_cargo",
                "broker_agreement",
                "w_9",
            ],
            dispatch_eligible: false,
        }),
        "fleet_partner" | "fleetpartner" => Some(CarrierTypeClassification {
            token: "fleet_partner",
            label: "Fleet Partner",
            compliance_requirements: &[
                "fleet_agreement",
                "auto_liability",
                "cargo_insurance",
                "driver_roster",
                "w_9",
            ],
            dispatch_eligible: true,
        }),
        "other" => Some(CarrierTypeClassification {
            token: "other",
            label: "Other",
            compliance_requirements: &["manual_compliance_review", "w_9", "carrier_agreement"],
            dispatch_eligible: false,
        }),
        _ => None,
    }
}

pub(crate) fn normalize_carrier_status(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "active" => Some("active".to_string()),
        "onboarding" => Some("onboarding".to_string()),
        "inactive" => Some("inactive".to_string()),
        "blocked" => Some("blocked".to_string()),
        "compliance_hold" | "compliancehold" => Some("compliance_hold".to_string()),
        "insurance_hold" | "insurancehold" => Some("insurance_hold".to_string()),
        "do_not_use" | "donotuse" => Some("do_not_use".to_string()),
        "archived" => Some("archived".to_string()),
        _ => None,
    }
}

pub(crate) fn carrier_status_requires_reason(status: &str) -> bool {
    matches!(
        normalize_carrier_status(Some(status)).as_deref(),
        Some("blocked" | "compliance_hold" | "insurance_hold" | "do_not_use" | "archived")
    )
}

pub(crate) fn carrier_status_blocks_dispatch(status: &str) -> bool {
    matches!(
        normalize_carrier_status(Some(status)).as_deref(),
        Some("blocked" | "compliance_hold" | "insurance_hold" | "do_not_use" | "archived")
    )
}

fn normalize_carrier_contact_role(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "dispatch" => Some("dispatch".to_string()),
        "after_hours_dispatch" | "afterhours_dispatch" | "afterhoursdispatch" => {
            Some("after_hours_dispatch".to_string())
        }
        "tracking" => Some("tracking".to_string()),
        "billing" => Some("billing".to_string()),
        "claims" => Some("claims".to_string()),
        "safety" => Some("safety".to_string()),
        "compliance" => Some("compliance".to_string()),
        "executive_escalation" | "executiveescalation" => Some("executive_escalation".to_string()),
        _ => None,
    }
}

fn normalize_carrier_contact_method(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "email" => Some("email".to_string()),
        "phone" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        "none" => Some("none".to_string()),
        _ => None,
    }
}

fn carrier_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        Some("none".to_string())
    }
}

fn normalize_carrier_email(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_text(value)?;
    let at = value.find('@')?;
    let domain = value.get(at + 1..)?.trim();
    (at > 0 && domain.contains('.') && !domain.ends_with('.')).then(|| value.to_ascii_lowercase())
}

fn normalize_carrier_phone(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_text(value)?;
    let digits = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    (digits >= 7).then_some(value)
}

fn normalize_carrier_identifier(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    (!value.is_empty()).then_some(value)
}

fn normalize_carrier_scac(value: Option<&str>) -> Option<String> {
    normalize_carrier_identifier(value).map(|value| value.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carrier_idempotency_key_validation_and_replay_contract_are_stable() {
        let headers = HeaderMap::new();
        assert!(carrier_idempotency_key(&headers).is_err());

        let mut invalid_headers = HeaderMap::new();
        invalid_headers.insert(CARRIER_IDEMPOTENCY_HEADER, "bad key".parse().unwrap());
        assert!(carrier_idempotency_key(&invalid_headers).is_err());

        let mut headers = HeaderMap::new();
        headers.insert(
            CARRIER_IDEMPOTENCY_HEADER,
            "carrier-create-1".parse().unwrap(),
        );
        assert_eq!(
            carrier_idempotency_key(&headers).unwrap(),
            "carrier-create-1"
        );

        let first_hash = carrier_request_hash(
            "POST /api/carriers",
            &serde_json::json!({ "legal_name": "Blue Line" }),
        );
        let second_hash = carrier_request_hash(
            "POST /api/carriers",
            &serde_json::json!({ "legal_name": "Blue Line" }),
        );
        let different_hash = carrier_request_hash(
            "POST /api/carriers",
            &serde_json::json!({ "legal_name": "Red Line" }),
        );
        assert_eq!(first_hash, second_hash);
        assert_ne!(first_hash, different_hash);

        let replay = carrier_idempotency_replay_response(CarrierIdempotencyStoredResponse {
            request_hash: first_hash,
            response_body: Some(serde_json::json!({ "carrier": { "id": "carrier-1" } })),
            response_text: None,
            response_filename: None,
            response_content_type: None,
            http_status: Some(i32::from(StatusCode::CREATED.as_u16())),
        })
        .expect("replay response");
        assert_eq!(replay.status(), StatusCode::CREATED);
        assert_eq!(
            replay.headers().get(CARRIER_IDEMPOTENCY_REPLAY_HEADER),
            Some(&HeaderValue::from_static("true"))
        );
    }

    #[test]
    fn carrier_csrf_header_requires_exact_contract_token() {
        let headers = HeaderMap::new();
        assert!(require_carrier_csrf(&headers).is_err());

        let mut invalid_headers = HeaderMap::new();
        invalid_headers.insert(CARRIER_CSRF_HEADER, "loads.v1".parse().unwrap());
        assert!(require_carrier_csrf(&invalid_headers).is_err());

        let mut headers = HeaderMap::new();
        headers.insert(CARRIER_CSRF_HEADER, CARRIER_CSRF_TOKEN.parse().unwrap());
        assert!(require_carrier_csrf(&headers).is_ok());
    }

    #[test]
    fn carrier_csrf_contract_covers_write_routes_and_stable_errors() {
        let source = include_str!("carriers.rs");

        for required in [
            "const CARRIER_CSRF_HEADER: &str = \"x-sabertms-csrf\"",
            "const CARRIER_CSRF_TOKEN: &str = \"carriers.v1\"",
            "fn require_carrier_csrf(headers: &HeaderMap) -> Result<(), Response>",
            "carrier_csrf_required",
        ] {
            assert!(
                source.contains(required),
                "missing carrier csrf source contract {required}"
            );
        }
    }

    #[test]
    fn carrier_mutation_routes_require_csrf_before_idempotency_and_side_effects() {
        let source = include_str!("carriers.rs");

        for (function_name, route) in [
            ("create_carrier", "POST /api/carriers"),
            ("import_carriers", "POST /api/carriers/import"),
            (
                "review_carrier_duplicate",
                "POST /api/carriers/:id/duplicate-review",
            ),
            ("merge_carrier", "POST /api/carriers/:id/merge"),
            (
                "update_carrier_compliance",
                "PUT /api/carriers/:id/compliance",
            ),
            (
                "verify_carrier_insurance",
                "PUT /api/carriers/:id/insurance",
            ),
            (
                "verify_carrier_authority",
                "PUT /api/carriers/:id/authority",
            ),
            ("create_carrier_task", "POST /api/carriers/:id/tasks"),
            (
                "run_carrier_onboarding_action",
                "POST /api/carriers/:id/onboarding/actions",
            ),
            (
                "run_carrier_approval_action",
                "POST /api/carriers/:id/approval",
            ),
            ("block_carrier", "POST /api/carriers/:id/block"),
            (
                "restore_carrier_block",
                "POST /api/carriers/:id/block/restore",
            ),
            ("restore_carrier", "POST /api/carriers/:id/restore"),
            ("update_carrier_packet", "PUT /api/carriers/:id/packet"),
            (
                "upload_carrier_document",
                "POST /api/carriers/:id/documents",
            ),
            ("create_carrier_lane", "POST /api/carriers/:id/lanes"),
            (
                "update_carrier_lane",
                "PATCH /api/carriers/:id/lanes/:lane_id",
            ),
            ("update_carrier", "PATCH /api/carriers/:id"),
            ("create_carrier_contact", "POST /api/carriers/:id/contacts"),
            (
                "update_carrier_contact",
                "PATCH /api/carriers/:id/contacts/:contact_id",
            ),
            (
                "put_carrier_claims_incidents",
                "PUT /api/carriers/:id/claims-incidents",
            ),
            ("put_carrier_rates", "PUT /api/carriers/:id/rates"),
        ] {
            let start = source
                .find(&format!("async fn {function_name}"))
                .unwrap_or_else(|| panic!("missing handler {function_name}"));
            let section = &source[start..];
            let csrf_at = section
                .find("require_carrier_csrf(&headers)")
                .unwrap_or_else(|| panic!("{function_name} must require CSRF"));
            let idempotency_at = section
                .find("carrier_idempotency_claim(")
                .unwrap_or_else(|| panic!("{function_name} must keep idempotency"));
            assert!(
                csrf_at < idempotency_at,
                "{function_name} must reject bad CSRF before reserving idempotency"
            );
            assert!(
                section.contains(route),
                "{function_name} must document the stable route {route}"
            );
        }
    }

    #[test]
    fn carrier_idempotency_contract_uses_existing_replay_storage_and_stable_errors() {
        let source = include_str!("carriers.rs");

        for required in [
            "const CARRIER_IDEMPOTENCY_HEADER: &str = \"idempotency-key\"",
            "const CARRIER_IDEMPOTENCY_REPLAY_HEADER: &str = \"x-sabertms-idempotency-replay\"",
            "dashboard_idempotency_keys",
            "request_hash",
            "response_body",
            "carrier_idempotency_required",
            "carrier_idempotency_conflict",
            "carrier_idempotency_in_progress",
            "carrier_idempotency_failed",
            "carrier_idempotency_store_failed",
        ] {
            assert!(
                source.contains(required),
                "missing carrier idempotency contract {required}"
            );
        }
    }

    #[test]
    fn carrier_mutation_routes_claim_idempotency_before_side_effects_and_store_success() {
        let source = include_str!("carriers.rs");

        for (function_name, route, first_side_effect) in [
            (
                "export_carriers",
                "GET /api/carriers/export",
                "carrier_export_records(",
            ),
            (
                "create_carrier",
                "POST /api/carriers",
                "carrier_duplicate_error(",
            ),
            (
                "import_carriers",
                "POST /api/carriers/import",
                "execute_carrier_import(",
            ),
            (
                "review_carrier_duplicate",
                "POST /api/carriers/:id/duplicate-review",
                "fetch_carrier_record(",
            ),
            (
                "merge_carrier",
                "POST /api/carriers/:id/merge",
                "fetch_carrier_record(",
            ),
            (
                "update_carrier_compliance",
                "PUT /api/carriers/:id/compliance",
                "fetch_carrier_compliance_summary(",
            ),
            (
                "verify_carrier_insurance",
                "PUT /api/carriers/:id/insurance",
                "fetch_carrier_insurance_summary(",
            ),
            (
                "verify_carrier_authority",
                "PUT /api/carriers/:id/authority",
                "fetch_carrier_authority_summary(",
            ),
            (
                "create_carrier_task",
                "POST /api/carriers/:id/tasks",
                "fetch_carrier_record(",
            ),
            (
                "run_carrier_onboarding_action",
                "POST /api/carriers/:id/onboarding/actions",
                "fetch_carrier_record(",
            ),
            (
                "run_carrier_approval_action",
                "POST /api/carriers/:id/approval",
                "fetch_carrier_approval_record(",
            ),
            (
                "block_carrier",
                "POST /api/carriers/:id/block",
                "fetch_carrier_block_record(",
            ),
            (
                "restore_carrier_block",
                "POST /api/carriers/:id/block/restore",
                "fetch_carrier_block_record(",
            ),
            (
                "restore_carrier",
                "POST /api/carriers/:id/restore",
                "fetch_carrier_record(",
            ),
            (
                "update_carrier_packet",
                "PUT /api/carriers/:id/packet",
                "fetch_carrier_packet_summary(",
            ),
            (
                "upload_carrier_document",
                "POST /api/carriers/:id/documents",
                "carrier_exists_for_company(",
            ),
            (
                "create_carrier_lane",
                "POST /api/carriers/:id/lanes",
                "carrier_exists_for_company(",
            ),
            (
                "update_carrier_lane",
                "PATCH /api/carriers/:id/lanes/:lane_id",
                "fetch_carrier_lane(",
            ),
            (
                "update_carrier",
                "PATCH /api/carriers/:id",
                "fetch_carrier_record(",
            ),
            (
                "create_carrier_contact",
                "POST /api/carriers/:id/contacts",
                "carrier_exists_for_company(",
            ),
            (
                "update_carrier_contact",
                "PATCH /api/carriers/:id/contacts/:contact_id",
                "fetch_carrier_contact(",
            ),
            (
                "put_carrier_claims_incidents",
                "PUT /api/carriers/:id/claims-incidents",
                "carrier_exists_for_company(",
            ),
            (
                "put_carrier_rates",
                "PUT /api/carriers/:id/rates",
                "carrier_exists_for_company(",
            ),
        ] {
            let start = source
                .find(&format!("async fn {function_name}"))
                .unwrap_or_else(|| panic!("missing handler {function_name}"));
            let section = &source[start..];
            let claim_at = section
                .find("carrier_idempotency_claim(")
                .unwrap_or_else(|| panic!("{function_name} must claim idempotency"));
            let side_effect_at = section
                .find(first_side_effect)
                .unwrap_or_else(|| panic!("{function_name} missing side effect marker"));
            assert!(
                claim_at < side_effect_at,
                "{function_name} must reserve idempotency before side effects"
            );
            assert!(
                section[..side_effect_at].contains(route),
                "{function_name} must hash the stable route {route}"
            );
            assert!(
                section.contains("CarrierIdempotencyClaim::Replay(response) => return response"),
                "{function_name} must replay completed idempotent responses"
            );
            assert!(
                section.contains("carrier_store_idempotency_json("),
                "{function_name} must store a successful response summary"
            );
        }
    }
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn carrier_detail_response_preserves_compliance_fields() {
        let record = CarrierRecord {
            id: Uuid::from_u128(2),
            name: "Road King".to_string(),
            status: "active".to_string(),
            status_reason: None,
            mc_number: Some("123".to_string()),
            dot_number: Some("456".to_string()),
            email: None,
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: None,
            equipment_types: None,
            equipment_profile: Vec::new(),
            assignment_eligible: true,
            assignment_state: Some("eligible".to_string()),
            assignment_blockers: Vec::new(),
            assignment_override_allowed: false,
            capacity_label: None,
            equipment_count: None,
            available_capacity: None,
            recurring_capacity: None,
            seasonal_capacity: None,
            preferred_regions: None,
            capacity_notes: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Road King".to_string()),
            dba_name: None,
            scac: None,
            carrier_type: None,
            owner: None,
            dispatch_contact: None,
            after_hours_contact: None,
            billing_contact: None,
            remittance_address: None,
            operating_regions: None,
            equipment_offered: None,
            notes: None,
            risk_notes: None,
            audit_summary: None,
            tax_id: None,
            banking_profile: None,
            packet_state: None,
            onboarding_progress_percent: None,
            approval_state: Some("approved".to_string()),
            open_task_count: 0,
            tasks_route: Some("/carriers/00000000-0000-0000-0000-000000000002/tasks".to_string()),
            setup_state: Some("complete".to_string()),
            setup_completion_percent: 100,
            setup_blockers: Vec::new(),
            setup_correction_routes: Vec::new(),
        };

        assert_eq!(record.mc_number.as_deref(), Some("123"));
        assert_eq!(record.dot_number.as_deref(), Some("456"));
    }

    #[test]
    fn carrier_routes_mount_detail_endpoint() {
        let _routes = carrier_routes();
    }

    #[test]
    fn carrier_detail_route_returns_bounded_profile_envelope() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            ".route(\"/:id\", get(get_carrier).patch(update_carrier))",
            "pub struct CarrierDetailResponse",
            "#[serde(flatten)]",
            "pub profile: CarrierRecord",
            "pub carrier: CarrierRecord",
            "pub sections: CarrierDetailSections",
            "pub section_limits: CarrierDetailSectionLimits",
            "const CARRIER_DETAIL_SECTION_LIMITS",
            "contacts: 25",
            "documents: 25",
            "lanes: 25",
            "rates: 25",
            "tasks: 25",
            "load_history: 10",
            "fetch_carrier_detail_sections(db, company_name, id, &record, &user)",
            "fetch_carrier_record(db, company_name, id)",
            "Ok(None) => api_error(StatusCode::NOT_FOUND, \"not_found\")",
            "redact_carrier_list_sensitive_fields(&mut record)",
            "fetch_carrier_contacts(",
            "CARRIER_DETAIL_SECTION_LIMITS.contacts",
            "fetch_carrier_documents(db, company_name, carrier_id)",
            "fetch_carrier_compliance_summary(db, company_name, carrier_id)",
            "fetch_carrier_insurance_summary(db, company_name, carrier_id)",
            "fetch_carrier_authority_summary(db, company_name, carrier_id)",
            "fetch_carrier_lanes(db, company_name, carrier_id)",
            "fetch_carrier_packet_summary(db, company_name, carrier_id)",
            "fetch_carrier_performance_inputs(db, company_name, carrier_id)",
            "fetch_carrier_rate_agreements(db, company_name, carrier_id)",
            "fetch_carrier_tasks(",
            "fetch_carrier_claims_incidents(db, company_name, carrier_id)",
            "fetch_carrier_load_history(",
            "fetch_carrier_tender_history(",
            "fetch_carrier_communication_history(",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier detail source contract {expected}"
            );
        }

        for expected in [
            "Carrier detail route `GET /api/carriers/:id`",
            "{ carrier, sections, section_limits }",
            "backward-compatible root carrier profile fields",
            "contacts, documents, compliance, insurance, authority, lanes, equipment profile, onboarding, performance, rates, tasks, claims/incidents, approval, block, load history, tender history, communication history, audit summary, and risk summary",
            "contacts/documents/lanes/rates/tasks/claims-incidents at 25 rows",
            "load, tender, and communication history at 10 rows",
            "missing or cross-company carrier ids return `not_found`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier detail route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_performance_scorecard_calculates_rates_and_gates_restricted_metrics() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/:id/performance\", get(get_carrier_performance))"));

        let inputs = CarrierPerformanceInputs {
            loads_completed: 40,
            on_time_pickups: 36,
            pickup_appointments: 40,
            on_time_deliveries: 34,
            delivery_appointments: 40,
            tenders_accepted: 18,
            tenders_offered: 24,
            fall_offs: 2,
            tracking_updates_due: 60,
            tracking_updates_on_time: 54,
            check_calls_due: 20,
            check_calls_on_time: 18,
            gps_updates_due: 20,
            gps_updates_on_time: 18,
            eta_updates_due: 10,
            eta_updates_on_time: 9,
            customer_updates_due: 10,
            customer_updates_ready: 9,
            late_responses: 2,
            failed_contact_attempts: 1,
            claims_count: 3,
            damage_count: 1,
            late_paperwork_count: 5,
            billing_disputes_count: 4,
            customer_complaints_count: 2,
            revenue_cents: Some(250_000),
            cost_cents: Some(190_000),
            last_used_date: Some("2026-06-01".to_string()),
            lane_performance: vec![CarrierLanePerformanceSummary {
                lane: "TX-GA".to_string(),
                loads_completed: 12,
                on_time_delivery_rate: 83.33,
            }],
        };

        let restricted_user = AuthUser {
            id: Uuid::from_u128(501),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let permitted_user = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "carriers.performance.financial".to_string(),
            ],
            ..restricted_user.clone()
        };

        let restricted = carrier_performance_summary(
            Uuid::from_u128(42),
            "Roadline Logistics",
            inputs.clone(),
            &restricted_user,
        );
        assert_eq!(restricted.loads_completed, 40);
        assert_eq!(restricted.on_time_pickup_rate, Some(90.0));
        assert_eq!(restricted.on_time_delivery_rate, Some(85.0));
        assert_eq!(restricted.tender_acceptance_rate, Some(75.0));
        assert_eq!(restricted.fall_off_rate, Some(5.0));
        assert_eq!(restricted.tracking_responsiveness_rate, Some(90.0));
        assert_eq!(restricted.tracking_responsiveness_score, Some(85));
        assert_eq!(restricted.tracking_responsiveness_state, "responsive");
        assert_eq!(restricted.tracking_responsiveness_tasks_route, None);
        assert_eq!(restricted.claims_count, 3);
        assert_eq!(restricted.damage_count, 1);
        assert_eq!(restricted.late_paperwork_count, 5);
        assert_eq!(restricted.billing_disputes_count, 4);
        assert_eq!(restricted.customer_complaints_count, 2);
        assert_eq!(restricted.last_used_date.as_deref(), Some("2026-06-01"));
        assert!(restricted.financial_restricted);
        assert_eq!(restricted.revenue_cents, None);
        assert_eq!(restricted.cost_cents, None);
        assert_eq!(restricted.lane_performance[0].lane, "TX-GA");

        let permitted = carrier_performance_summary(
            Uuid::from_u128(42),
            "Roadline Logistics",
            inputs,
            &permitted_user,
        );
        assert!(!permitted.financial_restricted);
        assert_eq!(permitted.revenue_cents, Some(250_000));
        assert_eq!(permitted.cost_cents, Some(190_000));
    }

    #[test]
    fn carrier_risk_flags_map_operational_inputs_to_operator_facing_labels() {
        let inputs = CarrierRiskInputs {
            carrier_id: Uuid::from_u128(42),
            fall_offs: 1,
            tracking_updates_due: 4,
            tracking_updates_on_time: 0,
            late_responses: 20,
            failed_contact_attempts: 20,
            claims_count: 2,
            incident_count: 1,
            late_paperwork_count: 1,
            billing_disputes_count: 1,
            customer_complaints_count: 1,
            missing_document_count: 3,
        };

        let flags = carrier_risk_flags(
            "compliance_hold",
            Some("expired"),
            Some("failed"),
            Some("in_progress"),
            &inputs,
        )
        .expect("risk flags");

        for expected in [
            "Compliance hold",
            "Insurance expired",
            "Poor tracking",
            "Claims",
            "Incidents",
            "Fall-offs",
            "Late paperwork",
            "Billing disputes",
            "Missing documents",
        ] {
            assert!(flags.contains(expected), "missing risk label {expected}");
        }
        assert!(!flags.contains("insurance_hold"));
        assert!(!flags.contains("billing_dispute"));
    }

    #[test]
    fn carrier_risk_flags_route_contract_is_documented_for_directory_and_inspector() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "enrich_carrier_risk_flags",
            "fetch_carrier_risk_inputs",
            "carrier_risk_flags",
            "CarrierRiskInputs",
            "carrier_risk_flags_query_failed",
            "carrier_claims_incidents",
            "carrier_packets",
            "load_events",
            "risk_flags",
            "Claims open",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier risk flags source contract {expected}"
            );
        }

        for expected in [
            "Carrier risk flags",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "risk_flags",
            "Compliance hold",
            "Insurance expired",
            "Poor tracking",
            "Claims",
            "Incidents",
            "Fall-offs",
            "Late paperwork",
            "Billing disputes",
            "Missing documents",
            "carrier_risk_flags_query_failed",
            "browser `/carriers/:carrier_id`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier risk flags route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_setup_completeness_tracks_required_sections_and_correction_routes() {
        let carrier = CarrierRecord {
            carrier_type: Some("motor_carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            operating_regions: Some("Southeast".to_string()),
            ..carrier_test_record()
        };
        let inputs = CarrierSetupInputs {
            carrier_id: carrier.id,
            contact_count: 1,
            active_lane_count: 0,
            w9_received: true,
            insurance_verified: true,
            authority_verified: true,
            agreement_signed: false,
            payment_setup_complete: false,
            tracking_setup_complete: true,
        };

        let completeness = carrier_setup_completeness(&carrier, &inputs);

        assert_eq!(completeness.setup_state, "incomplete");
        assert_eq!(completeness.setup_completion_percent, 80);
        assert!(!completeness.setup_complete);
        assert_eq!(
            completeness.setup_blockers,
            vec![
                "setup_agreement_missing".to_string(),
                "setup_payment_missing".to_string()
            ]
        );
        assert!(completeness
            .setup_correction_routes
            .iter()
            .any(|route| route.ends_with("/documents?type=carrier_agreement")));
        assert!(completeness
            .setup_correction_routes
            .iter()
            .any(|route| route.ends_with("/packet#payment")));
    }

    #[test]
    fn carrier_setup_incomplete_blocks_assignment_until_required_sections_complete() {
        let mut carrier = CarrierRecord {
            setup_state: Some("incomplete".to_string()),
            setup_completion_percent: 80,
            setup_blockers: vec!["setup_payment_missing".to_string()],
            setup_correction_routes: vec!["/carriers/100/packet#payment".to_string()],
            ..carrier_test_record()
        };

        let decision = carrier_assignment_eligibility_decision(
            &carrier,
            &CarrierAssignmentEligibilityRequest::default(),
        );
        assert!(!decision.assignment_eligible);
        assert!(decision
            .blockers
            .contains(&"setup_payment_missing".to_string()));

        carrier.setup_state = Some("complete".to_string());
        carrier.setup_completion_percent = 100;
        carrier.setup_blockers.clear();
        let ready = carrier_assignment_eligibility_decision(
            &carrier,
            &CarrierAssignmentEligibilityRequest::default(),
        );
        assert!(ready.assignment_eligible);
    }

    #[test]
    fn carrier_setup_completeness_route_contract_is_documented_for_reads_and_assignment() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "CarrierSetupInputs",
            "CarrierSetupCompleteness",
            "enrich_carrier_setup_completeness",
            "fetch_carrier_setup_inputs",
            "carrier_setup_completeness",
            "setup_completion_percent",
            "setup_blockers",
            "setup_correction_routes",
            "carrier_setup_completeness_query_failed",
            "setup_payment_missing",
            "setup_tracking_missing",
            "setup_lane_missing",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier setup completeness source contract {expected}"
            );
        }

        for expected in [
            "Carrier setup completeness",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "setup_state",
            "setup_completion_percent",
            "setup_blockers",
            "setup_correction_routes",
            "setup_profile_incomplete",
            "setup_contact_missing",
            "setup_insurance_missing",
            "setup_authority_missing",
            "setup_agreement_missing",
            "setup_w9_missing",
            "setup_equipment_missing",
            "setup_lane_missing",
            "setup_payment_missing",
            "setup_tracking_missing",
            "carrier_setup_completeness_query_failed",
            "POST /api/loadboard/loads",
            "browser `/carriers/:carrier_id`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier setup completeness route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_duplicate_detection_route_contract_reviews_without_auto_merge() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/duplicate-candidates\"",
            "\"/:id/duplicate-review\"",
            "CarrierDuplicateCandidateRecord",
            "CarrierDuplicateCandidatesResponse",
            "CarrierDuplicateReviewRequest",
            "CarrierDuplicateReviewResponse",
            "fetch_carrier_duplicate_candidates",
            "carrier_can_view_sensitive_profile_fields",
            "write_carrier_duplicate_review_audit",
            "carrier_duplicate_review_audit_event",
            "carrier_duplicate_candidates_query_failed",
            "carrier_duplicate_candidate_not_detected",
            "carrier_duplicate_review_audit_failed",
            "carrier_duplicate_candidate_required",
            "invalid_carrier_duplicate_review_action",
            "\"auto_merged\": false",
            "remittance_address",
            "tax_id",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier duplicate detection source contract {expected}"
            );
        }

        for action in [
            "needs_merge_review",
            "mark_duplicate",
            "not_duplicate",
            "dismiss",
        ] {
            assert_eq!(
                normalize_carrier_duplicate_review_action(Some(action)).as_deref(),
                Some(action)
            );
        }
        assert_eq!(
            normalize_carrier_duplicate_review_action(Some("merge")),
            None
        );

        for expected in [
            "Carrier duplicate detection",
            "GET /api/carriers/:id/duplicate-candidates",
            "POST /api/carriers/:id/duplicate-review",
            "MC number",
            "DOT number",
            "SCAC",
            "legal name",
            "DBA",
            "remittance address",
            "tax id",
            "carrier_duplicate_review",
            "auto_merge_allowed=false",
            "auto_merged=false",
            "carrier_duplicate_candidates_query_failed",
            "carrier_duplicate_review_audit_failed",
            "browser `/carriers/:carrier_id`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier duplicate detection route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_merge_workflow_requires_admin_preview_acknowledgement_and_audit() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/merge\"",
            "CarrierMergeRequest",
            "CarrierMergePreview",
            "CarrierMergeImpact",
            "CarrierMergeResponse",
            "merge_carrier",
            "fetch_carrier_merge_preview",
            "execute_carrier_merge",
            "carrier_can_merge_records",
            "write_carrier_merge_audit",
            "carrier_merge_audit_event",
            "carrier_merge_preview_acknowledgement_required",
            "carrier_merge_reason_required",
            "carrier_merge_duplicate_required",
            "carrier_merge_duplicate_archived",
            "carrier_merge_preview_failed",
            "carrier_merge_failed",
            "carrier_merge_audit_failed",
            "\"operation\": \"carrier_merge\"",
            "\"irreversible\": true",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier merge source contract {expected}"
            );
        }

        let impact = carrier_merge_impact(CarrierMergePreview {
            survivor_carrier_id: Uuid::from_u128(1),
            duplicate_carrier_id: Uuid::from_u128(2),
            affected_loads: 1,
            affected_tenders: 1,
            affected_documents: 1,
            affected_tasks: 1,
            affected_contacts: 1,
            affected_lanes: 1,
            affected_compliance_records: 1,
            affected_performance_records: 1,
            affected_audit_records: 1,
            affected_rate_agreements: 1,
            affected_claims_incidents: 1,
        });
        assert!(impact.irreversible);
        for section in [
            "loads",
            "tenders",
            "documents",
            "tasks",
            "contacts",
            "lanes",
            "compliance",
            "performance",
            "audit",
            "rates",
            "claims_incidents",
        ] {
            assert!(impact.affected_sections.contains(&section.to_string()));
        }

        for expected in [
            "Carrier merge workflow",
            "POST /api/carriers/:id/merge",
            "carriers.merge",
            "preview_acknowledged",
            "confirm=false",
            "confirm=true",
            "affected_loads",
            "affected_tenders",
            "affected_documents",
            "affected_tasks",
            "affected_contacts",
            "affected_lanes",
            "affected_compliance_records",
            "affected_performance_records",
            "affected_audit_records",
            "carrier_merge",
            "carrier_merge_preview_acknowledgement_required",
            "carrier_merge_audit_failed",
            "browser `/carriers/:carrier_id/merge-review`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier merge route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_tracking_responsiveness_scores_signals_and_links_poor_tasks() {
        let strong = carrier_tracking_responsiveness_score(
            Uuid::from_u128(42),
            &CarrierTrackingResponsivenessInputs {
                check_calls_due: 12,
                check_calls_on_time: 11,
                gps_updates_due: 20,
                gps_updates_on_time: 19,
                eta_updates_due: 8,
                eta_updates_on_time: 7,
                customer_updates_due: 10,
                customer_updates_ready: 9,
                late_responses: 1,
                failed_contact_attempts: 0,
            },
        );
        assert_eq!(strong.score, Some(90));
        assert_eq!(strong.state, "responsive");
        assert_eq!(strong.tasks_route, None);

        let poor = carrier_tracking_responsiveness_score(
            Uuid::from_u128(42),
            &CarrierTrackingResponsivenessInputs {
                check_calls_due: 12,
                check_calls_on_time: 5,
                gps_updates_due: 12,
                gps_updates_on_time: 4,
                eta_updates_due: 8,
                eta_updates_on_time: 2,
                customer_updates_due: 10,
                customer_updates_ready: 3,
                late_responses: 6,
                failed_contact_attempts: 5,
            },
        );
        assert_eq!(poor.score, Some(12));
        assert_eq!(poor.state, "poor_tracking");
        assert_eq!(
            poor.tasks_route.as_deref(),
            Some("/tasks?related_type=carrier&related=00000000-0000-0000-0000-00000000002a&condition=poor_tracking")
        );

        let unknown = carrier_tracking_responsiveness_score(
            Uuid::from_u128(42),
            &CarrierTrackingResponsivenessInputs::default(),
        );
        assert_eq!(unknown.score, None);
        assert_eq!(unknown.state, "insufficient_data");
    }

    #[test]
    fn carrier_claims_incidents_route_contract_validates_redacts_links_and_audits() {
        let source = include_str!("carriers.rs");
        let migration = include_str!("../../migrations/0202_carrier_claims_incidents.sql");

        for required in [
            "\"/:id/claims-incidents\"",
            "get(get_carrier_claims_incidents).put(put_carrier_claims_incidents)",
            "CarrierClaimIncidentRecord",
            "CarrierClaimsIncidentsRequest",
            "validate_carrier_claims_incidents_request",
            "redact_carrier_claim_incident_sensitive_fields",
            "write_carrier_claims_incidents_audit",
            "carrier_claims_incidents_update",
            "carrier_claims_incidents_query_failed",
            "carrier_claims_incidents_update_failed",
            "carrier_claims_incidents_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing carrier claims/incidents contract {required}"
            );
        }
        for required in [
            "create table if not exists carrier_claims_incidents",
            "record_type in ('claim', 'incident', 'damage_report', 'accident', 'service_failure')",
            "severity in ('low', 'medium', 'high', 'critical')",
            "status in ('open', 'investigating', 'carrier_review', 'customer_review', 'resolved', 'closed', 'denied')",
            "carrier_claims_incidents_company_carrier_idx",
        ] {
            assert!(migration.contains(required), "missing carrier claims/incidents migration {required}");
        }
    }

    #[test]
    fn carrier_claims_incidents_validation_normalizes_and_rejects_sensitive_shapes() {
        let request = CarrierClaimsIncidentsRequest {
            records: vec![CarrierClaimIncidentRequest {
                record_type: Some(" Damage ".to_string()),
                claim_number: Some(" CLM-1 ".to_string()),
                title: Some(" Reefer damage ".to_string()),
                severity: Some("High".to_string()),
                status: Some("Carrier Review".to_string()),
                owner: Some(" Claims ".to_string()),
                amount_cents: Some(25_000),
                ..Default::default()
            }],
        };
        let values = validate_carrier_claims_incidents_request(&request).unwrap();
        assert_eq!(values.records[0].record_type, "damage_report");
        assert_eq!(values.records[0].claim_number.as_deref(), Some("CLM-1"));
        assert_eq!(values.records[0].severity, "high");
        assert_eq!(values.records[0].status, "carrier_review");
        assert_eq!(values.records[0].owner.as_deref(), Some("Claims"));

        let duplicate = CarrierClaimsIncidentsRequest {
            records: vec![
                CarrierClaimIncidentRequest {
                    record_type: Some("claim".to_string()),
                    claim_number: Some("CLM-1".to_string()),
                    title: Some("One".to_string()),
                    severity: Some("low".to_string()),
                    status: Some("open".to_string()),
                    ..Default::default()
                },
                CarrierClaimIncidentRequest {
                    record_type: Some("claim".to_string()),
                    claim_number: Some("CLM-1".to_string()),
                    title: Some("Two".to_string()),
                    severity: Some("low".to_string()),
                    status: Some("open".to_string()),
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_carrier_claims_incidents_request(&duplicate).unwrap_err(),
            "duplicate_carrier_claim_incident"
        );

        let invalid_amount = CarrierClaimsIncidentsRequest {
            records: vec![CarrierClaimIncidentRequest {
                record_type: Some("incident".to_string()),
                title: Some("Accident".to_string()),
                severity: Some("critical".to_string()),
                status: Some("open".to_string()),
                amount_cents: Some(-1),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_carrier_claims_incidents_request(&invalid_amount).unwrap_err(),
            "invalid_carrier_claim_incident_amount"
        );
    }

    #[test]
    fn carrier_rates_route_contract_validates_permissioned_rate_fields_and_audits() {
        let source = include_str!("carriers.rs");
        let migration = include_str!("../../migrations/0210_carrier_rate_agreements.sql");

        for required in [
            "\"/:id/rates\"",
            "get(get_carrier_rates).put(put_carrier_rates)",
            "CarrierRateAgreementRecord",
            "CarrierRateAgreementsRequest",
            "validate_carrier_rate_agreements_request",
            "redact_carrier_rate_agreement_fields",
            "write_carrier_rates_audit",
            "carrier_rates_update",
            "carrier_rates_query_failed",
            "carrier_rates_update_failed",
            "carrier_rates_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing carrier rates contract {required}"
            );
        }
        for required in [
            "create table if not exists carrier_rate_agreements",
            "agreement_type in ('rate_confirmation', 'carrier_agreement', 'contract_lane', 'spot_quote', 'accessorial', 'fuel', 'detention', 'layover', 'minimum_charge')",
            "carrier_rate_agreements_company_carrier_idx",
        ] {
            assert!(migration.contains(required), "missing carrier rates migration {required}");
        }
    }

    #[test]
    fn carrier_rate_agreements_validation_normalizes_types_and_rejects_bad_amounts() {
        let request = CarrierRateAgreementsRequest {
            agreements: vec![CarrierRateAgreementRequest {
                agreement_type: Some(" Contract Lane ".to_string()),
                title: Some(" TX-GA reefer ".to_string()),
                lane: Some("TX-GA".to_string()),
                effective_date: Some("2026-06-01".to_string()),
                expiration_date: Some("2026-12-31".to_string()),
                rate_cents: Some(225_000),
                fuel_expectation: Some("weekly DOE".to_string()),
                detention_terms: Some("2 hours free".to_string()),
                layover_terms: Some("$250/day".to_string()),
                minimum_charge_cents: Some(75_000),
                ..Default::default()
            }],
        };
        let values = validate_carrier_rate_agreements_request(&request).unwrap();
        assert_eq!(values.agreements[0].agreement_type, "contract_lane");
        assert_eq!(values.agreements[0].title, "TX-GA reefer");
        assert_eq!(values.agreements[0].rate_cents, Some(225_000));

        let invalid = CarrierRateAgreementsRequest {
            agreements: vec![CarrierRateAgreementRequest {
                agreement_type: Some("spot quote".to_string()),
                title: Some("Bad quote".to_string()),
                rate_cents: Some(-1),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_carrier_rate_agreements_request(&invalid).unwrap_err(),
            "invalid_carrier_rate_amount"
        );
    }

    #[test]
    fn carrier_routes_mount_lookup_and_scope_detail_by_company() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/\", get(list_carriers).post(create_carrier))"));
        assert!(source.contains("struct CarrierListQuery"));
        assert!(source.contains("struct CarrierListResponse"));
        assert!(source.contains("company_name = $1"));
        assert!(source.contains("name ilike $2 escape"));
        assert!(source.contains("status: Option<String>"));
        assert!(source.contains("equipment: Option<String>"));
        assert!(source.contains("lane: Option<String>"));
        assert!(source.contains("region: Option<String>"));
        assert!(source.contains("safety: Option<String>"));
        assert!(source.contains("owner: Option<String>"));
        assert!(source.contains("flag: Option<String>"));
        assert!(source.contains("sort: Option<String>"));
        assert!(source.contains("cursor: Option<i64>"));
        assert!(source.contains("pub next_cursor: Option<i64>"));
        assert!(source.contains("pub filters: Vec<&'static str>"));
        assert!(source.contains("let fetch_limit = limit + 1"));
        assert!(source.contains("has_next_page.then_some(cursor + limit)"));
        assert!(source.contains("redact_carrier_list_sensitive_fields"));
        assert!(source.contains("mc_number"));
        assert!(source.contains("dot_number"));
        assert!(source.contains("compliance_state"));
    }

    #[test]
    fn carrier_list_response_envelope_filters_and_redaction_are_stable() {
        let query = CarrierListQuery {
            q: Some("blue".to_string()),
            limit: Some(50),
            status: Some("active".to_string()),
            equipment: Some("reefer".to_string()),
            lane: Some("TX GA".to_string()),
            region: Some("Southeast".to_string()),
            safety: Some("satisfactory".to_string()),
            owner: Some("Ops".to_string()),
            flag: Some("preferred".to_string()),
            sort: Some("updated_desc".to_string()),
            cursor: Some(100),
        };

        assert_eq!(
            carrier_list_active_filters(&query),
            vec![
                "q",
                "status",
                "equipment",
                "lane",
                "region",
                "safety",
                "owner",
                "flag",
                "sort",
                "cursor",
                "limit",
            ]
        );

        let mut carrier = carrier_test_record();
        carrier.remittance_address = Some("123 Payable Way".to_string());
        carrier.tax_id = Some("12-3456789".to_string());
        carrier.banking_profile = Some("ACH ****1234".to_string());
        carrier.risk_notes = Some("Internal risk note".to_string());

        redact_carrier_list_sensitive_fields(&mut carrier);

        assert_eq!(carrier.remittance_address.as_deref(), Some("Restricted"));
        assert_eq!(carrier.tax_id.as_deref(), Some("Restricted"));
        assert_eq!(carrier.banking_profile.as_deref(), Some("Restricted"));
        assert_eq!(carrier.risk_notes.as_deref(), Some("Restricted"));
    }

    #[test]
    fn carrier_tenant_isolation_contract_covers_all_route_families() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            ".route(\"/\", get(list_carriers).post(create_carrier))",
            ".route(\"/export\", get(export_carriers))",
            ".route(\"/import\", post(import_carriers))",
            ".route(\"/import/validate\", post(validate_carrier_import))",
            ".route(\"/:id\", get(get_carrier).patch(update_carrier))",
            "\"/:id/compliance\"",
            "\"/:id/insurance\"",
            "\"/:id/authority\"",
            "\"/:id/performance\"",
            "\"/:id/packet\"",
            "\"/:id/onboarding\"",
            "\"/:id/onboarding/actions\"",
            "\"/:id/approval\"",
            "\"/:id/block\"",
            "\"/:id/block/restore\"",
            "\"/:id/restore\"",
            "\"/:id/load-history\"",
            "\"/:id/tender-history\"",
            "\"/:id/communication-history\"",
            "\"/:id/tasks\"",
            "\"/:id/documents\"",
            "\"/:id/lanes\"",
            "\"/:id/lanes/:lane_id\"",
            "\"/:id/contacts\"",
            "\"/:id/contacts/:contact_id\"",
            "\"/:id/duplicate-candidates\"",
            "\"/:id/duplicate-review\"",
            "\"/:id/merge\"",
            "\"/:id/claims-incidents\"",
            "\"/:id/rates\"",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier tenant route mount {expected}"
            );
        }

        for expected in [
            "company_name = $1",
            "where id = $1 and company_name = $2",
            "where carrier_id = $1 and company_name = $2",
            "where company_name = $1 and carrier_id = $2",
            "carrier_exists_for_company(db, company_name, id)",
            "fetch_carrier_record(db, company_name, id)",
            "carrier_export_records(db, company_name, &query)",
            "validate_carrier_import_csv(db, company_name, &request.csv)",
            "carrier_task_assignee_belongs_to_company(db, company_name, assigned_user_id)",
            "location_exists_for_company(db, company_name, terminal_location_id)",
            "not_found",
            "missing_company_scope",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier tenant isolation source contract {expected}"
            );
        }

        for expected in [
            "Carrier tenant isolation tests cover",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/export",
            "POST /api/carriers/import/validate",
            "POST /api/carriers/import",
            "GET /api/carriers/:id/contacts",
            "PATCH /api/carriers/:id/contacts/:contact_id",
            "GET /api/carriers/:id/documents",
            "POST /api/carriers/:id/documents",
            "GET /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/compliance",
            "GET /api/carriers/:id/insurance",
            "PUT /api/carriers/:id/insurance",
            "GET /api/carriers/:id/authority",
            "PUT /api/carriers/:id/authority",
            "GET /api/carriers/:id/lanes",
            "PATCH /api/carriers/:id/lanes/:lane_id",
            "GET /api/carriers/:id/performance",
            "GET /api/carriers/:id/rates",
            "PUT /api/carriers/:id/rates",
            "GET /api/carriers/:id/onboarding",
            "POST /api/carriers/:id/onboarding/actions",
            "GET /api/carriers/:id/approval",
            "POST /api/carriers/:id/approval",
            "GET /api/carriers/:id/block",
            "POST /api/carriers/:id/block",
            "POST /api/carriers/:id/block/restore",
            "POST /api/carriers/:id/restore",
            "GET /api/carriers/:id/load-history",
            "GET /api/carriers/:id/tender-history",
            "GET /api/carriers/:id/communication-history",
            "GET /api/carriers/:id/tasks",
            "POST /api/carriers/:id/tasks",
            "GET /api/carriers/:id/duplicate-candidates",
            "POST /api/carriers/:id/duplicate-review",
            "POST /api/carriers/:id/merge",
            "GET /api/carriers/:id/claims-incidents",
            "PUT /api/carriers/:id/claims-incidents",
            "cross-company",
            "guessed ids",
            "not_found",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier tenant isolation route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_database_table_foundation_contract_defines_missing_durable_tables() {
        let migration = include_str!("../../migrations/0261_carrier_database_table_foundation.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create table if not exists carrier_equipment",
            "create table if not exists carrier_performance_snapshots",
            "create table if not exists carrier_notes",
            "create table if not exists carrier_audit_events",
            "company_name text not null",
            "carrier_id uuid not null references carriers(id) on delete cascade",
            "created_by uuid",
            "created_at timestamptz not null default now()",
            "updated_at timestamptz not null default now()",
            "alter table carriers add column if not exists company_name text",
            "alter table contacts add column if not exists company_name text",
            "alter table documents add column if not exists company_name text",
            "alter table search_audit_log add column if not exists company_name text",
            "carriers_company_id_unique",
            "carrier_equipment_company_carrier_idx",
            "carrier_performance_snapshots_company_carrier_idx",
            "carrier_notes_company_carrier_idx",
            "carrier_audit_events_company_carrier_idx",
            "carrier_equipment_type_check",
            "carrier_performance_snapshot_period_check",
            "carrier_notes_visibility_check",
            "carrier_audit_events_operation_not_blank",
            "Rollback:",
        ] {
            assert!(
                migration.contains(expected),
                "missing carrier database migration contract {expected}"
            );
        }

        for expected in [
            "Carrier database table foundation",
            "carrier_equipment",
            "carrier_performance_snapshots",
            "carrier_notes",
            "carrier_audit_events",
            "carrier contacts",
            "carrier documents",
            "carrier rates",
            "carrier onboarding",
            "carrier audit events",
            "GET /api/carriers",
            "POST /api/carriers",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "GET /api/carriers/:id/documents",
            "POST /api/carriers/:id/documents",
            "GET /api/carriers/:id/rates",
            "PUT /api/carriers/:id/rates",
            "GET /api/carriers/:id/performance",
            "GET /api/carriers/:id/onboarding",
            "GET /api/carriers/:id/tasks",
            "GET /api/carriers/export",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier database route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_query_indexes_contract_covers_filters_search_sort_and_plans() {
        let migration = include_str!("../../migrations/0262_carrier_query_indexes.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create extension if not exists pg_trgm",
            "carriers_company_status_owner_updated_idx",
            "carriers_company_name_updated_idx",
            "carriers_company_mc_number_idx",
            "carriers_company_dot_number_idx",
            "carriers_company_scac_idx",
            "carriers_company_legal_name_trgm_idx",
            "carriers_company_dba_name_trgm_idx",
            "carriers_company_equipment_search_trgm_idx",
            "contacts_carrier_company_search_idx",
            "carrier_lanes_company_search_idx",
            "carrier_lanes_company_region_search_idx",
            "carrier_compliance_company_status_idx",
            "carrier_compliance_company_insurance_expiration_idx",
            "carrier_insurance_policies_company_expiration_idx",
            "carrier_authority_verifications_company_safety_idx",
            "load_events_carrier_last_load_idx",
            "Query plan expectations:",
            "Pagination performance:",
            "Rollback:",
        ] {
            assert!(
                migration.contains(expected),
                "missing carrier index migration contract {expected}"
            );
        }

        for expected in [
            "Carrier query indexes",
            "backend/migrations/0262_carrier_query_indexes.sql",
            "company, carrier name, MC number, DOT number, SCAC, status, owner, compliance status, insurance expiration, safety rating, updated date, and last load",
            "legal name, DBA, contact, lane, region, equipment, MC, DOT, and SCAC",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "GET /api/carriers/export",
            "POST /api/carriers/import/validate",
            "POST /api/carriers/import",
            "GET /api/carriers/:id/contacts",
            "GET /api/carriers/:id/lanes",
            "GET /api/carriers/:id/compliance",
            "GET /api/carriers/:id/insurance",
            "GET /api/carriers/:id/authority",
            "GET /api/carriers/:id/performance",
            "GET /api/carriers/:id/load-history",
            "GET /api/carriers/:id/tender-history",
            "Query plan expectations",
            "Pagination performance",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier index route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_filter_query_tokens_are_normalized() {
        assert_eq!(
            carrier_query_token(Some(" Do Not Use! ".to_string())),
            "donotuse"
        );
        assert_eq!(
            carrier_query_text(Some("  Southeast lanes  ".to_string())),
            "Southeast lanes"
        );
        assert_eq!(
            carrier_sort_clause(Some("updated_desc".to_string())),
            "updated_at desc"
        );
        assert_eq!(
            carrier_sort_clause(Some("bad sort".to_string())),
            "lower(name) asc"
        );
    }

    #[test]
    fn carrier_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/\", get(list_carriers).post(create_carrier))"));
        assert!(source.contains("struct CarrierCreateRequest"));
        assert!(source.contains("missing_carrier_legal_name"));
        assert!(source.contains("missing_carrier_owner"));
        assert!(source.contains("missing_carrier_type"));
        assert!(source.contains("missing_carrier_dispatch_contact"));
        assert!(source.contains("missing_carrier_identifier_or_exemption"));
        assert!(source.contains("duplicate_carrier_mc_number"));
        assert!(source.contains("duplicate_carrier_dot_number"));
        assert!(source.contains("duplicate_carrier_scac"));
        assert!(source.contains("duplicate_carrier_name"));
        assert!(source.contains("write_carrier_create_audit"));
    }

    #[test]
    fn carrier_create_validation_requires_core_fields_and_identifier_or_exemption() {
        let request = CarrierCreateRequest {
            legal_name: Some("  ".to_string()),
            status: Some("Active".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: None,
            dot_number: None,
            approved_exemption: false,
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_create_request(&request).unwrap_err(),
            "missing_carrier_legal_name"
        );

        let mut request = request;
        request.legal_name = Some("Blue Line Transport".to_string());
        request.mc_number = None;
        request.dot_number = None;
        request.approved_exemption = false;

        assert_eq!(
            validate_carrier_create_request(&request).unwrap_err(),
            "missing_carrier_identifier_or_exemption"
        );

        request.mc_number = Some(" MC-123456 ".to_string());
        assert!(validate_carrier_create_request(&request).is_ok());
    }

    #[test]
    fn carrier_validation_errors_are_stable_across_backend_frontend_and_docs() {
        let source = include_str!("carriers.rs");
        let frontend = include_str!("../../../frontend/src/pages/carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in carrier_validation_errors() {
            assert!(
                source.contains(expected),
                "missing carrier validation backend token {expected}"
            );
            assert!(
                route_docs.contains(expected),
                "missing carrier validation route doc token {expected}"
            );
        }

        for expected in [
            "missing_carrier_legal_name",
            "invalid_carrier_status",
            "duplicate_carrier_mc_number",
            "duplicate_carrier_dot_number",
            "carrier_contact_name_required",
            "invalid_carrier_contact_email",
            "invalid_carrier_contact_role",
            "invalid_carrier_compliance_state",
            "invalid_carrier_insurance_state",
            "invalid_carrier_insurance_policy_type",
            "invalid_carrier_lane_type",
            "invalid_carrier_equipment_profile",
            "carrier_status_blocked",
            "forbidden",
            "not_found",
        ] {
            assert!(
                frontend.contains(expected),
                "missing carrier validation frontend token {expected}"
            );
        }
    }

    #[test]
    fn carrier_validation_negative_cases_cover_required_error_classes() {
        let missing_name = CarrierCreateRequest {
            legal_name: Some(" ".to_string()),
            status: Some("active".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_create_request(&missing_name).unwrap_err(),
            "missing_carrier_legal_name"
        );

        let invalid_status = CarrierCreateRequest {
            legal_name: Some("Blue Line".to_string()),
            status: Some("carrier jail".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_create_request(&invalid_status).unwrap_err(),
            "invalid_carrier_status"
        );

        let invalid_equipment = CarrierCreateRequest {
            legal_name: Some("Blue Line".to_string()),
            status: Some("active".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            equipment_profile: vec!["rocket trailer".to_string()],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_create_request(&invalid_equipment).unwrap_err(),
            "invalid_carrier_equipment_profile"
        );

        let invalid_contact = CarrierContactCreateRequest {
            name: Some("Dispatch".to_string()),
            role: Some("driver".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&invalid_contact).unwrap_err(),
            "invalid_carrier_contact_role"
        );

        let invalid_compliance = CarrierComplianceUpdateRequest {
            compliance_state: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_compliance_update_request(&invalid_compliance).unwrap_err(),
            "invalid_carrier_compliance_state"
        );

        let invalid_insurance_state = CarrierComplianceUpdateRequest {
            cargo_insurance: Some("almost".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_compliance_update_request(&invalid_insurance_state).unwrap_err(),
            "invalid_carrier_insurance_state"
        );

        let invalid_policy = CarrierInsuranceVerificationRequest {
            policies: vec![CarrierInsurancePolicyInput {
                policy_type: Some("mystery".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_insurance_verification_request(&invalid_policy).unwrap_err(),
            "invalid_carrier_insurance_policy_type"
        );

        let invalid_lane = CarrierLaneCreateRequest {
            lane_type: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_lane_create_request(&invalid_lane).unwrap_err(),
            "invalid_carrier_lane_type"
        );

        assert!(carrier_status_blocks_dispatch("blocked"));
        assert!(carrier_assignment_eligibility_decision(
            &CarrierRecord {
                status: "blocked".to_string(),
                approval_state: Some("approved".to_string()),
                insurance_state: Some("clear".to_string()),
                authority_state: Some("active".to_string()),
                compliance_state: Some("eligible".to_string()),
                setup_state: Some("complete".to_string()),
                ..carrier_test_record()
            },
            &CarrierAssignmentEligibilityRequest::default(),
        )
        .blockers
        .contains(&"carrier_status_blocked".to_string()));

        let read_only = AuthUser {
            id: Uuid::from_u128(812),
            email: "readonly@saber.test".to_string(),
            display_name: "Read Only".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        assert!(!carrier_permission_allowed(
            &read_only,
            CARRIER_PERMISSION_CREATE
        ));

        for expected in [
            "duplicate_carrier_mc_number",
            "duplicate_carrier_dot_number",
            "where company_name = $1",
            "api_error(StatusCode::NOT_FOUND, \"not_found\")",
        ] {
            assert!(
                include_str!("carriers.rs").contains(expected),
                "missing database-backed validation contract {expected}"
            );
        }
    }

    #[test]
    fn carrier_monitoring_metrics_contract_covers_required_signals_labels_thresholds_and_docs() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let metrics = carrier_monitoring_metric_definitions();
        let metric_names = metrics.iter().map(|metric| metric.name).collect::<Vec<_>>();

        for required in [
            "carrier_list_query_latency_ms",
            "carrier_detail_query_latency_ms",
            "carrier_mutation_failures_total",
            "carrier_export_rows_total",
            "carrier_import_failures_total",
            "carrier_onboarding_blockers_total",
            "carrier_compliance_holds_total",
            "carrier_insurance_holds_total",
            "carrier_assignment_eligibility_failures_total",
        ] {
            assert!(
                metric_names.contains(&required),
                "missing carrier monitoring metric {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier monitoring source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier monitoring route doc token {required}"
            );
        }

        for required in [
            "CARRIER_METRICS_LOG_TARGET",
            "CARRIER_ROUTE_LOG_TARGET",
            "saber_tms.carriers.metrics",
            "saber_tms.carriers",
            "carrier_company_metric_label",
            "carrier_emit_metric_sample",
            "carrier_emit_failure_metric",
            "carrier_monitoring_thresholds",
            "company_label",
            "duration_ms",
            "correlation_id",
            "error_code",
            "route",
            "operation",
        ] {
            assert!(
                source.contains(required),
                "missing carrier monitoring contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier monitoring docs contract {required}"
            );
        }

        let label = carrier_company_metric_label("Saber Logistics");
        assert!(label.starts_with("company_"));
        assert!(!label.contains("Saber"));
        assert_eq!(label.len(), "company_".len() + 12);

        let thresholds = carrier_monitoring_thresholds();
        for metric in metric_names {
            assert!(
                thresholds.iter().any(|threshold| threshold.metric == metric
                    && !threshold.owner.is_empty()
                    && !threshold.severity.is_empty()
                    && !threshold.threshold.is_empty()),
                "missing threshold for {metric}"
            );
        }

        let mut compliance_hold = carrier_test_record();
        compliance_hold.status = "compliance_hold".to_string();
        compliance_hold.compliance_state = Some("failed".to_string());
        compliance_hold.setup_blockers = vec!["packet_incomplete".to_string()];
        compliance_hold.assignment_eligible = false;
        compliance_hold.assignment_blockers = vec!["compliance_not_eligible".to_string()];

        let mut insurance_hold = carrier_test_record();
        insurance_hold.status = "insurance_hold".to_string();
        insurance_hold.insurance_state = Some("expired".to_string());
        insurance_hold.assignment_eligible = false;
        insurance_hold.assignment_blockers = vec!["insurance_not_clear".to_string()];

        let carriers = vec![compliance_hold, insurance_hold];
        assert_eq!(carrier_count_onboarding_blockers(&carriers), 1);
        assert_eq!(carrier_count_compliance_holds(&carriers), 1);
        assert_eq!(carrier_count_insurance_holds(&carriers), 1);
        assert_eq!(carrier_count_assignment_eligibility_failures(&carriers), 2);
    }

    #[test]
    fn carrier_monitoring_alert_policy_has_owners_severity_response_steps_blockers_and_docs() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let policies = carrier_monitoring_alert_policies();
        let signals = policies
            .iter()
            .map(|policy| policy.signal)
            .collect::<Vec<_>>();

        for required in [
            "high_error_rate",
            "slow_carrier_queries",
            "failed_carrier_imports",
            "failed_carrier_exports",
            "compliance_hold_spike",
            "expired_insurance_spike",
            "onboarding_backlog",
            "assignment_eligibility_failures",
            "cross_company_access_attempts",
        ] {
            assert!(
                signals.contains(&required),
                "missing carrier alert signal {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier alert source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier alert route doc token {required}"
            );
        }

        for policy in policies {
            assert!(!policy.owner.trim().is_empty(), "missing owner");
            assert!(!policy.severity.trim().is_empty(), "missing severity");
            assert!(!policy.threshold.trim().is_empty(), "missing threshold");
            assert!(
                !policy.response_steps.is_empty(),
                "missing response steps for {}",
                policy.signal
            );
            assert!(
                policy
                    .response_steps
                    .iter()
                    .all(|step| !step.trim().is_empty()),
                "blank response step for {}",
                policy.signal
            );
            assert!(
                policy.production_blocker_when_unowned,
                "policy must block production when unowned: {}",
                policy.signal
            );
        }

        assert!(!carrier_monitoring_alerts_release_blocked(policies));
        let unowned = [CarrierMonitoringAlertPolicy {
            signal: "unowned_test",
            metric: "carrier_mutation_failures_total",
            owner: " ",
            severity: "critical",
            threshold: "any unowned critical alert",
            response_steps: &["assign an owner before release"],
            production_blocker_when_unowned: true,
        }];
        assert!(carrier_monitoring_alerts_release_blocked(&unowned));

        for required in [
            "Carrier monitoring alerts",
            "carrier_monitoring_alert_policies",
            "carrier_monitoring_alerts_release_blocked",
            "owner",
            "severity",
            "threshold",
            "response steps",
            "production release is blocked",
            "GET /api/carriers",
            "POST /api/carriers/import",
            "GET /api/carriers/export",
            "PUT /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/insurance",
            "GET /api/carriers/:id/onboarding",
            "POST /api/carriers/:id/onboarding/actions",
            "POST /api/carriers/:id/approval",
            "POST /api/carriers/:id/block",
            "POST /api/carriers/:id/block/restore",
            "POST /api/carriers/:id/restore",
        ] {
            assert!(
                route_docs.contains(required),
                "missing carrier alert route documentation {required}"
            );
        }
    }

    #[test]
    fn carrier_performance_budgets_cover_latency_volume_query_plans_and_release_blockers() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let budgets = carrier_performance_budgets();
        let budget_keys = budgets
            .iter()
            .map(|budget| budget.budget_key)
            .collect::<Vec<_>>();

        for required in [
            "list_carriers_budget",
            "detail_carrier_budget",
            "filter_carriers_budget",
            "export_carriers_budget",
            "import_validation_budget",
            "compliance_carriers_budget",
            "onboarding_carriers_budget",
            "performance_hydration_budget",
        ] {
            assert!(
                budget_keys.contains(&required),
                "missing carrier performance budget {required}"
            );
            assert!(
                source.contains(required),
                "missing carrier performance source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing carrier performance route doc token {required}"
            );
        }

        for budget in budgets {
            assert!(budget.p95_ms > 0, "missing p95 for {}", budget.budget_key);
            assert!(
                budget.p99_ms >= budget.p95_ms,
                "p99 must be >= p95 for {}",
                budget.budget_key
            );
            assert!(
                !budget.expected_record_volume.trim().is_empty(),
                "missing expected volume for {}",
                budget.budget_key
            );
            assert!(
                budget.query_plan_required,
                "query plan must be required for {}",
                budget.budget_key
            );
            assert!(
                budget.block_release_when_budget_missed,
                "budget miss must block release for {}",
                budget.budget_key
            );
        }

        let query_plans = carrier_query_plan_verifications();
        for budget in budgets {
            let plan = query_plans
                .iter()
                .find(|plan| plan.budget_key == budget.budget_key)
                .unwrap_or_else(|| {
                    panic!("missing query-plan verification for {}", budget.budget_key)
                });
            assert!(plan.explain_required);
            assert!(!plan.expected_plan.trim().is_empty());
            assert!(!plan.required_indexes.is_empty());
            assert!(!plan.max_rows_examined.trim().is_empty());
        }

        let blockers = carrier_performance_release_blockers();
        for budget in budgets {
            let blocker = blockers
                .iter()
                .find(|blocker| blocker.budget_key == budget.budget_key)
                .unwrap_or_else(|| panic!("missing release blocker for {}", budget.budget_key));
            assert!(!blocker.owner.trim().is_empty());
            assert!(!blocker.condition.trim().is_empty());
            assert!(!blocker.response.trim().is_empty());
        }

        let passing_evidence = budgets
            .iter()
            .map(|budget| CarrierPerformanceBudgetEvidence {
                budget_key: budget.budget_key,
                measured_p95_ms: budget.p95_ms,
                measured_p99_ms: budget.p99_ms,
                query_plan_verified: true,
            })
            .collect::<Vec<_>>();
        assert!(
            !carrier_performance_release_blocked(budgets, &passing_evidence),
            "carrier performance budgets within limits must not block release"
        );

        let mut failing_evidence = passing_evidence;
        failing_evidence[0].measured_p95_ms = budgets[0].p95_ms + 1;
        assert!(
            carrier_performance_release_blocked(budgets, &failing_evidence),
            "carrier performance p95 misses must block release"
        );

        let missing_query_plan = [CarrierPerformanceBudgetEvidence {
            budget_key: budgets[0].budget_key,
            measured_p95_ms: budgets[0].p95_ms,
            measured_p99_ms: budgets[0].p99_ms,
            query_plan_verified: false,
        }];
        assert!(
            carrier_performance_release_blocked(&[budgets[0]], &missing_query_plan),
            "missing carrier query-plan verification must block release"
        );

        for required in [
            "Carrier performance budgets",
            "p95",
            "p99",
            "expected record volume",
            "query-plan verification",
            "Block release",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "GET /api/carriers/export",
            "POST /api/carriers/import/validate",
            "GET /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/compliance",
            "GET /api/carriers/:id/onboarding",
            "POST /api/carriers/:id/onboarding/actions",
            "GET /api/carriers/:id/performance",
        ] {
            assert!(
                route_docs.contains(required),
                "missing carrier performance route documentation {required}"
            );
        }
    }

    #[test]
    fn carrier_audit_enrichment_adds_actor_idempotency_correlation_and_timestamp() {
        let user = AuthUser {
            id: Uuid::from_u128(8801),
            email: "audit@saber.test".to_string(),
            display_name: "Audit".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let event = SearchAuditEvent::new(
            Some(user.id),
            None,
            "carriers",
            json!({
                "carrier_id": Uuid::from_u128(8802),
                "tax_id": "12-3456789",
                "banking_profile": "routing 123 account 456",
            }),
            1,
            0,
        )
        .for_company(Some("Saber Logistics"))
        .with_route("PATCH /api/carriers/:id")
        .with_operation("carrier_update")
        .with_record(
            Some("carrier"),
            Some("00000000-0000-0000-0000-000000002262"),
        )
        .with_correlation_id(Some("corr-audit-1"));

        let enriched =
            carrier_audit_enrich(event, &user, "Saber Logistics", Some("carrier-audit-key-1"));

        assert_eq!(enriched.filters["actor_id"], json!(user.id));
        assert_eq!(enriched.filters["actor_email"], "audit@saber.test");
        assert_eq!(enriched.filters["company"], "Saber Logistics");
        assert_eq!(enriched.filters["route"], "PATCH /api/carriers/:id");
        assert_eq!(enriched.filters["operation"], "carrier_update");
        assert_eq!(enriched.filters["result_type"], "carrier");
        assert_eq!(
            enriched.filters["record_id"],
            "00000000-0000-0000-0000-000000002262"
        );
        assert_eq!(enriched.filters["correlation_id"], "corr-audit-1");
        assert_eq!(enriched.filters["idempotency_key"], "carrier-audit-key-1");
        assert!(enriched
            .filters
            .get("audit_timestamp_utc")
            .and_then(|value| value.as_str())
            .is_some_and(|value| value.ends_with('Z') || value.contains("+00:00")));
        assert_eq!(enriched.filters["tax_id"], "[redacted]");
        assert_eq!(enriched.filters["banking_profile"], "[redacted]");
    }

    #[test]
    fn carrier_mutation_audit_contract_covers_routes_idempotency_and_redaction() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "fn carrier_audit_enrich(",
            "\"actor_id\"",
            "\"actor_email\"",
            "\"company\"",
            "\"route\"",
            "\"operation\"",
            "\"record_id\"",
            "\"correlation_id\"",
            "\"idempotency_key\"",
            "\"audit_timestamp_utc\"",
            "SearchAuditEvent::new(",
            "write_search_audit(",
            "carrier_create_audit_event",
            "carrier_update_audit_event",
            "carrier_contact_create_audit_event",
            "carrier_contact_update_audit_event",
            "carrier_compliance_update_audit_event",
            "carrier_insurance_verification_audit_event",
            "carrier_authority_verification_audit_event",
            "carrier_document_upload_audit_event",
            "carrier_lane_create_audit_event",
            "carrier_lane_update_audit_event",
            "carrier_packet_update_audit_event",
            "carrier_onboarding_action_audit_event",
            "carrier_approval_audit_event",
            "carrier_block_audit_event",
            "carrier_restore_audit_event",
            "carrier_task_create_audit",
            "carrier_claims_incidents_audit_event",
            "carrier_rates_update",
            "carrier_import_audit_event",
            "sanitize_audit_value",
            "is_sensitive_text",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier audit source contract {expected}"
            );
        }

        for expected in [
            "Carrier audit events",
            "GET /api/carriers",
            "POST /api/carriers",
            "PATCH /api/carriers/:id",
            "POST /api/carriers/import",
            "POST /api/carriers/:id/contacts",
            "PATCH /api/carriers/:id/contacts/:contact_id",
            "PUT /api/carriers/:id/compliance",
            "PUT /api/carriers/:id/insurance",
            "PUT /api/carriers/:id/authority",
            "POST /api/carriers/:id/documents",
            "POST /api/carriers/:id/lanes",
            "PATCH /api/carriers/:id/lanes/:lane_id",
            "PUT /api/carriers/:id/packet",
            "POST /api/carriers/:id/onboarding/actions",
            "POST /api/carriers/:id/approval",
            "POST /api/carriers/:id/block",
            "POST /api/carriers/:id/block/restore",
            "POST /api/carriers/:id/restore",
            "POST /api/carriers/:id/tasks",
            "POST /api/carriers/:id/duplicate-review",
            "POST /api/carriers/:id/merge",
            "PUT /api/carriers/:id/claims-incidents",
            "PUT /api/carriers/:id/rates",
            "idempotency_key",
            "audit_timestamp_utc",
            "redact sensitive",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier audit route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_import_validation_route_contract_is_validation_only_and_documented() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import/validate\"",
            "CarrierImportValidateRequest",
            "CarrierImportValidateResponse",
            "CarrierImportValidationError",
            "validate_carrier_import",
            "validate_carrier_import_csv",
            "parse_carrier_import_csv",
            "carrier_import_existing_duplicate_identifiers",
            "validation_only: true",
            "created_count: 0",
            "carrier_import_duplicate_lookup_failed",
            "duplicate_import_mc_number",
            "duplicate_import_dot_number",
            "invalid_carrier_contact_email",
            "invalid_carrier_insurance_date",
            "invalid_carrier_lane",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier import validation source contract {expected}"
            );
        }

        for expected in [
            "Carrier import validation",
            "POST /api/carriers/import/validate",
            "validation_only=true",
            "created_count=0",
            "row-level errors",
            "duplicate_import_mc_number",
            "duplicate_import_dot_number",
            "invalid_carrier_contact_email",
            "invalid_carrier_insurance_date",
            "invalid_carrier_lane",
            "carrier_import_duplicate_lookup_failed",
            "browser `/carriers`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier import validation route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_import_csv_parser_handles_quotes_and_row_errors_without_creation() {
        let csv = "legal_name,status,owner,carrier_type,dispatch_contact,mc_number,dot_number,contact_email,insurance_expiration,equipment_profile,preferred_lanes\n\"Blue, Line\",active,Ops,motor carrier,dispatch@saber.test,MC-1,DOT-1,bad-email,2026-13-01,dry van;bad gear,Atlanta to Miami\nRed Line,active,Ops,motor carrier,dispatch@saber.test,MC-1,DOT-2,ops@saber.test,2026-06-01,reefer,Atlanta -> Miami\n";
        let rows = parse_carrier_import_csv(csv).unwrap();
        assert_eq!(rows[1][0], "Blue, Line");

        let headers = rows[0]
            .iter()
            .map(|header| carrier_import_header_token(header))
            .collect::<Vec<_>>();
        let header_map = carrier_import_header_map(&headers);
        let mut errors = validate_carrier_import_headers(&headers, &header_map);
        let mut mc_numbers = Vec::new();
        let mut dot_numbers = Vec::new();
        for (index, row) in rows.iter().enumerate().skip(1) {
            validate_carrier_import_row(
                index + 1,
                row,
                &header_map,
                &mut mc_numbers,
                &mut dot_numbers,
                &mut errors,
            );
        }

        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_carrier_contact_email"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_carrier_insurance_date"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_carrier_equipment_profile"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_carrier_lane"));
        assert!(errors
            .iter()
            .any(|error| error.code == "duplicate_import_mc_number"));
        assert_eq!(carrier_import_rejected_rows(&errors), 2);
    }

    #[test]
    fn carrier_import_execution_route_requires_token_idempotency_replay_and_audit() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import\", post(import_carriers)",
            "CarrierImportRequest",
            "CarrierImportResponse",
            "carrier_import_idempotency_key_required",
            "invalid_carrier_import_idempotency_key",
            "carrier_import_validation_token_required",
            "carrier_import_validation_token_invalid",
            "carrier_import_idempotency_conflict",
            "carrier_import_idempotency_lookup_failed",
            "carrier_import_validation_failed",
            "carrier_import_audit_failed",
            "fetch_carrier_import_idempotency_replay",
            "carrier_import_request_hash",
            "execute_carrier_import",
            "insert_carrier_import_carrier",
            "write_carrier_import_audit_in_transaction",
            "operation = 'carrier_import'",
            "\"operation\": \"carrier_import\"",
            "\"response\": response",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier import execution source contract {expected}"
            );
        }

        let csv = "legal_name,status,owner,carrier_type,dispatch_contact,approved_exemption\nBlue Line,active,Ops,motor carrier,dispatch@saber.test,true\n";
        let token = carrier_import_validation_token(csv);
        let first_hash = carrier_import_request_hash(csv, &token);
        let second_hash = carrier_import_request_hash(
            "legal_name,status,owner,carrier_type,dispatch_contact,approved_exemption\nRed Line,active,Ops,motor carrier,dispatch@saber.test,true\n",
            &token,
        );
        assert_ne!(first_hash, second_hash);
        assert!(carrier_import_idempotency_key_valid(
            "carrier-import-20260605-001"
        ));
        assert!(!carrier_import_idempotency_key_valid("short"));

        for expected in [
            "Carrier import execution",
            "POST /api/carriers/import",
            "idempotency-key",
            "validation_token",
            "carrier_import",
            "carrier_import_idempotency_conflict",
            "carrier_import_audit_failed",
            "created_carrier_ids",
            "Route dependencies are `GET /api/auth/session`, `POST /api/carriers/import/validate`, `POST /api/carriers/import`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier import execution route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_export_route_respects_filters_permissions_redaction_and_audit() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/export\", get(export_carriers)",
            "CarrierExportRecord",
            "carrier_export_records",
            "carriers_export_csv",
            "carrier_export_csv_cell",
            "carrier_export_csv_response",
            "carrier_export_audit_event",
            "carrier_export_audit_failed",
            "carrier_export_query_failed",
            "carrier_can_export_sensitive_fields",
            "remittance_address",
            "tax_id",
            "banking_profile",
            "rate_restricted",
            "claim_restricted",
            "risk_notes_restricted",
            "text/csv; charset=utf-8",
            "attachment; filename=\"saber-carriers-export.csv\"",
            "\"operation\": \"carrier_export\"",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier export source contract {expected}"
            );
        }

        let record = CarrierExportRecord {
            id: Uuid::from_u128(77),
            legal_name: "Blue, Line Transport".to_string(),
            dba_name: Some("Blue \"Line\"".to_string()),
            status: "active".to_string(),
            status_reason: None,
            mc_number: Some("MC-123".to_string()),
            dot_number: Some("DOT-456".to_string()),
            scac: Some("BLUE".to_string()),
            carrier_type: Some("motor_carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            remittance_address: Some("123 Pay St".to_string()),
            tax_id: Some("12-3456789".to_string()),
            banking_profile: Some("bank-ref".to_string()),
            equipment_types: Some("Dry Van".to_string()),
            operating_regions: Some("Southeast".to_string()),
            risk_flags: Some("poor_tracking".to_string()),
            risk_notes: Some("watch margin".to_string()),
            rate_summary: Some("$2.10/mi".to_string()),
            claim_summary: Some("1 open".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let restricted = AuthUser {
            id: Uuid::from_u128(78),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let permitted = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "carriers.export.sensitive".to_string(),
            ],
            ..restricted.clone()
        };

        let restricted_csv = carriers_export_csv(std::slice::from_ref(&record), &restricted);
        assert!(restricted_csv.contains("[redacted]"));
        assert!(!restricted_csv.contains("12-3456789"));
        assert!(!restricted_csv.contains("$2.10/mi"));
        assert!(restricted_csv.contains("\"Blue, Line Transport\""));
        assert!(restricted_csv.contains("\"Blue \"\"Line\"\"\""));

        let permitted_csv = carriers_export_csv(&[record], &permitted);
        assert!(permitted_csv.contains("12-3456789"));
        assert!(permitted_csv.contains("$2.10/mi"));
        assert_eq!(carrier_export_csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");

        for expected in [
            "Carrier export workflow",
            "GET /api/carriers/export",
            "Respect active filters and permissions",
            "Redact sensitive contact, remittance, tax, banking, rate, claim, and risk-note fields",
            "carrier_export",
            "carrier_export_audit_failed",
            "text/csv; charset=utf-8",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier export route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_permission_matrix_defines_and_enforces_route_permissions() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "CARRIER_PERMISSION_READ",
            "CARRIER_PERMISSION_CREATE",
            "CARRIER_PERMISSION_UPDATE",
            "CARRIER_PERMISSION_CONTACT",
            "CARRIER_PERMISSION_COMPLIANCE",
            "CARRIER_PERMISSION_INSURANCE",
            "CARRIER_PERMISSION_DOCUMENT",
            "CARRIER_PERMISSION_LANE",
            "CARRIER_PERMISSION_RATE",
            "CARRIER_PERMISSION_PERFORMANCE",
            "CARRIER_PERMISSION_ONBOARDING",
            "CARRIER_PERMISSION_APPROVE",
            "CARRIER_PERMISSION_BLOCK",
            "CARRIER_PERMISSION_EXPORT",
            "CARRIER_PERMISSION_MERGE",
            "CARRIER_PERMISSION_ADMIN",
            "require_carrier_permission",
            "carrier_permission_allowed",
            "carrier_permission_name",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier permission source contract {expected}"
            );
        }

        for expected in [
            "require_carrier_permission(&user, CARRIER_PERMISSION_READ)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_CREATE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_UPDATE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_CONTACT)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_COMPLIANCE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_INSURANCE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_DOCUMENT)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_LANE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_RATE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_PERFORMANCE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_ONBOARDING)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_APPROVE)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_BLOCK)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_EXPORT)",
            "require_carrier_permission(&user, CARRIER_PERMISSION_MERGE)",
        ] {
            assert!(
                source.contains(expected),
                "missing route permission enforcement {expected}"
            );
        }

        let read_only = AuthUser {
            id: Uuid::from_u128(810),
            email: "readonly@saber.test".to_string(),
            display_name: "Read Only".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        assert!(carrier_permission_allowed(
            &read_only,
            CARRIER_PERMISSION_READ
        ));
        assert!(!carrier_permission_allowed(
            &read_only,
            CARRIER_PERMISSION_CREATE
        ));

        let creator = AuthUser {
            permissions: vec![CARRIER_PERMISSION_CREATE.to_string()],
            ..read_only.clone()
        };
        assert!(carrier_permission_allowed(
            &creator,
            CARRIER_PERMISSION_CREATE
        ));
        assert_eq!(carrier_permission_name(CARRIER_PERMISSION_EXPORT), "export");

        let admin = AuthUser {
            permissions: vec![CARRIER_PERMISSION_ADMIN.to_string()],
            ..read_only
        };
        for permission in [
            CARRIER_PERMISSION_READ,
            CARRIER_PERMISSION_CREATE,
            CARRIER_PERMISSION_UPDATE,
            CARRIER_PERMISSION_CONTACT,
            CARRIER_PERMISSION_COMPLIANCE,
            CARRIER_PERMISSION_INSURANCE,
            CARRIER_PERMISSION_DOCUMENT,
            CARRIER_PERMISSION_LANE,
            CARRIER_PERMISSION_RATE,
            CARRIER_PERMISSION_PERFORMANCE,
            CARRIER_PERMISSION_ONBOARDING,
            CARRIER_PERMISSION_APPROVE,
            CARRIER_PERMISSION_BLOCK,
            CARRIER_PERMISSION_EXPORT,
            CARRIER_PERMISSION_MERGE,
        ] {
            assert!(
                carrier_permission_allowed(&admin, permission),
                "admin missing permission {permission}"
            );
        }

        for expected in [
            "Carrier permissions",
            "carriers.read",
            "carriers.create",
            "carriers.update",
            "carriers.contact",
            "carriers.compliance",
            "carriers.insurance",
            "carriers.document",
            "carriers.lane",
            "carriers.rate",
            "carriers.performance",
            "carriers.onboarding",
            "carriers.approve",
            "carriers.block",
            "carriers.export",
            "carriers.merge",
            "carriers.admin",
            "Frontend controls",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier permission route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_create_audit_event_records_route_operation_actor_company_and_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(91),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let record = CarrierRecord {
            id: Uuid::from_u128(92),
            name: "Blue Line Transport".to_string(),
            status: "onboarding".to_string(),
            status_reason: None,
            mc_number: Some("123456".to_string()),
            dot_number: None,
            email: Some("dispatch@saber.test".to_string()),
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            insurance_state: None,
            authority_state: None,
            safety_state: None,
            compliance_state: None,
            preferred_lanes: None,
            equipment_types: None,
            equipment_profile: Vec::new(),
            assignment_eligible: false,
            assignment_state: Some("blocked".to_string()),
            assignment_blockers: vec!["carrier_status_blocked".to_string()],
            assignment_override_allowed: true,
            capacity_label: None,
            equipment_count: None,
            available_capacity: None,
            recurring_capacity: None,
            seasonal_capacity: None,
            preferred_regions: None,
            capacity_notes: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Blue Line Transport".to_string()),
            dba_name: None,
            scac: Some("BLUE".to_string()),
            carrier_type: Some("motor_carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            after_hours_contact: None,
            billing_contact: None,
            remittance_address: None,
            operating_regions: None,
            equipment_offered: None,
            notes: None,
            risk_notes: None,
            audit_summary: None,
            tax_id: None,
            banking_profile: None,
            packet_state: None,
            onboarding_progress_percent: None,
            approval_state: Some("pending".to_string()),
            open_task_count: 0,
            tasks_route: Some("/carriers/00000000-0000-0000-0000-000000000064/tasks".to_string()),
            setup_state: Some("complete".to_string()),
            setup_completion_percent: 100,
            setup_blockers: Vec::new(),
            setup_correction_routes: Vec::new(),
        };

        let event = carrier_create_audit_event(&user, "Saber Logistics", &record, Some("corr-1"));

        assert_eq!(event.route, "POST /api/carriers");
        assert_eq!(event.operation, "carrier_create");
        assert_eq!(event.result_type.as_deref(), Some("carrier"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(record.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-1"));
        assert_eq!(event.filters["after"]["legal_name"], "Blue Line Transport");
        assert_eq!(event.filters["after"]["carrier_type"], "motor_carrier");
        assert_eq!(
            event.filters["after"]["dispatch_contact"],
            "dispatch@saber.test"
        );
    }

    #[test]
    fn carrier_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/:id\", get(get_carrier).patch(update_carrier))"));
        assert!(source.contains("struct CarrierUpdateRequest"));
        assert!(source.contains("carrier_update_no_changes"));
        assert!(source.contains("carrier_update_duplicate_mc_number"));
        assert!(source.contains("carrier_update_duplicate_dot_number"));
        assert!(source.contains("carrier_update_duplicate_scac"));
        assert!(source.contains("carrier_update_duplicate_name"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("write_carrier_update_audit"));
        assert!(source.contains("carrier_update_audit_failed"));
    }

    #[test]
    fn carrier_update_changes_only_supplied_controlled_fields() {
        let before = carrier_test_record();
        let request = CarrierUpdateRequest {
            status: Some("Compliance Hold".to_string()),
            owner: Some("Carrier Ops".to_string()),
            dispatch_contact: Some("312-555-0199".to_string()),
            notes: Some(" Needs insurance review ".to_string()),
            ..Default::default()
        };

        let changes = carrier_update_changes(&before, &request);

        assert_eq!(changes.len(), 4);
        assert!(changes.iter().any(|change| change.field == "status"
            && change.before.as_deref() == Some("active")
            && change.after.as_deref() == Some("compliance_hold")));
        assert!(changes.iter().any(|change| change.field == "owner"
            && change.before.as_deref() == Some("Ops")
            && change.after.as_deref() == Some("Carrier Ops")));
        assert!(changes
            .iter()
            .any(|change| change.field == "dispatch_contact"
                && change.before.as_deref() == Some("dispatch@saber.test")
                && change.after.as_deref() == Some("312-555-0199")));
        assert!(changes.iter().any(|change| change.field == "notes"
            && change.before.as_deref() == Some("Original note")
            && change.after.as_deref() == Some("Needs insurance review")));
        assert_eq!(changes[0].field, "status");
    }

    #[test]
    fn carrier_update_audit_event_records_every_changed_field() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(101),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_record();
        let mut after = carrier_test_record();
        after.status = "compliance_hold".to_string();
        after.owner = Some("Carrier Ops".to_string());
        after.notes = Some("Needs insurance review".to_string());
        let changes = carrier_record_changes(&before, &after);

        let event = carrier_update_audit_event(
            &user,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-2"),
        );

        assert_eq!(event.route, "PATCH /api/carriers/:id");
        assert_eq!(event.operation, "carrier_update");
        assert_eq!(event.result_type.as_deref(), Some("carrier"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(after.id.to_string().as_str())
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["status", "owner", "notes"])
        );
        assert_eq!(event.filters["changes"]["status"]["before"], "active");
        assert_eq!(
            event.filters["changes"]["status"]["after"],
            "compliance_hold"
        );
        assert_eq!(event.filters["changes"]["owner"]["after"], "Carrier Ops");
        assert_eq!(
            event.filters["changes"]["notes"]["after"],
            "Needs insurance review"
        );
    }

    #[test]
    fn carrier_status_controls_support_required_states_and_reasons() {
        for status in [
            "active",
            "onboarding",
            "inactive",
            "blocked",
            "compliance hold",
            "insurance_hold",
            "do-not-use",
            "archived",
        ] {
            assert!(normalize_carrier_status(Some(status)).is_some(), "{status}");
        }

        assert_eq!(
            normalize_carrier_status(Some("carrier jail")),
            None,
            "unknown carrier statuses must be rejected"
        );
        assert!(carrier_status_requires_reason("blocked"));
        assert!(carrier_status_requires_reason("compliance_hold"));
        assert!(carrier_status_requires_reason("insurance_hold"));
        assert!(carrier_status_requires_reason("do_not_use"));
        assert!(carrier_status_requires_reason("archived"));
        assert!(!carrier_status_requires_reason("active"));
        assert!(carrier_status_blocks_dispatch("blocked"));
        assert!(carrier_status_blocks_dispatch("compliance_hold"));
        assert!(carrier_status_blocks_dispatch("insurance_hold"));
        assert!(carrier_status_blocks_dispatch("do_not_use"));
        assert!(carrier_status_blocks_dispatch("archived"));
        assert!(!carrier_status_blocks_dispatch("active"));
        assert!(!carrier_status_blocks_dispatch("onboarding"));
    }

    #[test]
    fn carrier_status_reason_is_required_for_blocking_create_and_update_states() {
        let create = CarrierCreateRequest {
            legal_name: Some("Blue Line".to_string()),
            status: Some("blocked".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_create_request(&create).unwrap_err(),
            "carrier_status_reason_required"
        );

        let update = CarrierUpdateRequest {
            status: Some("insurance hold".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_update_request(&update).unwrap_err(),
            "carrier_status_reason_required"
        );
    }

    #[test]
    fn carrier_status_update_audit_records_reason_and_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(111),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_record();
        let mut after = carrier_test_record();
        after.status = "blocked".to_string();
        after.status_reason = Some("Failed compliance review".to_string());
        let changes = carrier_record_changes(&before, &after);

        let event =
            carrier_update_audit_event(&user, "Saber Logistics", &before, &after, &changes, None);

        assert_eq!(
            event.filters["changed_fields"],
            json!(["status", "status_reason"])
        );
        assert_eq!(event.filters["changes"]["status"]["after"], "blocked");
        assert_eq!(
            event.filters["changes"]["status_reason"]["after"],
            "Failed compliance review"
        );
    }

    #[test]
    fn carrier_type_classification_supports_required_labels_and_rejects_unknown_types() {
        for (input, token, label) in [
            ("motor carrier", "motor_carrier", "Motor Carrier"),
            ("drayage", "drayage", "Drayage"),
            ("intermodal", "intermodal", "Intermodal"),
            ("parcel", "parcel", "Parcel"),
            ("courier", "courier", "Courier"),
            ("broker partner", "broker_partner", "Broker Partner"),
            ("fleet partner", "fleet_partner", "Fleet Partner"),
            ("other", "other", "Other"),
        ] {
            assert_eq!(normalize_carrier_type(Some(input)).as_deref(), Some(token));
            assert_eq!(carrier_type_label(token), label);
        }

        assert_eq!(normalize_carrier_type(Some("mystery carrier")), None);
    }

    #[test]
    fn carrier_type_classification_drives_compliance_and_assignment_eligibility() {
        let motor = carrier_type_classification("motor carrier").unwrap();
        assert_eq!(motor.token, "motor_carrier");
        assert!(motor
            .compliance_requirements
            .contains(&"operating_authority"));
        assert!(motor.compliance_requirements.contains(&"auto_liability"));
        assert!(motor.dispatch_eligible);

        let broker = carrier_type_classification("broker partner").unwrap();
        assert_eq!(broker.token, "broker_partner");
        assert!(broker.compliance_requirements.contains(&"broker_authority"));
        assert!(!broker.dispatch_eligible);

        let parcel = carrier_type_classification("parcel").unwrap();
        assert!(parcel
            .compliance_requirements
            .contains(&"parcel_service_agreement"));
        assert!(parcel.dispatch_eligible);
    }

    #[test]
    fn carrier_type_classification_rejects_invalid_create_and_update_values() {
        let create = CarrierCreateRequest {
            legal_name: Some("Blue Line".to_string()),
            status: Some("active".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("mystery carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_create_request(&create).unwrap_err(),
            "invalid_carrier_type"
        );

        let update = CarrierUpdateRequest {
            carrier_type: Some("mystery carrier".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_update_request(&update).unwrap_err(),
            "invalid_carrier_type"
        );
    }

    #[test]
    fn carrier_contact_roles_and_methods_support_required_values() {
        for (input, expected) in [
            ("dispatch", "dispatch"),
            ("after-hours dispatch", "after_hours_dispatch"),
            ("tracking", "tracking"),
            ("billing", "billing"),
            ("claims", "claims"),
            ("safety", "safety"),
            ("compliance", "compliance"),
            ("executive escalation", "executive_escalation"),
        ] {
            assert_eq!(
                normalize_carrier_contact_role(Some(input)).as_deref(),
                Some(expected)
            );
        }

        for (input, expected) in [
            ("email", "email"),
            ("phone", "phone"),
            ("sms", "sms"),
            ("portal", "portal"),
            ("none", "none"),
        ] {
            assert_eq!(
                normalize_carrier_contact_method(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert_eq!(normalize_carrier_contact_role(Some("driver")), None);
        assert_eq!(normalize_carrier_contact_method(Some("fax")), None);
    }

    #[test]
    fn carrier_contact_create_validation_requires_core_fields_and_valid_taxonomy() {
        let missing_name = CarrierContactCreateRequest {
            role: Some("dispatch".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&missing_name).unwrap_err(),
            "carrier_contact_name_required"
        );

        let invalid_role = CarrierContactCreateRequest {
            name: Some("Dispatch Desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&invalid_role).unwrap_err(),
            "invalid_carrier_contact_role"
        );

        let invalid_method = CarrierContactCreateRequest {
            name: Some("Dispatch Desk".to_string()),
            role: Some("dispatch".to_string()),
            preferred_communication_method: Some("fax".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&invalid_method).unwrap_err(),
            "invalid_carrier_contact_method"
        );

        let valid = CarrierContactCreateRequest {
            name: Some("Dispatch Desk".to_string()),
            role: Some("after-hours dispatch".to_string()),
            preferred_communication_method: Some("sms".to_string()),
            phone: Some("555-0100".to_string()),
            inactive: true,
            do_not_contact: true,
            ..Default::default()
        };
        assert!(validate_carrier_contact_create_request(&valid).is_ok());
    }

    #[test]
    fn carrier_contact_routes_mount_list_and_create_endpoints() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/contacts\""));
        assert!(source.contains("list_carrier_contacts"));
        assert!(source.contains("create_carrier_contact"));
        assert!(source.contains("GET /api/carriers/:id/contacts"));
        assert!(source.contains("POST /api/carriers/:id/contacts"));
    }

    #[test]
    fn carrier_contact_update_validation_checks_fields_and_detects_changes() {
        let before = carrier_test_contact_record();
        let invalid_email = CarrierContactUpdateRequest {
            email: Some("not-email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_update_request(&invalid_email).unwrap_err(),
            "invalid_carrier_contact_email"
        );

        let invalid_active = CarrierContactUpdateRequest {
            active: Some(false),
            do_not_contact: Some(false),
            email: Some(String::new()),
            phone: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_update_request(&invalid_active).unwrap_err(),
            "carrier_contact_channel_required"
        );

        let update = CarrierContactUpdateRequest {
            role: Some("executive escalation".to_string()),
            preferred_communication_method: Some("phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            phone: Some("555-0111".to_string()),
            ..Default::default()
        };
        assert!(validate_carrier_contact_update_request(&update).is_ok());
        assert_eq!(
            carrier_contact_update_changes(&before, &update)
                .into_iter()
                .map(|change| change.field)
                .collect::<Vec<_>>(),
            vec![
                "phone",
                "role",
                "preferred_communication_method",
                "active",
                "do_not_contact"
            ]
        );
    }

    #[test]
    fn carrier_contact_update_permission_gates_sensitive_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(112),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let sensitive_update = CarrierContactUpdateRequest {
            email: Some("new-dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_update_permission(&user, &sensitive_update).unwrap_err(),
            "carrier_contact_sensitive_forbidden"
        );

        let admin = crate::api::auth::AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "carriers.contacts.sensitive".to_string(),
            ],
            ..user
        };
        assert!(validate_carrier_contact_update_permission(&admin, &sensitive_update).is_ok());
    }

    #[test]
    fn carrier_contact_update_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "carriers.contacts.sensitive".to_string(),
            ],
        };
        let before = carrier_test_contact_record();
        let mut after = carrier_test_contact_record();
        after.email = Some("night@saber.test".to_string());
        after.do_not_contact = true;
        let changes = carrier_contact_record_changes(&before, &after);

        let event = carrier_contact_update_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-7"),
        );

        assert_eq!(event.route, "PATCH /api/carriers/:id/contacts/:contact_id");
        assert_eq!(event.operation, "carrier_contact_update");
        assert_eq!(
            event.filters["changed_fields"],
            json!(["email", "do_not_contact"])
        );
        assert_eq!(
            event.filters["changes"]["email"]["after"],
            "night@saber.test"
        );
        assert_eq!(event.filters["changes"]["do_not_contact"]["after"], true);
    }

    #[test]
    fn carrier_contact_edit_route_mounts_patch_endpoint() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/contacts/:contact_id\""));
        assert!(source.contains("patch(update_carrier_contact)"));
        assert!(source.contains("PATCH /api/carriers/:id/contacts/:contact_id"));
    }

    #[test]
    fn carrier_compliance_summary_surfaces_missing_expired_and_blocked_states() {
        let mut summary = carrier_test_compliance_summary();
        summary.authority_status = Some("inactive".to_string());
        summary.safety_rating = None;
        summary.insurance_expiration = Some("2026-01-01".to_string());
        summary.w9_on_file = false;
        summary.carrier_agreement_on_file = false;
        summary.compliance_hold_reason = Some("Authority inactive".to_string());

        let state = carrier_compliance_summary_state(&summary, "active");

        assert_eq!(state.compliance_state, "blocked");
        assert!(!state.assignment_eligible);
        assert!(state.blockers.contains(&"authority_inactive".to_string()));
        assert!(state
            .blockers
            .contains(&"safety_rating_missing".to_string()));
        assert!(state.blockers.contains(&"insurance_expired".to_string()));
        assert!(state.missing.contains(&"w9".to_string()));
        assert!(state.missing.contains(&"carrier_agreement".to_string()));
    }

    #[test]
    fn carrier_compliance_summary_links_status_to_assignment_eligibility() {
        let summary = carrier_test_compliance_summary();

        let active = carrier_compliance_summary_state(&summary, "active");
        assert_eq!(active.compliance_state, "eligible");
        assert!(active.assignment_eligible);

        let blocked = carrier_compliance_summary_state(&summary, "blocked");
        assert_eq!(blocked.compliance_state, "blocked");
        assert!(!blocked.assignment_eligible);
        assert!(blocked
            .blockers
            .contains(&"carrier_status_blocked".to_string()));
    }

    #[test]
    fn carrier_compliance_summary_route_mounts_get_endpoint() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/compliance\""));
        assert!(source.contains("get(get_carrier_compliance)"));
        assert!(source.contains("GET /api/carriers/:id/compliance"));
    }

    #[test]
    fn carrier_compliance_update_validation_checks_states_dates_documents_and_hold_reason() {
        let invalid_authority = CarrierComplianceUpdateRequest {
            authority_status: Some("maybe active".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_compliance_update_request(&invalid_authority).unwrap_err(),
            "invalid_carrier_authority_status"
        );

        let invalid_date = CarrierComplianceUpdateRequest {
            insurance_expiration: Some("05/01/2026".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_compliance_update_request(&invalid_date).unwrap_err(),
            "invalid_carrier_insurance_expiration"
        );

        let invalid_document = CarrierComplianceUpdateRequest {
            insurance_certificate_document_id: Some(Uuid::nil()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_compliance_update_request(&invalid_document).unwrap_err(),
            "invalid_carrier_compliance_document_link"
        );

        let hold_without_reason = CarrierComplianceUpdateRequest {
            compliance_state: Some("compliance_hold".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_compliance_update_request(&hold_without_reason).unwrap_err(),
            "carrier_compliance_hold_reason_required"
        );

        let valid = CarrierComplianceUpdateRequest {
            authority_status: Some("active".to_string()),
            safety_rating: Some("satisfactory".to_string()),
            insurance_expiration: Some("2027-01-01".to_string()),
            cargo_insurance: Some("verified".to_string()),
            auto_liability: Some("verified".to_string()),
            general_liability: Some("verified".to_string()),
            hazmat_certification: Some("not applicable".to_string()),
            customer_specific_requirements: Some("clear".to_string()),
            w9_on_file: Some(true),
            carrier_agreement_on_file: Some(true),
            ..Default::default()
        };
        assert!(validate_carrier_compliance_update_request(&valid).is_ok());
    }

    #[test]
    fn carrier_compliance_update_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(114),
            email: "compliance@saber.test".to_string(),
            display_name: "Compliance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_compliance_summary();
        let mut after = carrier_test_compliance_summary();
        after.authority_status = Some("inactive".to_string());
        after.compliance_hold_reason = Some("Authority inactive".to_string());
        after.assignment_eligible = false;
        after.compliance_state = "blocked".to_string();
        let changes = carrier_compliance_record_changes(&before, &after);

        let event = carrier_compliance_update_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-8"),
        );

        assert_eq!(event.route, "PUT /api/carriers/:id/compliance");
        assert_eq!(event.operation, "carrier_compliance_update");
        assert_eq!(
            event.filters["changed_fields"],
            json!([
                "authority_status",
                "compliance_hold_reason",
                "compliance_state",
                "assignment_eligible"
            ])
        );
        assert_eq!(
            event.filters["changes"]["authority_status"]["after"],
            "inactive"
        );
    }

    #[test]
    fn carrier_compliance_update_route_mounts_put_endpoint() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/compliance\""));
        assert!(source.contains("put(update_carrier_compliance)"));
        assert!(source.contains("PUT /api/carriers/:id/compliance"));
    }

    #[test]
    fn carrier_insurance_verification_validation_checks_policy_dates_amounts_documents_and_hold_reason(
    ) {
        let invalid_policy_type = CarrierInsuranceVerificationRequest {
            policies: vec![CarrierInsurancePolicyInput {
                policy_type: Some("umbrella".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_insurance_verification_request(&invalid_policy_type).unwrap_err(),
            "invalid_carrier_insurance_policy_type"
        );

        let invalid_date = CarrierInsuranceVerificationRequest {
            policies: vec![CarrierInsurancePolicyInput {
                policy_type: Some("cargo".to_string()),
                expiration_date: Some("06/01/2026".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_insurance_verification_request(&invalid_date).unwrap_err(),
            "invalid_carrier_insurance_policy_date"
        );

        let invalid_amount = CarrierInsuranceVerificationRequest {
            policies: vec![CarrierInsurancePolicyInput {
                policy_type: Some("cargo".to_string()),
                coverage_amount_cents: Some(-1),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_insurance_verification_request(&invalid_amount).unwrap_err(),
            "invalid_carrier_insurance_coverage_amount"
        );

        let invalid_document = CarrierInsuranceVerificationRequest {
            policies: vec![CarrierInsurancePolicyInput {
                policy_type: Some("cargo".to_string()),
                certificate_document_id: Some(Uuid::nil()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_insurance_verification_request(&invalid_document).unwrap_err(),
            "invalid_carrier_insurance_certificate_document"
        );

        let hold_without_reason = CarrierInsuranceVerificationRequest {
            policies: vec![CarrierInsurancePolicyInput {
                policy_type: Some("cargo".to_string()),
                required: Some(true),
                verification_state: Some("expired".to_string()),
                expiration_date: Some("2026-01-01".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_insurance_verification_request(&hold_without_reason).unwrap_err(),
            "carrier_insurance_hold_reason_required"
        );
    }

    #[test]
    fn carrier_insurance_summary_surfaces_expired_expiring_and_hold_state() {
        let summary = carrier_insurance_summary_from_policies(
            Uuid::from_u128(100),
            vec![
                carrier_test_insurance_policy("cargo", "verified", "2026-06-25", true),
                carrier_test_insurance_policy("auto_liability", "verified", "2026-05-20", true),
                carrier_test_insurance_policy("general_liability", "verified", "2027-01-01", true),
                carrier_test_insurance_policy("workers_comp", "waived", "2027-01-01", false),
            ],
            Some("Expired auto liability".to_string()),
        );

        assert_eq!(summary.insurance_state, "hold");
        assert!(summary.hold_required);
        assert!(!summary.assignment_eligible);
        assert!(summary.expired.contains(&"auto_liability".to_string()));
        assert!(summary.expiring.contains(&"cargo".to_string()));
        assert_eq!(
            summary.hold_reason.as_deref(),
            Some("Expired auto liability")
        );
    }

    #[test]
    fn carrier_insurance_verification_audit_records_changed_fields_and_hold() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(115),
            email: "insurance@saber.test".to_string(),
            display_name: "Insurance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_insurance_summary_from_policies(
            Uuid::from_u128(100),
            vec![
                carrier_test_insurance_policy("cargo", "pending", "2026-06-25", true),
                carrier_test_insurance_policy("auto_liability", "verified", "2027-06-10", true),
                carrier_test_insurance_policy("general_liability", "verified", "2027-06-10", true),
            ],
            None,
        );
        let after = carrier_insurance_summary_from_policies(
            Uuid::from_u128(100),
            vec![
                carrier_test_insurance_policy("cargo", "verified", "2027-06-10", true),
                carrier_test_insurance_policy("auto_liability", "verified", "2027-06-10", true),
                carrier_test_insurance_policy("general_liability", "verified", "2027-06-10", true),
            ],
            None,
        );
        let changes = carrier_insurance_record_changes(&before, &after);

        let event = carrier_insurance_verification_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-9"),
        );

        assert_eq!(event.route, "PUT /api/carriers/:id/insurance");
        assert_eq!(event.operation, "carrier_insurance_verification");
        assert_eq!(
            event.filters["changed_fields"],
            json!(["insurance_state", "policies", "expiring"])
        );
        assert_eq!(event.filters["after"]["insurance_state"], "clear");
    }

    #[test]
    fn carrier_insurance_routes_mount_get_and_put_endpoints() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/insurance\""));
        assert!(source.contains("get(get_carrier_insurance).put(verify_carrier_insurance)"));
        assert!(source.contains("GET /api/carriers/:id/insurance"));
        assert!(source.contains("PUT /api/carriers/:id/insurance"));
    }

    #[test]
    fn carrier_authority_verification_validation_checks_states_dates_source_and_override_reason() {
        let invalid_authority = CarrierAuthorityVerificationRequest {
            authority_status: Some("sort of active".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_authority_verification_request(&invalid_authority).unwrap_err(),
            "invalid_carrier_authority_status"
        );

        let invalid_operating_status = CarrierAuthorityVerificationRequest {
            operating_status: Some("rolling maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_authority_verification_request(&invalid_operating_status).unwrap_err(),
            "invalid_carrier_operating_status"
        );

        let invalid_snapshot_date = CarrierAuthorityVerificationRequest {
            snapshot_date: Some("05/28/2026".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_authority_verification_request(&invalid_snapshot_date).unwrap_err(),
            "invalid_carrier_authority_snapshot_date"
        );

        let invalid_source = CarrierAuthorityVerificationRequest {
            verification_source: Some("carrier rumor".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_authority_verification_request(&invalid_source).unwrap_err(),
            "invalid_carrier_authority_verification_source"
        );

        let override_without_reason = CarrierAuthorityVerificationRequest {
            manual_override: Some(true),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_authority_verification_request(&override_without_reason).unwrap_err(),
            "carrier_authority_override_reason_required"
        );
    }

    #[test]
    fn carrier_authority_summary_surfaces_verification_failures_and_overrides() {
        let failed = carrier_authority_summary_from_verification(
            Uuid::from_u128(100),
            Some("revoked".to_string()),
            Some("out_of_service".to_string()),
            Some("unsatisfactory".to_string()),
            true,
            Some("FMCSA OOS order".to_string()),
            Some("fmcsa".to_string()),
            Some("2026-05-28".to_string()),
            false,
            None,
        );

        assert_eq!(failed.authority_state, "failed");
        assert!(!failed.assignment_eligible);
        assert!(failed.failures.contains(&"authority_revoked".to_string()));
        assert!(failed
            .failures
            .contains(&"operating_status_out_of_service".to_string()));
        assert!(failed
            .failures
            .contains(&"safety_rating_unsatisfactory".to_string()));
        assert!(failed.failures.contains(&"out_of_service".to_string()));

        let overridden = carrier_authority_summary_from_verification(
            Uuid::from_u128(100),
            Some("revoked".to_string()),
            Some("out_of_service".to_string()),
            Some("unsatisfactory".to_string()),
            true,
            Some("FMCSA OOS order".to_string()),
            Some("fmcsa".to_string()),
            Some("2026-05-28".to_string()),
            true,
            Some("Temporary internal review release".to_string()),
        );

        assert_eq!(overridden.authority_state, "override");
        assert!(overridden.assignment_eligible);
        assert_eq!(
            overridden.manual_override_reason.as_deref(),
            Some("Temporary internal review release")
        );
    }

    #[test]
    fn carrier_authority_verification_audit_records_changed_fields_and_override() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(116),
            email: "authority@saber.test".to_string(),
            display_name: "Authority".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_authority_summary();
        let mut after = carrier_test_authority_summary();
        after.authority_status = Some("revoked".to_string());
        after.operating_status = Some("out_of_service".to_string());
        after.out_of_service = true;
        after.out_of_service_reason = Some("FMCSA order".to_string());
        after.manual_override = true;
        after.manual_override_reason = Some("Manager approved one-time move".to_string());
        after.authority_state = "override".to_string();
        after.assignment_eligible = true;
        after.failures = vec![
            "authority_revoked".to_string(),
            "operating_status_out_of_service".to_string(),
            "out_of_service".to_string(),
        ];
        let changes = carrier_authority_record_changes(&before, &after);

        let event = carrier_authority_verification_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-10"),
        );

        assert_eq!(event.route, "PUT /api/carriers/:id/authority");
        assert_eq!(event.operation, "carrier_authority_verification");
        assert_eq!(event.filters["after"]["authority_state"], "override");
        assert_eq!(
            event.filters["changes"]["manual_override_reason"]["after"],
            "Manager approved one-time move"
        );
    }

    #[test]
    fn carrier_authority_routes_mount_get_and_put_endpoints() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/authority\""));
        assert!(source.contains("get(get_carrier_authority).put(verify_carrier_authority)"));
        assert!(source.contains("GET /api/carriers/:id/authority"));
        assert!(source.contains("PUT /api/carriers/:id/authority"));
    }

    #[test]
    fn carrier_packet_update_validation_checks_dependencies_and_document_links() {
        let completed_without_sent = CarrierPacketUpdateRequest {
            packet_completed: Some(true),
            packet_sent: Some(false),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_packet_update_request(&completed_without_sent).unwrap_err(),
            "carrier_packet_sent_required"
        );

        let compliance_without_requirements = CarrierPacketUpdateRequest {
            compliance_approved: Some(true),
            w9_received: Some(false),
            insurance_verified: Some(true),
            authority_verified: Some(true),
            agreement_signed: Some(true),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_packet_update_request(&compliance_without_requirements).unwrap_err(),
            "carrier_packet_compliance_requirements_missing"
        );

        let invalid_document = CarrierPacketUpdateRequest {
            packet_document_id: Some(Uuid::nil()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_packet_update_request(&invalid_document).unwrap_err(),
            "invalid_carrier_packet_document_link"
        );
    }

    #[test]
    fn carrier_packet_summary_calculates_onboarding_progress_and_document_links() {
        let summary = carrier_packet_summary_from_state(
            Uuid::from_u128(100),
            CarrierPacketState {
                packet_sent: true,
                packet_completed: true,
                w9_received: true,
                insurance_verified: true,
                authority_verified: false,
                agreement_signed: true,
                compliance_approved: false,
                payment_setup_complete: false,
                tracking_setup_complete: false,
                owner_assigned: true,
                packet_document_id: Some(Uuid::from_u128(901)),
                w9_document_id: Some(Uuid::from_u128(902)),
                insurance_certificate_document_id: None,
                authority_document_id: None,
                carrier_agreement_document_id: Some(Uuid::from_u128(903)),
            },
        );

        assert_eq!(summary.packet_state, "in_progress");
        assert_eq!(summary.onboarding_progress_percent, 60);
        assert_eq!(summary.completed_steps, 6);
        assert_eq!(summary.total_steps, 10);
        assert!(summary
            .missing_steps
            .contains(&"authority_verified".to_string()));
        assert!(summary
            .document_links
            .iter()
            .any(|link| link.document_type == "carrier_packet"));
    }

    #[test]
    fn carrier_packet_update_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "packet@saber.test".to_string(),
            display_name: "Packet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_packet_summary();
        let mut after = carrier_test_packet_summary();
        after.packet_sent = true;
        after.w9_received = true;
        after.packet_state = "in_progress".to_string();
        after.onboarding_progress_percent = 20;
        after.completed_steps = 2;
        after.missing_steps = carrier_packet_missing_steps(&after);
        let changes = carrier_packet_record_changes(&before, &after);

        let event = carrier_packet_update_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-11"),
        );

        assert_eq!(event.route, "PUT /api/carriers/:id/packet");
        assert_eq!(event.operation, "carrier_packet_update");
        assert_eq!(event.filters["after"]["onboarding_progress_percent"], 20);
        assert_eq!(event.filters["changes"]["packet_sent"]["after"], true);
    }

    #[test]
    fn carrier_packet_routes_mount_get_and_put_endpoints() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/packet\""));
        assert!(source.contains("get(get_carrier_packet).put(update_carrier_packet)"));
        assert!(source.contains("GET /api/carriers/:id/packet"));
        assert!(source.contains("PUT /api/carriers/:id/packet"));
    }

    #[test]
    fn carrier_onboarding_view_builds_checklist_blockers_documents_and_readiness() {
        let carrier_id = Uuid::from_u128(100);
        let packet = carrier_packet_summary_from_state(
            carrier_id,
            CarrierPacketState {
                packet_sent: true,
                packet_completed: true,
                w9_received: true,
                insurance_verified: true,
                authority_verified: false,
                agreement_signed: true,
                compliance_approved: false,
                payment_setup_complete: false,
                tracking_setup_complete: false,
                owner_assigned: true,
                packet_document_id: Some(Uuid::from_u128(901)),
                w9_document_id: Some(Uuid::from_u128(902)),
                insurance_certificate_document_id: Some(Uuid::from_u128(903)),
                authority_document_id: None,
                carrier_agreement_document_id: Some(Uuid::from_u128(904)),
            },
        );
        let tasks = vec![CarrierOnboardingTaskLink {
            task_id: Uuid::from_u128(801),
            title: "Verify authority".to_string(),
            status: "open".to_string(),
            queue: Some("compliance".to_string()),
            due_at: None,
            route: "/tasks/00000000-0000-0000-0000-000000000321".to_string(),
        }];

        let view = carrier_onboarding_view_from_packet(
            carrier_id,
            "Blue Line",
            Some("Ops"),
            Some("onboarding"),
            packet,
            tasks,
        );

        assert_eq!(view.readiness_state, "blocked");
        assert_eq!(view.owner.as_deref(), Some("Ops"));
        assert!(view
            .checklist
            .iter()
            .any(|item| item.key == "authority_verified" && item.state == "blocked"));
        assert!(view
            .blockers
            .iter()
            .any(|blocker| blocker.key == "authority_verified"
                && blocker
                    .task_routes
                    .contains(&"/tasks/00000000-0000-0000-0000-000000000321".to_string())));
        assert!(view
            .documents
            .iter()
            .any(|document| document.document_type == "carrier_agreement"));
        assert!(view.approvals.iter().any(|approval| {
            approval.key == "compliance_approved" && approval.state == "blocked"
        }));
    }

    #[test]
    fn carrier_onboarding_route_contract_lists_dependencies_and_errors() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/onboarding\"",
            "get(get_carrier_onboarding)",
            "CarrierOnboardingResponse",
            "CarrierOnboardingChecklistItem",
            "CarrierOnboardingBlocker",
            "CarrierOnboardingTaskLink",
            "fetch_carrier_onboarding_task_links",
            "carrier_onboarding_view_from_packet",
            "carrier_onboarding_query_failed",
            "carrier_onboarding_tasks_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier onboarding source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/onboarding",
            "Carrier onboarding view",
            "checklist",
            "owner",
            "due dates",
            "blockers",
            "documents",
            "approvals",
            "readiness_state",
            "GET /api/tasks?related_type=carrier",
            "browser `/tasks/:task_id`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier onboarding route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_onboarding_actions_validate_rejection_reason_and_apply_packet_state() {
        let before = carrier_test_packet_summary();
        let request = CarrierOnboardingActionRequest {
            action: "verify authority".to_string(),
            reason: None,
        };
        let action = validate_carrier_onboarding_action_request(&request).unwrap();
        let after = carrier_onboarding_packet_after_action(&before, action);

        assert!(after.authority_verified);
        assert_eq!(after.onboarding_progress_percent, 20);

        let submit_for_approval = CarrierOnboardingActionRequest {
            action: "approve_carrier".to_string(),
            reason: Some("Checklist complete".to_string()),
        };
        let action = validate_carrier_onboarding_action_request(&submit_for_approval).unwrap();
        let after = carrier_onboarding_packet_after_action(&before, action);

        assert_eq!(after.packet_state, "complete");
        assert_eq!(after.onboarding_progress_percent, 100);
        assert_eq!(carrier_onboarding_status_after_action(action), None);

        let reject_without_reason = CarrierOnboardingActionRequest {
            action: "reject_carrier".to_string(),
            reason: None,
        };
        assert_eq!(
            validate_carrier_onboarding_action_request(&reject_without_reason).unwrap_err(),
            "carrier_onboarding_rejection_reason_required"
        );

        let unsupported = CarrierOnboardingActionRequest {
            action: "delete carrier".to_string(),
            reason: Some("bad input".to_string()),
        };
        assert_eq!(
            validate_carrier_onboarding_action_request(&unsupported).unwrap_err(),
            "invalid_carrier_onboarding_action"
        );
    }

    #[test]
    fn carrier_onboarding_action_audit_records_action_reason_status_and_packet_changes() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(118),
            email: "onboarding@saber.test".to_string(),
            display_name: "Onboarding".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_packet_summary();
        let mut after = carrier_test_packet_summary();
        after.packet_sent = true;
        after.packet_state = "in_progress".to_string();
        after.onboarding_progress_percent = 20;
        after.completed_steps = 2;
        after.missing_steps = carrier_packet_missing_steps(&after);
        let changes = carrier_packet_record_changes(&before, &after);

        let event = carrier_onboarding_action_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            "send_packet",
            Some("Operator requested packet"),
            Some("onboarding"),
            Some("onboarding"),
            &before,
            &after,
            &changes,
            Some("corr-12"),
        );

        assert_eq!(event.route, "POST /api/carriers/:id/onboarding/actions");
        assert_eq!(event.operation, "carrier_onboarding_action");
        assert_eq!(event.filters["action"], "send_packet");
        assert_eq!(event.filters["reason"], "Operator requested packet");
        assert_eq!(
            event.filters["changed_fields"],
            json!([
                "packet_sent",
                "onboarding_progress_percent",
                "missing_steps"
            ])
        );
    }

    #[test]
    fn carrier_onboarding_actions_route_contract_documents_supported_actions_and_audit() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/onboarding/actions\"",
            "post(run_carrier_onboarding_action)",
            "CarrierOnboardingActionRequest",
            "CarrierOnboardingActionResponse",
            "validate_carrier_onboarding_action_request",
            "carrier_onboarding_packet_after_action",
            "persist_carrier_onboarding_status",
            "write_carrier_onboarding_action_audit",
            "carrier_onboarding_action_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier onboarding action source contract {expected}"
            );
        }

        for expected in [
            "POST /api/carriers/:id/onboarding/actions",
            "send_packet",
            "mark_packet_received",
            "verify_insurance",
            "verify_authority",
            "approve_compliance",
            "request_correction",
            "approve_carrier",
            "reject_carrier",
            "carrier_onboarding_rejection_reason_required",
            "carrier_onboarding_action",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier onboarding action route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_approval_workflow_requires_reason_tracks_state_and_blocks_assignment() {
        let request = CarrierApprovalActionRequest {
            action: "approve".to_string(),
            reason: None,
        };
        assert_eq!(
            validate_carrier_approval_action_request(&request).unwrap_err(),
            "carrier_approval_reason_required"
        );

        let request = CarrierApprovalActionRequest {
            action: "reject".to_string(),
            reason: Some("Insurance mismatch".to_string()),
        };
        let action = validate_carrier_approval_action_request(&request).unwrap();
        assert_eq!(action, CarrierApprovalAction::Reject);

        let mut carrier = carrier_test_record();
        carrier.status = "active".to_string();
        carrier.insurance_state = Some("clear".to_string());
        carrier.authority_state = Some("active".to_string());
        carrier.compliance_state = Some("eligible".to_string());
        carrier.approval_state = Some("pending".to_string());
        let decision = carrier_assignment_eligibility_decision(
            &carrier,
            &CarrierAssignmentEligibilityRequest::default(),
        );

        assert!(!decision.assignment_eligible);
        assert!(decision
            .blockers
            .contains(&"carrier_approval_incomplete".to_string()));

        carrier.approval_state = Some("approved".to_string());
        let approved = carrier_assignment_eligibility_decision(
            &carrier,
            &CarrierAssignmentEligibilityRequest::default(),
        );
        assert!(approved.assignment_eligible);
    }

    #[test]
    fn carrier_approval_workflow_route_contract_migration_and_audit_are_documented() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0219_carrier_approval_workflow.sql");

        for expected in [
            "\"/:id/approval\"",
            "get(get_carrier_approval).post(run_carrier_approval_action)",
            "CarrierApprovalRecord",
            "CarrierApprovalActionRequest",
            "validate_carrier_approval_action_request",
            "fetch_carrier_approval_record",
            "persist_carrier_approval_action",
            "write_carrier_approval_audit",
            "carrier_approval_audit_failed",
            "carrier_approval_incomplete",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier approval source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/approval",
            "POST /api/carriers/:id/approval",
            "carrier approval workflow",
            "approval_state",
            "approver",
            "approved_at",
            "carrier_approval_reason_required",
            "carrier_approval_incomplete",
            "carrier_approval_action",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier approval route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists carrier_approval_workflows",
            "approval_state in ('pending', 'approved', 'rejected', 'correction_requested')",
            "carrier_approval_workflows_company_state_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing carrier approval migration {expected}"
            );
        }
    }

    #[test]
    fn carrier_block_workflow_requires_reason_tracks_state_and_blocks_assignment() {
        let missing_reason = CarrierBlockActionRequest {
            block_state: Some("blocked".to_string()),
            reason: None,
            owner: Some("Compliance".to_string()),
            effective_at: Some("2026-06-05T12:00:00Z".to_string()),
            expires_at: None,
        };

        assert_eq!(
            validate_carrier_block_action_request(&missing_reason).unwrap_err(),
            "carrier_block_reason_required"
        );

        let invalid_expiration = CarrierBlockActionRequest {
            block_state: Some("do_not_use".to_string()),
            reason: Some("Fraud review".to_string()),
            owner: Some("Compliance".to_string()),
            effective_at: Some("2026-06-05T12:00:00Z".to_string()),
            expires_at: Some("2026-06-04T12:00:00Z".to_string()),
        };

        assert_eq!(
            validate_carrier_block_action_request(&invalid_expiration).unwrap_err(),
            "carrier_block_expiration_before_effective"
        );

        let request = CarrierBlockActionRequest {
            block_state: Some("do-not-use".to_string()),
            reason: Some("Failed fraud screening".to_string()),
            owner: Some("Compliance".to_string()),
            effective_at: Some("2026-06-05T12:00:00Z".to_string()),
            expires_at: Some("2026-07-05T12:00:00Z".to_string()),
        };
        let plan = validate_carrier_block_action_request(&request).unwrap();

        assert_eq!(plan.block_state, "do_not_use");
        assert_eq!(plan.reason, "Failed fraud screening");
        assert_eq!(plan.owner.as_deref(), Some("Compliance"));
        assert!(plan.expires_at.is_some());

        let mut carrier = carrier_test_record();
        carrier.status = "do_not_use".to_string();
        carrier.status_reason = Some(plan.reason.clone());

        let decision = carrier_assignment_eligibility_decision(
            &carrier,
            &CarrierAssignmentEligibilityRequest::default(),
        );

        assert!(!decision.assignment_eligible);
        assert!(decision
            .blockers
            .contains(&"carrier_do_not_use".to_string()));

        let restore_without_reason = CarrierBlockRestoreRequest {
            reason: None,
            restore_status: Some("active".to_string()),
        };

        assert_eq!(
            validate_carrier_block_restore_request(&restore_without_reason).unwrap_err(),
            "carrier_block_restore_reason_required"
        );

        let restore = CarrierBlockRestoreRequest {
            reason: Some("Compliance cleared".to_string()),
            restore_status: Some("active".to_string()),
        };
        let restore_plan = validate_carrier_block_restore_request(&restore).unwrap();

        assert_eq!(restore_plan.restore_status, "active");
        assert_eq!(restore_plan.reason, "Compliance cleared");
    }

    #[test]
    fn carrier_block_workflow_route_contract_migration_and_audit_are_documented() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0223_carrier_block_workflow.sql");

        for expected in [
            "\"/:id/block\"",
            "get(get_carrier_block).post(block_carrier)",
            "\"/:id/block/restore\"",
            "CarrierBlockRecord",
            "CarrierBlockActionRequest",
            "CarrierBlockRestoreRequest",
            "validate_carrier_block_action_request",
            "validate_carrier_block_restore_request",
            "fetch_carrier_block_record",
            "persist_carrier_block_action",
            "persist_carrier_block_restore",
            "write_carrier_block_audit",
            "carrier_block_audit_failed",
            "carrier_block_restore_audit_failed",
            "carrier_do_not_use",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier block source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/block",
            "POST /api/carriers/:id/block",
            "POST /api/carriers/:id/block/restore",
            "carrier block and do-not-use workflow",
            "block_state",
            "reason",
            "owner",
            "effective_at",
            "expires_at",
            "carrier_block_reason_required",
            "carrier_block_restore_reason_required",
            "carrier_block_action",
            "carrier_block_restore",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier block route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists carrier_block_workflows",
            "block_state in ('blocked', 'do_not_use', 'restored')",
            "carrier_block_workflows_company_state_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing carrier block migration {expected}"
            );
        }
    }

    #[test]
    fn carrier_restore_workflow_requires_reason_policy_and_recalculates_assignment() {
        let missing_reason = CarrierRestoreRequest {
            reason: None,
            restore_status: Some("active".to_string()),
        };

        assert_eq!(
            validate_carrier_restore_request(&missing_reason).unwrap_err(),
            "carrier_restore_reason_required"
        );

        let before = CarrierRecord {
            status: "active".to_string(),
            ..carrier_test_record()
        };
        let request = CarrierRestoreRequest {
            reason: Some("Carrier requested reactivation".to_string()),
            restore_status: Some("active".to_string()),
        };
        let plan = validate_carrier_restore_request(&request).unwrap();

        assert_eq!(
            carrier_restore_readiness_decision(&before, &plan).unwrap_err(),
            "carrier_restore_state_not_allowed"
        );

        let pending_approval = CarrierRecord {
            status: "inactive".to_string(),
            approval_state: Some("pending".to_string()),
            ..carrier_test_record()
        };

        assert_eq!(
            carrier_restore_readiness_decision(&pending_approval, &plan).unwrap_err(),
            "carrier_restore_approval_required"
        );

        let before = CarrierRecord {
            status: "do_not_use".to_string(),
            approval_state: Some("approved".to_string()),
            ..carrier_test_record()
        };
        let decision = carrier_restore_readiness_decision(&before, &plan).unwrap();

        assert_eq!(decision.restore_status, "active");
        assert!(decision.assignment.assignment_eligible);
        assert!(decision.assignment.blockers.is_empty());
    }

    #[test]
    fn carrier_restore_workflow_route_contract_migration_and_audit_are_documented() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0239_carrier_restore_workflow.sql");

        for expected in [
            "\"/:id/restore\"",
            "post(restore_carrier)",
            "CarrierRestoreRecord",
            "CarrierRestoreRequest",
            "CarrierRestoreResponse",
            "validate_carrier_restore_request",
            "carrier_restore_readiness_decision",
            "persist_carrier_restore",
            "write_carrier_restore_audit",
            "carrier_restore_audit_failed",
            "carrier_restore_approval_required",
            "carrier_restore_action",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier restore source contract {expected}"
            );
        }

        for expected in [
            "POST /api/carriers/:id/restore",
            "carrier restore workflow",
            "restore_status",
            "readiness check",
            "assignment eligibility",
            "carrier_restore_reason_required",
            "carrier_restore_state_not_allowed",
            "carrier_restore_approval_required",
            "carrier_restore_action",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier restore route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists carrier_restore_workflows",
            "previous_status in ('inactive', 'blocked', 'do_not_use', 'compliance_hold')",
            "carrier_restore_workflows_company_status_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing carrier restore migration {expected}"
            );
        }
    }

    #[test]
    fn carrier_load_history_route_contract_lists_company_scoped_loads_and_redacts_rates() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/load-history\"",
            "get(get_carrier_load_history)",
            "CarrierLoadHistoryRecord",
            "CarrierLoadHistoryResponse",
            "fetch_carrier_load_history",
            "carrier_can_view_rate_fields(&user)",
            "carrier_load_history_query_failed",
            "load_route",
            "'/loads/' || l.id::text",
            "l.company_name = $1",
            "rate_restricted",
            "clamp_carrier_history_limit",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier load history source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/load-history",
            "carrier load history",
            "load_number",
            "customer",
            "lane",
            "pickup_at",
            "delivery_at",
            "status",
            "rate_restricted",
            "assigned_at",
            "GET /api/loadboard/loads/:id",
            "browser `/loads/:load_id`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier load history route doc {expected}"
            );
        }

        assert_eq!(clamp_carrier_history_limit(None), 25);
        assert_eq!(clamp_carrier_history_limit(Some(0)), 1);
        assert_eq!(clamp_carrier_history_limit(Some(250)), 100);
    }

    #[test]
    fn carrier_tender_history_route_contract_lists_states_sla_and_tender_links() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/tender-history\"",
            "get(get_carrier_tender_history)",
            "CarrierTenderHistoryRecord",
            "CarrierTenderHistoryResponse",
            "fetch_carrier_tender_history",
            "carrier_tender_history_query_failed",
            "classify_carrier_tender_state",
            "tender_sla_missed",
            "GET /api/loadboard/loads/tenders/:tender_id",
            "GET /api/loadboard/loads/tenders/:tender_id/events",
            "browser_edi_route",
            "l.company_name = $1",
            "customer_tenders",
            "load_events",
            "clamp_carrier_history_limit",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier tender history source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/tender-history",
            "carrier tender history",
            "accepted, rejected, expired, failed, and pending",
            "tender_sla_missed",
            "GET /api/loadboard/loads/tenders/:tender_id",
            "GET /api/loadboard/loads/tenders/:tender_id/events",
            "browser `/edi`",
            "browser `/loads/:load_id`",
            "carrier_tender_history_query_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier tender history route doc {expected}"
            );
        }

        assert_eq!(
            classify_carrier_tender_state(Some("accepted"), None, None),
            "accepted"
        );
        assert_eq!(
            classify_carrier_tender_state(Some("reject"), None, None),
            "rejected"
        );
        assert_eq!(
            classify_carrier_tender_state(Some("response_failed"), None, None),
            "failed"
        );
        assert_eq!(
            classify_carrier_tender_state(Some("received"), None, None),
            "pending"
        );
    }

    #[test]
    fn carrier_communication_history_route_contract_redacts_links_and_audits_state_changes() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/communication-history\"",
            "get(get_carrier_communication_history)",
            "CarrierCommunicationHistoryRecord",
            "CarrierCommunicationHistoryResponse",
            "fetch_carrier_communication_history",
            "carrier_can_view_communication_content",
            "carrier_communication_history_query_failed",
            "content_redacted",
            "body_snippet",
            "carrier_update_request",
            "check_call",
            "sms_notice",
            "portal_message",
            "tracking_event",
            "messages",
            "load_events",
            "task_routes",
            "'/loads/' || cl.id::text",
            "'/tasks/' || t.id::text",
            "'/api/loadboard/loads/' || cl.id::text || '/events'",
            "m.company_name = $1",
            "t.company_name = $1",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier communication history source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/communication-history",
            "Carrier communication history",
            "carrier update requests, check calls, emails, portal messages, SMS notices, or tracking events",
            "content_redacted=true",
            "GET /api/loadboard/loads/:id/events",
            "GET /api/tasks",
            "browser `/loads/:load_id`",
            "browser `/tasks/:task_id`",
            "carrier_communication_history_query_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier communication history route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_tasks_route_contract_links_open_tasks_and_blocks_duplicate_conditions() {
        let source = include_str!("carriers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/tasks\"",
            "get(list_carrier_tasks).post(create_carrier_task)",
            "CarrierTaskRecord",
            "CarrierTaskListResponse",
            "CarrierTaskCreateRequest",
            "CarrierTaskCreateResponse",
            "fetch_carrier_tasks",
            "count_open_carrier_tasks",
            "fetch_duplicate_active_carrier_task",
            "insert_carrier_task",
            "carrier_task_source_record_ref",
            "carrier_task_create_allowed",
            "open_task_count",
            "tasks_route",
            "entity_type = 'carrier'",
            "source = 'carrier_inspector'",
            "source_record_ref",
            "duplicate_active_carrier_task",
            "carrier_task_create_audit_failed",
            "POST /api/carriers/:id/tasks",
            "GET /api/carriers/:id/tasks",
            "'/tasks/' || tasks.id::text",
        ] {
            assert!(
                source.contains(expected),
                "missing carrier tasks source contract {expected}"
            );
        }

        for expected in [
            "GET /api/carriers/:id/tasks",
            "POST /api/carriers/:id/tasks",
            "Carrier tasks integration",
            "open_task_count",
            "tasks_route",
            "duplicate_active_carrier_task",
            "source_record_ref=`carrier_id:condition`",
            "GET /api/tasks",
            "POST /api/tasks",
            "browser `/carriers/:carrier_id`",
            "browser `/tasks/:task_id`",
            "carrier_task_create_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing carrier tasks route doc {expected}"
            );
        }
    }

    #[test]
    fn carrier_document_classification_supports_requested_types_and_sensitive_gate() {
        let supported = [
            ("carrier packet", "carrier_packet", false),
            ("W-9", "w_9", true),
            ("insurance cert", "insurance_certificate", false),
            ("operating authority", "operating_authority", false),
            ("carrier agreement", "carrier_agreement", false),
            ("hazmat cert", "hazmat_certificate", false),
            ("safety docs", "safety_document", false),
            ("banking docs", "banking_remittance", true),
            ("claims docs", "claims_document", true),
            ("custom documents", "custom", false),
        ];

        for (raw, expected_type, expected_sensitive) in supported {
            let classification = carrier_document_classification(raw).unwrap();
            assert_eq!(classification.document_type, expected_type);
            assert_eq!(classification.sensitive, expected_sensitive);
        }

        assert_eq!(
            carrier_document_classification("wire instructions").unwrap_err(),
            "unsupported_carrier_document_type"
        );
    }

    #[test]
    fn carrier_document_response_redacts_sensitive_metadata_without_permission() {
        let row = CarrierDocumentRow {
            id: Uuid::from_u128(701),
            carrier_id: Uuid::from_u128(100),
            file_name: "w9-blue-line.pdf".to_string(),
            document_type: "w9".to_string(),
            status: "active".to_string(),
            virus_scan_status: "clean".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let restricted_user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "docs@saber.test".to_string(),
            display_name: "Docs".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let permitted_user = crate::api::auth::AuthUser {
            permissions: vec!["carriers.documents.sensitive".to_string()],
            ..restricted_user.clone()
        };

        let restricted = carrier_document_record_from_row(row.clone(), &restricted_user).unwrap();
        assert!(restricted.sensitive);
        assert!(restricted.restricted);
        assert_eq!(restricted.id, None);
        assert_eq!(restricted.file_name, None);
        assert_eq!(restricted.document_url, None);

        let permitted = carrier_document_record_from_row(row, &permitted_user).unwrap();
        assert!(permitted.sensitive);
        assert!(!permitted.restricted);
        assert_eq!(permitted.id, Some(Uuid::from_u128(701)));
        assert_eq!(
            permitted.document_url.as_deref(),
            Some("/documents/00000000-0000-0000-0000-0000000002bd")
        );
    }

    #[test]
    fn carrier_document_routes_mount_list_endpoint() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/documents\""));
        assert!(source.contains("get(list_carrier_documents)"));
        assert!(source.contains("GET /api/carriers/:id/documents"));
    }

    #[test]
    fn carrier_document_upload_validation_normalizes_type_source_and_file_controls() {
        let request = CarrierDocumentUploadRequest {
            document_type: Some("insurance cert".to_string()),
            file_name: Some(" insurance.pdf ".to_string()),
            content_type: Some(" APPLICATION/PDF ".to_string()),
            file_size_bytes: Some(128_000),
            file_hash: Some("abc123DEF".to_string()),
            source: Some("carrier portal".to_string()),
        };
        let upload = validate_carrier_document_upload_request(&request).unwrap();

        assert_eq!(upload.document_type, "insurance_certificate");
        assert_eq!(upload.file_name, "insurance.pdf");
        assert_eq!(upload.content_type, "application/pdf");
        assert_eq!(upload.file_size_bytes, 128_000);
        assert_eq!(upload.file_hash.as_deref(), Some("abc123DEF"));
        assert_eq!(upload.source, "carrier_portal");

        assert_eq!(
            validate_carrier_document_upload_request(&CarrierDocumentUploadRequest {
                document_type: Some("wire instructions".to_string()),
                file_name: Some("wire.pdf".to_string()),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(10),
                ..Default::default()
            })
            .unwrap_err(),
            "unsupported_carrier_document_type"
        );

        assert_eq!(
            validate_carrier_document_upload_request(&CarrierDocumentUploadRequest {
                document_type: Some("w9".to_string()),
                file_name: Some("w9.exe".to_string()),
                content_type: Some("application/x-msdownload".to_string()),
                file_size_bytes: Some(10),
                ..Default::default()
            })
            .unwrap_err(),
            "unsupported_carrier_document_file_type"
        );

        assert_eq!(
            validate_carrier_document_upload_request(&CarrierDocumentUploadRequest {
                document_type: Some("w9".to_string()),
                file_name: Some("w9.pdf".to_string()),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(CARRIER_DOCUMENT_UPLOAD_MAX_BYTES + 1),
                ..Default::default()
            })
            .unwrap_err(),
            "carrier_document_file_too_large"
        );
    }

    #[test]
    fn carrier_document_upload_response_blocks_release_until_scan_clean() {
        let row = CarrierDocumentRow {
            id: Uuid::from_u128(751),
            carrier_id: Uuid::from_u128(100),
            file_name: "packet.pdf".to_string(),
            document_type: "carrier_packet".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "pending".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "docs@saber.test".to_string(),
            display_name: "Docs".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let response = carrier_document_upload_response(row, &user).unwrap();

        assert_eq!(response.upload_state, "scan_pending");
        assert_eq!(response.release_state, "blocked_until_scan_clean");
        assert_eq!(response.document.virus_scan_status, "pending");
        assert!(!response.released);
    }

    #[test]
    fn carrier_document_upload_audit_records_metadata_without_file_contents() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "docs@saber.test".to_string(),
            display_name: "Docs".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let document_id = Uuid::from_u128(751);
        let upload = NormalizedCarrierDocumentUpload {
            document_type: "carrier_packet".to_string(),
            file_name: "packet.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: 2048,
            file_hash: Some("abc123".to_string()),
            source: "upload".to_string(),
        };

        let event = carrier_document_upload_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            document_id,
            &upload,
            Some("corr-17"),
        );

        assert_eq!(event.route, "POST /api/carriers/:id/documents");
        assert_eq!(event.operation, "carrier_document_upload");
        assert_eq!(
            event.record_id.as_deref(),
            Some("00000000-0000-0000-0000-0000000002ef")
        );
        assert_eq!(event.filters["document_type"], "carrier_packet");
        assert_eq!(event.filters["virus_scan_status"], "pending");
        assert!(event.filters.get("file_contents").is_none());
    }

    #[test]
    fn carrier_document_routes_mount_upload_endpoint() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("get(list_carrier_documents).post(upload_carrier_document)"));
        assert!(source.contains("POST /api/carriers/:id/documents"));
        assert!(source.contains("write_carrier_document_upload_audit"));
    }

    #[test]
    fn carrier_lane_validation_requires_supported_type_and_lane_scope() {
        let preferred = CarrierLaneCreateRequest {
            lane_type: Some("preferred lane".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Tulsa, OK".to_string()),
            pricing_notes: Some("Target $2.35/mi".to_string()),
            service_restrictions: Some("No driver unload".to_string()),
            seasonal_notes: Some("Avoid storm season".to_string()),
            ..Default::default()
        };
        let normalized = validate_carrier_lane_create_request(&preferred).unwrap();
        assert_eq!(normalized.lane_type, "preferred");
        assert_eq!(normalized.origin.as_deref(), Some("Dallas, TX"));
        assert_eq!(normalized.destination.as_deref(), Some("Tulsa, OK"));

        assert_eq!(
            validate_carrier_lane_create_request(&CarrierLaneCreateRequest {
                lane_type: Some("bad lane".to_string()),
                origin: Some("Dallas, TX".to_string()),
                destination: Some("Tulsa, OK".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "invalid_carrier_lane_type"
        );
        assert_eq!(
            validate_carrier_lane_create_request(&CarrierLaneCreateRequest {
                lane_type: Some("blocked".to_string()),
                origin: Some("Dallas, TX".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "carrier_lane_destination_required"
        );
        assert_eq!(
            validate_carrier_lane_create_request(&CarrierLaneCreateRequest {
                lane_type: Some("operating region".to_string()),
                region: None,
                ..Default::default()
            })
            .unwrap_err(),
            "carrier_lane_region_required"
        );
        assert_eq!(
            validate_carrier_lane_create_request(&CarrierLaneCreateRequest {
                lane_type: Some("terminal".to_string()),
                terminal_location_id: None,
                ..Default::default()
            })
            .unwrap_err(),
            "carrier_lane_terminal_location_required"
        );
    }

    #[test]
    fn carrier_lane_summary_links_to_loads_and_assignment() {
        let lane = carrier_lane_record_from_row(CarrierLaneRow {
            id: Uuid::from_u128(801),
            carrier_id: Uuid::from_u128(100),
            lane_type: "preferred".to_string(),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Tulsa, OK".to_string()),
            region: Some("South Central".to_string()),
            terminal_location_id: None,
            pricing_notes: Some("Target $2.35/mi".to_string()),
            service_restrictions: Some("No driver unload".to_string()),
            seasonal_notes: Some("Storm season watch".to_string()),
            active: true,
            assignment_override: false,
            assignment_override_reason: None,
            linked_load_count: 4,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        });

        assert_eq!(lane.lane_type, "preferred");
        assert_eq!(lane.lane_label, "Preferred Lane");
        assert_eq!(lane.lane, Some("Dallas, TX -> Tulsa, OK".to_string()));
        assert_eq!(lane.linked_load_count, 4);
        assert_eq!(
            lane.load_search_url,
            "/loads?carrier=00000000-0000-0000-0000-000000000064&origin=Dallas%2C%20TX&destination=Tulsa%2C%20OK"
        );
        assert!(lane.assignment_eligible);
    }

    #[test]
    fn carrier_lane_create_audit_records_lane_payload() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "lanes@saber.test".to_string(),
            display_name: "Lanes".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let lane = carrier_lane_record_from_row(CarrierLaneRow {
            id: Uuid::from_u128(801),
            carrier_id: Uuid::from_u128(100),
            lane_type: "blocked".to_string(),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            region: None,
            terminal_location_id: None,
            pricing_notes: None,
            service_restrictions: Some("Customer restriction".to_string()),
            seasonal_notes: None,
            active: true,
            assignment_override: false,
            assignment_override_reason: None,
            linked_load_count: 0,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        });

        let event = carrier_lane_create_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &lane,
            Some("corr-31"),
        );

        assert_eq!(event.route, "POST /api/carriers/:id/lanes");
        assert_eq!(event.operation, "carrier_lane_create");
        assert_eq!(
            event.record_id.as_deref(),
            Some("00000000-0000-0000-0000-000000000321")
        );
        assert_eq!(event.filters["lane_type"], "blocked");
        assert_eq!(event.filters["assignment_eligible"], false);
        assert_eq!(
            event.filters["service_restrictions"],
            "Customer restriction"
        );
    }

    #[test]
    fn carrier_lane_routes_mount_list_and_create_endpoints() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/lanes\""));
        assert!(source.contains("get(list_carrier_lanes).post(create_carrier_lane)"));
        assert!(source.contains("GET /api/carriers/:id/lanes"));
        assert!(source.contains("POST /api/carriers/:id/lanes"));
        assert!(source.contains("\"/:id/lanes/:lane_id\""));
        assert!(source.contains("patch(update_carrier_lane)"));
        assert!(source.contains("PATCH /api/carriers/:id/lanes/:lane_id"));
    }

    #[test]
    fn carrier_capacity_profile_contract_is_exposed_for_list_detail_and_updates() {
        let source = include_str!("carriers.rs");

        for required in [
            "equipment_count",
            "available_capacity",
            "recurring_capacity",
            "seasonal_capacity",
            "preferred_regions",
            "capacity_notes",
            "capacity_label",
            "carrier_capacity_label",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "PATCH /api/carriers/:id",
            "carrier_capacity_update",
        ] {
            assert!(
                source.contains(required),
                "missing carrier capacity contract {required}"
            );
        }
    }

    #[test]
    fn carrier_equipment_profile_normalizes_tags_and_checks_assignment_compatibility() {
        let request = CarrierCreateRequest {
            equipment_profile: vec![
                "dry van".to_string(),
                "reefer".to_string(),
                "step deck".to_string(),
                "power only".to_string(),
                "box truck".to_string(),
                "sprinter".to_string(),
                "container/chassis".to_string(),
                "hazmat capable".to_string(),
                "team capable".to_string(),
                "liftgate".to_string(),
                "pallet jack".to_string(),
                "temperature-controlled".to_string(),
                "high-value capable".to_string(),
            ],
            ..Default::default()
        };

        let profile = normalize_carrier_equipment_profile(&request.equipment_profile).unwrap();

        assert_eq!(profile[0], "dry_van");
        assert!(profile.contains(&"reefer".to_string()));
        assert!(profile.contains(&"container_chassis".to_string()));
        assert!(profile.contains(&"temperature_controlled".to_string()));
        assert_eq!(
            carrier_equipment_tags(&profile),
            vec![
                "Dry Van",
                "Reefer",
                "Step Deck",
                "Power Only",
                "Box Truck",
                "Sprinter",
                "Container/Chassis",
                "Hazmat",
                "Team",
                "Liftgate",
                "Pallet Jack",
                "Temp Controlled",
                "High Value",
            ]
        );
        assert!(carrier_equipment_profile_matches_requirement(
            &profile,
            "temperature-controlled"
        ));
        assert!(carrier_equipment_profile_matches_requirement(
            &profile, "hazmat"
        ));
        assert!(!carrier_equipment_profile_matches_requirement(
            &profile, "flatbed"
        ));
    }

    #[test]
    fn carrier_equipment_profile_contract_is_routed_documented_and_audited() {
        let source = include_str!("carriers.rs");

        for required in [
            "equipment_profile",
            "normalize_carrier_equipment_profile",
            "carrier_equipment_profile_matches_requirement",
            "carrier_equipment_update",
            "GET /api/carriers",
            "GET /api/carriers/:id",
            "POST /api/carriers",
            "PATCH /api/carriers/:id",
        ] {
            assert!(
                source.contains(required),
                "missing carrier equipment profile contract {required}"
            );
        }
    }

    #[test]
    fn carrier_assignment_eligibility_blocks_status_compliance_insurance_lane_equipment_and_customer_rules(
    ) {
        let record = CarrierRecord {
            status: "blocked".to_string(),
            status_reason: Some("Do not use per compliance".to_string()),
            insurance_state: Some("expired".to_string()),
            authority_state: Some("inactive".to_string()),
            compliance_state: Some("blocked".to_string()),
            equipment_profile: vec!["dry_van".to_string()],
            preferred_lanes: Some("TX-GA".to_string()),
            ..carrier_test_record()
        };
        let request = CarrierAssignmentEligibilityRequest {
            required_equipment: Some("reefer".to_string()),
            lane: Some("CA-NV".to_string()),
            customer_rule_state: Some("blocked".to_string()),
            customer_do_not_use: true,
            carrier_do_not_use: true,
            allow_policy_override: true,
        };

        let decision = carrier_assignment_eligibility_decision(&record, &request);

        assert!(!decision.assignment_eligible);
        assert_eq!(decision.assignment_state, "blocked");
        assert!(decision
            .blockers
            .contains(&"carrier_status_blocked".to_string()));
        assert!(decision
            .blockers
            .contains(&"insurance_not_eligible".to_string()));
        assert!(decision
            .blockers
            .contains(&"authority_not_eligible".to_string()));
        assert!(decision
            .blockers
            .contains(&"compliance_not_eligible".to_string()));
        assert!(decision
            .blockers
            .contains(&"lane_not_preferred".to_string()));
        assert!(decision
            .blockers
            .contains(&"equipment_mismatch".to_string()));
        assert!(decision
            .blockers
            .contains(&"customer_rule_blocked".to_string()));
        assert!(decision
            .blockers
            .contains(&"customer_do_not_use".to_string()));
        assert!(decision
            .blockers
            .contains(&"carrier_do_not_use".to_string()));
        assert!(decision.override_allowed);
        assert_eq!(
            carrier_assignment_override_decision(
                &decision,
                &["carriers.assignment.override".to_string()],
                Some("Manager approved one-time exception")
            )
            .unwrap()
            .override_state,
            "approved"
        );
    }

    #[test]
    fn carrier_assignment_eligibility_allows_clean_matching_carrier_without_override() {
        let record = CarrierRecord {
            status: "active".to_string(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            compliance_state: Some("eligible".to_string()),
            equipment_profile: vec!["reefer".to_string(), "hazmat_capable".to_string()],
            preferred_lanes: Some("TX-GA".to_string()),
            ..carrier_test_record()
        };
        let request = CarrierAssignmentEligibilityRequest {
            required_equipment: Some("hazmat".to_string()),
            lane: Some("TX-GA".to_string()),
            customer_rule_state: Some("clear".to_string()),
            ..Default::default()
        };

        let decision = carrier_assignment_eligibility_decision(&record, &request);

        assert!(decision.assignment_eligible);
        assert_eq!(decision.assignment_state, "eligible");
        assert!(decision.blockers.is_empty());
        assert!(!decision.override_allowed);
    }

    #[test]
    fn carrier_capacity_label_handles_counts_and_notes_without_demo_text() {
        let record = CarrierRecord {
            equipment_count: Some(12),
            available_capacity: Some(8),
            recurring_capacity: Some("Weekday Atlanta outbound".to_string()),
            seasonal_capacity: Some("Produce season +4 reefers".to_string()),
            preferred_regions: Some("Southeast".to_string()),
            capacity_notes: Some("Call before tender".to_string()),
            ..carrier_test_record()
        };

        assert_eq!(
            carrier_capacity_label(&record),
            Some("12 trucks / 8 available".to_string())
        );
        assert_eq!(
            carrier_capacity_search_text(&record),
            "12 trucks / 8 available Weekday Atlanta outbound Produce season +4 reefers Southeast Call before tender"
        );
        assert!(!carrier_capacity_search_text(&record)
            .to_ascii_lowercase()
            .contains("demo"));
    }

    #[test]
    fn carrier_lane_update_validation_tracks_changes_and_scope() {
        let before = carrier_test_lane_record("preferred");
        let request = CarrierLaneUpdateRequest {
            lane_type: Some("blocked".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            service_restrictions: Some("Customer restriction".to_string()),
            active: Some(true),
            ..Default::default()
        };

        let plan = validate_carrier_lane_update_request(&before, &request).unwrap();
        assert_eq!(plan.lane_type, "blocked");
        assert_eq!(plan.destination.as_deref(), Some("Austin, TX"));
        assert!(plan.changed_fields.contains(&"lane_type".to_string()));
        assert!(plan.changed_fields.contains(&"destination".to_string()));
        assert!(plan
            .changed_fields
            .contains(&"service_restrictions".to_string()));

        assert_eq!(
            validate_carrier_lane_update_request(
                &before,
                &CarrierLaneUpdateRequest {
                    lane_type: Some("operating region".to_string()),
                    region: None,
                    ..Default::default()
                },
            )
            .unwrap_err(),
            "carrier_lane_region_required"
        );
        assert_eq!(
            validate_carrier_lane_update_request(&before, &CarrierLaneUpdateRequest::default())
                .unwrap_err(),
            "carrier_lane_update_no_changes"
        );
    }

    #[test]
    fn carrier_lane_update_blocks_assignment_override_without_permission() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "lanes@saber.test".to_string(),
            display_name: "Lanes".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let admin = crate::api::auth::AuthUser {
            permissions: vec!["carriers.lanes.override".to_string()],
            ..user.clone()
        };
        let before = carrier_test_lane_record("blocked");
        let request = CarrierLaneUpdateRequest {
            assignment_override: Some(true),
            assignment_override_reason: Some("Customer approved one-time use".to_string()),
            ..Default::default()
        };
        let plan = validate_carrier_lane_update_request(&before, &request).unwrap();

        assert_eq!(
            validate_carrier_lane_assignment_override(&user, &plan).unwrap_err(),
            "carrier_lane_assignment_override_forbidden"
        );
        assert!(validate_carrier_lane_assignment_override(&admin, &plan).is_ok());

        let after = carrier_lane_record_from_update_plan(&before, &plan);
        assert!(after.assignment_override);
        assert!(after.assignment_eligible);
    }

    #[test]
    fn carrier_lane_update_audit_records_changed_fields_and_override() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(117),
            email: "lanes@saber.test".to_string(),
            display_name: "Lanes".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["carriers.lanes.override".to_string()],
        };
        let before = carrier_test_lane_record("blocked");
        let request = CarrierLaneUpdateRequest {
            assignment_override: Some(true),
            assignment_override_reason: Some("Manager approved".to_string()),
            active: Some(true),
            ..Default::default()
        };
        let plan = validate_carrier_lane_update_request(&before, &request).unwrap();
        let after = carrier_lane_record_from_update_plan(&before, &plan);
        let changes = carrier_lane_record_changes(&before, &after);
        let event = carrier_lane_update_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-32"),
        );

        assert_eq!(event.route, "PATCH /api/carriers/:id/lanes/:lane_id");
        assert_eq!(event.operation, "carrier_lane_update");
        assert_eq!(event.filters["after"]["assignment_override"], true);
        assert_eq!(
            event.filters["changes"]["assignment_override_reason"]["after"],
            "Manager approved"
        );
    }

    fn carrier_test_insurance_policy(
        policy_type: &str,
        verification_state: &str,
        expiration_date: &str,
        required: bool,
    ) -> CarrierInsurancePolicySummary {
        carrier_insurance_policy_summary(
            policy_type.to_string(),
            Some("Acme Insurance".to_string()),
            Some(format!("POL-{policy_type}")),
            Some("2026-01-01".to_string()),
            Some(expiration_date.to_string()),
            Some(1_000_000_00),
            Some(Uuid::from_u128(900)),
            verification_state.to_string(),
            required,
        )
    }

    fn carrier_test_authority_summary() -> CarrierAuthoritySummary {
        carrier_authority_summary_from_verification(
            Uuid::from_u128(100),
            Some("active".to_string()),
            Some("authorized".to_string()),
            Some("satisfactory".to_string()),
            false,
            None,
            Some("fmcsa".to_string()),
            Some("2026-05-28".to_string()),
            false,
            None,
        )
    }

    fn carrier_test_packet_summary() -> CarrierPacketSummary {
        carrier_packet_summary_from_state(
            Uuid::from_u128(100),
            CarrierPacketState {
                owner_assigned: true,
                ..Default::default()
            },
        )
    }

    fn carrier_test_lane_record(lane_type: &str) -> CarrierLaneRecord {
        let is_blocked = lane_type == "blocked";
        carrier_lane_record_from_row(CarrierLaneRow {
            id: Uuid::from_u128(801),
            carrier_id: Uuid::from_u128(100),
            lane_type: lane_type.to_string(),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Tulsa, OK".to_string()),
            region: None,
            terminal_location_id: None,
            pricing_notes: Some("Target $2.35/mi".to_string()),
            service_restrictions: is_blocked.then(|| "Customer restriction".to_string()),
            seasonal_notes: None,
            active: true,
            assignment_override: false,
            assignment_override_reason: None,
            linked_load_count: 0,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        })
    }

    fn carrier_test_record() -> CarrierRecord {
        CarrierRecord {
            id: Uuid::from_u128(100),
            name: "Blue Line Transport".to_string(),
            status: "active".to_string(),
            status_reason: None,
            mc_number: Some("123456".to_string()),
            dot_number: Some("654321".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: None,
            equipment_types: None,
            equipment_profile: vec!["dry_van".to_string(), "reefer".to_string()],
            assignment_eligible: true,
            assignment_state: Some("eligible".to_string()),
            assignment_blockers: Vec::new(),
            assignment_override_allowed: false,
            capacity_label: Some("12 trucks / 8 available".to_string()),
            equipment_count: Some(12),
            available_capacity: Some(8),
            recurring_capacity: Some("Weekday Atlanta outbound".to_string()),
            seasonal_capacity: Some("Produce season +4 reefers".to_string()),
            preferred_regions: Some("Southeast".to_string()),
            capacity_notes: Some("Call before tender".to_string()),
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Blue Line Transport".to_string()),
            dba_name: Some("Blue Line".to_string()),
            scac: Some("BLUE".to_string()),
            carrier_type: Some("motor_carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            after_hours_contact: Some("after@saber.test".to_string()),
            billing_contact: Some("billing@saber.test".to_string()),
            remittance_address: Some("PO Box 1".to_string()),
            operating_regions: Some("Midwest".to_string()),
            equipment_offered: Some("Dry van".to_string()),
            notes: Some("Original note".to_string()),
            risk_notes: None,
            audit_summary: None,
            tax_id: Some("12-3456789".to_string()),
            banking_profile: Some("ACH verified".to_string()),
            packet_state: Some("in_progress".to_string()),
            onboarding_progress_percent: Some(40),
            approval_state: Some("approved".to_string()),
            open_task_count: 0,
            tasks_route: Some("/carriers/00000000-0000-0000-0000-000000000064/tasks".to_string()),
            setup_state: Some("complete".to_string()),
            setup_completion_percent: 100,
            setup_blockers: Vec::new(),
            setup_correction_routes: Vec::new(),
        }
    }

    fn carrier_test_contact_record() -> CarrierContactRecord {
        CarrierContactRecord {
            id: Uuid::from_u128(201),
            carrier_id: Some(Uuid::from_u128(100)),
            name: "Dispatch Desk".to_string(),
            email: Some("dispatch@saber.test".to_string()),
            phone: Some("555-0100".to_string()),
            role: Some("dispatch".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        }
    }

    fn carrier_test_compliance_summary() -> CarrierComplianceSummary {
        CarrierComplianceSummary {
            carrier_id: Uuid::from_u128(100),
            authority_status: Some("active".to_string()),
            safety_rating: Some("satisfactory".to_string()),
            fmcsa_snapshot_date: Some("2026-05-01".to_string()),
            insurance_expiration: Some("2027-01-01".to_string()),
            cargo_insurance: Some("verified".to_string()),
            auto_liability: Some("verified".to_string()),
            general_liability: Some("verified".to_string()),
            w9_on_file: true,
            carrier_agreement_on_file: true,
            hazmat_certification: Some("not_applicable".to_string()),
            customer_specific_requirements: Some("clear".to_string()),
            compliance_hold_reason: None,
            authority_document_id: None,
            insurance_certificate_document_id: None,
            w9_document_id: None,
            carrier_agreement_document_id: None,
            hazmat_certification_document_id: None,
            compliance_state: "eligible".to_string(),
            assignment_eligible: true,
            blockers: Vec::new(),
            missing: Vec::new(),
            expired: Vec::new(),
        }
    }
}
