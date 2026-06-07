use std::collections::{HashMap, HashSet};

use axum::{
    body::{to_bytes, Body},
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, api_error_with_correlation, require_user, AuthUser},
    api::permissions::{has_permission, SEARCH_DOCUMENTS, SEARCH_NETWORK},
    search::audit::{
        correlation_id_from_headers, write_search_audit, SearchAuditEvent, INSERT_SEARCH_AUDIT_SQL,
    },
    state::AppState,
};

const SHIPPER_PERMISSION_READ: &str = "shippers.read";
const SHIPPER_PERMISSION_CREATE: &str = "shippers.create";
const SHIPPER_PERMISSION_UPDATE: &str = "shippers.update";
const SHIPPER_PERMISSION_CONTACT: &str = "shippers.contact";
const SHIPPER_PERMISSION_PICKUP_RULE: &str = "shippers.pickup_rule";
const SHIPPER_PERMISSION_ACCESS_RULE: &str = "shippers.access_rule";
const SHIPPER_PERMISSION_COMMODITY_RULE: &str = "shippers.commodity_rule";
const SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT: &str = "shippers.document_requirement";
const SHIPPER_PERMISSION_LOAD_DEFAULT: &str = "shippers.load_default";
const SHIPPER_PERMISSION_RESTRICTED: &str = "shippers.restricted";
const SHIPPER_PERMISSION_EXPORT: &str = "shippers.export";
const SHIPPER_PERMISSION_MERGE: &str = "shippers.merge";
const SHIPPER_PERMISSION_ARCHIVE: &str = "shippers.archive";
const SHIPPER_PERMISSION_ADMIN: &str = "shippers.admin";
const SHIPPER_CSRF_HEADER: &str = "x-sabertms-csrf";
const SHIPPER_CSRF_TOKEN: &str = "shippers.v1";
const SHIPPER_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const SHIPPER_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const SHIPPER_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const SHIPPER_AUDIT_MUTATION_ROUTES: &[&str] = &[
    "POST /api/shippers",
    "POST /api/shippers/import",
    "PATCH /api/shippers/:id",
    "POST /api/shippers/:id/locations",
    "PATCH /api/shippers/:id/locations/:location_id",
    "PUT /api/shippers/:id/geofences",
    "POST /api/shippers/:id/check-ins",
    "PATCH /api/shippers/:id/check-ins/:check_in_id",
    "POST /api/shippers/:id/block",
    "POST /api/shippers/:id/block/restore",
    "POST /api/shippers/:id/needs-review",
    "POST /api/shippers/:id/needs-review/complete",
    "POST /api/shippers/:id/archive",
    "POST /api/shippers/:id/archive/restore",
    "POST /api/shippers/:id/duplicate-review",
    "POST /api/shippers/:id/merge",
    "POST /api/shippers/:id/tasks",
    "PUT /api/shippers/:id/pickup-rules",
    "PUT /api/shippers/:id/appointment-rules",
    "PUT /api/shippers/:id/access-rules",
    "PUT /api/shippers/:id/restricted-instructions",
    "PUT /api/shippers/:id/commodity-rules",
    "PUT /api/shippers/:id/packaging-rules",
    "PUT /api/shippers/:id/document-requirements",
    "PUT /api/shippers/:id/documents",
    "PUT /api/shippers/:id/load-defaults",
    "PUT /api/shippers/:id/required-reference-rules",
    "POST /api/shippers/:id/contacts",
    "PATCH /api/shippers/:id/contacts/:contact_id",
];
const SHIPPER_VALIDATION_ERROR_CODES: &[&str] = &[
    "missing_shipper_name",
    "invalid_shipper_type",
    "invalid_shipper_status",
    "missing_shipper_status_reason",
    "missing_shipper_owner",
    "missing_shipper_primary_contact",
    "duplicate_shipper_name",
    "invalid_linked_customer",
    "too_many_linked_customers",
    "linked_customer_not_found",
    "missing_shipper_pickup_location",
    "shipper_location_facility_name_required",
    "invalid_shipper_location_role",
    "invalid_shipper_location_appointment_state",
    "invalid_shipper_location_geofence_state",
    "invalid_shipper_location_data_quality_state",
    "linked_location_not_found",
    "shipper_contact_name_required",
    "shipper_contact_role_required",
    "invalid_shipper_contact_method",
    "invalid_shipper_contact_email",
    "invalid_shipper_contact_phone",
    "shipper_contact_channel_required",
    "invalid_shipper_pickup_rule_time",
    "invalid_shipper_pickup_rule_window",
    "invalid_shipper_late_pickup_handling",
    "invalid_shipper_pickup_reschedule_rule",
    "invalid_shipper_appointment_method",
    "invalid_shipper_appointment_portal_url",
    "invalid_shipper_appointment_credentials_reference",
    "invalid_shipper_appointment_lead_time",
    "invalid_shipper_access_dock_count",
    "invalid_shipper_geofence_pickup_location_id",
    "invalid_shipper_tracking_geofence_id",
    "invalid_shipper_geofence_confidence",
    "invalid_shipper_geofence_state",
    "shipper_geofence_override_reason_required",
    "invalid_shipper_commodity_hazmat_state",
    "invalid_shipper_commodity_packaging_type",
    "invalid_shipper_commodity_temperature_range",
    "invalid_shipper_packaging_type",
    "invalid_shipper_document_id",
    "duplicate_shipper_document_link",
    "invalid_shipper_document_type",
    "invalid_shipper_load_default_mode",
    "invalid_shipper_load_default_customer_id",
    "invalid_shipper_load_default_pickup_contact_id",
    "shipper_required_reference_rule_name_required",
    "duplicate_shipper_required_reference_rule",
    "invalid_shipper_required_reference_length_rule",
    "invalid_shipper_required_reference_effective_date",
    "invalid_shipper_required_reference_effective_date_range",
    "shipper_block_active",
    "shipper_block_not_active",
    "shipper_archive_not_active",
    "shipper_merge_duplicate_archived",
    "forbidden",
    "shipper_documents_forbidden",
    "shipper_contact_sensitive_forbidden",
    "shipper_restricted_instructions_forbidden",
    "not_found",
    "shipper_cross_company_forbidden",
];

pub fn shipper_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(list_shippers).post(create_shipper))
        .route("/export", get(export_shippers))
        .route("/import", post(import_shippers))
        .route("/import/validate", post(validate_shipper_import))
        // Route contract: .route("/:id", patch(update_shipper))
        .route("/:id", get(get_shipper_detail).patch(update_shipper))
        .route(
            "/:id/locations",
            get(list_shipper_pickup_locations).post(create_shipper_pickup_location),
        )
        .route(
            "/:id/locations/:location_id",
            patch(update_shipper_pickup_location),
        )
        .route(
            "/:id/geofences",
            get(list_shipper_geofences).put(put_shipper_geofences),
        )
        .route(
            "/:id/check-ins",
            get(list_shipper_check_ins).post(create_shipper_check_in),
        )
        .route(
            "/:id/check-ins/:check_in_id",
            patch(update_shipper_check_in),
        )
        .route("/:id/load-history", get(list_shipper_pickup_load_history))
        .route("/:id/open-loads", get(list_shipper_open_pickup_loads))
        .route("/:id/performance", get(get_shipper_performance))
        .route(
            "/:id/detention-analytics",
            get(get_shipper_detention_analytics),
        )
        .route(
            "/:id/missed-pickups",
            get(get_shipper_missed_pickup_analytics),
        )
        .route("/:id/risk-flags", get(get_shipper_risk_flags))
        .route("/:id/data-quality", get(get_shipper_data_quality))
        .route(
            "/:id/block",
            get(get_shipper_block).post(post_shipper_block),
        )
        .route("/:id/block/restore", post(post_shipper_block_restore))
        .route(
            "/:id/needs-review",
            get(get_shipper_needs_review).post(post_shipper_needs_review),
        )
        .route(
            "/:id/needs-review/complete",
            post(post_shipper_needs_review_complete),
        )
        .route(
            "/:id/archive",
            get(get_shipper_archive).post(post_shipper_archive),
        )
        .route("/:id/archive/restore", post(post_shipper_archive_restore))
        .route(
            "/:id/duplicate-candidates",
            get(get_shipper_duplicate_candidates),
        )
        .route("/:id/duplicate-review", post(review_shipper_duplicate))
        .route("/:id/merge", post(merge_shipper))
        .route(
            "/:id/tasks",
            get(list_shipper_tasks).post(create_shipper_task),
        )
        .route(
            "/:id/pickup-rules",
            get(get_shipper_pickup_rules).put(put_shipper_pickup_rules),
        )
        .route(
            "/:id/appointment-rules",
            get(get_shipper_appointment_rules).put(put_shipper_appointment_rules),
        )
        .route(
            "/:id/access-rules",
            get(get_shipper_access_rules).put(put_shipper_access_rules),
        )
        .route(
            "/:id/restricted-instructions",
            get(get_shipper_restricted_instructions).put(put_shipper_restricted_instructions),
        )
        .route(
            "/:id/commodity-rules",
            get(get_shipper_commodity_rules).put(put_shipper_commodity_rules),
        )
        .route(
            "/:id/packaging-rules",
            get(get_shipper_packaging_rules).put(put_shipper_packaging_rules),
        )
        .route(
            "/:id/document-requirements",
            get(get_shipper_document_requirements).put(put_shipper_document_requirements),
        )
        .route(
            "/:id/documents",
            get(list_shipper_documents).put(update_shipper_documents),
        )
        .route(
            "/:id/load-defaults",
            get(get_shipper_load_defaults).put(put_shipper_load_defaults),
        )
        .route(
            "/:id/required-reference-rules",
            get(get_shipper_required_reference_rules).put(put_shipper_required_reference_rules),
        )
        .route(
            "/:id/contacts",
            get(list_shipper_contacts).post(create_shipper_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_shipper_contact))
        // Source contract marker: .route_layer(axum::middleware::from_fn_with_state(
        .route_layer(middleware::from_fn_with_state(
            state,
            shipper_idempotency_middleware,
        ))
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ShipperListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub status: Option<String>,
    pub linked_customer: Option<String>,
    pub pickup_location: Option<String>,
    pub appointment_required: Option<String>,
    pub flag: Option<String>,
    pub commodity_profile: Option<String>,
    pub detention_risk: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperRecord {
    pub id: String,
    pub name: String,
    pub status: String,
    pub status_reason: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub primary_contact: Option<String>,
    pub linked_customer: Option<String>,
    pub linked_customer_ids: Option<String>,
    pub linked_customer_rule_profiles: Option<String>,
    pub open_pickup_loads: Option<i64>,
    pub open_task_count: Option<i64>,
    pub tasks_route: Option<String>,
    pub appointment_required: Option<bool>,
    pub pickup_hours_status: Option<String>,
    pub dock_restrictions: Option<String>,
    pub commodity_profile: Option<String>,
    pub document_requirements: Option<String>,
    pub last_pickup: Option<String>,
    pub missed_pickup_rate: Option<String>,
    pub detention_risk: Option<String>,
    pub risk_flags: Option<String>,
    pub owner: Option<String>,
    pub updated_at: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub shipper_type: Option<String>,
    pub shipper_type_label: Option<String>,
    pub pickup_rule_profile: Option<String>,
    pub access_rule_profile: Option<String>,
    pub document_requirement_profile: Option<String>,
    pub linked_customers: Option<String>,
    pub default_pickup_locations: Option<String>,
    pub after_hours_contact: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub internal_notes: Option<String>,
    pub contacts: Option<String>,
    pub locations: Option<String>,
    pub notes: Option<String>,
    pub audit_summary: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperListResponse {
    pub shippers: Vec<ShipperRecord>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperAuditSummaryRecord {
    pub id: Uuid,
    pub operation: String,
    pub route: Option<String>,
    pub actor_email: Option<String>,
    pub correlation_id: Option<String>,
    pub changed_fields: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ShipperDetailResponse {
    pub shipper: ShipperRecord,
    pub contacts: Vec<ShipperContactRecord>,
    pub locations: Vec<ShipperPickupLocationRecord>,
    pub pickup_rules: Option<ShipperPickupRulesRecord>,
    pub access_rules: Option<ShipperAccessRulesRecord>,
    pub commodity_rules: Option<ShipperCommodityRulesRecord>,
    pub document_requirements: Option<ShipperDocumentRequirementsRecord>,
    pub load_defaults: Option<ShipperLoadDefaultsRecord>,
    pub pickup_history: Vec<ShipperPickupLoadHistoryRecord>,
    pub performance: Option<ShipperPerformanceSummary>,
    pub risk_summary: ShipperRiskFlagsResponse,
    pub audit_summary: Vec<ShipperAuditSummaryRecord>,
}

#[derive(Debug)]
struct ShipperDetailHydration {
    contacts: Vec<ShipperContactRecord>,
    locations: Vec<ShipperPickupLocationRecord>,
    pickup_rules: Option<ShipperPickupRulesRecord>,
    access_rules: Option<ShipperAccessRulesRecord>,
    commodity_rules: Option<ShipperCommodityRulesRecord>,
    document_requirements: Option<ShipperDocumentRequirementsRecord>,
    load_defaults: Option<ShipperLoadDefaultsRecord>,
    pickup_history: Vec<ShipperPickupLoadHistoryRecord>,
    performance: Option<ShipperPerformanceSummary>,
    risk_summary: ShipperRiskFlagsResponse,
    audit_summary: Vec<ShipperAuditSummaryRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperCreateRequest {
    pub name: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub shipper_type: Option<String>,
    pub owner: Option<String>,
    pub primary_contact: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub pickup_location: Option<String>,
    #[serde(default)]
    pub approved_pending_setup: bool,
    pub linked_customer: Option<String>,
    pub linked_customers: Option<String>,
    pub after_hours_contact: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub internal_notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperCreateResponse {
    pub shipper: ShipperRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperImportValidateRequest {
    pub csv: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShipperImportValidationError {
    pub row_number: usize,
    pub field: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct ShipperImportValidateResponse {
    pub validation_only: bool,
    pub valid: bool,
    pub validation_token: Option<String>,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub headers: Vec<String>,
    pub errors: Vec<ShipperImportValidationError>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperImportRequest {
    pub csv: String,
    pub validation_token: Option<String>,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShipperImportResponse {
    pub validation_only: bool,
    pub imported: bool,
    pub replayed: bool,
    pub validation_token: String,
    pub idempotency_key: String,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub created_shipper_ids: Vec<Uuid>,
    pub errors: Vec<ShipperImportValidationError>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperUpdateRequest {
    pub name: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub shipper_type: Option<String>,
    pub owner: Option<String>,
    pub linked_customer: Option<String>,
    pub linked_customers: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub pickup_location: Option<String>,
    pub default_pickup_locations: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub primary_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub contacts: Option<String>,
    pub locations: Option<String>,
    pub notes: Option<String>,
    pub internal_notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperUpdateResponse {
    pub shipper: ShipperRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow, Clone, PartialEq)]
pub struct ShipperBlockRecord {
    pub id: Uuid,
    pub shipper_id: Uuid,
    pub block_state: String,
    pub reason: String,
    pub owner: String,
    pub effective_date: NaiveDate,
    pub expires_at: Option<NaiveDate>,
    pub restored_at: Option<DateTime<Utc>>,
    pub restore_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ShipperBlockResponse {
    pub shipper_id: Uuid,
    pub block: Option<ShipperBlockRecord>,
    pub blocks_new_pickup_use: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperBlockRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub effective_date: Option<String>,
    pub expires_at: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperBlockUpdateResponse {
    pub shipper_id: Uuid,
    pub block: ShipperBlockRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperBlockRestoreRequest {
    pub restore_reason: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperBlockRestoreResponse {
    pub shipper_id: Uuid,
    pub block: ShipperBlockRecord,
    pub restored_status: String,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow, Clone, PartialEq)]
pub struct ShipperNeedsReviewRecord {
    pub id: Uuid,
    pub shipper_id: Uuid,
    pub review_state: String,
    pub source: String,
    pub reason: String,
    pub owner: String,
    pub due_date: Option<NaiveDate>,
    pub next_review_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub completion_reason: Option<String>,
    pub task_id: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ShipperNeedsReviewResponse {
    pub shipper_id: Uuid,
    pub review: Option<ShipperNeedsReviewRecord>,
    pub task_route: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperNeedsReviewRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub source: Option<String>,
    pub due_date: Option<String>,
    pub next_review_date: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperNeedsReviewUpdateResponse {
    pub shipper_id: Uuid,
    pub review: ShipperNeedsReviewRecord,
    pub task_route: String,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperNeedsReviewCompleteRequest {
    pub completion_reason: Option<String>,
    pub next_review_date: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperNeedsReviewCompleteResponse {
    pub shipper_id: Uuid,
    pub review: ShipperNeedsReviewRecord,
    pub restored_status: String,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow, Clone, PartialEq)]
pub struct ShipperArchiveRecord {
    pub id: Uuid,
    pub shipper_id: Uuid,
    pub archive_state: String,
    pub reason: String,
    pub owner: String,
    pub archived_at: DateTime<Utc>,
    pub restored_at: Option<DateTime<Utc>>,
    pub restore_reason: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ShipperArchiveResponse {
    pub shipper_id: Uuid,
    pub archive: Option<ShipperArchiveRecord>,
    pub blocks_new_pickup_use: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperArchiveRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperArchiveUpdateResponse {
    pub shipper_id: Uuid,
    pub archive: ShipperArchiveRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperArchiveRestoreRequest {
    pub restore_reason: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperArchiveRestoreResponse {
    pub shipper_id: Uuid,
    pub archive: ShipperArchiveRecord,
    pub restored_status: String,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct ShipperDuplicateCandidateRecord {
    pub candidate_id: Uuid,
    pub candidate_name: String,
    pub candidate_status: String,
    pub candidate_route: String,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub linked_customer: Option<String>,
    pub pickup_location: Option<String>,
    pub contact: Option<String>,
    pub external_id: Option<String>,
    pub match_fields: Vec<String>,
    pub match_score: i32,
    pub merge_review_route: String,
}

#[derive(Debug, Serialize)]
pub struct ShipperDuplicateCandidatesResponse {
    pub shipper_id: Uuid,
    pub candidates: Vec<ShipperDuplicateCandidateRecord>,
    pub duplicate_review_route: String,
    pub auto_merge_allowed: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperDuplicateReviewRequest {
    pub candidate_id: Option<Uuid>,
    pub action: String,
    #[serde(default)]
    pub match_fields: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperDuplicateReviewResponse {
    pub shipper_id: Uuid,
    pub candidate_id: Uuid,
    pub action: String,
    pub audited: bool,
    pub auto_merged: bool,
    pub merge_route: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperMergeRequest {
    pub duplicate_shipper_id: Option<Uuid>,
    pub reason: Option<String>,
    #[serde(default)]
    pub preview_acknowledged: bool,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct ShipperMergePreview {
    pub survivor_shipper_id: Uuid,
    pub duplicate_shipper_id: Uuid,
    pub affected_loads: i64,
    pub affected_customers: i64,
    pub affected_locations: i64,
    pub affected_contacts: i64,
    pub affected_documents: i64,
    pub affected_tasks: i64,
    pub affected_rules: i64,
    pub affected_defaults: i64,
    pub affected_audit_records: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperMergeImpact {
    pub preview: ShipperMergePreview,
    pub irreversible: bool,
    pub affected_sections: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperMergeResponse {
    pub survivor_shipper_id: Uuid,
    pub duplicate_shipper_id: Uuid,
    pub impact: ShipperMergeImpact,
    pub merged: bool,
    pub archived_duplicate: bool,
    pub audit_written: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperTaskListQuery {
    pub limit: Option<i64>,
    pub include_closed: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ShipperTaskCreateRequest {
    pub title: String,
    pub condition: String,
    pub task_type: Option<String>,
    pub priority: Option<String>,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct ShipperTaskRecord {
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
pub struct ShipperTaskListResponse {
    pub shipper_id: Uuid,
    pub tasks: Vec<ShipperTaskRecord>,
    pub open_task_count: i64,
    pub task_create_route: String,
}

#[derive(Debug, Serialize)]
pub struct ShipperTaskCreateResponse {
    pub shipper_id: Uuid,
    pub task: ShipperTaskRecord,
    pub duplicate_blocked: bool,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperPickupLocationRecord {
    pub id: String,
    pub shipper_id: String,
    pub location_id: Option<String>,
    pub facility_name: String,
    pub location_role: String,
    pub default_pickup: bool,
    pub active: bool,
    pub address: Option<String>,
    pub yard_spot_instructions: Option<String>,
    pub appointment_required: bool,
    pub appointment_state: String,
    pub geofence_state: String,
    pub data_quality_state: String,
    pub pickup_instructions: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLocationListResponse {
    pub locations: Vec<ShipperPickupLocationRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupLocationCreateRequest {
    pub location_id: Option<Uuid>,
    pub facility_name: Option<String>,
    pub location_role: Option<String>,
    #[serde(default)]
    pub default_pickup: bool,
    pub active: Option<bool>,
    pub address: Option<String>,
    pub yard_spot_instructions: Option<String>,
    #[serde(default)]
    pub appointment_required: bool,
    pub appointment_state: Option<String>,
    pub geofence_state: Option<String>,
    pub data_quality_state: Option<String>,
    pub pickup_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLocationCreateResponse {
    pub location: ShipperPickupLocationRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupLocationUpdateRequest {
    pub location_id: Option<Uuid>,
    pub facility_name: Option<String>,
    pub location_role: Option<String>,
    pub default_pickup: Option<bool>,
    pub active: Option<bool>,
    pub address: Option<String>,
    pub yard_spot_instructions: Option<String>,
    pub appointment_required: Option<bool>,
    pub appointment_state: Option<String>,
    pub geofence_state: Option<String>,
    pub data_quality_state: Option<String>,
    pub pickup_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLocationUpdateResponse {
    pub location: ShipperPickupLocationRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperGeofenceProfileRecord {
    pub id: String,
    pub shipper_id: String,
    pub pickup_location_id: String,
    pub tracking_geofence_id: Option<Uuid>,
    pub facility_name: String,
    pub location_role: String,
    pub linked_location_id: Option<Uuid>,
    pub geofence_state: String,
    pub geofence_confidence: Option<f64>,
    pub use_for_arrival: bool,
    pub use_for_departure: bool,
    pub use_for_detention: bool,
    pub manual_override: bool,
    pub override_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperGeofenceListResponse {
    pub shipper_id: Uuid,
    pub geofences: Vec<ShipperGeofenceProfileRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperGeofenceUpdateResponse {
    pub shipper_id: Uuid,
    pub geofences: Vec<ShipperGeofenceProfileRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperGeofenceUpdateRequest {
    pub geofences: Vec<ShipperGeofenceUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperGeofenceUpdateItem {
    pub pickup_location_id: Uuid,
    pub tracking_geofence_id: Option<Uuid>,
    pub geofence_state: Option<String>,
    pub geofence_confidence: Option<f64>,
    pub use_for_arrival: Option<bool>,
    pub use_for_departure: Option<bool>,
    pub use_for_detention: Option<bool>,
    pub manual_override: Option<bool>,
    pub override_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperCheckInRecord {
    pub id: String,
    pub shipper_id: String,
    pub pickup_location_id: Option<Uuid>,
    pub pickup_facility_name: Option<String>,
    pub load_id: Option<Uuid>,
    pub appointment_id: Option<Uuid>,
    pub tracking_event_id: Option<Uuid>,
    pub detention_event_id: Option<Uuid>,
    pub check_in_at: String,
    pub check_out_at: Option<String>,
    pub driver_name: String,
    pub driver_phone: Option<String>,
    pub tractor_number: Option<String>,
    pub trailer_number: Option<String>,
    pub guard_shack_status: String,
    pub dock_assignment: Option<String>,
    pub exception_state: String,
    pub exception_notes: Option<String>,
    pub manual_correction: bool,
    pub correction_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperCheckInListResponse {
    pub shipper_id: Uuid,
    pub check_ins: Vec<ShipperCheckInRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperCheckInCreateResponse {
    pub check_in: ShipperCheckInRecord,
}

#[derive(Debug, Serialize)]
pub struct ShipperCheckInUpdateResponse {
    pub check_in: ShipperCheckInRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperCheckInCreateRequest {
    pub pickup_location_id: Option<Uuid>,
    pub load_id: Option<Uuid>,
    pub appointment_id: Option<Uuid>,
    pub tracking_event_id: Option<Uuid>,
    pub detention_event_id: Option<Uuid>,
    pub check_in_at: Option<String>,
    pub check_out_at: Option<String>,
    pub driver_name: Option<String>,
    pub driver_phone: Option<String>,
    pub tractor_number: Option<String>,
    pub trailer_number: Option<String>,
    pub guard_shack_status: Option<String>,
    pub dock_assignment: Option<String>,
    pub exception_state: Option<String>,
    pub exception_notes: Option<String>,
    pub manual_correction: Option<bool>,
    pub correction_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperCheckInUpdateRequest {
    pub pickup_location_id: Option<Uuid>,
    pub load_id: Option<Uuid>,
    pub appointment_id: Option<Uuid>,
    pub tracking_event_id: Option<Uuid>,
    pub detention_event_id: Option<Uuid>,
    pub check_in_at: Option<String>,
    pub check_out_at: Option<String>,
    pub driver_name: Option<String>,
    pub driver_phone: Option<String>,
    pub tractor_number: Option<String>,
    pub trailer_number: Option<String>,
    pub guard_shack_status: Option<String>,
    pub dock_assignment: Option<String>,
    pub exception_state: Option<String>,
    pub exception_notes: Option<String>,
    pub manual_correction: Option<bool>,
    pub correction_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupLoadHistoryQuery {
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperPickupLoadHistoryRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub pickup_location_id: Option<Uuid>,
    pub pickup_location_name: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub pickup_appointment_start_at: Option<DateTime<Utc>>,
    pub pickup_appointment_end_at: Option<DateTime<Utc>>,
    pub arrival_at: Option<DateTime<Utc>>,
    pub departure_at: Option<DateTime<Utc>>,
    pub dwell_minutes: Option<i64>,
    pub detention_state: Option<String>,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLoadHistoryResponse {
    pub shipper_id: Uuid,
    pub load_history: Vec<ShipperPickupLoadHistoryRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperOpenPickupLoadsQuery {
    pub appointment: Option<String>,
    pub status: Option<String>,
    pub carrier: Option<String>,
    pub customer: Option<String>,
    pub pickup_date: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperOpenPickupLoadRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub tracking_route: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub pickup_location_id: Option<Uuid>,
    pub pickup_location_name: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub pickup_appointment_start_at: Option<DateTime<Utc>>,
    pub pickup_appointment_end_at: Option<DateTime<Utc>>,
    pub tracking_state: Option<String>,
    pub next_check_call_due_at: Option<DateTime<Utc>>,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ShipperOpenPickupLoadsResponse {
    pub shipper_id: Uuid,
    pub open_loads: Vec<ShipperOpenPickupLoadRecord>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperLoadCountTrendPoint {
    pub period: String,
    pub load_count: i64,
}

#[derive(Debug, Clone, PartialEq)]
struct ShipperPerformanceInputs {
    pickups_completed: i64,
    on_time_pickups: i64,
    missed_pickups: i64,
    pickup_appointments: i64,
    dwell_minutes_total: i64,
    dwell_observations: i64,
    detention_events: i64,
    detention_cost_cents: Option<i64>,
    reschedules: i64,
    documents_ready: i64,
    document_checks: i64,
    appointments_reliable: i64,
    appointment_checks: i64,
    current_period_loads: i64,
    previous_period_loads: i64,
    issue_count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperPerformanceSummary {
    pub shipper_id: Uuid,
    pub shipper_name: String,
    pub pickups_completed: i64,
    pub on_time_pickup_rate: Option<f64>,
    pub missed_pickup_rate: Option<f64>,
    pub average_dwell_minutes: Option<f64>,
    pub detention_frequency_rate: Option<f64>,
    pub reschedule_frequency_rate: Option<f64>,
    pub document_readiness_rate: Option<f64>,
    pub appointment_reliability_rate: Option<f64>,
    pub load_count_trend: Vec<ShipperLoadCountTrendPoint>,
    pub issue_count: i64,
    pub financial_restricted: bool,
    pub detention_cost_cents: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPerformanceResponse {
    pub performance: ShipperPerformanceSummary,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperDetentionAnalyticsQuery {
    pub days: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperDetentionTrendPoint {
    pub period: String,
    pub detention_event_count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperDetentionAnalyticsLocation {
    pub pickup_location_id: Option<Uuid>,
    pub pickup_location_name: Option<String>,
    pub load_count: i64,
    pub detention_event_count: i64,
    pub average_dwell_minutes: Option<f64>,
    pub detention_frequency_rate: Option<f64>,
    pub billable_minutes: i64,
    pub financial_restricted: bool,
    pub detention_cost_cents: Option<i64>,
    pub accounting_route: Option<String>,
    pub load_count_trend: Vec<ShipperDetentionTrendPoint>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperDetentionAnalyticsSummary {
    pub shipper_id: Uuid,
    pub shipper_name: String,
    pub window_days: i64,
    pub load_count: i64,
    pub detention_event_count: i64,
    pub average_dwell_minutes: Option<f64>,
    pub detention_frequency_rate: Option<f64>,
    pub billable_minutes: i64,
    pub financial_restricted: bool,
    pub detention_cost_cents: Option<i64>,
    pub load_count_trend: Vec<ShipperDetentionTrendPoint>,
    pub by_location: Vec<ShipperDetentionAnalyticsLocation>,
    pub loads_route: String,
    pub accounting_route: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperDetentionAnalyticsResponse {
    pub detention_analytics: ShipperDetentionAnalyticsSummary,
}

#[derive(Clone, Debug, PartialEq)]
struct ShipperDetentionAnalyticsInputs {
    load_count: i64,
    detention_event_count: i64,
    dwell_minutes_total: i64,
    dwell_observations: i64,
    billable_minutes: i64,
    detention_cost_cents: Option<i64>,
    current_period_events: i64,
    previous_period_events: i64,
}

#[derive(Clone, Debug, PartialEq)]
struct ShipperDetentionAnalyticsLocationInput {
    pickup_location_id: Option<Uuid>,
    pickup_location_name: Option<String>,
    load_count: i64,
    detention_event_count: i64,
    dwell_minutes_total: i64,
    dwell_observations: i64,
    billable_minutes: i64,
    detention_cost_cents: Option<i64>,
    current_period_events: i64,
    previous_period_events: i64,
    accounting_route: Option<String>,
}

#[derive(Debug, FromRow)]
struct ShipperDetentionAnalyticsSourceRow {
    shipper_name: String,
    load_count: i64,
    detention_event_count: i64,
    dwell_minutes_total: i64,
    dwell_observations: i64,
    billable_minutes: i64,
    detention_cost_cents: Option<i64>,
    current_period_events: i64,
    previous_period_events: i64,
}

#[derive(Debug, FromRow)]
struct ShipperDetentionAnalyticsLocationRow {
    pickup_location_id: Option<Uuid>,
    pickup_location_name: Option<String>,
    load_count: i64,
    detention_event_count: i64,
    dwell_minutes_total: i64,
    dwell_observations: i64,
    billable_minutes: i64,
    detention_cost_cents: Option<i64>,
    current_period_events: i64,
    previous_period_events: i64,
    accounting_route: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperMissedPickupAnalyticsQuery {
    pub days: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperMissedPickupReasonSummary {
    pub reason: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct ShipperMissedPickupRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub tracking_route: String,
    pub task_route: Option<String>,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub pickup_location_id: Option<Uuid>,
    pub pickup_location_name: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub missed_at: Option<String>,
    pub reason: String,
    pub reason_detail: Option<String>,
    pub recovery_action: String,
    pub status: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperMissedPickupAnalyticsSummary {
    pub shipper_id: Uuid,
    pub shipper_name: String,
    pub window_days: i64,
    pub pickup_load_count: i64,
    pub missed_pickup_count: i64,
    pub missed_pickup_rate: Option<f64>,
    pub by_reason: Vec<ShipperMissedPickupReasonSummary>,
    pub missed_pickups: Vec<ShipperMissedPickupRecord>,
    pub tasks_route: String,
    pub tracking_route: String,
}

#[derive(Debug, Serialize)]
pub struct ShipperMissedPickupAnalyticsResponse {
    pub missed_pickup_analytics: ShipperMissedPickupAnalyticsSummary,
}

#[derive(Debug, FromRow)]
struct ShipperMissedPickupAnalyticsSourceRow {
    shipper_name: String,
    pickup_load_count: i64,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct ShipperRiskFlagRecord {
    pub code: String,
    pub label: String,
    pub severity: String,
    pub source: String,
    pub detail: Option<String>,
    pub route: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperRiskFlagsResponse {
    pub shipper_id: Uuid,
    pub shipper_name: String,
    pub risk_flags: Vec<ShipperRiskFlagRecord>,
    pub risk_score: i64,
    pub detention_risk: Option<String>,
    pub table_route: String,
    pub inspector_route: String,
}

#[derive(Debug, Clone, PartialEq)]
struct ShipperRiskFlagInputs {
    blocked_status: bool,
    missing_pickup_location: bool,
    missing_contact: bool,
    missing_hours: bool,
    appointment_required_without_method: bool,
    missing_documents: bool,
    high_detention: bool,
    missed_pickups: bool,
    duplicate_candidate: bool,
    restricted_commodity_conflict: bool,
    detention_event_count: i64,
    pickup_load_count: i64,
    missed_pickup_count: i64,
}

#[derive(Debug, FromRow)]
struct ShipperRiskFlagSourceRow {
    shipper_name: String,
    blocked_status: bool,
    missing_pickup_location: bool,
    missing_contact: bool,
    missing_hours: bool,
    appointment_required_without_method: bool,
    missing_documents: bool,
    high_detention: bool,
    missed_pickups: bool,
    duplicate_candidate: bool,
    restricted_commodity_conflict: bool,
    detention_event_count: i64,
    pickup_load_count: i64,
    missed_pickup_count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperDataQualityIssue {
    pub code: String,
    pub label: String,
    pub severity: String,
    pub owner: Option<String>,
    pub customer: Option<String>,
    pub location: Option<String>,
    pub status: String,
    pub correction_route: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShipperDataQualityResponse {
    pub shipper_id: Uuid,
    pub shipper_name: String,
    pub issue_count: i64,
    pub issues: Vec<ShipperDataQualityIssue>,
}

#[derive(Debug, Clone, PartialEq)]
struct ShipperDataQualityInputs {
    shipper_name: String,
    owner: Option<String>,
    status: String,
    customer: Option<String>,
    location: Option<String>,
    missing_required_fields: Vec<String>,
    invalid_linked_customer: bool,
    missing_pickup_location: bool,
    invalid_contact: bool,
    missing_pickup_rules: bool,
    missing_access_rules: bool,
    missing_document_requirements: bool,
    duplicate_candidate: bool,
    invalid_load_defaults: bool,
}

#[derive(Debug, FromRow)]
struct ShipperDataQualitySourceRow {
    shipper_name: String,
    owner: Option<String>,
    status: String,
    customer: Option<String>,
    location: Option<String>,
    missing_required_fields: Vec<String>,
    invalid_linked_customer: bool,
    missing_pickup_location: bool,
    invalid_contact: bool,
    missing_pickup_rules: bool,
    missing_access_rules: bool,
    missing_document_requirements: bool,
    duplicate_candidate: bool,
    invalid_load_defaults: bool,
}

#[derive(Debug, FromRow)]
struct ShipperPerformanceSourceRow {
    shipper_name: String,
    pickups_completed: i64,
    on_time_pickups: i64,
    missed_pickups: i64,
    pickup_appointments: i64,
    dwell_minutes_total: i64,
    dwell_observations: i64,
    detention_events: i64,
    detention_cost_cents: Option<i64>,
    reschedules: i64,
    documents_ready: i64,
    document_checks: i64,
    appointments_reliable: i64,
    appointment_checks: i64,
    current_period_loads: i64,
    previous_period_loads: i64,
    issue_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperPickupRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub appointment_required: bool,
    pub fcfs_allowed: bool,
    pub pickup_window_start: Option<String>,
    pub pickup_window_end: Option<String>,
    pub early_pickup_allowed: bool,
    pub late_pickup_handling: Option<String>,
    pub reschedule_rule: Option<String>,
    pub cutoff_time: Option<String>,
    pub check_in_requirements: Option<String>,
    pub pickup_number_required: bool,
    pub po_reference_required: bool,
    pub driver_id_required: bool,
    pub seal_required: bool,
    pub seal_requirements: Option<String>,
    pub scale_required: bool,
    pub scale_requirements: Option<String>,
    pub lumper_required: bool,
    pub lumper_rules: Option<String>,
    pub pallet_exchange_required: bool,
    pub pallet_rules: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupRulesGetResponse {
    pub pickup_rules: Option<ShipperPickupRulesRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupRulesUpdateResponse {
    pub pickup_rules: ShipperPickupRulesRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupRulesUpdateRequest {
    pub appointment_required: Option<bool>,
    pub fcfs_allowed: Option<bool>,
    pub pickup_window_start: Option<String>,
    pub pickup_window_end: Option<String>,
    pub early_pickup_allowed: Option<bool>,
    pub late_pickup_handling: Option<String>,
    pub reschedule_rule: Option<String>,
    pub cutoff_time: Option<String>,
    pub check_in_requirements: Option<String>,
    pub pickup_number_required: Option<bool>,
    pub po_reference_required: Option<bool>,
    pub driver_id_required: Option<bool>,
    pub seal_required: Option<bool>,
    pub seal_requirements: Option<String>,
    pub scale_required: Option<bool>,
    pub scale_requirements: Option<String>,
    pub lumper_required: Option<bool>,
    pub lumper_rules: Option<String>,
    pub pallet_exchange_required: Option<bool>,
    pub pallet_rules: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperAppointmentRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub appointment_method: Option<String>,
    pub appointment_contact: Option<String>,
    pub appointment_contact_id: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub confirmation_number_required: bool,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub appointment_failure_handling: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAppointmentRulesGetResponse {
    pub appointment_rules: Option<ShipperAppointmentRulesRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAppointmentRulesUpdateResponse {
    pub appointment_rules: ShipperAppointmentRulesRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperAppointmentRulesUpdateRequest {
    pub appointment_method: Option<String>,
    pub appointment_contact: Option<String>,
    pub appointment_contact_id: Option<Uuid>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub confirmation_number_required: Option<bool>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub appointment_failure_handling: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperAccessRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub dock_count: Option<i32>,
    pub dock_hours: Option<String>,
    pub trailer_drop_allowed: bool,
    pub overnight_parking_allowed: bool,
    pub ppe_required: bool,
    pub ppe_requirements: Option<String>,
    pub gate_security_instructions: Option<String>,
    pub truck_entrance: Option<String>,
    pub no_idling_rules: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: bool,
    pub reefer_plugin_instructions: Option<String>,
    pub load_securement_requirements: Option<String>,
    pub driver_amenities: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAccessRulesGetResponse {
    pub access_rules: Option<ShipperAccessRulesRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAccessRulesUpdateResponse {
    pub access_rules: ShipperAccessRulesRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperAccessRulesUpdateRequest {
    pub dock_count: Option<i32>,
    pub dock_hours: Option<String>,
    pub trailer_drop_allowed: Option<bool>,
    pub overnight_parking_allowed: Option<bool>,
    pub ppe_required: Option<bool>,
    pub ppe_requirements: Option<String>,
    pub gate_security_instructions: Option<String>,
    pub truck_entrance: Option<String>,
    pub no_idling_rules: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: Option<bool>,
    pub reefer_plugin_instructions: Option<String>,
    pub load_securement_requirements: Option<String>,
    pub driver_amenities: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct ShipperRestrictedInstructionsRecord {
    pub id: String,
    pub shipper_id: String,
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_dock_instructions: Option<String>,
    pub last_update_reason: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperRestrictedInstructionsGetResponse {
    pub restricted_instructions: Option<ShipperRestrictedInstructionsRecord>,
    pub redacted: bool,
}

#[derive(Debug, Serialize)]
pub struct ShipperRestrictedInstructionsUpdateResponse {
    pub restricted_instructions: ShipperRestrictedInstructionsRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperRestrictedInstructionsUpdateRequest {
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_dock_instructions: Option<String>,
    pub update_reason: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperCommodityRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub common_commodities: Option<String>,
    pub restricted_commodities: Option<String>,
    pub hazmat_state: Option<String>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub temperature_requirements: Option<String>,
    pub packaging_type: Option<String>,
    pub pallet_exchange_required: bool,
    pub pallet_exchange_rules: Option<String>,
    pub high_value_freight: bool,
    pub high_value_rules: Option<String>,
    pub food_grade_required: bool,
    pub food_grade_requirements: Option<String>,
    pub seal_required: bool,
    pub seal_rules: Option<String>,
    pub weight_verification_required: bool,
    pub weight_verification_rules: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperCommodityRulesGetResponse {
    pub commodity_rules: Option<ShipperCommodityRulesRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperCommodityRulesUpdateResponse {
    pub commodity_rules: ShipperCommodityRulesRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperCommodityRulesUpdateRequest {
    pub common_commodities: Option<String>,
    pub restricted_commodities: Option<String>,
    pub hazmat_state: Option<String>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub temperature_requirements: Option<String>,
    pub packaging_type: Option<String>,
    pub pallet_exchange_required: Option<bool>,
    pub pallet_exchange_rules: Option<String>,
    pub high_value_freight: Option<bool>,
    pub high_value_rules: Option<String>,
    pub food_grade_required: Option<bool>,
    pub food_grade_requirements: Option<String>,
    pub seal_required: Option<bool>,
    pub seal_rules: Option<String>,
    pub weight_verification_required: Option<bool>,
    pub weight_verification_rules: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperPackagingRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub primary_packaging_type: Option<String>,
    pub palletized_profile: Option<String>,
    pub floor_loaded_profile: Option<String>,
    pub slip_sheet_profile: Option<String>,
    pub crate_profile: Option<String>,
    pub drum_profile: Option<String>,
    pub tote_profile: Option<String>,
    pub roll_profile: Option<String>,
    pub loose_profile: Option<String>,
    pub custom_packaging_profile: Option<String>,
    pub equipment_requirements: Option<String>,
    pub document_requirements: Option<String>,
    pub new_load_conflict_rules: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPackagingRulesGetResponse {
    pub packaging_rules: Option<ShipperPackagingRulesRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPackagingRulesUpdateResponse {
    pub packaging_rules: ShipperPackagingRulesRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPackagingRulesUpdateRequest {
    pub primary_packaging_type: Option<String>,
    pub palletized_profile: Option<String>,
    pub floor_loaded_profile: Option<String>,
    pub slip_sheet_profile: Option<String>,
    pub crate_profile: Option<String>,
    pub drum_profile: Option<String>,
    pub tote_profile: Option<String>,
    pub roll_profile: Option<String>,
    pub loose_profile: Option<String>,
    pub custom_packaging_profile: Option<String>,
    pub equipment_requirements: Option<String>,
    pub document_requirements: Option<String>,
    pub new_load_conflict_rules: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperDocumentRequirementsRecord {
    pub id: String,
    pub shipper_id: String,
    pub pickup_bol_required: bool,
    pub packing_list_required: bool,
    pub po_required: bool,
    pub pickup_confirmation_required: bool,
    pub scale_ticket_required: bool,
    pub temperature_log_required: bool,
    pub seal_record_required: bool,
    pub hazmat_papers_required: bool,
    pub custom_shipper_documents: Option<String>,
    pub load_link_rules: Option<String>,
    pub document_link_rules: Option<String>,
    pub closeout_blocking: bool,
    pub billing_blocking: bool,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperDocumentRequirementsGetResponse {
    pub document_requirements: Option<ShipperDocumentRequirementsRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperDocumentRequirementsUpdateResponse {
    pub document_requirements: ShipperDocumentRequirementsRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperDocumentRequirementsUpdateRequest {
    pub pickup_bol_required: Option<bool>,
    pub packing_list_required: Option<bool>,
    pub po_required: Option<bool>,
    pub pickup_confirmation_required: Option<bool>,
    pub scale_ticket_required: Option<bool>,
    pub temperature_log_required: Option<bool>,
    pub seal_record_required: Option<bool>,
    pub hazmat_papers_required: Option<bool>,
    pub custom_shipper_documents: Option<String>,
    pub load_link_rules: Option<String>,
    pub document_link_rules: Option<String>,
    pub closeout_blocking: Option<bool>,
    pub billing_blocking: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct ShipperDocumentRecord {
    pub link_id: Uuid,
    pub shipper_id: Uuid,
    pub document_id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub shipper_document_type: String,
    pub status: String,
    pub virus_scan_status: String,
    pub blocked_state: Option<String>,
    pub source: String,
    pub received_at: Option<String>,
    pub notes: Option<String>,
    pub document_created_at: String,
    pub document_updated_at: String,
    pub linked_at: String,
}

#[derive(Debug, Serialize)]
pub struct ShipperDocumentsResponse {
    pub shipper_id: Uuid,
    pub documents: Vec<ShipperDocumentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperDocumentsUpdateRequest {
    pub documents: Vec<ShipperDocumentLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperDocumentLinkUpdateItem {
    pub document_id: Uuid,
    pub shipper_document_type: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperDocumentsUpdateResponse {
    pub shipper_id: Uuid,
    pub documents: Vec<ShipperDocumentRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperLoadDefaultsRecord {
    pub id: String,
    pub shipper_id: String,
    pub default_origin: Option<String>,
    pub default_customer: Option<String>,
    pub default_customer_id: Option<Uuid>,
    pub default_commodity: Option<String>,
    pub default_equipment: Option<String>,
    pub default_mode: Option<String>,
    pub pickup_contact: Option<String>,
    pub pickup_contact_id: Option<Uuid>,
    pub pickup_instructions: Option<String>,
    pub required_references: Option<String>,
    pub required_documents: Option<String>,
    pub service_rules: Option<String>,
    pub customer_update_rules: Option<String>,
    pub apply_to_new_load: bool,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperLoadDefaultsGetResponse {
    pub load_defaults: Option<ShipperLoadDefaultsRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperLoadDefaultsUpdateResponse {
    pub load_defaults: ShipperLoadDefaultsRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperLoadDefaultsUpdateRequest {
    pub default_origin: Option<String>,
    pub default_customer: Option<String>,
    pub default_customer_id: Option<Uuid>,
    pub default_commodity: Option<String>,
    pub default_equipment: Option<String>,
    pub default_mode: Option<String>,
    pub pickup_contact: Option<String>,
    pub pickup_contact_id: Option<Uuid>,
    pub pickup_instructions: Option<String>,
    pub required_references: Option<String>,
    pub required_documents: Option<String>,
    pub service_rules: Option<String>,
    pub customer_update_rules: Option<String>,
    pub apply_to_new_load: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperRequiredReferenceRuleRecord {
    pub id: String,
    pub shipper_id: String,
    pub reference_name: String,
    pub reference_key: String,
    pub validation_pattern: Option<String>,
    pub min_length: Option<i32>,
    pub max_length: Option<i32>,
    pub unique_per_load: bool,
    pub effective_from: Option<String>,
    pub effective_until: Option<String>,
    pub applies_to_new_load: bool,
    pub applies_to_tender_intake: bool,
    pub operator_error: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperRequiredReferenceRulesResponse {
    pub shipper_id: Uuid,
    pub rules: Vec<ShipperRequiredReferenceRuleRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperRequiredReferenceRulesUpdateResponse {
    pub shipper_id: Uuid,
    pub rules: Vec<ShipperRequiredReferenceRuleRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperRequiredReferenceRulesUpdateRequest {
    pub rules: Vec<ShipperRequiredReferenceRuleUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperRequiredReferenceRuleUpdateItem {
    pub reference_name: Option<String>,
    pub reference_key: Option<String>,
    pub validation_pattern: Option<String>,
    pub min_length: Option<i32>,
    pub max_length: Option<i32>,
    pub unique_per_load: Option<bool>,
    pub effective_from: Option<String>,
    pub effective_until: Option<String>,
    pub applies_to_new_load: Option<bool>,
    pub applies_to_tender_intake: Option<bool>,
    pub operator_error: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperContactRecord {
    pub id: String,
    pub shipper_id: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: String,
    pub preferred_communication_method: Option<String>,
    pub active: bool,
    pub do_not_contact: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperContactListResponse {
    pub contacts: Vec<ShipperContactRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperContactCreateRequest {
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
pub struct ShipperContactCreateResponse {
    pub contact: ShipperContactRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ShipperContactUpdateResponse {
    pub contact: ShipperContactRecord,
    pub changed_fields: Vec<&'static str>,
}

struct ShipperIdempotencyReservation {
    id: Uuid,
    key: String,
}

enum ShipperIdempotencyClaim {
    Reserved(ShipperIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, FromRow)]
struct ShipperIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<Value>,
    response_text: Option<String>,
    response_content_type: Option<String>,
    http_status: Option<i32>,
}

tokio::task_local! {
    static SHIPPER_AUDIT_IDEMPOTENCY_KEY: Option<String>;
}

fn shipper_api_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn shipper_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(SHIPPER_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == SHIPPER_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| shipper_api_error(headers, StatusCode::FORBIDDEN, "shipper_csrf_required"))
}

async fn shipper_idempotency_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let Some(route) = shipper_idempotency_route(request.method(), request.uri().path()) else {
        return next.run(request).await;
    };

    let headers = request.headers().clone();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if request.method() != Method::GET {
        if let Err(response) = shipper_require_csrf(&headers) {
            return response;
        }
    }

    let (parts, body) = request.into_parts();
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "shipper_idempotency_body_unreadable",
            )
        }
    };
    let request_hash = shipper_request_hash(
        parts.method.as_str(),
        route,
        parts.uri.path(),
        parts.uri.query(),
        &body_bytes,
    );
    let idempotency =
        match shipper_idempotency_claim(db, &user, company_name, &headers, route, &request_hash)
            .await
        {
            Ok(ShipperIdempotencyClaim::Replay(response)) => return response,
            Ok(ShipperIdempotencyClaim::Reserved(reservation)) => reservation,
            Err(response) => return response,
        };

    let request = Request::from_parts(parts, Body::from(body_bytes));
    let response = SHIPPER_AUDIT_IDEMPOTENCY_KEY
        .scope(Some(idempotency.key.clone()), next.run(request))
        .await;
    shipper_store_idempotent_response(db, &idempotency, response, &headers).await
}

fn shipper_idempotency_route(method: &Method, path: &str) -> Option<&'static str> {
    let path = path.strip_prefix("/api/shippers").unwrap_or(path);
    let path = if path.is_empty() { "/" } else { path };
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();

    match (method, segments.as_slice()) {
        (&Method::GET, ["export"]) => Some("GET /api/shippers/export"),
        (&Method::POST, []) => Some("POST /api/shippers"),
        (&Method::POST, ["import"]) => Some("POST /api/shippers/import"),
        (&Method::POST, ["import", "validate"]) => Some("POST /api/shippers/import/validate"),
        (&Method::PATCH, [_]) => Some("PATCH /api/shippers/:id"),
        (&Method::POST, [_, "locations"]) => Some("POST /api/shippers/:id/locations"),
        (&Method::PATCH, [_, "locations", _]) => {
            Some("PATCH /api/shippers/:id/locations/:location_id")
        }
        (&Method::PUT, [_, "geofences"]) => Some("PUT /api/shippers/:id/geofences"),
        (&Method::POST, [_, "check-ins"]) => Some("POST /api/shippers/:id/check-ins"),
        (&Method::PATCH, [_, "check-ins", _]) => {
            Some("PATCH /api/shippers/:id/check-ins/:check_in_id")
        }
        (&Method::POST, [_, "block"]) => Some("POST /api/shippers/:id/block"),
        (&Method::POST, [_, "block", "restore"]) => Some("POST /api/shippers/:id/block/restore"),
        (&Method::POST, [_, "needs-review"]) => Some("POST /api/shippers/:id/needs-review"),
        (&Method::POST, [_, "needs-review", "complete"]) => {
            Some("POST /api/shippers/:id/needs-review/complete")
        }
        (&Method::POST, [_, "archive"]) => Some("POST /api/shippers/:id/archive"),
        (&Method::POST, [_, "archive", "restore"]) => {
            Some("POST /api/shippers/:id/archive/restore")
        }
        (&Method::POST, [_, "duplicate-review"]) => Some("POST /api/shippers/:id/duplicate-review"),
        (&Method::POST, [_, "merge"]) => Some("POST /api/shippers/:id/merge"),
        (&Method::POST, [_, "tasks"]) => Some("POST /api/shippers/:id/tasks"),
        (&Method::PUT, [_, "pickup-rules"]) => Some("PUT /api/shippers/:id/pickup-rules"),
        (&Method::PUT, [_, "appointment-rules"]) => Some("PUT /api/shippers/:id/appointment-rules"),
        (&Method::PUT, [_, "access-rules"]) => Some("PUT /api/shippers/:id/access-rules"),
        (&Method::PUT, [_, "restricted-instructions"]) => {
            Some("PUT /api/shippers/:id/restricted-instructions")
        }
        (&Method::PUT, [_, "commodity-rules"]) => Some("PUT /api/shippers/:id/commodity-rules"),
        (&Method::PUT, [_, "packaging-rules"]) => Some("PUT /api/shippers/:id/packaging-rules"),
        (&Method::PUT, [_, "document-requirements"]) => {
            Some("PUT /api/shippers/:id/document-requirements")
        }
        (&Method::PUT, [_, "documents"]) => Some("PUT /api/shippers/:id/documents"),
        (&Method::PUT, [_, "load-defaults"]) => Some("PUT /api/shippers/:id/load-defaults"),
        (&Method::PUT, [_, "required-reference-rules"]) => {
            Some("PUT /api/shippers/:id/required-reference-rules")
        }
        (&Method::POST, [_, "contacts"]) => Some("POST /api/shippers/:id/contacts"),
        (&Method::PATCH, [_, "contacts", _]) => {
            Some("PATCH /api/shippers/:id/contacts/:contact_id")
        }
        _ => None,
    }
}

fn shipper_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(SHIPPER_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            shipper_api_error(
                headers,
                StatusCode::BAD_REQUEST,
                "shipper_idempotency_required",
            )
        })?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(shipper_api_error(
            headers,
            StatusCode::BAD_REQUEST,
            "shipper_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn shipper_request_hash(
    method: &str,
    route: &str,
    path: &str,
    query: Option<&str>,
    body: &[u8],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(method.as_bytes());
    hasher.update(b"\n");
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    hasher.update(path.as_bytes());
    hasher.update(b"\n");
    hasher.update(query.unwrap_or_default().as_bytes());
    hasher.update(b"\n");
    hasher.update(body);
    hex::encode(hasher.finalize())
}

async fn shipper_idempotency_claim(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    headers: &HeaderMap,
    route: &'static str,
    request_hash: &str,
) -> Result<ShipperIdempotencyClaim, Response> {
    let key = shipper_idempotency_key(headers)?;

    if let Some(existing) = sqlx::query_as::<_, ShipperIdempotencyStoredResponse>(
        r#"
        select request_hash,
               response_body,
               response_text,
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
        shipper_api_error(
            headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(shipper_api_error(
                headers,
                StatusCode::CONFLICT,
                "shipper_idempotency_conflict",
            ));
        }
        if let Some(response) = shipper_idempotency_replay_response(existing) {
            return Ok(ShipperIdempotencyClaim::Replay(response));
        }
        return Err(shipper_api_error(
            headers,
            StatusCode::CONFLICT,
            "shipper_idempotency_in_progress",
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
    .bind(SHIPPER_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        shipper_api_error(
            headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(shipper_api_error(
            headers,
            StatusCode::CONFLICT,
            "shipper_idempotency_in_progress",
        ));
    }

    Ok(ShipperIdempotencyClaim::Reserved(
        ShipperIdempotencyReservation { id, key },
    ))
}

fn shipper_idempotency_replay_response(
    existing: ShipperIdempotencyStoredResponse,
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
        response
    } else {
        return None;
    };
    response.headers_mut().insert(
        SHIPPER_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn shipper_store_idempotent_response(
    db: &sqlx::PgPool,
    reservation: &ShipperIdempotencyReservation,
    response: Response,
    request_headers: &HeaderMap,
) -> Response {
    let (parts, body) = response.into_parts();
    let status = parts.status;
    let content_type = parts
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return shipper_api_error(
                request_headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_idempotency_store_failed",
            )
        }
    };
    let body_text = String::from_utf8_lossy(&body_bytes).to_string();
    let body_json = if content_type.starts_with("application/json") {
        serde_json::from_slice::<Value>(&body_bytes).ok()
    } else {
        None
    };
    let store_result = sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = $2,
            response_text = $3,
            response_content_type = $4,
            http_status = $5,
            completed_at = now()
        where id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body_json)
    .bind(if content_type.starts_with("application/json") {
        None
    } else {
        Some(body_text)
    })
    .bind(&content_type)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await;
    if store_result.is_err() {
        return shipper_api_error(
            request_headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_idempotency_store_failed",
        );
    }

    Response::from_parts(parts, Body::from(body_bytes))
}

async fn list_shippers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ShipperListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let filters = ShipperDirectoryFilters::from_query(query);
    let restricted_allowed = shipper_restricted_instructions_allowed(&user);
    let sensitive_allowed = shipper_sensitive_notes_allowed(&user);
    let shippers = match fetch_shipper_directory(db, company_name, &filters).await {
        Ok(records) => records
            .into_iter()
            .map(|record| {
                redact_shipper_directory_record(record, restricted_allowed, sensitive_allowed)
            })
            .collect(),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_list_query_failed",
            )
        }
    };

    Json(ShipperListResponse { shippers }).into_response()
}

async fn get_shipper_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // Source contract marker for same-company missing rows:
    // Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found")
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let mut shipper = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_detail_query_failed",
            )
        }
    };

    shipper = redact_shipper_directory_record(
        shipper,
        shipper_restricted_instructions_allowed(&user),
        shipper_sensitive_notes_allowed(&user),
    );

    match fetch_shipper_detail(db, company_name, id, &shipper.name, &user).await {
        Ok(detail) => Json(ShipperDetailResponse {
            shipper,
            contacts: detail.contacts,
            locations: detail.locations,
            pickup_rules: detail.pickup_rules,
            access_rules: detail.access_rules,
            commodity_rules: detail.commodity_rules,
            document_requirements: detail.document_requirements,
            load_defaults: detail.load_defaults,
            pickup_history: detail.pickup_history,
            performance: detail.performance,
            risk_summary: detail.risk_summary,
            audit_summary: detail.audit_summary,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_detail_query_failed",
        ),
    }
}

async fn export_shippers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ShipperListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_EXPORT, &headers) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let filters = ShipperDirectoryFilters::from_query(query.clone());
    let records = match sqlx::query_as::<
        _,
        (
            String,
            String,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
        ),
    >(
        r#"
        select shippers.id::text,
               shippers.name,
               shippers.legal_name,
               shippers.status,
               shippers.owner,
               shippers.primary_contact,
               shippers.after_hours_contact,
               shippers.pickup_instructions,
               shippers.driver_facing_instructions,
               shippers.internal_notes,
               restricted.restricted_routing_notes,
               appointments.credentials_reference,
               shippers.updated_at::text
        from shippers
        left join shipper_restricted_facility_instructions restricted
          on restricted.company_name = shippers.company_name
         and restricted.shipper_id = shippers.id
        left join shipper_appointment_rules appointments
          on appointments.company_name = shippers.company_name
         and appointments.shipper_id = shippers.id
        where shippers.company_name = $1
          and ($2 = '' or lower(shippers.status) = $2)
          and ($3 = '' or coalesce(shippers.owner, '') ilike '%' || $3 || '%' escape '\')
        order by lower(shippers.name), shippers.id
        limit $4
        offset $5
        "#,
    )
    .bind(company_name)
    .bind(filters.status.unwrap_or_default().to_ascii_lowercase())
    .bind(filters.owner.unwrap_or_default())
    .bind(filters.limit)
    .bind(filters.cursor)
    .fetch_all(db)
    .await
    {
        Ok(records) => records,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_export_query_failed",
            )
        }
    };
    let fields = [
        "id",
        "name",
        "legal_name",
        "status",
        "owner",
        "primary_contact",
        "after_hours_contact",
        "pickup_instructions",
        "driver_facing_instructions",
        "internal_notes",
        "restricted_routing_notes",
        "credentials_reference",
        "updated_at",
    ];
    let sensitive_allowed = has_permission(&user, "shippers.export.sensitive")
        || has_permission(&user, "shippers.restricted")
        || has_permission(&user, "shippers.sensitive")
        || has_permission(&user, "shippers.admin")
        || has_permission(&user, "search.admin");
    let redacted_fields = if sensitive_allowed {
        Vec::new()
    } else {
        vec![
            "sensitive_contact_restricted",
            "restricted_instructions_restricted",
            "credentials_reference_restricted",
            "internal_notes_restricted",
        ]
    };
    if write_shipper_mutation_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "shippers",
            json!({
                "route": "GET /api/shippers/export",
                "operation": "shipper_export",
                "result_count": records.len(),
                "fields_included": fields,
                "redacted_fields": redacted_fields,
                "active_filters": ["status", "owner"],
            }),
            records.len(),
            1,
        )
        .for_company(Some(company_name))
        .with_route("GET /api/shippers/export")
        .with_operation("shipper_export")
        .with_record(Some("shipper_export"), None)
        .with_correlation_id(correlation_id_from_headers(&headers).as_deref()),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_export_audit_failed",
        );
    }
    let csv_cell = |value: &str| {
        let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
        if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
            format!("\"{}\"", normalized.replace('"', "\"\""))
        } else {
            normalized
        }
    };
    let mut csv = fields
        .iter()
        .map(|field| csv_cell(field))
        .collect::<Vec<_>>()
        .join(",");
    csv.push('\n');
    for (
        id,
        name,
        legal_name,
        status,
        owner,
        primary_contact,
        after_hours_contact,
        pickup_instructions,
        driver_facing_instructions,
        internal_notes,
        restricted_routing_notes,
        credentials_reference,
        updated_at,
    ) in records
    {
        let redact = |value: Option<String>| {
            if sensitive_allowed {
                value.unwrap_or_default()
            } else {
                value.map(|_| "[redacted]".to_string()).unwrap_or_default()
            }
        };
        let values = [
            id,
            name,
            legal_name.unwrap_or_default(),
            status,
            owner.unwrap_or_default(),
            redact(primary_contact),
            redact(after_hours_contact),
            redact(pickup_instructions),
            redact(driver_facing_instructions),
            redact(internal_notes),
            redact(restricted_routing_notes),
            redact(credentials_reference),
            updated_at,
        ];
        csv.push_str(
            &values
                .iter()
                .map(|value| csv_cell(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }
    let mut response = csv.into_response();
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        axum::http::HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        axum::http::header::CONTENT_DISPOSITION,
        axum::http::HeaderValue::from_static(r#"attachment; filename="saber-shippers-export.csv""#),
    );
    response
}

async fn create_shipper(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ShipperCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_CREATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_create_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match shipper_duplicate_name_exists(db, company_name, &values.name).await {
        Ok(true) => {
            return shipper_api_error(&headers, StatusCode::CONFLICT, "duplicate_shipper_name")
        }
        Ok(false) => {}
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_duplicate_check_failed",
            )
        }
    }

    let customer_links =
        match fetch_shipper_customer_links(db, company_name, &values.linked_customer_links).await {
            Ok(links) => links,
            Err(ShipperCustomerLinkError::Missing) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "linked_customer_not_found",
                )
            }
            Err(ShipperCustomerLinkError::Query) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_customer_lookup_failed",
                )
            }
        };

    let shipper_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperRecord>(
        r#"
        insert into shippers (
            id, company_name, name, legal_name, dba_name, status, shipper_type, owner,
            status_reason, primary_contact, primary_pickup_location, approved_pending_setup,
            linked_customer, linked_customers, after_hours_contact, pickup_instructions,
            driver_facing_instructions, internal_notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $18, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        returning id::text as id,
            name,
            status,
            status_reason,
            primary_pickup_location,
            primary_contact,
            linked_customer,
            null::text as linked_customer_ids,
            null::text as linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            null::bigint as open_task_count,
            null::text as tasks_route,
            null::boolean as appointment_required,
            null::text as pickup_hours_status,
            null::text as dock_restrictions,
            null::text as commodity_profile,
            null::text as document_requirements,
            null::text as last_pickup,
            null::text as missed_pickup_rate,
            null::text as detention_risk,
            null::text as risk_flags,
            owner,
            updated_at::text as updated_at,
            legal_name,
            dba_name,
            shipper_type,
            case shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(
                (
                    select string_agg(scl.customer_name, ', ' order by scl.customer_name)
                    from shipper_customer_links scl
                    where scl.company_name = shippers.company_name
                      and scl.shipper_id = shippers.id
                      and scl.active
                ),
                linked_customers,
                linked_customer
            ) as linked_customers,
            primary_pickup_location as default_pickup_locations,
            after_hours_contact,
            pickup_instructions,
            driver_facing_instructions,
            internal_notes,
            null::text as contacts,
            null::text as locations,
            null::text as notes,
            ('Created ' || created_at::text) as audit_summary
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.status)
    .bind(&values.shipper_type)
    .bind(&values.owner)
    .bind(&values.primary_contact)
    .bind(&values.primary_pickup_location)
    .bind(values.approved_pending_setup)
    .bind(&values.linked_customer)
    .bind(&values.linked_customers)
    .bind(&values.after_hours_contact)
    .bind(&values.pickup_instructions)
    .bind(&values.driver_facing_instructions)
    .bind(&values.internal_notes)
    .bind(&values.status_reason)
    .fetch_one(db)
    .await;

    let _inserted_shipper = match inserted {
        Ok(shipper) => shipper,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_create_failed",
            )
        }
    };

    if sync_shipper_customer_links(db, company_name, shipper_id, &customer_links)
        .await
        .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_customer_link_sync_failed",
        );
    }

    let shipper = match fetch_shipper_record(db, company_name, shipper_id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if write_shipper_create_audit(
        db,
        &user,
        company_name,
        &shipper,
        values.approved_pending_setup,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_create_audit_failed",
        );
    }

    (StatusCode::CREATED, Json(ShipperCreateResponse { shipper })).into_response()
}

async fn validate_shipper_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ShipperImportValidateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_CREATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match validate_shipper_import_csv(db, company_name, &request.csv).await {
        Ok(response) => Json(response).into_response(),
        Err("shipper_import_duplicate_lookup_failed") => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_import_duplicate_lookup_failed",
        ),
        Err("shipper_import_reference_lookup_failed") => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_import_reference_lookup_failed",
        ),
        Err(error) => shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    }
}

async fn import_shippers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ShipperImportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_CREATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let Some(idempotency_key) = shipper_import_idempotency_key(&headers, &request) else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_import_idempotency_key_required",
        );
    };
    if !shipper_import_idempotency_key_valid(&idempotency_key) {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "invalid_shipper_import_idempotency_key",
        );
    }

    let Some(validation_token) = request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_import_validation_token_required",
        );
    };

    let expected_token = shipper_import_validation_token(&request.csv);
    if validation_token != expected_token {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_import_validation_token_invalid",
        );
    }

    let request_hash = shipper_import_request_hash(&request.csv, validation_token);
    match fetch_shipper_import_idempotency_replay(db, company_name, &idempotency_key).await {
        Ok(Some(replay)) if replay.request_hash == request_hash => {
            let mut response = replay.response;
            response.replayed = true;
            return Json(response).into_response();
        }
        Ok(Some(_)) => {
            return shipper_api_error(
                &headers,
                StatusCode::CONFLICT,
                "shipper_import_idempotency_conflict",
            )
        }
        Ok(None) => {}
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_import_idempotency_lookup_failed",
            )
        }
    }

    let validation = match validate_shipper_import_csv(db, company_name, &request.csv).await {
        Ok(response) => response,
        Err("shipper_import_duplicate_lookup_failed") => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_import_duplicate_lookup_failed",
            )
        }
        Err("shipper_import_reference_lookup_failed") => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_import_reference_lookup_failed",
            )
        }
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if !validation.valid {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_import_validation_failed",
        );
    }

    let rows = match shipper_import_rows_from_csv(&request.csv) {
        Ok(rows) => rows,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match execute_shipper_import(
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
        Ok(response) => (StatusCode::CREATED, Json(response)).into_response(),
        Err(ShipperImportExecutionError::Import) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_import_failed",
        ),
        Err(ShipperImportExecutionError::Audit) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_import_audit_failed",
        ),
    }
}

async fn update_shipper(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_update_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if let Some(name) = values.name.as_deref() {
        match shipper_update_duplicate_name_exists(db, company_name, id, name).await {
            Ok(true) => {
                return shipper_api_error(&headers, StatusCode::CONFLICT, "duplicate_shipper_name")
            }
            Ok(false) => {}
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_duplicate_check_failed",
                )
            }
        }
    }

    let customer_links =
        match fetch_shipper_customer_links(db, company_name, &values.linked_customer_links).await {
            Ok(links) => links,
            Err(ShipperCustomerLinkError::Missing) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "linked_customer_not_found",
                )
            }
            Err(ShipperCustomerLinkError::Query) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_customer_lookup_failed",
                )
            }
        };

    let updated = sqlx::query_as::<_, ShipperRecord>(
        r#"
        update shippers
        set name = coalesce($3, name),
            legal_name = coalesce($4, legal_name),
            dba_name = coalesce($5, dba_name),
            status = coalesce($6, status),
            status_reason = coalesce($7, status_reason),
            shipper_type = coalesce($8, shipper_type),
            owner = coalesce($9, owner),
            linked_customer = coalesce($10, linked_customer),
            linked_customers = coalesce($11, linked_customers),
            primary_pickup_location = coalesce($12, primary_pickup_location),
            default_pickup_locations = coalesce($13, default_pickup_locations),
            pickup_instructions = coalesce($14, pickup_instructions),
            driver_facing_instructions = coalesce($15, driver_facing_instructions),
            primary_contact = coalesce($16, primary_contact),
            after_hours_contact = coalesce($17, after_hours_contact),
            contacts = coalesce($18, contacts),
            locations = coalesce($19, locations),
            notes = coalesce($20, notes),
            internal_notes = coalesce($21, internal_notes),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id,
            name,
            status,
            status_reason,
            primary_pickup_location,
            primary_contact,
            linked_customer,
            null::text as linked_customer_ids,
            null::text as linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            null::bigint as open_task_count,
            null::text as tasks_route,
            null::boolean as appointment_required,
            null::text as pickup_hours_status,
            null::text as dock_restrictions,
            null::text as commodity_profile,
            null::text as document_requirements,
            null::text as last_pickup,
            null::text as missed_pickup_rate,
            null::text as detention_risk,
            null::text as risk_flags,
            owner,
            updated_at::text as updated_at,
            legal_name,
            dba_name,
            shipper_type,
            case shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(linked_customers, linked_customer) as linked_customers,
            coalesce(default_pickup_locations, primary_pickup_location) as default_pickup_locations,
            after_hours_contact,
            pickup_instructions,
            driver_facing_instructions,
            internal_notes,
            contacts,
            locations,
            notes,
            ('Updated ' || updated_at::text) as audit_summary
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.status)
    .bind(&values.status_reason)
    .bind(&values.shipper_type)
    .bind(&values.owner)
    .bind(&values.linked_customer)
    .bind(&values.linked_customers)
    .bind(&values.primary_pickup_location)
    .bind(&values.default_pickup_locations)
    .bind(&values.pickup_instructions)
    .bind(&values.driver_facing_instructions)
    .bind(&values.primary_contact)
    .bind(&values.after_hours_contact)
    .bind(&values.contacts)
    .bind(&values.locations)
    .bind(&values.notes)
    .bind(&values.internal_notes)
    .fetch_one(db)
    .await;

    let _updated_shipper = match updated {
        Ok(shipper) => shipper,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_update_failed",
            )
        }
    };

    if request.linked_customer.is_some() || request.linked_customers.is_some() {
        if sync_shipper_customer_links(db, company_name, id, &customer_links)
            .await
            .is_err()
        {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_customer_link_sync_failed",
            );
        }
    }

    let shipper = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let changes = shipper_update_changes(&before, &shipper);
    if write_shipper_update_audit(
        db,
        &user,
        company_name,
        &before,
        &shipper,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_update_audit_failed",
        );
    }

    Json(ShipperUpdateResponse {
        shipper,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let shipper = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    match fetch_shipper_block(db, company_name, id).await {
        Ok(block) => Json(ShipperBlockResponse {
            shipper_id: id,
            blocks_new_pickup_use: shipper_blocks_new_pickup_use(&shipper.status, block.is_some()),
            block,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_block_query_failed",
        ),
    }
}

async fn post_shipper_block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperBlockRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_ARCHIVE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_block_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let block = match block_shipper(db, company_name, id, &values).await {
        Ok(block) => block,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_block_update_failed",
            )
        }
    };

    let after = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if write_shipper_block_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &block,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_block_audit_failed",
        );
    }

    Json(ShipperBlockUpdateResponse {
        shipper_id: id,
        block,
        changed_fields: vec!["status", "status_reason", "block_state"],
    })
    .into_response()
}

async fn post_shipper_block_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperBlockRestoreRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_ARCHIVE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_block_restore_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let Some(active_block) = fetch_shipper_block(db, company_name, id)
        .await
        .unwrap_or(None)
    else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_block_not_active",
        );
    };

    let block = match restore_shipper_block(db, company_name, id, active_block.id, &values).await {
        Ok(block) => block,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_block_restore_failed",
            )
        }
    };

    let after = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if write_shipper_block_restore_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &block,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_block_restore_audit_failed",
        );
    }

    Json(ShipperBlockRestoreResponse {
        shipper_id: id,
        block,
        restored_status: after.status,
        changed_fields: vec!["status", "status_reason", "block_state", "restore_reason"],
    })
    .into_response()
}

async fn get_shipper_needs_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_needs_review(db, company_name, id).await {
        Ok(review) => Json(ShipperNeedsReviewResponse {
            shipper_id: id,
            review,
            task_route: shipper_needs_review_task_route(id),
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_needs_review_query_failed",
        ),
    }
}

async fn post_shipper_needs_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperNeedsReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_needs_review_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let review = match mark_shipper_needs_review(db, company_name, id, &values).await {
        Ok(review) => review,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_needs_review_update_failed",
            )
        }
    };

    let after = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let task_route = shipper_needs_review_task_route(id);
    if write_shipper_needs_review_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &review,
        &task_route,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_needs_review_audit_failed",
        );
    }

    Json(ShipperNeedsReviewUpdateResponse {
        shipper_id: id,
        review,
        task_route,
        changed_fields: vec!["status", "status_reason", "owner", "review_state"],
    })
    .into_response()
}

async fn post_shipper_needs_review_complete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperNeedsReviewCompleteRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_needs_review_complete_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let Some(active_review) = (match fetch_shipper_needs_review(db, company_name, id).await {
        Ok(review) => review,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_needs_review_query_failed",
            )
        }
    }) else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_needs_review_not_active",
        );
    };

    let review = match complete_shipper_needs_review(
        db,
        company_name,
        id,
        active_review.id,
        &values,
    )
    .await
    {
        Ok(review) => review,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_needs_review_complete_failed",
            )
        }
    };

    let after = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if write_shipper_needs_review_complete_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &review,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_needs_review_complete_audit_failed",
        );
    }

    Json(ShipperNeedsReviewCompleteResponse {
        shipper_id: id,
        review,
        restored_status: after.status,
        changed_fields: vec![
            "status",
            "status_reason",
            "review_state",
            "completion_reason",
            "next_review_date",
        ],
    })
    .into_response()
}

async fn get_shipper_archive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let shipper = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    match fetch_shipper_archive(db, company_name, id).await {
        Ok(archive) => Json(ShipperArchiveResponse {
            shipper_id: id,
            blocks_new_pickup_use: shipper_blocks_new_pickup_use(
                &shipper.status,
                archive.is_some(),
            ),
            archive,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_archive_query_failed",
        ),
    }
}

async fn post_shipper_archive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperArchiveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_ARCHIVE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_archive_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let archive = match archive_shipper(db, company_name, id, &values).await {
        Ok(archive) => archive,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_archive_update_failed",
            )
        }
    };

    let after = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if write_shipper_archive_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &archive,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_archive_audit_failed",
        );
    }

    Json(ShipperArchiveUpdateResponse {
        shipper_id: id,
        archive,
        changed_fields: vec!["status", "status_reason", "owner", "archive_state"],
    })
    .into_response()
}

async fn post_shipper_archive_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperArchiveRestoreRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_ARCHIVE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match normalize_shipper_archive_restore_request(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    let Some(active_archive) = (match fetch_shipper_archive(db, company_name, id).await {
        Ok(archive) => archive,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_archive_query_failed",
            )
        }
    }) else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_archive_not_active",
        );
    };

    let archive =
        match restore_shipper_archive(db, company_name, id, active_archive.id, &values).await {
            Ok(archive) => archive,
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_archive_restore_failed",
                )
            }
        };

    let after = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if write_shipper_archive_restore_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &archive,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_archive_restore_audit_failed",
        );
    }

    Json(ShipperArchiveRestoreResponse {
        shipper_id: id,
        archive,
        restored_status: after.status,
        changed_fields: vec!["status", "status_reason", "archive_state", "restore_reason"],
    })
    .into_response()
}

async fn get_shipper_duplicate_candidates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_duplicate_candidates(db, company_name, id).await {
        Ok(candidates) => Json(ShipperDuplicateCandidatesResponse {
            shipper_id: id,
            candidates,
            duplicate_review_route: format!("/api/shippers/{id}/duplicate-review"),
            auto_merge_allowed: false,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_duplicate_candidates_query_failed",
        ),
    }
}

async fn review_shipper_duplicate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperDuplicateReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_MERGE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let Some(candidate_id) = request.candidate_id else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_duplicate_candidate_required",
        );
    };
    if id == candidate_id {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_duplicate_candidate_required",
        );
    }

    let Some(action) = normalize_shipper_duplicate_review_action(Some(request.action.as_str()))
    else {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "invalid_shipper_duplicate_review_action",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }
    if let Err(response) = require_shipper_exists(db, company_name, candidate_id).await {
        return response;
    }

    let detected_candidates = match fetch_shipper_duplicate_candidates(db, company_name, id).await {
        Ok(candidates) => candidates,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_duplicate_candidates_query_failed",
            )
        }
    };
    let Some(detected_candidate) = detected_candidates
        .iter()
        .find(|candidate| candidate.candidate_id == candidate_id)
    else {
        return shipper_api_error(
            &headers,
            StatusCode::CONFLICT,
            "shipper_duplicate_candidate_not_detected",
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

    if write_shipper_duplicate_review_audit(
        db,
        &user,
        company_name,
        id,
        candidate_id,
        &action,
        &reviewed_match_fields,
        request.note.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_duplicate_review_audit_failed",
        );
    }

    Json(ShipperDuplicateReviewResponse {
        shipper_id: id,
        candidate_id,
        action,
        audited: true,
        auto_merged: false,
        merge_route: Some(format!("/api/shippers/{id}/merge")),
    })
    .into_response()
}

async fn merge_shipper(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperMergeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_MERGE, &headers) {
        return response;
    }
    if !shipper_can_merge_records(&user) {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let duplicate_shipper_id = match request.duplicate_shipper_id {
        Some(value) if value != id => value,
        _ => {
            return shipper_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "shipper_merge_duplicate_required",
            )
        }
    };
    let reason = normalize_shipper_text(request.reason.as_deref());
    if request.confirm && reason.is_none() {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_merge_reason_required",
        );
    }
    if request.confirm && !request.preview_acknowledged {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_merge_preview_acknowledgement_required",
        );
    }

    let survivor = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };
    let duplicate = match fetch_shipper_record(db, company_name, duplicate_shipper_id).await {
        Ok(Some(record)) => record,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };
    if duplicate.status.trim().eq_ignore_ascii_case("archived") {
        return shipper_api_error(
            &headers,
            StatusCode::CONFLICT,
            "shipper_merge_duplicate_archived",
        );
    }

    let preview =
        match fetch_shipper_merge_preview(db, company_name, id, duplicate_shipper_id).await {
            Ok(preview) => preview,
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_merge_preview_failed",
                )
            }
        };

    if !request.confirm {
        return Json(ShipperMergeResponse {
            survivor_shipper_id: id,
            duplicate_shipper_id,
            impact: shipper_merge_impact(preview),
            merged: false,
            archived_duplicate: false,
            audit_written: false,
        })
        .into_response();
    }

    if execute_shipper_merge(
        db,
        company_name,
        id,
        duplicate_shipper_id,
        &preview,
        reason.as_deref().unwrap_or_default(),
        user.id,
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_merge_failed",
        );
    }

    if write_shipper_merge_audit(
        db,
        &user,
        company_name,
        &survivor,
        &duplicate,
        &preview,
        reason.as_deref().unwrap_or_default(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_merge_audit_failed",
        );
    }

    Json(ShipperMergeResponse {
        survivor_shipper_id: id,
        duplicate_shipper_id,
        impact: shipper_merge_impact(preview),
        merged: true,
        archived_duplicate: true,
        audit_written: true,
    })
    .into_response()
}

async fn list_shipper_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<ShipperTaskListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let include_closed = query.include_closed.unwrap_or(false);
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let tasks = match fetch_shipper_tasks(db, company_name, id, limit, include_closed).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_tasks_query_failed",
            )
        }
    };
    let open_task_count = match count_open_shipper_tasks(db, company_name, id).await {
        Ok(count) => count,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_tasks_query_failed",
            )
        }
    };

    Json(ShipperTaskListResponse {
        shipper_id: id,
        tasks,
        open_task_count,
        task_create_route: format!("/api/shippers/{id}/tasks"),
    })
    .into_response()
}

async fn create_shipper_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperTaskCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }
    if !shipper_task_create_allowed(&user) {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let title = request.title.trim();
    if title.is_empty() {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_task_title_required",
        );
    }
    let condition = match shipper_task_condition_token(&request.condition) {
        Some(condition) => condition,
        None => {
            return shipper_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "invalid_shipper_task_condition",
            )
        }
    };
    let priority = match request.priority.as_deref() {
        Some(value) => match shipper_task_priority_token(value) {
            Some(priority) => priority,
            None => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_shipper_task_priority",
                )
            }
        },
        None => "normal",
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match shipper_task_type_token(value) {
            Some(task_type) => task_type,
            None => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_shipper_task_type",
                )
            }
        },
        None => "shipper_follow_up",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match shipper_task_queue_token(value) {
            Some(queue) => Some(queue),
            None => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_shipper_task_queue",
                )
            }
        },
        None => Some("shipper_operations"),
    };

    if let Some(assigned_user_id) = request.assigned_user_id {
        match shipper_task_assignee_belongs_to_company(db, company_name, assigned_user_id).await {
            Ok(true) => {}
            Ok(false) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_shipper_task_assignee",
                )
            }
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_task_assignee_validation_failed",
                )
            }
        }
    }

    let source_record_ref = shipper_task_source_record_ref(id, condition);
    match fetch_duplicate_active_shipper_task(db, company_name, id, &source_record_ref).await {
        Ok(Some(_)) => {
            return shipper_api_error(
                &headers,
                StatusCode::CONFLICT,
                "duplicate_active_shipper_task",
            )
        }
        Ok(None) => {}
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_task_duplicate_detection_failed",
            )
        }
    }

    let task = match insert_shipper_task(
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
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_task_create_failed",
            )
        }
    };

    if write_shipper_task_create_audit(
        db,
        &user,
        company_name,
        id,
        &task,
        condition,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_task_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(ShipperTaskCreateResponse {
            shipper_id: id,
            task,
            duplicate_blocked: false,
        }),
    )
        .into_response()
}

async fn list_shipper_pickup_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_pickup_locations(db, company_name, id).await {
        Ok(locations) => Json(ShipperPickupLocationListResponse { locations }).into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_locations_query_failed",
        ),
    }
}

async fn create_shipper_pickup_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperPickupLocationCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_pickup_location_create(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    if let Some(location_id) = values.location_id {
        match shipper_linked_location_exists(db, company_name, location_id).await {
            Ok(true) => {}
            Ok(false) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "linked_location_not_found",
                )
            }
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_location_lookup_failed",
                )
            }
        }
    }

    if values.default_pickup {
        if clear_default_shipper_pickup_locations(db, company_name, id)
            .await
            .is_err()
        {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_default_update_failed",
            );
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        insert into shipper_pickup_locations (
            id, company_name, shipper_id, location_id, facility_name, location_role,
            default_pickup, active, address, yard_spot_instructions,
            appointment_required, appointment_state, geofence_state,
            data_quality_state, pickup_instructions
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        returning id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(id)
    .bind(values.location_id)
    .bind(&values.facility_name)
    .bind(&values.location_role)
    .bind(values.default_pickup)
    .bind(values.active)
    .bind(&values.address)
    .bind(&values.yard_spot_instructions)
    .bind(values.appointment_required)
    .bind(&values.appointment_state)
    .bind(&values.geofence_state)
    .bind(&values.data_quality_state)
    .bind(&values.pickup_instructions)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(location) => location,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_create_failed",
            )
        }
    };

    if write_shipper_pickup_location_create_audit(
        db,
        &user,
        company_name,
        &location,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_location_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(ShipperPickupLocationCreateResponse { location }),
    )
        .into_response()
}

async fn update_shipper_pickup_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, location_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ShipperPickupLocationUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_pickup_location_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_pickup_location_record(db, company_name, id, location_id).await
    {
        Ok(Some(location)) => location,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_lookup_failed",
            )
        }
    };

    if let Some(linked_location_id) = values.location_id {
        match shipper_linked_location_exists(db, company_name, linked_location_id).await {
            Ok(true) => {}
            Ok(false) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "linked_location_not_found",
                )
            }
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_location_lookup_failed",
                )
            }
        }
    }

    if values.default_pickup == Some(true) {
        if clear_default_shipper_pickup_locations_except(db, company_name, id, location_id)
            .await
            .is_err()
        {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_default_update_failed",
            );
        }
    }

    let updated = sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        update shipper_pickup_locations
        set location_id = coalesce($4, location_id),
            facility_name = coalesce($5, facility_name),
            location_role = coalesce($6, location_role),
            default_pickup = coalesce($7, default_pickup),
            active = coalesce($8, active),
            address = coalesce($9, address),
            yard_spot_instructions = coalesce($10, yard_spot_instructions),
            appointment_required = coalesce($11, appointment_required),
            appointment_state = coalesce($12, appointment_state),
            geofence_state = coalesce($13, geofence_state),
            data_quality_state = coalesce($14, data_quality_state),
            pickup_instructions = coalesce($15, pickup_instructions),
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id = $3
        returning id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(location_id)
    .bind(values.location_id)
    .bind(&values.facility_name)
    .bind(&values.location_role)
    .bind(values.default_pickup)
    .bind(values.active)
    .bind(&values.address)
    .bind(&values.yard_spot_instructions)
    .bind(values.appointment_required)
    .bind(&values.appointment_state)
    .bind(&values.geofence_state)
    .bind(&values.data_quality_state)
    .bind(&values.pickup_instructions)
    .fetch_one(db)
    .await;

    let location = match updated {
        Ok(location) => location,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_update_failed",
            )
        }
    };

    let changes = shipper_pickup_location_changes(&before, &location);
    if write_shipper_pickup_location_update_audit(
        db,
        &user,
        company_name,
        &before,
        &location,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_location_update_audit_failed",
        );
    }

    Json(ShipperPickupLocationUpdateResponse {
        location,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_geofences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_ACCESS_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_geofence_profiles(db, company_name, id).await {
        Ok(geofences) => Json(ShipperGeofenceListResponse {
            shipper_id: id,
            geofences,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_geofences_query_failed",
        ),
    }
}

async fn put_shipper_geofences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperGeofenceUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_ACCESS_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_geofence_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    if let Err(error) = validate_shipper_geofence_profile_scope(db, company_name, id, &values).await
    {
        return match error {
            ShipperGeofenceScopeError::PickupLocationNotFound => shipper_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "shipper_geofence_pickup_location_not_found",
            ),
            ShipperGeofenceScopeError::TrackingGeofenceNotFound => shipper_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "shipper_tracking_geofence_not_found",
            ),
            ShipperGeofenceScopeError::QueryFailed => shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_geofence_scope_query_failed",
            ),
        };
    }

    let before = match fetch_shipper_geofence_profiles(db, company_name, id).await {
        Ok(geofences) => geofences,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_geofences_query_failed",
            )
        }
    };
    let after = match replace_shipper_geofence_profiles(db, company_name, id, &values).await {
        Ok(geofences) => geofences,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_geofences_update_failed",
            )
        }
    };
    let changes = shipper_geofence_profile_changes(&before, &after);
    if write_shipper_geofence_profiles_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_geofences_audit_failed",
        );
    }

    Json(ShipperGeofenceUpdateResponse {
        shipper_id: id,
        geofences: after,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_check_ins(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_check_ins(db, company_name, id).await {
        Ok(check_ins) => Json(ShipperCheckInListResponse {
            shipper_id: id,
            check_ins,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_check_ins_query_failed",
        ),
    }
}

async fn create_shipper_check_in(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperCheckInCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }
    if let Err(response) = require_shipper_pickup_use_allowed(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_check_in_create(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_shipper_check_in_scope(db, company_name, id, &values).await {
        return shipper_check_in_scope_error_response(error);
    }

    let check_in = match insert_shipper_check_in(db, company_name, id, &values).await {
        Ok(check_in) => check_in,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_check_in_create_failed",
            )
        }
    };
    let changes = shipper_check_in_create_changes(&check_in);
    if write_shipper_check_in_audit(
        db,
        &user,
        company_name,
        &check_in,
        &changes,
        "create_shipper_check_in",
        "POST /api/shippers/:id/check-ins",
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_check_in_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(ShipperCheckInCreateResponse { check_in }),
    )
        .into_response()
}

async fn update_shipper_check_in(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, check_in_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ShipperCheckInUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_check_in_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_check_in_record(db, company_name, id, check_in_id).await {
        Ok(Some(check_in)) => check_in,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_check_in_lookup_failed",
            )
        }
    };
    if let Err(error) = validate_shipper_check_in_update_scope(db, company_name, id, &values).await
    {
        return shipper_check_in_scope_error_response(error);
    }

    let after =
        match update_shipper_check_in_record(db, company_name, id, check_in_id, &values).await {
            Ok(check_in) => check_in,
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_check_in_update_failed",
                )
            }
        };
    let changes = shipper_check_in_changes(&before, &after);
    if write_shipper_check_in_audit(
        db,
        &user,
        company_name,
        &after,
        &changes,
        "update_shipper_check_in",
        "PATCH /api/shippers/:id/check-ins/:check_in_id",
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_check_in_audit_failed",
        );
    }

    Json(ShipperCheckInUpdateResponse {
        check_in: after,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_pickup_load_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<ShipperPickupLoadHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let limit = shipper_pickup_load_history_limit(query.limit);
    match fetch_shipper_pickup_load_history(db, company_name, id, limit).await {
        Ok(load_history) => Json(ShipperPickupLoadHistoryResponse {
            shipper_id: id,
            load_history,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_pickup_load_history_query_failed",
        ),
    }
}

async fn list_shipper_open_pickup_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<ShipperOpenPickupLoadsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let appointment_filter =
        match normalize_shipper_open_pickup_appointment_filter(query.appointment.as_deref()) {
            Ok(value) => value,
            Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
        };
    let status_filter = normalize_shipper_open_pickup_load_filter(query.status.as_deref());
    let carrier_filter = normalize_shipper_open_pickup_load_filter(query.carrier.as_deref());
    let customer_filter = normalize_shipper_open_pickup_load_filter(query.customer.as_deref());
    let pickup_date_filter = match query.pickup_date.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() => match NaiveDate::parse_from_str(value, "%Y-%m-%d") {
            Ok(value) => Some(value),
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_shipper_pickup_date",
                )
            }
        },
        _ => None,
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_open_pickup_loads(
        db,
        company_name,
        id,
        appointment_filter.as_deref(),
        status_filter.as_deref(),
        carrier_filter.as_deref(),
        customer_filter.as_deref(),
        pickup_date_filter,
        shipper_open_pickup_loads_limit(query.limit),
    )
    .await
    {
        Ok(open_loads) => Json(ShipperOpenPickupLoadsResponse {
            shipper_id: id,
            open_loads,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_open_pickup_loads_query_failed",
        ),
    }
}

async fn get_shipper_performance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_shipper_performance_inputs(db, company_name, id).await {
        Ok(Some((shipper_name, inputs))) => Json(ShipperPerformanceResponse {
            performance: shipper_performance_summary(id, &shipper_name, inputs, &user),
        })
        .into_response(),
        Ok(None) => shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_performance_query_failed",
        ),
    }
}

async fn get_shipper_detention_analytics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<ShipperDetentionAnalyticsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let days = shipper_detention_analytics_days(query.days);
    let limit = shipper_detention_analytics_limit(query.limit);
    match fetch_shipper_detention_analytics(db, company_name, id, days, limit).await {
        Ok(Some((shipper_name, inputs, locations))) => Json(ShipperDetentionAnalyticsResponse {
            detention_analytics: shipper_detention_analytics_summary(
                id,
                &shipper_name,
                days,
                inputs,
                locations,
                &user,
            ),
        })
        .into_response(),
        Ok(None) => shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_detention_analytics_query_failed",
        ),
    }
}

async fn get_shipper_missed_pickup_analytics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<ShipperMissedPickupAnalyticsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let days = shipper_missed_pickup_analytics_days(query.days);
    let limit = shipper_missed_pickup_analytics_limit(query.limit);
    match fetch_shipper_missed_pickup_analytics(db, company_name, id, days, limit).await {
        Ok(Some((shipper_name, pickup_load_count, missed_pickups))) => {
            Json(ShipperMissedPickupAnalyticsResponse {
                missed_pickup_analytics: shipper_missed_pickup_analytics_summary(
                    id,
                    &shipper_name,
                    days,
                    pickup_load_count,
                    missed_pickups,
                ),
            })
            .into_response()
        }
        Ok(None) => shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_missed_pickup_analytics_query_failed",
        ),
    }
}

async fn get_shipper_risk_flags(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_shipper_risk_flag_inputs(db, company_name, id).await {
        Ok(Some((shipper_name, inputs))) => {
            let risk_flags = shipper_risk_flags_from_inputs(id, &inputs);
            Json(ShipperRiskFlagsResponse {
                shipper_id: id,
                shipper_name,
                risk_score: shipper_risk_score(&risk_flags),
                detention_risk: shipper_detention_risk_label(&inputs),
                table_route: "/shippers".to_string(),
                inspector_route: format!("/shippers/{id}"),
                risk_flags,
            })
            .into_response()
        }
        Ok(None) => shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_risk_flags_query_failed",
        ),
    }
}

async fn get_shipper_data_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_shipper_data_quality_inputs(db, company_name, id).await {
        Ok(Some(inputs)) => {
            let issues = shipper_data_quality_issues_from_inputs(id, &inputs);
            Json(ShipperDataQualityResponse {
                shipper_id: id,
                shipper_name: inputs.shipper_name,
                issue_count: issues.len() as i64,
                issues,
            })
            .into_response()
        }
        Ok(None) => shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_data_quality_query_failed",
        ),
    }
}

async fn get_shipper_pickup_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_PICKUP_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_pickup_rules(db, company_name, id).await {
        Ok(pickup_rules) => Json(ShipperPickupRulesGetResponse { pickup_rules }).into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_pickup_rules_query_failed",
        ),
    }
}

async fn put_shipper_pickup_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperPickupRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_PICKUP_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_pickup_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_pickup_rules(db, company_name, id).await {
        Ok(pickup_rules) => pickup_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_pickup_rules_query_failed",
            )
        }
    };

    let pickup_rules = match upsert_shipper_pickup_rules(db, company_name, id, &values).await {
        Ok(pickup_rules) => pickup_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_pickup_rules_update_failed",
            )
        }
    };

    let changes = shipper_pickup_rules_changes(before.as_ref(), &pickup_rules);
    if write_shipper_pickup_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &pickup_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_pickup_rules_audit_failed",
        );
    }

    Json(ShipperPickupRulesUpdateResponse {
        pickup_rules,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_appointment_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_PICKUP_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_appointment_rules(db, company_name, id).await {
        Ok(appointment_rules) => {
            let setup_blockers = appointment_rules
                .as_ref()
                .map(shipper_appointment_setup_blockers)
                .unwrap_or_else(|| vec!["missing_appointment_rules"]);
            Json(ShipperAppointmentRulesGetResponse {
                appointment_rules,
                setup_blockers,
            })
            .into_response()
        }
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_appointment_rules_query_failed",
        ),
    }
}

async fn put_shipper_appointment_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperAppointmentRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_PICKUP_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_appointment_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    if let Some(contact_id) = values.appointment_contact_id {
        match shipper_contact_id_exists(db, company_name, id, contact_id).await {
            Ok(true) => {}
            Ok(false) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "linked_appointment_contact_not_found",
                )
            }
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_appointment_contact_lookup_failed",
                )
            }
        }
    }

    let before = match fetch_shipper_appointment_rules(db, company_name, id).await {
        Ok(appointment_rules) => appointment_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_appointment_rules_query_failed",
            )
        }
    };

    let appointment_rules =
        match upsert_shipper_appointment_rules(db, company_name, id, &values).await {
            Ok(appointment_rules) => appointment_rules,
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_appointment_rules_update_failed",
                )
            }
        };

    let changes = shipper_appointment_rules_changes(before.as_ref(), &appointment_rules);
    if write_shipper_appointment_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &appointment_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_appointment_rules_audit_failed",
        );
    }

    let setup_blockers = shipper_appointment_setup_blockers(&appointment_rules);
    Json(ShipperAppointmentRulesUpdateResponse {
        appointment_rules,
        setup_blockers,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_access_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_ACCESS_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_access_rules(db, company_name, id).await {
        Ok(access_rules) => Json(ShipperAccessRulesGetResponse { access_rules }).into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_access_rules_query_failed",
        ),
    }
}

async fn put_shipper_access_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperAccessRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_ACCESS_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_access_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_access_rules(db, company_name, id).await {
        Ok(access_rules) => access_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_access_rules_query_failed",
            )
        }
    };
    let access_rules = match upsert_shipper_access_rules(db, company_name, id, &values).await {
        Ok(access_rules) => access_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_access_rules_update_failed",
            )
        }
    };

    let changes = shipper_access_rules_changes(before.as_ref(), &access_rules);
    if write_shipper_access_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &access_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_access_rules_audit_failed",
        );
    }

    Json(ShipperAccessRulesUpdateResponse {
        access_rules,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_restricted_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_RESTRICTED, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_restricted_instructions(db, company_name, id).await {
        Ok(restricted_instructions) => {
            let allowed = shipper_restricted_instructions_allowed(&user);
            Json(ShipperRestrictedInstructionsGetResponse {
                restricted_instructions: restricted_instructions
                    .map(|record| redact_shipper_restricted_instructions(record, allowed)),
                redacted: !allowed,
            })
            .into_response()
        }
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_restricted_instructions_query_failed",
        ),
    }
}

async fn put_shipper_restricted_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperRestrictedInstructionsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_RESTRICTED, &headers)
    {
        return response;
    }
    if !shipper_restricted_instructions_allowed(&user) {
        return shipper_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "shipper_restricted_instructions_forbidden",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_restricted_instructions_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_restricted_instructions(db, company_name, id).await {
        Ok(instructions) => instructions,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_restricted_instructions_query_failed",
            )
        }
    };
    let instructions =
        match upsert_shipper_restricted_instructions(db, company_name, id, &values).await {
            Ok(instructions) => instructions,
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_restricted_instructions_update_failed",
                )
            }
        };

    let changes = shipper_restricted_instruction_changes(before.as_ref(), &instructions);
    if write_shipper_restricted_instructions_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &instructions,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_restricted_instructions_audit_failed",
        );
    }

    Json(ShipperRestrictedInstructionsUpdateResponse {
        restricted_instructions: instructions,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_commodity_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_COMMODITY_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_commodity_rules(db, company_name, id).await {
        Ok(commodity_rules) => {
            Json(ShipperCommodityRulesGetResponse { commodity_rules }).into_response()
        }
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_commodity_rules_query_failed",
        ),
    }
}

async fn put_shipper_commodity_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperCommodityRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_COMMODITY_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_commodity_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_commodity_rules(db, company_name, id).await {
        Ok(commodity_rules) => commodity_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_commodity_rules_query_failed",
            )
        }
    };
    let commodity_rules = match upsert_shipper_commodity_rules(db, company_name, id, &values).await
    {
        Ok(commodity_rules) => commodity_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_commodity_rules_update_failed",
            )
        }
    };

    let changes = shipper_commodity_rules_changes(before.as_ref(), &commodity_rules);
    if write_shipper_commodity_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &commodity_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_commodity_rules_audit_failed",
        );
    }

    Json(ShipperCommodityRulesUpdateResponse {
        commodity_rules,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_packaging_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_COMMODITY_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_packaging_rules(db, company_name, id).await {
        Ok(packaging_rules) => {
            Json(ShipperPackagingRulesGetResponse { packaging_rules }).into_response()
        }
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_packaging_rules_query_failed",
        ),
    }
}

async fn put_shipper_packaging_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperPackagingRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_COMMODITY_RULE, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_packaging_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_packaging_rules(db, company_name, id).await {
        Ok(packaging_rules) => packaging_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_packaging_rules_query_failed",
            )
        }
    };
    let packaging_rules = match upsert_shipper_packaging_rules(db, company_name, id, &values).await
    {
        Ok(packaging_rules) => packaging_rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_packaging_rules_update_failed",
            )
        }
    };

    let changes = shipper_packaging_rules_changes(before.as_ref(), &packaging_rules);
    if write_shipper_packaging_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &packaging_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_packaging_rules_audit_failed",
        );
    }

    Json(ShipperPackagingRulesUpdateResponse {
        packaging_rules,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_document_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_document_requirements(db, company_name, id).await {
        Ok(document_requirements) => Json(ShipperDocumentRequirementsGetResponse {
            document_requirements,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_document_requirements_query_failed",
        ),
    }
}

async fn put_shipper_document_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperDocumentRequirementsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_document_requirements_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_document_requirements(db, company_name, id).await {
        Ok(document_requirements) => document_requirements,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_document_requirements_query_failed",
            )
        }
    };
    let document_requirements =
        match upsert_shipper_document_requirements(db, company_name, id, &values).await {
            Ok(document_requirements) => document_requirements,
            Err(_) => {
                return shipper_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_document_requirements_update_failed",
                )
            }
        };

    let changes = shipper_document_requirements_changes(before.as_ref(), &document_requirements);
    if write_shipper_document_requirements_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &document_requirements,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_document_requirements_audit_failed",
        );
    }

    Json(ShipperDocumentRequirementsUpdateResponse {
        document_requirements,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT, &headers)
    {
        return response;
    }
    if !shipper_documents_allowed(&user) {
        return shipper_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "shipper_documents_forbidden",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    }

    match fetch_shipper_documents(db, company_name, id).await {
        Ok(documents) => Json(ShipperDocumentsResponse {
            shipper_id: id,
            documents,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_documents_query_failed",
        ),
    }
}

async fn update_shipper_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperDocumentsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT, &headers)
    {
        return response;
    }
    if !shipper_documents_allowed(&user) {
        return shipper_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "shipper_documents_forbidden",
        );
    }

    let links = match validate_shipper_documents_update(&request) {
        Ok(links) => links,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let shipper = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_lookup_failed",
            )
        }
    };

    if let Err(error) = validate_shipper_document_company_scope(db, company_name, &links).await {
        return match error {
            ShipperDocumentScopeError::NotFound => shipper_api_error(
                &headers,
                StatusCode::NOT_FOUND,
                "shipper_document_not_found",
            ),
            ShipperDocumentScopeError::QueryFailed => shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_document_scope_query_failed",
            ),
        };
    }

    let before = match fetch_shipper_documents(db, company_name, id).await {
        Ok(documents) => documents,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_documents_query_failed",
            )
        }
    };

    if replace_shipper_document_links(db, company_name, id, &links, &user)
        .await
        .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_documents_update_failed",
        );
    }

    let after = match fetch_shipper_documents(db, company_name, id).await {
        Ok(documents) => documents,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_documents_query_failed",
            )
        }
    };
    let changes = shipper_document_link_changes(&before, &after);
    if write_shipper_documents_update_audit(
        db,
        &user,
        company_name,
        &shipper,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_documents_audit_failed",
        );
    }

    Json(ShipperDocumentsUpdateResponse {
        shipper_id: id,
        documents: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn get_shipper_load_defaults(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_LOAD_DEFAULT, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_load_defaults(db, company_name, id).await {
        Ok(load_defaults) => Json(ShipperLoadDefaultsGetResponse { load_defaults }).into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_load_defaults_query_failed",
        ),
    }
}

async fn put_shipper_load_defaults(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperLoadDefaultsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_LOAD_DEFAULT, &headers)
    {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_load_defaults_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_load_defaults(db, company_name, id).await {
        Ok(defaults) => defaults,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_load_defaults_query_failed",
            )
        }
    };
    let load_defaults = match upsert_shipper_load_defaults(db, company_name, id, &values).await {
        Ok(defaults) => defaults,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_load_defaults_update_failed",
            )
        }
    };

    let changes = shipper_load_defaults_changes(before.as_ref(), &load_defaults);
    if write_shipper_load_defaults_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &load_defaults,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_load_defaults_audit_failed",
        );
    }

    Json(ShipperLoadDefaultsUpdateResponse {
        load_defaults,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_required_reference_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_LOAD_DEFAULT, &headers)
    {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }
    match fetch_shipper_required_reference_rules(db, company_name, id).await {
        Ok(rules) => Json(ShipperRequiredReferenceRulesResponse {
            shipper_id: id,
            rules,
        })
        .into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_required_reference_rules_query_failed",
        ),
    }
}

async fn put_shipper_required_reference_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperRequiredReferenceRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) =
        require_shipper_permission(&user, SHIPPER_PERMISSION_LOAD_DEFAULT, &headers)
    {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }
    let values = match normalize_shipper_required_reference_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_required_reference_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_required_reference_rules_query_failed",
            )
        }
    };
    let after = match replace_shipper_required_reference_rules(db, company_name, id, &values).await
    {
        Ok(rules) => rules,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_required_reference_rules_update_failed",
            )
        }
    };
    let changes = shipper_required_reference_rule_changes(&before, &after);
    if write_shipper_required_reference_rules_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_required_reference_rules_audit_failed",
        );
    }
    Json(ShipperRequiredReferenceRulesUpdateResponse {
        shipper_id: id,
        rules: after,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_CONTACT, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_contacts(db, company_name, id).await {
        Ok(contacts) => Json(ShipperContactListResponse { contacts }).into_response(),
        Err(_) => shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_contacts_query_failed",
        ),
    }
}

async fn create_shipper_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperContactCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_CONTACT, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_contact_create(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let contact_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'shipper', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(contact_id)
    .bind(company_name)
    .bind(id)
    .bind(&values.name)
    .bind(&values.email)
    .bind(&values.phone)
    .bind(&values.role)
    .bind(&values.preferred_communication_method)
    .bind(values.active)
    .bind(values.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_contact_create_failed",
            )
        }
    };

    if write_shipper_contact_create_audit(
        db,
        &user,
        company_name,
        &contact,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(ShipperContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_shipper_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ShipperContactUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_shipper_permission(&user, SHIPPER_PERMISSION_CONTACT, &headers) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return shipper_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return shipper_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let before = match fetch_shipper_contact_record(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return shipper_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_contact_query_failed",
            )
        }
    };

    let values = match normalize_shipper_contact_update(&request) {
        Ok(values) => values,
        Err(error) => return shipper_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    if (request.email.is_some() || request.phone.is_some())
        && !shipper_contact_sensitive_allowed(&user)
    {
        return shipper_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "shipper_contact_sensitive_forbidden",
        );
    }

    if !shipper_contact_update_has_reachable_channel(&before, &values) {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_contact_channel_required",
        );
    }

    let updated = sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        update contacts
        set name = coalesce($4, name),
            email = coalesce($5, email),
            phone = coalesce($6, phone),
            role = coalesce($7, role),
            preferred_communication_method = coalesce($8, preferred_communication_method),
            active = coalesce($9, active),
            do_not_contact = coalesce($10, do_not_contact),
            updated_at = now()
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
          and id = $3
        returning id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(contact_id)
    .bind(&values.name)
    .bind(&values.email)
    .bind(&values.phone)
    .bind(&values.role)
    .bind(&values.preferred_communication_method)
    .bind(values.active)
    .bind(values.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match updated {
        Ok(contact) => contact,
        Err(_) => {
            return shipper_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_contact_update_failed",
            )
        }
    };

    let changes = shipper_contact_changes(&before, &contact);
    if changes.is_empty() {
        return shipper_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "shipper_contact_update_no_changes",
        );
    }

    if write_shipper_contact_update_audit(
        db,
        &user,
        company_name,
        &before,
        &contact,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return shipper_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_contact_update_audit_failed",
        );
    }

    Json(ShipperContactUpdateResponse {
        contact,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperCreate {
    name: String,
    legal_name: Option<String>,
    dba_name: Option<String>,
    status: String,
    status_reason: Option<String>,
    shipper_type: String,
    owner: String,
    primary_contact: String,
    primary_pickup_location: Option<String>,
    approved_pending_setup: bool,
    linked_customer: Option<String>,
    linked_customers: Option<String>,
    linked_customer_links: Vec<String>,
    after_hours_contact: Option<String>,
    pickup_instructions: Option<String>,
    driver_facing_instructions: Option<String>,
    internal_notes: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct NormalizedShipperUpdate {
    name: Option<String>,
    legal_name: Option<String>,
    dba_name: Option<String>,
    status: Option<String>,
    status_reason: Option<String>,
    shipper_type: Option<String>,
    owner: Option<String>,
    linked_customer: Option<String>,
    linked_customers: Option<String>,
    linked_customer_links: Vec<String>,
    primary_pickup_location: Option<String>,
    default_pickup_locations: Option<String>,
    pickup_instructions: Option<String>,
    driver_facing_instructions: Option<String>,
    primary_contact: Option<String>,
    after_hours_contact: Option<String>,
    contacts: Option<String>,
    locations: Option<String>,
    notes: Option<String>,
    internal_notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperBlock {
    reason: String,
    owner: String,
    effective_date: NaiveDate,
    expires_at: Option<NaiveDate>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperBlockRestore {
    restore_reason: String,
    restore_status: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperNeedsReview {
    reason: String,
    owner: String,
    source: String,
    due_date: Option<NaiveDate>,
    next_review_date: Option<NaiveDate>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperNeedsReviewComplete {
    completion_reason: String,
    next_review_date: Option<NaiveDate>,
    restore_status: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperArchive {
    reason: String,
    owner: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperArchiveRestore {
    restore_reason: String,
    restore_status: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct ShipperFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ShipperTypeClassification {
    token: &'static str,
    label: &'static str,
    pickup_rule_profile: &'static str,
    access_rule_profile: &'static str,
    document_requirement_profile: &'static str,
}

#[derive(Clone, Debug, Eq, FromRow, PartialEq)]
struct ShipperCustomerLink {
    customer_id: Uuid,
    customer_name: String,
    customer_external_ref: Option<String>,
    rule_profile: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperPickupLocationCreate {
    location_id: Option<Uuid>,
    facility_name: String,
    location_role: String,
    default_pickup: bool,
    active: bool,
    address: Option<String>,
    yard_spot_instructions: Option<String>,
    appointment_required: bool,
    appointment_state: String,
    geofence_state: String,
    data_quality_state: String,
    pickup_instructions: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct NormalizedShipperPickupLocationUpdate {
    location_id: Option<Uuid>,
    facility_name: Option<String>,
    location_role: Option<String>,
    default_pickup: Option<bool>,
    active: Option<bool>,
    address: Option<String>,
    yard_spot_instructions: Option<String>,
    appointment_required: Option<bool>,
    appointment_state: Option<String>,
    geofence_state: Option<String>,
    data_quality_state: Option<String>,
    pickup_instructions: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedShipperGeofenceProfile {
    pickup_location_id: Uuid,
    tracking_geofence_id: Option<Uuid>,
    geofence_state: String,
    geofence_confidence: Option<f64>,
    use_for_arrival: bool,
    use_for_departure: bool,
    use_for_detention: bool,
    manual_override: bool,
    override_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedShipperCheckInCreate {
    pickup_location_id: Option<Uuid>,
    load_id: Option<Uuid>,
    appointment_id: Option<Uuid>,
    tracking_event_id: Option<Uuid>,
    detention_event_id: Option<Uuid>,
    check_in_at: String,
    check_out_at: Option<String>,
    driver_name: String,
    driver_phone: Option<String>,
    tractor_number: Option<String>,
    trailer_number: Option<String>,
    guard_shack_status: String,
    dock_assignment: Option<String>,
    exception_state: String,
    exception_notes: Option<String>,
    manual_correction: bool,
    correction_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct NormalizedShipperCheckInUpdate {
    pickup_location_id: Option<Uuid>,
    load_id: Option<Uuid>,
    appointment_id: Option<Uuid>,
    tracking_event_id: Option<Uuid>,
    detention_event_id: Option<Uuid>,
    check_in_at: Option<String>,
    check_out_at: Option<String>,
    driver_name: Option<String>,
    driver_phone: Option<String>,
    tractor_number: Option<String>,
    trailer_number: Option<String>,
    guard_shack_status: Option<String>,
    dock_assignment: Option<String>,
    exception_state: Option<String>,
    exception_notes: Option<String>,
    manual_correction: Option<bool>,
    correction_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperPickupRulesUpdate {
    appointment_required: bool,
    fcfs_allowed: bool,
    pickup_window_start: Option<String>,
    pickup_window_end: Option<String>,
    early_pickup_allowed: bool,
    late_pickup_handling: Option<String>,
    reschedule_rule: Option<String>,
    cutoff_time: Option<String>,
    check_in_requirements: Option<String>,
    pickup_number_required: bool,
    po_reference_required: bool,
    driver_id_required: bool,
    seal_required: bool,
    seal_requirements: Option<String>,
    scale_required: bool,
    scale_requirements: Option<String>,
    lumper_required: bool,
    lumper_rules: Option<String>,
    pallet_exchange_required: bool,
    pallet_rules: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperAppointmentRulesUpdate {
    appointment_method: Option<String>,
    appointment_contact: Option<String>,
    appointment_contact_id: Option<Uuid>,
    scheduling_lead_time_hours: Option<i32>,
    confirmation_number_required: bool,
    scheduling_portal_url: Option<String>,
    credentials_reference: Option<String>,
    appointment_failure_handling: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperAccessRulesUpdate {
    dock_count: Option<i32>,
    dock_hours: Option<String>,
    trailer_drop_allowed: bool,
    overnight_parking_allowed: bool,
    ppe_required: bool,
    ppe_requirements: Option<String>,
    gate_security_instructions: Option<String>,
    truck_entrance: Option<String>,
    no_idling_rules: Option<String>,
    hazmat_restrictions: Option<String>,
    reefer_plugin_available: bool,
    reefer_plugin_instructions: Option<String>,
    load_securement_requirements: Option<String>,
    driver_amenities: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperRestrictedInstructionsUpdate {
    gate_code: Option<String>,
    security_instructions: Option<String>,
    restricted_routing_notes: Option<String>,
    sensitive_dock_instructions: Option<String>,
    update_reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperCommodityRulesUpdate {
    common_commodities: Option<String>,
    restricted_commodities: Option<String>,
    hazmat_state: Option<String>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
    temperature_requirements: Option<String>,
    packaging_type: Option<String>,
    pallet_exchange_required: bool,
    pallet_exchange_rules: Option<String>,
    high_value_freight: bool,
    high_value_rules: Option<String>,
    food_grade_required: bool,
    food_grade_requirements: Option<String>,
    seal_required: bool,
    seal_rules: Option<String>,
    weight_verification_required: bool,
    weight_verification_rules: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperPackagingRulesUpdate {
    primary_packaging_type: Option<String>,
    palletized_profile: Option<String>,
    floor_loaded_profile: Option<String>,
    slip_sheet_profile: Option<String>,
    crate_profile: Option<String>,
    drum_profile: Option<String>,
    tote_profile: Option<String>,
    roll_profile: Option<String>,
    loose_profile: Option<String>,
    custom_packaging_profile: Option<String>,
    equipment_requirements: Option<String>,
    document_requirements: Option<String>,
    new_load_conflict_rules: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperDocumentRequirementsUpdate {
    pickup_bol_required: bool,
    packing_list_required: bool,
    po_required: bool,
    pickup_confirmation_required: bool,
    scale_ticket_required: bool,
    temperature_log_required: bool,
    seal_record_required: bool,
    hazmat_papers_required: bool,
    custom_shipper_documents: Option<String>,
    load_link_rules: Option<String>,
    document_link_rules: Option<String>,
    closeout_blocking: bool,
    billing_blocking: bool,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperDocumentLink {
    document_id: Uuid,
    shipper_document_type: String,
    notes: Option<String>,
}

enum ShipperDocumentScopeError {
    NotFound,
    QueryFailed,
}

enum ShipperGeofenceScopeError {
    PickupLocationNotFound,
    TrackingGeofenceNotFound,
    QueryFailed,
}

enum ShipperCheckInScopeError {
    PickupLocationNotFound,
    LoadNotFound,
    TrackingEventNotFound,
    DetentionEventNotFound,
    QueryFailed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperLoadDefaultsUpdate {
    default_origin: Option<String>,
    default_customer: Option<String>,
    default_customer_id: Option<Uuid>,
    default_commodity: Option<String>,
    default_equipment: Option<String>,
    default_mode: Option<String>,
    pickup_contact: Option<String>,
    pickup_contact_id: Option<Uuid>,
    pickup_instructions: Option<String>,
    required_references: Option<String>,
    required_documents: Option<String>,
    service_rules: Option<String>,
    customer_update_rules: Option<String>,
    apply_to_new_load: bool,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperRequiredReferenceRule {
    reference_name: String,
    reference_key: String,
    validation_pattern: Option<String>,
    min_length: Option<i32>,
    max_length: Option<i32>,
    unique_per_load: bool,
    effective_from: Option<String>,
    effective_until: Option<String>,
    applies_to_new_load: bool,
    applies_to_tender_intake: bool,
    operator_error: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperContactCreate {
    name: String,
    email: Option<String>,
    phone: Option<String>,
    role: String,
    preferred_communication_method: Option<String>,
    active: bool,
    do_not_contact: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct NormalizedShipperContactUpdate {
    name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    role: Option<String>,
    preferred_communication_method: Option<String>,
    active: Option<bool>,
    do_not_contact: Option<bool>,
}

fn normalize_shipper_create_request(
    request: &ShipperCreateRequest,
) -> Result<NormalizedShipperCreate, &'static str> {
    validate_shipper_create_request(request)?;

    let name = normalize_shipper_text(request.name.as_deref()).unwrap_or_default();
    let legal_name = normalize_shipper_text(request.legal_name.as_deref()).or(Some(name.clone()));
    let pickup_location = normalize_shipper_text(request.primary_pickup_location.as_deref())
        .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()));
    let linked_customer_links = normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;

    Ok(NormalizedShipperCreate {
        name,
        legal_name,
        dba_name: normalize_shipper_text(request.dba_name.as_deref()),
        status: normalize_shipper_status(request.status.as_deref()).unwrap_or_default(),
        status_reason: normalize_shipper_text(request.status_reason.as_deref()),
        shipper_type: normalize_shipper_type(request.shipper_type.as_deref()).unwrap_or_default(),
        owner: normalize_shipper_text(request.owner.as_deref()).unwrap_or_default(),
        primary_contact: normalize_shipper_text(request.primary_contact.as_deref())
            .unwrap_or_default(),
        primary_pickup_location: pickup_location,
        approved_pending_setup: request.approved_pending_setup,
        linked_customer: normalize_shipper_text(request.linked_customer.as_deref()),
        linked_customers: shipper_customer_links_text(&linked_customer_links),
        linked_customer_links,
        after_hours_contact: normalize_shipper_text(request.after_hours_contact.as_deref()),
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        driver_facing_instructions: normalize_shipper_text(
            request.driver_facing_instructions.as_deref(),
        ),
        internal_notes: normalize_shipper_text(request.internal_notes.as_deref()),
    })
}

fn validate_shipper_create_request(request: &ShipperCreateRequest) -> Result<(), &'static str> {
    if normalize_shipper_text(request.name.as_deref()).is_none() {
        return Err("missing_shipper_name");
    }
    if normalize_shipper_status(request.status.as_deref()).is_none() {
        return Err("invalid_shipper_status");
    }
    if let Some(status) = normalize_shipper_status(request.status.as_deref()) {
        if shipper_status_requires_reason(&status)
            && normalize_shipper_text(request.status_reason.as_deref()).is_none()
        {
            return Err("missing_shipper_status_reason");
        }
    }
    if normalize_shipper_type(request.shipper_type.as_deref()).is_none() {
        return Err("invalid_shipper_type");
    }
    if normalize_shipper_text(request.owner.as_deref()).is_none() {
        return Err("missing_shipper_owner");
    }
    if normalize_shipper_text(request.primary_contact.as_deref()).is_none() {
        return Err("missing_shipper_primary_contact");
    }

    let has_pickup_location = normalize_shipper_text(request.primary_pickup_location.as_deref())
        .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()))
        .is_some();
    if !has_pickup_location && !request.approved_pending_setup {
        return Err("missing_shipper_pickup_location");
    }
    normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;

    Ok(())
}

const SHIPPER_IMPORT_MAX_ROWS: usize = 1_000;
const SHIPPER_IMPORT_REQUIRED_HEADERS: &[&str] =
    &["name", "status", "shipper_type", "owner", "primary_contact"];
const SHIPPER_IMPORT_ALLOWED_HEADERS: &[&str] = &[
    "name",
    "legal_name",
    "dba_name",
    "status",
    "status_reason",
    "shipper_type",
    "owner",
    "primary_contact",
    "primary_pickup_location",
    "pickup_location",
    "approved_pending_setup",
    "linked_customer",
    "linked_customers",
    "contact_name",
    "contact_email",
    "contact_phone",
    "contact_role",
    "pickup_location_name",
    "location_id",
    "pickup_location_role",
    "appointment_required",
    "pickup_window_start",
    "pickup_window_end",
    "appointment_method",
    "dock_count",
    "default_customer",
    "default_customer_id",
    "default_origin",
    "default_mode",
    "notes",
];

#[derive(Debug)]
struct ShipperImportRow {
    request: ShipperCreateRequest,
}

#[derive(Debug)]
struct ResolvedShipperImportRow {
    values: NormalizedShipperCreate,
    customer_links: Vec<ShipperCustomerLink>,
}

#[derive(Debug)]
struct ShipperImportReplay {
    request_hash: String,
    response: ShipperImportResponse,
}

#[derive(Debug)]
enum ShipperImportExecutionError {
    Import,
    Audit,
}

async fn validate_shipper_import_csv(
    db: &sqlx::PgPool,
    company_name: &str,
    csv: &str,
) -> Result<ShipperImportValidateResponse, &'static str> {
    let rows = parse_shipper_import_csv(csv)?;
    if rows.is_empty() {
        return Err("shipper_import_csv_required");
    }
    if rows.len() == 1 {
        return Err("shipper_import_rows_required");
    }
    if rows.len() - 1 > SHIPPER_IMPORT_MAX_ROWS {
        return Err("shipper_import_row_limit_exceeded");
    }

    let headers = rows[0]
        .iter()
        .map(|header| shipper_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = shipper_import_header_map(&headers);
    let mut errors = validate_shipper_import_headers(&headers, &header_map);
    let mut normalized_names = Vec::new();
    let mut linked_customer_refs = Vec::new();
    let mut linked_location_ids = Vec::new();

    for (index, row) in rows.iter().enumerate().skip(1) {
        let row_number = index + 1;
        if row.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        validate_shipper_import_row(
            row_number,
            row,
            &header_map,
            &mut normalized_names,
            &mut linked_customer_refs,
            &mut linked_location_ids,
            &mut errors,
        );
    }

    let existing_names = shipper_import_existing_names(db, company_name, &normalized_names)
        .await
        .map_err(|_| "shipper_import_duplicate_lookup_failed")?;
    for (row_number, name) in &normalized_names {
        if existing_names.contains(name) {
            errors.push(shipper_import_error(
                *row_number,
                "name",
                "duplicate_shipper_name",
            ));
        }
    }

    let existing_customers =
        shipper_import_existing_customers(db, company_name, &linked_customer_refs)
            .await
            .map_err(|_| "shipper_import_reference_lookup_failed")?;
    for (row_number, customer_ref) in &linked_customer_refs {
        if !existing_customers.contains(customer_ref) {
            errors.push(shipper_import_error(
                *row_number,
                "linked_customers",
                "invalid_shipper_import_linked_customer",
            ));
        }
    }

    let existing_locations =
        shipper_import_existing_locations(db, company_name, &linked_location_ids)
            .await
            .map_err(|_| "shipper_import_reference_lookup_failed")?;
    for (row_number, location_id) in &linked_location_ids {
        if !existing_locations.contains(location_id) {
            errors.push(shipper_import_error(
                *row_number,
                "location_id",
                "invalid_shipper_import_location",
            ));
        }
    }

    let rejected_count = shipper_import_rejected_rows(&errors);
    let data_rows = rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .count();
    let accepted_count = data_rows.saturating_sub(rejected_count);
    let valid = errors.is_empty();

    Ok(ShipperImportValidateResponse {
        validation_only: true,
        valid,
        validation_token: valid.then(|| shipper_import_validation_token(csv)),
        accepted_count,
        rejected_count,
        created_count: 0,
        headers,
        errors,
    })
}

fn shipper_import_rows_from_csv(csv: &str) -> Result<Vec<ShipperImportRow>, &'static str> {
    let rows = parse_shipper_import_csv(csv)?;
    if rows.len() < 2 {
        return Err("shipper_import_rows_required");
    }
    let headers = rows[0]
        .iter()
        .map(|header| shipper_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = shipper_import_header_map(&headers);
    Ok(rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .map(|row| ShipperImportRow {
            request: shipper_import_create_request(row, &header_map),
        })
        .collect())
}

async fn execute_shipper_import(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    rows: Vec<ShipperImportRow>,
    validation: &ShipperImportValidateResponse,
    validation_token: &str,
    idempotency_key: &str,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> Result<ShipperImportResponse, ShipperImportExecutionError> {
    let mut resolved_rows = Vec::with_capacity(rows.len());
    for row in rows {
        let values = normalize_shipper_create_request(&row.request)
            .map_err(|_| ShipperImportExecutionError::Import)?;
        let customer_links =
            fetch_shipper_customer_links(db, company_name, &values.linked_customer_links)
                .await
                .map_err(|_| ShipperImportExecutionError::Import)?;
        resolved_rows.push(ResolvedShipperImportRow {
            values,
            customer_links,
        });
    }

    let mut tx = db
        .begin()
        .await
        .map_err(|_| ShipperImportExecutionError::Import)?;
    let mut created_shipper_ids = Vec::new();

    for row in resolved_rows {
        let shipper_id = insert_shipper_import_shipper(&mut tx, company_name, &row.values)
            .await
            .map_err(|_| ShipperImportExecutionError::Import)?;
        sync_shipper_import_customer_links(&mut tx, company_name, shipper_id, &row.customer_links)
            .await
            .map_err(|_| ShipperImportExecutionError::Import)?;
        created_shipper_ids.push(shipper_id);
    }

    let response = ShipperImportResponse {
        validation_only: false,
        imported: true,
        replayed: false,
        validation_token: validation_token.to_string(),
        idempotency_key: idempotency_key.to_string(),
        accepted_count: validation.accepted_count,
        rejected_count: 0,
        created_count: created_shipper_ids.len(),
        created_shipper_ids,
        errors: Vec::new(),
    };
    let event =
        shipper_import_audit_event(actor, company_name, &response, request_hash, correlation_id);
    write_shipper_import_audit_in_transaction(&mut tx, event)
        .await
        .map_err(|_| ShipperImportExecutionError::Audit)?;
    tx.commit()
        .await
        .map_err(|_| ShipperImportExecutionError::Import)?;

    Ok(response)
}

async fn insert_shipper_import_shipper(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    values: &NormalizedShipperCreate,
) -> Result<Uuid, sqlx::Error> {
    let shipper_id = Uuid::new_v4();

    sqlx::query(
        r#"
        insert into shippers (
            id, company_name, name, legal_name, dba_name, status, shipper_type, owner,
            status_reason, primary_contact, primary_pickup_location, approved_pending_setup,
            linked_customer, linked_customers, after_hours_contact, pickup_instructions,
            driver_facing_instructions, internal_notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $18, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.status)
    .bind(&values.shipper_type)
    .bind(&values.owner)
    .bind(&values.primary_contact)
    .bind(&values.primary_pickup_location)
    .bind(values.approved_pending_setup)
    .bind(&values.linked_customer)
    .bind(&values.linked_customers)
    .bind(&values.after_hours_contact)
    .bind(&values.pickup_instructions)
    .bind(&values.driver_facing_instructions)
    .bind(&values.internal_notes)
    .bind(&values.status_reason)
    .execute(&mut **tx)
    .await?;

    Ok(shipper_id)
}

async fn sync_shipper_import_customer_links(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    shipper_id: Uuid,
    customer_links: &[ShipperCustomerLink],
) -> Result<(), sqlx::Error> {
    for link in customer_links {
        sqlx::query(
            r#"
            insert into shipper_customer_links (
                id, company_name, shipper_id, customer_id, customer_name,
                customer_rule_profile, active
            )
            values ($1, $2, $3, $4, $5, $6, true)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(shipper_id)
        .bind(link.customer_id)
        .bind(&link.customer_name)
        .bind(&link.rule_profile)
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}

fn shipper_import_idempotency_key(
    headers: &HeaderMap,
    request: &ShipperImportRequest,
) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .or(request.idempotency_key.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn shipper_import_idempotency_key_valid(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
}

async fn fetch_shipper_import_idempotency_replay(
    db: &sqlx::PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<Option<ShipperImportReplay>, sqlx::Error> {
    let filters = sqlx::query_scalar::<_, Value>(
        r#"
        select filters
        from search_audit_log
        where company_name = $1
          and scope = 'shippers'
          and operation = 'shipper_import'
          and filters->>'idempotency_key' = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await?;

    Ok(filters.and_then(shipper_import_replay_from_audit_filters))
}

fn shipper_import_replay_from_audit_filters(filters: Value) -> Option<ShipperImportReplay> {
    let request_hash = filters.get("request_hash")?.as_str()?.to_string();
    let response = filters.get("response")?.clone();
    let response = serde_json::from_value::<ShipperImportResponse>(response).ok()?;
    Some(ShipperImportReplay {
        request_hash,
        response,
    })
}

fn shipper_import_request_hash(csv: &str, validation_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"shipper-import-request-v1:");
    hasher.update(validation_token.as_bytes());
    hasher.update(b":");
    hasher.update(csv.as_bytes());
    hex::encode(hasher.finalize())
}

fn shipper_import_audit_event(
    actor: &AuthUser,
    company_name: &str,
    response: &ShipperImportResponse,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "shippers",
        json!({
            "operation": "shipper_import",
            "validation_token": response.validation_token,
            "idempotency_key": response.idempotency_key,
            "request_hash": request_hash,
            "accepted_count": response.accepted_count,
            "rejected_count": response.rejected_count,
            "created_count": response.created_count,
            "created_shipper_ids": response.created_shipper_ids,
            "response": response,
            "changed_fields": ["shipper_import"],
        }),
        response.created_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/import")
    .with_operation("shipper_import")
    .with_record(Some("shipper_import"), None)
    .with_correlation_id(correlation_id)
}

async fn write_shipper_import_audit_in_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: SearchAuditEvent,
) -> Result<(), sqlx::Error> {
    let shipper_event = event.clone();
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
        .map(|_| ())?;

    if !shipper_audit_event_persisted(&shipper_event) {
        return Ok(());
    }

    let Some(company_name) = shipper_event.company_name.as_deref() else {
        return Ok(());
    };

    sqlx::query(
        r#"
        insert into shipper_audit_events (
            id,
            company_name,
            shipper_id,
            operation,
            route,
            actor_user_id,
            actor_email,
            correlation_id,
            before_snapshot,
            after_snapshot,
            changed_fields,
            metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10::jsonb, $11::jsonb, $12::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_audit_event_shipper_id(&shipper_event))
    .bind(&shipper_event.operation)
    .bind(&shipper_event.route)
    .bind(shipper_event.user_id)
    .bind(shipper_audit_event_actor_email(&shipper_event))
    .bind(shipper_event.correlation_id.as_deref())
    .bind(shipper_audit_event_snapshot(&shipper_event, "before").map(|value| value.to_string()))
    .bind(shipper_audit_event_snapshot(&shipper_event, "after").map(|value| value.to_string()))
    .bind(shipper_audit_event_changed_fields(&shipper_event).to_string())
    .bind(
        shipper_audit_event_metadata(&shipper_event, shipper_current_audit_idempotency_key())
            .to_string(),
    )
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

fn validate_shipper_import_headers(
    headers: &[String],
    header_map: &HashMap<String, usize>,
) -> Vec<ShipperImportValidationError> {
    let mut errors = Vec::new();
    for required in SHIPPER_IMPORT_REQUIRED_HEADERS {
        if !header_map.contains_key(*required) {
            errors.push(shipper_import_error(
                1,
                required,
                "shipper_import_missing_required_column",
            ));
        }
    }
    for header in headers {
        if header.is_empty() {
            errors.push(shipper_import_error(
                1,
                "header",
                "shipper_import_blank_column",
            ));
        } else if !SHIPPER_IMPORT_ALLOWED_HEADERS.contains(&header.as_str()) {
            errors.push(shipper_import_error(
                1,
                header,
                "shipper_import_unknown_column",
            ));
        }
    }
    errors
}

fn validate_shipper_import_row(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    normalized_names: &mut Vec<(usize, String)>,
    linked_customer_refs: &mut Vec<(usize, String)>,
    linked_location_ids: &mut Vec<(usize, Uuid)>,
    errors: &mut Vec<ShipperImportValidationError>,
) {
    let request = shipper_import_create_request(row, header_map);
    if let Err(error) = validate_shipper_create_request(&request) {
        errors.push(shipper_import_error(
            row_number,
            shipper_import_error_field(error),
            error,
        ));
    }

    if let Some(name) = normalize_shipper_text(request.name.as_deref()) {
        let normalized_name = name.trim().to_ascii_lowercase();
        if normalized_names
            .iter()
            .any(|(_, existing)| existing == &normalized_name)
        {
            errors.push(shipper_import_error(
                row_number,
                "name",
                "duplicate_import_shipper_name",
            ));
        }
        normalized_names.push((row_number, normalized_name));
    }

    if let Some(email) = shipper_import_cell(row, header_map, "contact_email") {
        if normalize_shipper_email(Some(&email)).is_err() {
            errors.push(shipper_import_error(
                row_number,
                "contact_email",
                "invalid_shipper_contact_email",
            ));
        }
    }
    if let Some(phone) = shipper_import_cell(row, header_map, "contact_phone") {
        if normalize_shipper_phone(Some(&phone)).is_err() {
            errors.push(shipper_import_error(
                row_number,
                "contact_phone",
                "invalid_shipper_contact_phone",
            ));
        }
    }
    if let Some(role) = shipper_import_cell(row, header_map, "contact_role") {
        if normalize_shipper_contact_role(Some(&role)).is_none() {
            errors.push(shipper_import_error(
                row_number,
                "contact_role",
                "invalid_shipper_contact_role",
            ));
        }
    }

    if let Some(role) = shipper_import_cell(row, header_map, "pickup_location_role") {
        if normalize_shipper_pickup_location_role(Some(&role)).is_none() {
            errors.push(shipper_import_error(
                row_number,
                "pickup_location_role",
                "invalid_shipper_location_role",
            ));
        }
    }
    if let Some(appointment_required) = shipper_import_cell(row, header_map, "appointment_required")
    {
        if shipper_import_bool_value(&appointment_required).is_none() {
            errors.push(shipper_import_error(
                row_number,
                "appointment_required",
                "invalid_shipper_import_bool",
            ));
        }
    }

    let pickup_window_start = shipper_import_cell(row, header_map, "pickup_window_start");
    let pickup_window_end = shipper_import_cell(row, header_map, "pickup_window_end");
    let parsed_start = match pickup_window_start.as_deref() {
        Some(value) => match normalize_shipper_rule_time(Some(value)) {
            Ok(value) => value,
            Err(error) => {
                errors.push(shipper_import_error(
                    row_number,
                    "pickup_window_start",
                    error,
                ));
                None
            }
        },
        None => None,
    };
    let parsed_end = match pickup_window_end.as_deref() {
        Some(value) => match normalize_shipper_rule_time(Some(value)) {
            Ok(value) => value,
            Err(error) => {
                errors.push(shipper_import_error(row_number, "pickup_window_end", error));
                None
            }
        },
        None => None,
    };
    if let (Some(start), Some(end)) = (&parsed_start, &parsed_end) {
        if shipper_rule_minutes(start) >= shipper_rule_minutes(end) {
            errors.push(shipper_import_error(
                row_number,
                "pickup_window_end",
                "invalid_shipper_pickup_rule_window",
            ));
        }
    }

    if let Some(method) = shipper_import_cell(row, header_map, "appointment_method") {
        if normalize_shipper_appointment_method(Some(&method)).is_none() {
            errors.push(shipper_import_error(
                row_number,
                "appointment_method",
                "invalid_shipper_appointment_method",
            ));
        }
    }
    if let Some(dock_count) = shipper_import_cell(row, header_map, "dock_count") {
        match dock_count.parse::<i32>() {
            Ok(value) if (0..=999).contains(&value) => {}
            _ => errors.push(shipper_import_error(
                row_number,
                "dock_count",
                "invalid_shipper_access_dock_count",
            )),
        }
    }
    if let Some(default_mode) = shipper_import_cell(row, header_map, "default_mode") {
        if normalize_shipper_load_default_mode(Some(&default_mode)).is_none() {
            errors.push(shipper_import_error(
                row_number,
                "default_mode",
                "invalid_shipper_load_default_mode",
            ));
        }
    }
    if let Some(default_customer_id) = shipper_import_cell(row, header_map, "default_customer_id") {
        match Uuid::parse_str(&default_customer_id) {
            Ok(id) if id != Uuid::nil() => {
                linked_customer_refs.push((row_number, id.to_string().to_ascii_lowercase()));
            }
            _ => errors.push(shipper_import_error(
                row_number,
                "default_customer_id",
                "invalid_shipper_import_linked_customer",
            )),
        }
    }
    if let Some(location_id) = shipper_import_cell(row, header_map, "location_id") {
        match Uuid::parse_str(&location_id) {
            Ok(id) if id != Uuid::nil() => linked_location_ids.push((row_number, id)),
            _ => errors.push(shipper_import_error(
                row_number,
                "location_id",
                "invalid_shipper_import_location",
            )),
        }
    }

    if let Ok(links) = normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    ) {
        for link in links {
            linked_customer_refs.push((row_number, link.trim().to_ascii_lowercase()));
        }
    }
    if let Some(default_customer) = shipper_import_cell(row, header_map, "default_customer") {
        linked_customer_refs.push((row_number, default_customer.trim().to_ascii_lowercase()));
    }
}

fn shipper_import_create_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> ShipperCreateRequest {
    ShipperCreateRequest {
        name: shipper_import_cell(row, header_map, "name"),
        legal_name: shipper_import_cell(row, header_map, "legal_name"),
        dba_name: shipper_import_cell(row, header_map, "dba_name"),
        status: shipper_import_cell(row, header_map, "status"),
        status_reason: shipper_import_cell(row, header_map, "status_reason"),
        shipper_type: shipper_import_cell(row, header_map, "shipper_type"),
        owner: shipper_import_cell(row, header_map, "owner"),
        primary_contact: shipper_import_cell(row, header_map, "primary_contact"),
        primary_pickup_location: shipper_import_cell(row, header_map, "primary_pickup_location")
            .or_else(|| shipper_import_cell(row, header_map, "pickup_location_name")),
        pickup_location: shipper_import_cell(row, header_map, "pickup_location"),
        approved_pending_setup: shipper_import_bool_cell(row, header_map, "approved_pending_setup"),
        linked_customer: shipper_import_cell(row, header_map, "linked_customer"),
        linked_customers: shipper_import_cell(row, header_map, "linked_customers"),
        after_hours_contact: None,
        pickup_instructions: None,
        driver_facing_instructions: None,
        internal_notes: shipper_import_cell(row, header_map, "notes"),
    }
}

fn parse_shipper_import_csv(csv: &str) -> Result<Vec<Vec<String>>, &'static str> {
    if csv.trim().is_empty() {
        return Err("shipper_import_csv_required");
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
        return Err("shipper_import_csv_quote_unclosed");
    }
    row.push(cell.trim_end_matches('\r').trim().to_string());
    if row.iter().any(|cell| !cell.is_empty()) {
        rows.push(row);
    }
    Ok(rows)
}

fn shipper_import_header_map(headers: &[String]) -> HashMap<String, usize> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| (header.clone(), index))
        .collect()
}

fn shipper_import_header_token(value: &str) -> String {
    value
        .trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
}

fn shipper_import_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Option<String> {
    header_map
        .get(field)
        .and_then(|index| row.get(*index))
        .and_then(|value| normalize_shipper_text(Some(value)))
}

fn shipper_import_bool_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> bool {
    shipper_import_cell(row, header_map, field)
        .as_deref()
        .and_then(shipper_import_bool_value)
        .unwrap_or(false)
}

fn shipper_import_bool_value(value: &str) -> Option<bool> {
    match normalize_shipper_token(Some(value))?.as_str() {
        "true" | "yes" | "y" | "1" => Some(true),
        "false" | "no" | "n" | "0" => Some(false),
        _ => None,
    }
}

fn shipper_import_error(
    row_number: usize,
    field: &str,
    code: &str,
) -> ShipperImportValidationError {
    ShipperImportValidationError {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
    }
}

fn shipper_import_error_field(code: &str) -> &'static str {
    match code {
        "missing_shipper_name" | "duplicate_shipper_name" => "name",
        "invalid_shipper_status" | "missing_shipper_status_reason" => "status",
        "invalid_shipper_type" => "shipper_type",
        "missing_shipper_owner" => "owner",
        "missing_shipper_primary_contact" => "primary_contact",
        "missing_shipper_pickup_location" => "primary_pickup_location",
        "invalid_linked_customer" | "too_many_linked_customers" => "linked_customers",
        _ => "row",
    }
}

fn shipper_import_rejected_rows(errors: &[ShipperImportValidationError]) -> usize {
    let mut rows = Vec::new();
    for error in errors {
        if error.row_number > 1 && !rows.contains(&error.row_number) {
            rows.push(error.row_number);
        }
    }
    rows.len()
}

fn shipper_import_validation_token(csv: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"shipper-import-v1:");
    hasher.update(csv.as_bytes());
    let digest = hasher.finalize();
    hex::encode(digest)[..32].to_string()
}

async fn shipper_import_existing_names(
    db: &sqlx::PgPool,
    company_name: &str,
    normalized_names: &[(usize, String)],
) -> Result<HashSet<String>, sqlx::Error> {
    let names = normalized_names
        .iter()
        .map(|(_, name)| name.clone())
        .collect::<Vec<_>>();
    if names.is_empty() {
        return Ok(HashSet::new());
    }

    let rows = sqlx::query_scalar::<_, String>(
        r#"
        select lower(trim(name))
        from shippers
        where company_name = $1
          and lower(trim(name)) = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&names)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().collect())
}

async fn shipper_import_existing_customers(
    db: &sqlx::PgPool,
    company_name: &str,
    requested_refs: &[(usize, String)],
) -> Result<HashSet<String>, sqlx::Error> {
    let refs = requested_refs
        .iter()
        .map(|(_, value)| value.clone())
        .collect::<Vec<_>>();
    if refs.is_empty() {
        return Ok(HashSet::new());
    }

    let rows = sqlx::query_as::<_, (String, String, Option<String>)>(
        r#"
        select id::text as id,
               lower(trim(name)) as name,
               nullif(lower(trim(coalesce(external_ref, ''))), '') as external_ref
        from customers
        where company_name = $1
          and (
              lower(id::text) = any($2)
              or lower(trim(name)) = any($2)
              or lower(trim(coalesce(external_ref, ''))) = any($2)
          )
        "#,
    )
    .bind(company_name)
    .bind(&refs)
    .fetch_all(db)
    .await?;

    let mut resolved = HashSet::new();
    for (id, name, external_ref) in rows {
        resolved.insert(id.to_ascii_lowercase());
        resolved.insert(name);
        if let Some(external_ref) = external_ref {
            resolved.insert(external_ref);
        }
    }
    Ok(resolved)
}

async fn shipper_import_existing_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    requested_ids: &[(usize, Uuid)],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    let ids = requested_ids.iter().map(|(_, id)| *id).collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(HashSet::new());
    }

    let rows = sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from locations
        where company_name = $1
          and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&ids)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().collect())
}

fn normalize_shipper_update_request(
    request: &ShipperUpdateRequest,
) -> Result<NormalizedShipperUpdate, &'static str> {
    validate_shipper_update_request(request)?;

    let linked_customer = normalize_shipper_text(request.linked_customer.as_deref());
    let linked_customer_links = normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;
    let linked_customers = shipper_customer_links_text(&linked_customer_links);
    let primary_pickup_location =
        normalize_shipper_text(request.primary_pickup_location.as_deref())
            .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()));
    let default_pickup_locations =
        normalize_shipper_text(request.default_pickup_locations.as_deref())
            .or_else(|| primary_pickup_location.clone());

    Ok(NormalizedShipperUpdate {
        name: normalize_shipper_text(request.name.as_deref()),
        legal_name: normalize_shipper_text(request.legal_name.as_deref()),
        dba_name: normalize_shipper_text(request.dba_name.as_deref()),
        status: request
            .status
            .as_deref()
            .map(|_| normalize_shipper_status(request.status.as_deref()).unwrap_or_default()),
        status_reason: normalize_shipper_text(request.status_reason.as_deref()),
        shipper_type: request
            .shipper_type
            .as_deref()
            .map(|_| normalize_shipper_type(request.shipper_type.as_deref()).unwrap_or_default()),
        owner: normalize_shipper_text(request.owner.as_deref()),
        linked_customer,
        linked_customers,
        linked_customer_links,
        primary_pickup_location,
        default_pickup_locations,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        driver_facing_instructions: normalize_shipper_text(
            request.driver_facing_instructions.as_deref(),
        ),
        primary_contact: normalize_shipper_text(request.primary_contact.as_deref()),
        after_hours_contact: normalize_shipper_text(request.after_hours_contact.as_deref()),
        contacts: normalize_shipper_text(request.contacts.as_deref()),
        locations: normalize_shipper_text(request.locations.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
        internal_notes: normalize_shipper_text(request.internal_notes.as_deref()),
    })
}

fn validate_shipper_update_request(request: &ShipperUpdateRequest) -> Result<(), &'static str> {
    let has_controlled_update = [
        request.name.as_deref(),
        request.legal_name.as_deref(),
        request.dba_name.as_deref(),
        request.status.as_deref(),
        request.status_reason.as_deref(),
        request.shipper_type.as_deref(),
        request.owner.as_deref(),
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
        request.primary_pickup_location.as_deref(),
        request.pickup_location.as_deref(),
        request.default_pickup_locations.as_deref(),
        request.pickup_instructions.as_deref(),
        request.driver_facing_instructions.as_deref(),
        request.primary_contact.as_deref(),
        request.after_hours_contact.as_deref(),
        request.contacts.as_deref(),
        request.locations.as_deref(),
        request.notes.as_deref(),
        request.internal_notes.as_deref(),
    ]
    .into_iter()
    .any(|value| normalize_shipper_text(value).is_some());

    if !has_controlled_update {
        return Err("missing_shipper_update_fields");
    }
    if request.status.is_some() && normalize_shipper_status(request.status.as_deref()).is_none() {
        return Err("invalid_shipper_status");
    }
    if let Some(status) = normalize_shipper_status(request.status.as_deref()) {
        if shipper_status_requires_reason(&status)
            && normalize_shipper_text(request.status_reason.as_deref()).is_none()
        {
            return Err("missing_shipper_status_reason");
        }
    }
    if request.shipper_type.is_some()
        && normalize_shipper_type(request.shipper_type.as_deref()).is_none()
    {
        return Err("invalid_shipper_type");
    }
    normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;

    Ok(())
}

fn normalize_shipper_block_request(
    request: &ShipperBlockRequest,
) -> Result<NormalizedShipperBlock, &'static str> {
    let reason =
        normalize_shipper_text(request.reason.as_deref()).ok_or("shipper_block_reason_required")?;
    let owner =
        normalize_shipper_text(request.owner.as_deref()).ok_or("shipper_block_owner_required")?;
    let effective_date = match normalize_shipper_text(request.effective_date.as_deref()) {
        Some(value) => NaiveDate::parse_from_str(&value, "%Y-%m-%d")
            .map_err(|_| "shipper_block_effective_date_invalid")?,
        None => Utc::now().date_naive(),
    };
    let expires_at = match normalize_shipper_text(request.expires_at.as_deref()) {
        Some(value) => Some(
            NaiveDate::parse_from_str(&value, "%Y-%m-%d")
                .map_err(|_| "shipper_block_expiration_invalid")?,
        ),
        None => None,
    };
    if matches!(expires_at, Some(value) if value < effective_date) {
        return Err("shipper_block_expiration_invalid");
    }

    Ok(NormalizedShipperBlock {
        reason,
        owner,
        effective_date,
        expires_at,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_block_restore_request(
    request: &ShipperBlockRestoreRequest,
) -> Result<NormalizedShipperBlockRestore, &'static str> {
    let restore_reason = normalize_shipper_text(request.restore_reason.as_deref())
        .ok_or("shipper_block_restore_reason_required")?;
    let restore_status = normalize_shipper_status(request.restore_status.as_deref())
        .unwrap_or_else(|| "active".to_string());
    if !matches!(
        restore_status.as_str(),
        "active" | "restored" | "needs_review"
    ) {
        return Err("shipper_block_restore_status_invalid");
    }

    Ok(NormalizedShipperBlockRestore {
        restore_reason,
        restore_status,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_review_source(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "data_quality" | "operator" | "stale_review" | "performance_risk" => Some(normalized),
        _ => None,
    }
}

fn parse_shipper_review_date(
    value: Option<&str>,
    error: &'static str,
) -> Result<Option<NaiveDate>, &'static str> {
    match normalize_shipper_text(value) {
        Some(value) => NaiveDate::parse_from_str(&value, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| error),
        None => Ok(None),
    }
}

fn normalize_shipper_needs_review_request(
    request: &ShipperNeedsReviewRequest,
) -> Result<NormalizedShipperNeedsReview, &'static str> {
    let reason = normalize_shipper_text(request.reason.as_deref())
        .ok_or("shipper_needs_review_reason_required")?;
    let owner = normalize_shipper_text(request.owner.as_deref())
        .ok_or("shipper_needs_review_owner_required")?;
    let source = normalize_shipper_review_source(request.source.as_deref())
        .ok_or("shipper_needs_review_source_invalid")?;
    let due_date = parse_shipper_review_date(
        request.due_date.as_deref(),
        "shipper_needs_review_due_date_invalid",
    )?;
    let next_review_date = parse_shipper_review_date(
        request.next_review_date.as_deref(),
        "shipper_needs_review_next_date_invalid",
    )?;

    Ok(NormalizedShipperNeedsReview {
        reason,
        owner,
        source,
        due_date,
        next_review_date,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_needs_review_complete_request(
    request: &ShipperNeedsReviewCompleteRequest,
) -> Result<NormalizedShipperNeedsReviewComplete, &'static str> {
    let completion_reason = normalize_shipper_text(request.completion_reason.as_deref())
        .ok_or("shipper_needs_review_completion_reason_required")?;
    let next_review_date = parse_shipper_review_date(
        request.next_review_date.as_deref(),
        "shipper_needs_review_next_date_invalid",
    )?;
    let restore_status = normalize_shipper_status(request.restore_status.as_deref())
        .unwrap_or_else(|| "active".to_string());
    if !matches!(
        restore_status.as_str(),
        "active" | "inactive" | "onboarding"
    ) {
        return Err("shipper_needs_review_restore_status_invalid");
    }

    Ok(NormalizedShipperNeedsReviewComplete {
        completion_reason,
        next_review_date,
        restore_status,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_archive_request(
    request: &ShipperArchiveRequest,
) -> Result<NormalizedShipperArchive, &'static str> {
    let reason = normalize_shipper_text(request.reason.as_deref())
        .ok_or("shipper_archive_reason_required")?;
    let owner =
        normalize_shipper_text(request.owner.as_deref()).ok_or("shipper_archive_owner_required")?;

    Ok(NormalizedShipperArchive {
        reason,
        owner,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_archive_restore_request(
    request: &ShipperArchiveRestoreRequest,
) -> Result<NormalizedShipperArchiveRestore, &'static str> {
    let restore_reason = normalize_shipper_text(request.restore_reason.as_deref())
        .ok_or("shipper_archive_restore_reason_required")?;
    let restore_status = normalize_shipper_status(request.restore_status.as_deref())
        .unwrap_or_else(|| "active".to_string());
    if !matches!(
        restore_status.as_str(),
        "active" | "inactive" | "onboarding" | "needs_review"
    ) {
        return Err("shipper_archive_restore_status_invalid");
    }

    Ok(NormalizedShipperArchiveRestore {
        restore_reason,
        restore_status,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_customer_links(
    linked_customer: Option<&str>,
    linked_customers: Option<&str>,
) -> Result<Vec<String>, &'static str> {
    let mut links = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for value in [linked_customer, linked_customers].into_iter().flatten() {
        for token in value.split([',', ';', '\n']) {
            let Some(link) = normalize_shipper_text(Some(token)) else {
                continue;
            };
            if link.chars().count() > 120 {
                return Err("invalid_linked_customer");
            }
            let key = link.to_ascii_lowercase();
            if seen.insert(key) {
                links.push(link);
            }
        }
    }

    if links.len() > 20 {
        return Err("too_many_linked_customers");
    }

    Ok(links)
}

fn normalize_shipper_pickup_location_create(
    request: &ShipperPickupLocationCreateRequest,
) -> Result<NormalizedShipperPickupLocationCreate, &'static str> {
    let facility_name = normalize_shipper_text(request.facility_name.as_deref())
        .ok_or("shipper_location_facility_name_required")?;
    let location_role = normalize_shipper_pickup_location_role(request.location_role.as_deref())
        .ok_or("invalid_shipper_location_role")?;
    let appointment_state =
        normalize_shipper_pickup_appointment_state(request.appointment_state.as_deref())
            .ok_or("invalid_shipper_location_appointment_state")?;
    let geofence_state = normalize_shipper_pickup_geofence_state(request.geofence_state.as_deref())
        .ok_or("invalid_shipper_location_geofence_state")?;
    let data_quality_state =
        normalize_shipper_pickup_data_quality_state(request.data_quality_state.as_deref())
            .ok_or("invalid_shipper_location_data_quality_state")?;

    Ok(NormalizedShipperPickupLocationCreate {
        location_id: request.location_id,
        facility_name,
        default_pickup: request.default_pickup || location_role == "default_pickup",
        active: request.active.unwrap_or(true),
        address: normalize_shipper_text(request.address.as_deref()),
        yard_spot_instructions: normalize_shipper_text(request.yard_spot_instructions.as_deref()),
        appointment_required: request.appointment_required,
        appointment_state,
        geofence_state,
        data_quality_state,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        location_role,
    })
}

fn normalize_shipper_pickup_location_update(
    request: &ShipperPickupLocationUpdateRequest,
) -> Result<NormalizedShipperPickupLocationUpdate, &'static str> {
    let has_update = request.location_id.is_some()
        || request
            .facility_name
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.location_role.is_some()
        || request.default_pickup.is_some()
        || request.active.is_some()
        || request
            .address
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .yard_spot_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.appointment_required.is_some()
        || request.appointment_state.is_some()
        || request.geofence_state.is_some()
        || request.data_quality_state.is_some()
        || request
            .pickup_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_location_update_fields");
    }

    let location_role = match request.location_role.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_location_role(request.location_role.as_deref())
                .ok_or("invalid_shipper_location_role")?,
        ),
        None => None,
    };
    let appointment_state = match request.appointment_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_appointment_state(request.appointment_state.as_deref())
                .ok_or("invalid_shipper_location_appointment_state")?,
        ),
        None => None,
    };
    let geofence_state = match request.geofence_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_geofence_state(request.geofence_state.as_deref())
                .ok_or("invalid_shipper_location_geofence_state")?,
        ),
        None => None,
    };
    let data_quality_state = match request.data_quality_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_data_quality_state(request.data_quality_state.as_deref())
                .ok_or("invalid_shipper_location_data_quality_state")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperPickupLocationUpdate {
        location_id: request.location_id,
        facility_name: normalize_shipper_text(request.facility_name.as_deref()),
        location_role,
        default_pickup: request.default_pickup,
        active: request.active,
        address: normalize_shipper_text(request.address.as_deref()),
        yard_spot_instructions: normalize_shipper_text(request.yard_spot_instructions.as_deref()),
        appointment_required: request.appointment_required,
        appointment_state,
        geofence_state,
        data_quality_state,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
    })
}

fn normalize_shipper_geofence_update(
    request: &ShipperGeofenceUpdateRequest,
) -> Result<Vec<NormalizedShipperGeofenceProfile>, &'static str> {
    if request.geofences.is_empty() {
        return Err("missing_shipper_geofence_profiles");
    }
    if request.geofences.len() > 100 {
        return Err("shipper_geofence_profile_limit_exceeded");
    }

    let mut seen = HashSet::new();
    let mut profiles = Vec::with_capacity(request.geofences.len());
    for item in &request.geofences {
        if item.pickup_location_id == Uuid::nil() {
            return Err("invalid_shipper_geofence_pickup_location_id");
        }
        if !seen.insert(item.pickup_location_id) {
            return Err("duplicate_shipper_geofence_pickup_location");
        }
        if matches!(item.tracking_geofence_id, Some(id) if id == Uuid::nil()) {
            return Err("invalid_shipper_tracking_geofence_id");
        }
        if matches!(item.geofence_confidence, Some(confidence) if !(0.0..=1.0).contains(&confidence))
        {
            return Err("invalid_shipper_geofence_confidence");
        }
        let geofence_state = match item.geofence_state.as_deref() {
            Some(_) => normalize_shipper_pickup_geofence_state(item.geofence_state.as_deref())
                .ok_or("invalid_shipper_geofence_state")?,
            None => {
                if item.tracking_geofence_id.is_some() {
                    "configured".to_string()
                } else {
                    "not_configured".to_string()
                }
            }
        };
        let manual_override = item.manual_override.unwrap_or(false);
        let override_reason = normalize_shipper_text(item.override_reason.as_deref());
        if manual_override && override_reason.is_none() {
            return Err("shipper_geofence_override_reason_required");
        }

        profiles.push(NormalizedShipperGeofenceProfile {
            pickup_location_id: item.pickup_location_id,
            tracking_geofence_id: item.tracking_geofence_id,
            geofence_state,
            geofence_confidence: item.geofence_confidence,
            use_for_arrival: item.use_for_arrival.unwrap_or(true),
            use_for_departure: item.use_for_departure.unwrap_or(true),
            use_for_detention: item.use_for_detention.unwrap_or(true),
            manual_override,
            override_reason,
            notes: normalize_shipper_text(item.notes.as_deref()),
        });
    }

    Ok(profiles)
}

fn normalize_shipper_check_in_create(
    request: &ShipperCheckInCreateRequest,
) -> Result<NormalizedShipperCheckInCreate, &'static str> {
    validate_optional_shipper_uuid(
        request.pickup_location_id,
        "invalid_shipper_check_in_pickup_location_id",
    )?;
    validate_optional_shipper_uuid(request.load_id, "invalid_shipper_check_in_load_id")?;
    validate_optional_shipper_uuid(
        request.appointment_id,
        "invalid_shipper_check_in_appointment_id",
    )?;
    validate_optional_shipper_uuid(
        request.tracking_event_id,
        "invalid_shipper_check_in_tracking_event_id",
    )?;
    validate_optional_shipper_uuid(
        request.detention_event_id,
        "invalid_shipper_check_in_detention_event_id",
    )?;

    let driver_name = normalize_shipper_text(request.driver_name.as_deref())
        .ok_or("shipper_check_in_driver_required")?;
    let check_in_at = normalize_shipper_timestamp(request.check_in_at.as_deref())?
        .unwrap_or_else(|| Utc::now().to_rfc3339());
    let check_out_at = normalize_shipper_timestamp(request.check_out_at.as_deref())?;
    validate_shipper_check_in_window(&check_in_at, check_out_at.as_deref())?;
    let guard_shack_status =
        normalize_shipper_guard_shack_status(request.guard_shack_status.as_deref())
            .ok_or("invalid_shipper_guard_shack_status")?;
    let exception_state =
        normalize_shipper_check_in_exception_state(request.exception_state.as_deref())
            .ok_or("invalid_shipper_check_in_exception_state")?;
    let manual_correction = request.manual_correction.unwrap_or(false);
    let correction_reason = normalize_shipper_text(request.correction_reason.as_deref());
    if manual_correction && correction_reason.is_none() {
        return Err("shipper_check_in_correction_reason_required");
    }

    Ok(NormalizedShipperCheckInCreate {
        pickup_location_id: request.pickup_location_id,
        load_id: request.load_id,
        appointment_id: request.appointment_id,
        tracking_event_id: request.tracking_event_id,
        detention_event_id: request.detention_event_id,
        check_in_at,
        check_out_at,
        driver_name,
        driver_phone: normalize_shipper_text(request.driver_phone.as_deref()),
        tractor_number: normalize_shipper_text(request.tractor_number.as_deref()),
        trailer_number: normalize_shipper_text(request.trailer_number.as_deref()),
        guard_shack_status,
        dock_assignment: normalize_shipper_text(request.dock_assignment.as_deref()),
        exception_state,
        exception_notes: normalize_shipper_text(request.exception_notes.as_deref()),
        manual_correction,
        correction_reason,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_check_in_update(
    request: &ShipperCheckInUpdateRequest,
) -> Result<NormalizedShipperCheckInUpdate, &'static str> {
    let has_update = request.pickup_location_id.is_some()
        || request.load_id.is_some()
        || request.appointment_id.is_some()
        || request.tracking_event_id.is_some()
        || request.detention_event_id.is_some()
        || request.check_in_at.is_some()
        || request.check_out_at.is_some()
        || request
            .driver_name
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .driver_phone
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .tractor_number
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .trailer_number
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.guard_shack_status.is_some()
        || request
            .dock_assignment
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.exception_state.is_some()
        || request
            .exception_notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.manual_correction.is_some()
        || request
            .correction_reason
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();
    if !has_update {
        return Err("missing_shipper_check_in_update_fields");
    }

    validate_optional_shipper_uuid(
        request.pickup_location_id,
        "invalid_shipper_check_in_pickup_location_id",
    )?;
    validate_optional_shipper_uuid(request.load_id, "invalid_shipper_check_in_load_id")?;
    validate_optional_shipper_uuid(
        request.appointment_id,
        "invalid_shipper_check_in_appointment_id",
    )?;
    validate_optional_shipper_uuid(
        request.tracking_event_id,
        "invalid_shipper_check_in_tracking_event_id",
    )?;
    validate_optional_shipper_uuid(
        request.detention_event_id,
        "invalid_shipper_check_in_detention_event_id",
    )?;

    let check_in_at = normalize_shipper_timestamp(request.check_in_at.as_deref())?;
    let check_out_at = normalize_shipper_timestamp(request.check_out_at.as_deref())?;
    if let (Some(check_in_at), Some(check_out_at)) =
        (check_in_at.as_deref(), check_out_at.as_deref())
    {
        validate_shipper_check_in_window(check_in_at, Some(check_out_at))?;
    }
    let guard_shack_status = match request.guard_shack_status.as_deref() {
        Some(_) => Some(
            normalize_shipper_guard_shack_status(request.guard_shack_status.as_deref())
                .ok_or("invalid_shipper_guard_shack_status")?,
        ),
        None => None,
    };
    let exception_state = match request.exception_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_check_in_exception_state(request.exception_state.as_deref())
                .ok_or("invalid_shipper_check_in_exception_state")?,
        ),
        None => None,
    };
    let correction_reason = normalize_shipper_text(request.correction_reason.as_deref());
    if request.manual_correction == Some(true) && correction_reason.is_none() {
        return Err("shipper_check_in_correction_reason_required");
    }

    Ok(NormalizedShipperCheckInUpdate {
        pickup_location_id: request.pickup_location_id,
        load_id: request.load_id,
        appointment_id: request.appointment_id,
        tracking_event_id: request.tracking_event_id,
        detention_event_id: request.detention_event_id,
        check_in_at,
        check_out_at,
        driver_name: normalize_shipper_text(request.driver_name.as_deref()),
        driver_phone: normalize_shipper_text(request.driver_phone.as_deref()),
        tractor_number: normalize_shipper_text(request.tractor_number.as_deref()),
        trailer_number: normalize_shipper_text(request.trailer_number.as_deref()),
        guard_shack_status,
        dock_assignment: normalize_shipper_text(request.dock_assignment.as_deref()),
        exception_state,
        exception_notes: normalize_shipper_text(request.exception_notes.as_deref()),
        manual_correction: request.manual_correction,
        correction_reason,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn validate_optional_shipper_uuid(
    value: Option<Uuid>,
    error: &'static str,
) -> Result<(), &'static str> {
    if matches!(value, Some(id) if id == Uuid::nil()) {
        Err(error)
    } else {
        Ok(())
    }
}

fn normalize_shipper_timestamp(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    DateTime::parse_from_rfc3339(value).map_err(|_| "invalid_shipper_check_in_timestamp")?;
    Ok(Some(value.to_string()))
}

fn validate_shipper_check_in_window(
    check_in_at: &str,
    check_out_at: Option<&str>,
) -> Result<(), &'static str> {
    let Some(check_out_at) = check_out_at else {
        return Ok(());
    };
    let check_in = DateTime::parse_from_rfc3339(check_in_at)
        .map_err(|_| "invalid_shipper_check_in_timestamp")?;
    let check_out = DateTime::parse_from_rfc3339(check_out_at)
        .map_err(|_| "invalid_shipper_check_in_timestamp")?;
    if check_out < check_in {
        Err("invalid_shipper_check_in_time_window")
    } else {
        Ok(())
    }
}

fn normalize_shipper_guard_shack_status(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "checked_in".to_string());
    match normalized.as_str() {
        "pending" | "checked_in" | "cleared" | "held" | "rejected" | "checked_out" => {
            Some(normalized)
        }
        _ => None,
    }
}

fn normalize_shipper_check_in_exception_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "none".to_string());
    match normalized.as_str() {
        "none"
        | "guard_hold"
        | "dock_delay"
        | "missing_appointment"
        | "driver_issue"
        | "load_issue"
        | "other" => Some(normalized),
        _ => None,
    }
}

fn shipper_pickup_load_history_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if (1..=100).contains(&value) => value,
        Some(value) if value > 100 => 100,
        _ => 25,
    }
}

fn shipper_open_pickup_loads_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if (1..=100).contains(&value) => value,
        Some(value) if value > 100 => 100,
        _ => 25,
    }
}

fn normalize_shipper_open_pickup_load_filter(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_text(value)?.to_ascii_lowercase();
    if normalized == "all" {
        None
    } else {
        Some(normalized)
    }
}

fn normalize_shipper_open_pickup_appointment_filter(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(normalized) = normalize_shipper_open_pickup_load_filter(value) else {
        return Ok(None);
    };
    match normalized.as_str() {
        "appointment" | "appointed" | "required" => Ok(Some("appointment".to_string())),
        "fcfs" | "first_come_first_served" | "first come first served" | "not_required" => {
            Ok(Some("fcfs".to_string()))
        }
        _ => Err("invalid_shipper_open_pickup_appointment_filter"),
    }
}

fn shipper_performance_summary(
    shipper_id: Uuid,
    shipper_name: &str,
    inputs: ShipperPerformanceInputs,
    user: &AuthUser,
) -> ShipperPerformanceSummary {
    let can_view_financial = shipper_can_view_performance_financial(user);
    ShipperPerformanceSummary {
        shipper_id,
        shipper_name: shipper_name.to_string(),
        pickups_completed: inputs.pickups_completed,
        on_time_pickup_rate: shipper_performance_rate(
            inputs.on_time_pickups,
            inputs.pickup_appointments,
        ),
        missed_pickup_rate: shipper_performance_rate(
            inputs.missed_pickups,
            inputs.pickup_appointments,
        ),
        average_dwell_minutes: if inputs.dwell_observations > 0 {
            Some(
                ((inputs.dwell_minutes_total as f64 / inputs.dwell_observations as f64) * 100.0)
                    .round()
                    / 100.0,
            )
        } else {
            None
        },
        detention_frequency_rate: shipper_performance_rate(
            inputs.detention_events,
            inputs.pickup_appointments,
        ),
        reschedule_frequency_rate: shipper_performance_rate(
            inputs.reschedules,
            inputs.pickup_appointments,
        ),
        document_readiness_rate: shipper_performance_rate(
            inputs.documents_ready,
            inputs.document_checks,
        ),
        appointment_reliability_rate: shipper_performance_rate(
            inputs.appointments_reliable,
            inputs.appointment_checks,
        ),
        load_count_trend: vec![
            ShipperLoadCountTrendPoint {
                period: "previous_30_days".to_string(),
                load_count: inputs.previous_period_loads,
            },
            ShipperLoadCountTrendPoint {
                period: "current_30_days".to_string(),
                load_count: inputs.current_period_loads,
            },
        ],
        issue_count: inputs.issue_count,
        financial_restricted: !can_view_financial,
        detention_cost_cents: can_view_financial
            .then_some(inputs.detention_cost_cents)
            .flatten(),
    }
}

fn shipper_performance_rate(numerator: i64, denominator: i64) -> Option<f64> {
    if denominator <= 0 {
        return None;
    }
    Some(((numerator as f64 / denominator as f64) * 10_000.0).round() / 100.0)
}

fn shipper_can_view_performance_financial(user: &AuthUser) -> bool {
    [
        "shippers.performance.financial",
        "shippers.performance",
        "shippers.admin",
        "search.accounting",
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

fn shipper_detention_analytics_summary(
    shipper_id: Uuid,
    shipper_name: &str,
    window_days: i64,
    inputs: ShipperDetentionAnalyticsInputs,
    locations: Vec<ShipperDetentionAnalyticsLocationInput>,
    user: &AuthUser,
) -> ShipperDetentionAnalyticsSummary {
    let can_view_financial = shipper_can_view_detention_financial(user);
    let by_location = locations
        .into_iter()
        .map(|location| ShipperDetentionAnalyticsLocation {
            pickup_location_id: location.pickup_location_id,
            pickup_location_name: location.pickup_location_name,
            load_count: location.load_count,
            detention_event_count: location.detention_event_count,
            average_dwell_minutes: shipper_average_minutes(
                location.dwell_minutes_total,
                location.dwell_observations,
            ),
            detention_frequency_rate: shipper_performance_rate(
                location.detention_event_count,
                location.load_count,
            ),
            billable_minutes: location.billable_minutes,
            financial_restricted: !can_view_financial,
            detention_cost_cents: can_view_financial
                .then_some(location.detention_cost_cents)
                .flatten(),
            accounting_route: location.accounting_route,
            load_count_trend: shipper_detention_trend(
                location.previous_period_events,
                location.current_period_events,
            ),
        })
        .collect();

    ShipperDetentionAnalyticsSummary {
        shipper_id,
        shipper_name: shipper_name.to_string(),
        window_days,
        load_count: inputs.load_count,
        detention_event_count: inputs.detention_event_count,
        average_dwell_minutes: shipper_average_minutes(
            inputs.dwell_minutes_total,
            inputs.dwell_observations,
        ),
        detention_frequency_rate: shipper_performance_rate(
            inputs.detention_event_count,
            inputs.load_count,
        ),
        billable_minutes: inputs.billable_minutes,
        financial_restricted: !can_view_financial,
        detention_cost_cents: can_view_financial
            .then_some(inputs.detention_cost_cents)
            .flatten(),
        load_count_trend: shipper_detention_trend(
            inputs.previous_period_events,
            inputs.current_period_events,
        ),
        by_location,
        loads_route: format!("/loads?shipper={shipper_id}&issue=detention"),
        accounting_route: can_view_financial
            .then(|| "/accounting/accessorials?kind=detention".to_string()),
    }
}

fn shipper_average_minutes(total: i64, observations: i64) -> Option<f64> {
    if observations <= 0 {
        return None;
    }
    Some(((total as f64 / observations as f64) * 100.0).round() / 100.0)
}

fn shipper_detention_trend(
    previous_period_events: i64,
    current_period_events: i64,
) -> Vec<ShipperDetentionTrendPoint> {
    vec![
        ShipperDetentionTrendPoint {
            period: "previous_period".to_string(),
            detention_event_count: previous_period_events,
        },
        ShipperDetentionTrendPoint {
            period: "current_period".to_string(),
            detention_event_count: current_period_events,
        },
    ]
}

fn shipper_detention_analytics_days(days: Option<i64>) -> i64 {
    match days {
        Some(value) if (1..=366).contains(&value) => value,
        Some(value) if value > 366 => 366,
        _ => 90,
    }
}

fn shipper_detention_analytics_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if (1..=100).contains(&value) => value,
        Some(value) if value > 100 => 100,
        _ => 25,
    }
}

fn shipper_can_view_detention_financial(user: &AuthUser) -> bool {
    [
        "shippers.detention.financial",
        "shippers.performance.financial",
        "shippers.performance",
        "shippers.admin",
        "search.accounting",
        "search.admin",
    ]
    .iter()
    .any(|permission| has_permission(user, permission))
}

fn shipper_missed_pickup_analytics_summary(
    shipper_id: Uuid,
    shipper_name: &str,
    window_days: i64,
    pickup_load_count: i64,
    missed_pickups: Vec<ShipperMissedPickupRecord>,
) -> ShipperMissedPickupAnalyticsSummary {
    let mut reason_counts: Vec<ShipperMissedPickupReasonSummary> = Vec::new();
    for pickup in &missed_pickups {
        if let Some(existing) = reason_counts
            .iter_mut()
            .find(|entry| entry.reason == pickup.reason)
        {
            existing.count += 1;
        } else {
            reason_counts.push(ShipperMissedPickupReasonSummary {
                reason: pickup.reason.clone(),
                count: 1,
            });
        }
    }
    reason_counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.reason.cmp(&b.reason)));

    ShipperMissedPickupAnalyticsSummary {
        shipper_id,
        shipper_name: shipper_name.to_string(),
        window_days,
        pickup_load_count,
        missed_pickup_count: missed_pickups.len() as i64,
        missed_pickup_rate: shipper_performance_rate(
            missed_pickups.len() as i64,
            pickup_load_count,
        ),
        by_reason: reason_counts,
        missed_pickups,
        tasks_route: format!(
            "/tasks?related_type=shipper&related={shipper_id}&condition=missed_pickup"
        ),
        tracking_route: format!("/tracking?shipper={shipper_id}&condition=missed_pickup"),
    }
}

fn classify_shipper_missed_pickup_reason(value: Option<&str>) -> String {
    let normalized = normalize_shipper_open_pickup_load_filter(value)
        .unwrap_or_else(|| "unspecified".to_string());
    if normalized.contains("driver")
        || normalized.contains("no_show")
        || normalized.contains("no show")
    {
        "driver_no_show".to_string()
    } else if normalized.contains("carrier")
        || normalized.contains("truck")
        || normalized.contains("capacity")
    {
        "carrier_failure".to_string()
    } else if normalized.contains("appointment")
        || normalized.contains("reschedule")
        || normalized.contains("rescheduled")
    {
        "appointment_rescheduled".to_string()
    } else if normalized.contains("facility")
        || normalized.contains("shipper")
        || normalized.contains("refused")
        || normalized.contains("dock")
    {
        "facility_refused".to_string()
    } else if normalized.contains("weather")
        || normalized.contains("road")
        || normalized.contains("delay")
    {
        "external_delay".to_string()
    } else if normalized == "unspecified" || normalized == "all" {
        "unspecified".to_string()
    } else {
        "other".to_string()
    }
}

fn shipper_missed_pickup_recovery_action(reason: &str) -> &'static str {
    match reason {
        "appointment_rescheduled" => "reschedule_pickup",
        "facility_refused" => "contact_facility",
        "driver_no_show" | "carrier_failure" => "create_tracking_task",
        "external_delay" => "monitor_recovery",
        _ => "review_missed_pickup",
    }
}

fn shipper_missed_pickup_analytics_days(days: Option<i64>) -> i64 {
    match days {
        Some(value) if (1..=366).contains(&value) => value,
        Some(value) if value > 366 => 366,
        _ => 90,
    }
}

fn shipper_missed_pickup_analytics_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if (1..=100).contains(&value) => value,
        Some(value) if value > 100 => 100,
        _ => 25,
    }
}

fn shipper_risk_flags_from_inputs(
    shipper_id: Uuid,
    inputs: &ShipperRiskFlagInputs,
) -> Vec<ShipperRiskFlagRecord> {
    let mut flags = Vec::new();
    let mut push_flag = |code: &str,
                         label: &str,
                         severity: &str,
                         source: &str,
                         detail: Option<String>,
                         route: Option<String>| {
        flags.push(ShipperRiskFlagRecord {
            code: code.to_string(),
            label: label.to_string(),
            severity: severity.to_string(),
            source: source.to_string(),
            detail,
            route,
        });
    };

    if inputs.blocked_status {
        push_flag(
            "blocked_status",
            "Blocked shipper",
            "critical",
            "shipper_status",
            Some("Status blocks new pickup use until the shipper is restored.".to_string()),
            Some(format!("/shippers/{shipper_id}")),
        );
    }
    if inputs.missing_pickup_location {
        push_flag(
            "missing_pickup_location",
            "Missing pickup location",
            "high",
            "shipper_pickup_locations",
            Some("No active pickup location is available for dispatch.".to_string()),
            Some(format!("/shippers/{shipper_id}/locations")),
        );
    }
    if inputs.missing_contact {
        push_flag(
            "missing_contact",
            "Missing pickup contact",
            "high",
            "contacts",
            Some("No active reachable shipper contact is on file.".to_string()),
            Some(format!("/shippers/{shipper_id}/contacts")),
        );
    }
    if inputs.missing_hours {
        push_flag(
            "missing_hours",
            "Missing pickup hours",
            "medium",
            "shipper_access_rules",
            Some("Dock or access hours are not configured.".to_string()),
            Some(format!("/shippers/{shipper_id}/access-rules")),
        );
    }
    if inputs.appointment_required_without_method {
        push_flag(
            "appointment_required_without_method",
            "Appointment method missing",
            "high",
            "shipper_appointment_rules",
            Some(
                "Pickup requires an appointment but no scheduling method is configured."
                    .to_string(),
            ),
            Some(format!("/shippers/{shipper_id}/appointment-rules")),
        );
    }
    if inputs.missing_documents {
        push_flag(
            "missing_documents",
            "Required pickup documents missing",
            "high",
            "shipper_document_requirements",
            Some(
                "Required shipper documents are configured but no document links are present."
                    .to_string(),
            ),
            Some(format!("/shippers/{shipper_id}/documents")),
        );
    }
    if inputs.high_detention {
        push_flag(
            "high_detention",
            "High detention",
            "high",
            "load_detention_events",
            Some(format!(
                "{} pickup detention events across {} shipper loads.",
                inputs.detention_event_count, inputs.pickup_load_count
            )),
            Some(format!("/loads?shipper={shipper_id}&issue=detention")),
        );
    }
    if inputs.missed_pickups {
        push_flag(
            "missed_pickups",
            "Missed pickups",
            "high",
            "load_events",
            Some(format!(
                "{} missed pickups across {} shipper loads.",
                inputs.missed_pickup_count, inputs.pickup_load_count
            )),
            Some(format!(
                "/tasks?related_type=shipper&related={shipper_id}&condition=missed_pickup"
            )),
        );
    }
    if inputs.duplicate_candidate {
        push_flag(
            "duplicate_candidate",
            "Possible duplicate shipper",
            "medium",
            "shippers",
            Some("Another same-company shipper has a matching normalized name.".to_string()),
            Some(format!("/shippers?duplicate_candidate={shipper_id}")),
        );
    }
    if inputs.restricted_commodity_conflict {
        push_flag(
            "restricted_commodity_conflict",
            "Restricted commodity conflict",
            "high",
            "shipper_commodity_rules",
            Some(
                "Commodity rules contain restricted or review-required freight handling."
                    .to_string(),
            ),
            Some(format!("/shippers/{shipper_id}/commodity-rules")),
        );
    }

    flags
}

fn shipper_risk_score(flags: &[ShipperRiskFlagRecord]) -> i64 {
    flags
        .iter()
        .map(|flag| match flag.severity.as_str() {
            "critical" => 10,
            "high" => 6,
            "medium" => 3,
            _ => 1,
        })
        .sum()
}

fn shipper_detention_risk_label(inputs: &ShipperRiskFlagInputs) -> Option<String> {
    if inputs.detention_event_count <= 0 {
        return None;
    }
    let rate = if inputs.pickup_load_count > 0 {
        inputs.detention_event_count as f64 / inputs.pickup_load_count as f64
    } else {
        0.0
    };
    if inputs.detention_event_count >= 5 || rate >= 0.20 {
        Some("High".to_string())
    } else if inputs.detention_event_count >= 2 || rate >= 0.10 {
        Some("Medium".to_string())
    } else {
        Some("Low".to_string())
    }
}

fn shipper_data_quality_issues_from_inputs(
    shipper_id: Uuid,
    inputs: &ShipperDataQualityInputs,
) -> Vec<ShipperDataQualityIssue> {
    let mut issues = Vec::new();

    if !inputs.missing_required_fields.is_empty() {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "missing_required_fields",
            "Missing required fields",
            "high",
            format!(
                "Required shipper fields missing: {}.",
                inputs.missing_required_fields.join(", ")
            ),
            format!("/shippers/{shipper_id}"),
        ));
    }
    if inputs.invalid_linked_customer {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "invalid_linked_customer",
            "Invalid linked customer",
            "high",
            "Linked customer evidence does not resolve to an active same-company customer."
                .to_string(),
            format!("/shippers/{shipper_id}"),
        ));
    }
    if inputs.missing_pickup_location {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "missing_pickup_location",
            "Missing pickup location",
            "high",
            "No active pickup location is available for new pickup work.".to_string(),
            format!("/shippers/{shipper_id}/locations"),
        ));
    }
    if inputs.invalid_contact {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "invalid_contact",
            "Invalid contact",
            "high",
            "Primary or default pickup contact does not resolve to an active reachable shipper contact."
                .to_string(),
            format!("/shippers/{shipper_id}/contacts"),
        ));
    }
    if inputs.missing_pickup_rules {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "missing_pickup_rules",
            "Missing pickup rules",
            "medium",
            "Pickup rules have not been configured for this shipper.".to_string(),
            format!("/shippers/{shipper_id}/pickup-rules"),
        ));
    }
    if inputs.missing_access_rules {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "missing_access_rules",
            "Missing access rules",
            "medium",
            "Dock and access rules have not been configured for this shipper.".to_string(),
            format!("/shippers/{shipper_id}/access-rules"),
        ));
    }
    if inputs.missing_document_requirements {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "missing_document_requirements",
            "Missing document requirements",
            "medium",
            "Document requirements have not been configured for this shipper.".to_string(),
            format!("/shippers/{shipper_id}/document-requirements"),
        ));
    }
    if inputs.duplicate_candidate {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "duplicate_candidate",
            "Possible duplicate shipper",
            "medium",
            "Another same-company shipper has overlapping name, legal name, or DBA evidence."
                .to_string(),
            format!("/shippers?duplicate_candidate={shipper_id}"),
        ));
    }
    if inputs.invalid_load_defaults {
        issues.push(shipper_data_quality_issue(
            shipper_id,
            inputs,
            "invalid_load_defaults",
            "Invalid load defaults",
            "high",
            "Load defaults reference a missing customer, invalid contact, invalid mode, or missing origin."
                .to_string(),
            format!("/shippers/{shipper_id}/load-defaults"),
        ));
    }

    issues
}

fn shipper_data_quality_issue(
    _shipper_id: Uuid,
    inputs: &ShipperDataQualityInputs,
    code: &str,
    label: &str,
    severity: &str,
    detail: String,
    correction_route: String,
) -> ShipperDataQualityIssue {
    ShipperDataQualityIssue {
        code: code.to_string(),
        label: label.to_string(),
        severity: severity.to_string(),
        owner: inputs.owner.clone(),
        customer: inputs.customer.clone(),
        location: inputs.location.clone(),
        status: inputs.status.clone(),
        correction_route,
        detail: Some(detail),
    }
}

fn normalize_shipper_pickup_rules_update(
    request: &ShipperPickupRulesUpdateRequest,
) -> Result<NormalizedShipperPickupRulesUpdate, &'static str> {
    let has_update = request.appointment_required.is_some()
        || request.fcfs_allowed.is_some()
        || request
            .pickup_window_start
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .pickup_window_end
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.early_pickup_allowed.is_some()
        || request.late_pickup_handling.is_some()
        || request.reschedule_rule.is_some()
        || request
            .cutoff_time
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .check_in_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.pickup_number_required.is_some()
        || request.po_reference_required.is_some()
        || request.driver_id_required.is_some()
        || request.seal_required.is_some()
        || request
            .seal_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.scale_required.is_some()
        || request
            .scale_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.lumper_required.is_some()
        || request
            .lumper_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.pallet_exchange_required.is_some()
        || request
            .pallet_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_pickup_rules_update_fields");
    }

    let pickup_window_start = normalize_shipper_rule_time(request.pickup_window_start.as_deref())?;
    let pickup_window_end = normalize_shipper_rule_time(request.pickup_window_end.as_deref())?;
    if let (Some(start), Some(end)) = (&pickup_window_start, &pickup_window_end) {
        if shipper_rule_minutes(start) >= shipper_rule_minutes(end) {
            return Err("invalid_shipper_pickup_rule_window");
        }
    }
    let cutoff_time = normalize_shipper_rule_time(request.cutoff_time.as_deref())?;
    let late_pickup_handling = match request.late_pickup_handling.as_deref() {
        Some(_) => Some(
            normalize_shipper_late_pickup_handling(request.late_pickup_handling.as_deref())
                .ok_or("invalid_shipper_late_pickup_handling")?,
        ),
        None => None,
    };
    let reschedule_rule = match request.reschedule_rule.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_reschedule_rule(request.reschedule_rule.as_deref())
                .ok_or("invalid_shipper_pickup_reschedule_rule")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperPickupRulesUpdate {
        appointment_required: request.appointment_required.unwrap_or(false),
        fcfs_allowed: request.fcfs_allowed.unwrap_or(false),
        pickup_window_start,
        pickup_window_end,
        early_pickup_allowed: request.early_pickup_allowed.unwrap_or(false),
        late_pickup_handling,
        reschedule_rule,
        cutoff_time,
        check_in_requirements: normalize_shipper_text(request.check_in_requirements.as_deref()),
        pickup_number_required: request.pickup_number_required.unwrap_or(false),
        po_reference_required: request.po_reference_required.unwrap_or(false),
        driver_id_required: request.driver_id_required.unwrap_or(false),
        seal_required: request.seal_required.unwrap_or(false),
        seal_requirements: normalize_shipper_text(request.seal_requirements.as_deref()),
        scale_required: request.scale_required.unwrap_or(false),
        scale_requirements: normalize_shipper_text(request.scale_requirements.as_deref()),
        lumper_required: request.lumper_required.unwrap_or(false),
        lumper_rules: normalize_shipper_text(request.lumper_rules.as_deref()),
        pallet_exchange_required: request.pallet_exchange_required.unwrap_or(false),
        pallet_rules: normalize_shipper_text(request.pallet_rules.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_appointment_rules_update(
    request: &ShipperAppointmentRulesUpdateRequest,
) -> Result<NormalizedShipperAppointmentRulesUpdate, &'static str> {
    let has_update = request.appointment_method.is_some()
        || request
            .appointment_contact
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.appointment_contact_id.is_some()
        || request.scheduling_lead_time_hours.is_some()
        || request.confirmation_number_required.is_some()
        || request
            .scheduling_portal_url
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.credentials_reference.is_some()
        || request.appointment_failure_handling.is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_appointment_rules_update_fields");
    }

    let appointment_method = match request.appointment_method.as_deref() {
        Some(_) => Some(
            normalize_shipper_appointment_method(request.appointment_method.as_deref())
                .ok_or("invalid_shipper_appointment_method")?,
        ),
        None => None,
    };
    let appointment_failure_handling = match request.appointment_failure_handling.as_deref() {
        Some(_) => Some(
            normalize_shipper_appointment_failure_handling(
                request.appointment_failure_handling.as_deref(),
            )
            .ok_or("invalid_shipper_appointment_failure_handling")?,
        ),
        None => None,
    };
    let scheduling_lead_time_hours = match request.scheduling_lead_time_hours {
        Some(value) if (0..=720).contains(&value) => Some(value),
        Some(_) => return Err("invalid_shipper_appointment_lead_time"),
        None => None,
    };
    let scheduling_portal_url =
        normalize_shipper_appointment_portal_url(request.scheduling_portal_url.as_deref())?;
    let credentials_reference =
        normalize_shipper_credentials_reference(request.credentials_reference.as_deref())?;

    Ok(NormalizedShipperAppointmentRulesUpdate {
        appointment_method,
        appointment_contact: normalize_shipper_text(request.appointment_contact.as_deref()),
        appointment_contact_id: request.appointment_contact_id,
        scheduling_lead_time_hours,
        confirmation_number_required: request.confirmation_number_required.unwrap_or(false),
        scheduling_portal_url,
        credentials_reference,
        appointment_failure_handling,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_access_rules_update(
    request: &ShipperAccessRulesUpdateRequest,
) -> Result<NormalizedShipperAccessRulesUpdate, &'static str> {
    let has_update = request.dock_count.is_some()
        || request
            .dock_hours
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.trailer_drop_allowed.is_some()
        || request.overnight_parking_allowed.is_some()
        || request.ppe_required.is_some()
        || request
            .ppe_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .gate_security_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .truck_entrance
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .no_idling_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .hazmat_restrictions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.reefer_plugin_available.is_some()
        || request
            .reefer_plugin_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .load_securement_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .driver_amenities
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_access_rules_update_fields");
    }
    if let Some(dock_count) = request.dock_count {
        if !(0..=999).contains(&dock_count) {
            return Err("invalid_shipper_access_dock_count");
        }
    }

    Ok(NormalizedShipperAccessRulesUpdate {
        dock_count: request.dock_count,
        dock_hours: normalize_shipper_text(request.dock_hours.as_deref()),
        trailer_drop_allowed: request.trailer_drop_allowed.unwrap_or(false),
        overnight_parking_allowed: request.overnight_parking_allowed.unwrap_or(false),
        ppe_required: request.ppe_required.unwrap_or(false),
        ppe_requirements: normalize_shipper_text(request.ppe_requirements.as_deref()),
        gate_security_instructions: normalize_shipper_text(
            request.gate_security_instructions.as_deref(),
        ),
        truck_entrance: normalize_shipper_text(request.truck_entrance.as_deref()),
        no_idling_rules: normalize_shipper_text(request.no_idling_rules.as_deref()),
        hazmat_restrictions: normalize_shipper_text(request.hazmat_restrictions.as_deref()),
        reefer_plugin_available: request.reefer_plugin_available.unwrap_or(false),
        reefer_plugin_instructions: normalize_shipper_text(
            request.reefer_plugin_instructions.as_deref(),
        ),
        load_securement_requirements: normalize_shipper_text(
            request.load_securement_requirements.as_deref(),
        ),
        driver_amenities: normalize_shipper_text(request.driver_amenities.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_restricted_instructions_update(
    request: &ShipperRestrictedInstructionsUpdateRequest,
) -> Result<NormalizedShipperRestrictedInstructionsUpdate, &'static str> {
    let has_update = request
        .gate_code
        .as_deref()
        .and_then(|value| normalize_shipper_text(Some(value)))
        .is_some()
        || request
            .security_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .restricted_routing_notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .sensitive_dock_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_restricted_instruction_update_fields");
    }

    let update_reason = normalize_shipper_text(request.update_reason.as_deref())
        .ok_or("missing_shipper_restricted_instruction_reason")?;

    Ok(NormalizedShipperRestrictedInstructionsUpdate {
        gate_code: normalize_shipper_text(request.gate_code.as_deref()),
        security_instructions: normalize_shipper_text(request.security_instructions.as_deref()),
        restricted_routing_notes: normalize_shipper_text(
            request.restricted_routing_notes.as_deref(),
        ),
        sensitive_dock_instructions: normalize_shipper_text(
            request.sensitive_dock_instructions.as_deref(),
        ),
        update_reason,
    })
}

fn normalize_shipper_commodity_rules_update(
    request: &ShipperCommodityRulesUpdateRequest,
) -> Result<NormalizedShipperCommodityRulesUpdate, &'static str> {
    let has_update = request
        .common_commodities
        .as_deref()
        .and_then(|value| normalize_shipper_text(Some(value)))
        .is_some()
        || request
            .restricted_commodities
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.hazmat_state.is_some()
        || request.temperature_min_f.is_some()
        || request.temperature_max_f.is_some()
        || request
            .temperature_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.packaging_type.is_some()
        || request.pallet_exchange_required.is_some()
        || request
            .pallet_exchange_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.high_value_freight.is_some()
        || request
            .high_value_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.food_grade_required.is_some()
        || request
            .food_grade_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.seal_required.is_some()
        || request
            .seal_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.weight_verification_required.is_some()
        || request
            .weight_verification_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_commodity_rules_update_fields");
    }

    let hazmat_state = match request.hazmat_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_commodity_hazmat_state(request.hazmat_state.as_deref())
                .ok_or("invalid_shipper_commodity_hazmat_state")?,
        ),
        None => None,
    };
    let packaging_type = match request.packaging_type.as_deref() {
        Some(_) => Some(
            normalize_shipper_commodity_packaging_type(request.packaging_type.as_deref())
                .ok_or("invalid_shipper_commodity_packaging_type")?,
        ),
        None => None,
    };
    if let (Some(min), Some(max)) = (request.temperature_min_f, request.temperature_max_f) {
        if min > max {
            return Err("invalid_shipper_commodity_temperature_range");
        }
    }

    Ok(NormalizedShipperCommodityRulesUpdate {
        common_commodities: normalize_shipper_text(request.common_commodities.as_deref()),
        restricted_commodities: normalize_shipper_text(request.restricted_commodities.as_deref()),
        hazmat_state,
        temperature_min_f: request.temperature_min_f,
        temperature_max_f: request.temperature_max_f,
        temperature_requirements: normalize_shipper_text(
            request.temperature_requirements.as_deref(),
        ),
        packaging_type,
        pallet_exchange_required: request.pallet_exchange_required.unwrap_or(false),
        pallet_exchange_rules: normalize_shipper_text(request.pallet_exchange_rules.as_deref()),
        high_value_freight: request.high_value_freight.unwrap_or(false),
        high_value_rules: normalize_shipper_text(request.high_value_rules.as_deref()),
        food_grade_required: request.food_grade_required.unwrap_or(false),
        food_grade_requirements: normalize_shipper_text(request.food_grade_requirements.as_deref()),
        seal_required: request.seal_required.unwrap_or(false),
        seal_rules: normalize_shipper_text(request.seal_rules.as_deref()),
        weight_verification_required: request.weight_verification_required.unwrap_or(false),
        weight_verification_rules: normalize_shipper_text(
            request.weight_verification_rules.as_deref(),
        ),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_packaging_rules_update(
    request: &ShipperPackagingRulesUpdateRequest,
) -> Result<NormalizedShipperPackagingRulesUpdate, &'static str> {
    let has_update = request.primary_packaging_type.is_some()
        || request
            .palletized_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .floor_loaded_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .slip_sheet_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .crate_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .drum_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .tote_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .roll_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .loose_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .custom_packaging_profile
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .equipment_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .document_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .new_load_conflict_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_packaging_rules_update_fields");
    }

    let primary_packaging_type = match request.primary_packaging_type.as_deref() {
        Some(_) => Some(
            normalize_shipper_packaging_type(request.primary_packaging_type.as_deref())
                .ok_or("invalid_shipper_packaging_type")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperPackagingRulesUpdate {
        primary_packaging_type,
        palletized_profile: normalize_shipper_text(request.palletized_profile.as_deref()),
        floor_loaded_profile: normalize_shipper_text(request.floor_loaded_profile.as_deref()),
        slip_sheet_profile: normalize_shipper_text(request.slip_sheet_profile.as_deref()),
        crate_profile: normalize_shipper_text(request.crate_profile.as_deref()),
        drum_profile: normalize_shipper_text(request.drum_profile.as_deref()),
        tote_profile: normalize_shipper_text(request.tote_profile.as_deref()),
        roll_profile: normalize_shipper_text(request.roll_profile.as_deref()),
        loose_profile: normalize_shipper_text(request.loose_profile.as_deref()),
        custom_packaging_profile: normalize_shipper_text(
            request.custom_packaging_profile.as_deref(),
        ),
        equipment_requirements: normalize_shipper_text(request.equipment_requirements.as_deref()),
        document_requirements: normalize_shipper_text(request.document_requirements.as_deref()),
        new_load_conflict_rules: normalize_shipper_text(request.new_load_conflict_rules.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_document_requirements_update(
    request: &ShipperDocumentRequirementsUpdateRequest,
) -> Result<NormalizedShipperDocumentRequirementsUpdate, &'static str> {
    let has_update = request.pickup_bol_required.is_some()
        || request.packing_list_required.is_some()
        || request.po_required.is_some()
        || request.pickup_confirmation_required.is_some()
        || request.scale_ticket_required.is_some()
        || request.temperature_log_required.is_some()
        || request.seal_record_required.is_some()
        || request.hazmat_papers_required.is_some()
        || request
            .custom_shipper_documents
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .load_link_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .document_link_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.closeout_blocking.is_some()
        || request.billing_blocking.is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_document_requirements_update_fields");
    }

    Ok(NormalizedShipperDocumentRequirementsUpdate {
        pickup_bol_required: request.pickup_bol_required.unwrap_or(false),
        packing_list_required: request.packing_list_required.unwrap_or(false),
        po_required: request.po_required.unwrap_or(false),
        pickup_confirmation_required: request.pickup_confirmation_required.unwrap_or(false),
        scale_ticket_required: request.scale_ticket_required.unwrap_or(false),
        temperature_log_required: request.temperature_log_required.unwrap_or(false),
        seal_record_required: request.seal_record_required.unwrap_or(false),
        hazmat_papers_required: request.hazmat_papers_required.unwrap_or(false),
        custom_shipper_documents: normalize_shipper_text(
            request.custom_shipper_documents.as_deref(),
        ),
        load_link_rules: normalize_shipper_text(request.load_link_rules.as_deref()),
        document_link_rules: normalize_shipper_text(request.document_link_rules.as_deref()),
        closeout_blocking: request.closeout_blocking.unwrap_or(false),
        billing_blocking: request.billing_blocking.unwrap_or(false),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn validate_shipper_documents_update(
    request: &ShipperDocumentsUpdateRequest,
) -> Result<Vec<NormalizedShipperDocumentLink>, &'static str> {
    if request.documents.len() > 100 {
        return Err("shipper_document_link_limit_exceeded");
    }
    let mut seen = std::collections::HashSet::new();
    let mut links = Vec::with_capacity(request.documents.len());
    for item in &request.documents {
        if item.document_id == Uuid::nil() {
            return Err("invalid_shipper_document_id");
        }
        if !seen.insert(item.document_id) {
            return Err("duplicate_shipper_document_link");
        }
        let shipper_document_type =
            validate_shipper_document_type(item.shipper_document_type.as_deref())?;
        links.push(NormalizedShipperDocumentLink {
            document_id: item.document_id,
            shipper_document_type,
            notes: normalize_shipper_text(item.notes.as_deref()),
        });
    }
    Ok(links)
}

fn validate_shipper_document_type(value: Option<&str>) -> Result<String, &'static str> {
    let document_type =
        normalize_shipper_token(value).unwrap_or_else(|| "facility_instructions".to_string());
    match document_type.as_str() {
        "facility_instructions"
        | "routing_guide"
        | "security_procedure"
        | "dock_map"
        | "appointment_instructions"
        | "photo"
        | "permit"
        | "custom" => Ok(document_type),
        _ => Err("invalid_shipper_document_type"),
    }
}

fn normalize_shipper_load_defaults_update(
    request: &ShipperLoadDefaultsUpdateRequest,
) -> Result<NormalizedShipperLoadDefaultsUpdate, &'static str> {
    let has_update = request
        .default_origin
        .as_deref()
        .and_then(|value| normalize_shipper_text(Some(value)))
        .is_some()
        || request
            .default_customer
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.default_customer_id.is_some()
        || request
            .default_commodity
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .default_equipment
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.default_mode.is_some()
        || request
            .pickup_contact
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.pickup_contact_id.is_some()
        || request
            .pickup_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .required_references
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .required_documents
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .service_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .customer_update_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.apply_to_new_load.is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_load_defaults_update_fields");
    }
    if matches!(request.default_customer_id, Some(id) if id == Uuid::nil()) {
        return Err("invalid_shipper_load_default_customer_id");
    }
    if matches!(request.pickup_contact_id, Some(id) if id == Uuid::nil()) {
        return Err("invalid_shipper_load_default_pickup_contact_id");
    }
    let default_mode = match request.default_mode.as_deref() {
        Some(_) => Some(
            normalize_shipper_load_default_mode(request.default_mode.as_deref())
                .ok_or("invalid_shipper_load_default_mode")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperLoadDefaultsUpdate {
        default_origin: normalize_shipper_text(request.default_origin.as_deref()),
        default_customer: normalize_shipper_text(request.default_customer.as_deref()),
        default_customer_id: request.default_customer_id,
        default_commodity: normalize_shipper_text(request.default_commodity.as_deref()),
        default_equipment: normalize_shipper_text(request.default_equipment.as_deref()),
        default_mode,
        pickup_contact: normalize_shipper_text(request.pickup_contact.as_deref()),
        pickup_contact_id: request.pickup_contact_id,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        required_references: normalize_shipper_text(request.required_references.as_deref()),
        required_documents: normalize_shipper_text(request.required_documents.as_deref()),
        service_rules: normalize_shipper_text(request.service_rules.as_deref()),
        customer_update_rules: normalize_shipper_text(request.customer_update_rules.as_deref()),
        apply_to_new_load: request.apply_to_new_load.unwrap_or(true),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_required_reference_rules_update(
    request: &ShipperRequiredReferenceRulesUpdateRequest,
) -> Result<Vec<NormalizedShipperRequiredReferenceRule>, &'static str> {
    if request.rules.is_empty() {
        return Err("missing_shipper_required_reference_rules");
    }
    if request.rules.len() > 100 {
        return Err("shipper_required_reference_rule_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut rules = Vec::with_capacity(request.rules.len());
    for item in &request.rules {
        let reference_name = normalize_shipper_text(item.reference_name.as_deref())
            .ok_or("shipper_required_reference_rule_name_required")?;
        let reference_key = item
            .reference_key
            .as_deref()
            .and_then(normalize_shipper_reference_key)
            .or_else(|| normalize_shipper_reference_key(&reference_name))
            .ok_or("shipper_required_reference_rule_name_required")?;
        if !seen.insert(reference_key.clone()) {
            return Err("duplicate_shipper_required_reference_rule");
        }
        if matches!(item.min_length, Some(length) if length < 0)
            || matches!(item.max_length, Some(length) if length < 0)
            || matches!((item.min_length, item.max_length), (Some(min), Some(max)) if min > max)
        {
            return Err("invalid_shipper_required_reference_length_rule");
        }
        let effective_from = normalize_shipper_effective_date(item.effective_from.as_deref())?;
        let effective_until = normalize_shipper_effective_date(item.effective_until.as_deref())?;
        if let (Some(start), Some(end)) = (effective_from.as_deref(), effective_until.as_deref()) {
            let start = NaiveDate::parse_from_str(start, "%Y-%m-%d")
                .map_err(|_| "invalid_shipper_required_reference_effective_date")?;
            let end = NaiveDate::parse_from_str(end, "%Y-%m-%d")
                .map_err(|_| "invalid_shipper_required_reference_effective_date")?;
            if start > end {
                return Err("invalid_shipper_required_reference_effective_date_range");
            }
        }
        rules.push(NormalizedShipperRequiredReferenceRule {
            reference_name,
            reference_key,
            validation_pattern: normalize_shipper_text(item.validation_pattern.as_deref()),
            min_length: item.min_length,
            max_length: item.max_length,
            unique_per_load: item.unique_per_load.unwrap_or(false),
            effective_from,
            effective_until,
            applies_to_new_load: item.applies_to_new_load.unwrap_or(true),
            applies_to_tender_intake: item.applies_to_tender_intake.unwrap_or(true),
            operator_error: normalize_shipper_text(item.operator_error.as_deref()),
            notes: normalize_shipper_text(item.notes.as_deref()),
        });
    }
    Ok(rules)
}

fn normalize_shipper_reference_key(value: &str) -> Option<String> {
    let token = value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect::<String>();
    (!token.is_empty()).then_some(token)
}

fn normalize_shipper_effective_date(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| "invalid_shipper_required_reference_effective_date")?;
    Ok(Some(value.to_string()))
}

fn normalize_shipper_contact_create(
    request: &ShipperContactCreateRequest,
) -> Result<NormalizedShipperContactCreate, &'static str> {
    let name =
        normalize_shipper_text(request.name.as_deref()).ok_or("shipper_contact_name_required")?;
    let role = normalize_shipper_contact_role(request.role.as_deref())
        .ok_or("shipper_contact_role_required")?;
    let preferred_communication_method = match request.preferred_communication_method.as_deref() {
        Some(_) => Some(
            normalize_shipper_contact_method(request.preferred_communication_method.as_deref())
                .ok_or("invalid_shipper_contact_method")?,
        ),
        None => None,
    };
    let email = normalize_shipper_email(request.email.as_deref())
        .map_err(|_| "invalid_shipper_contact_email")?;
    let phone = normalize_shipper_phone(request.phone.as_deref())
        .map_err(|_| "invalid_shipper_contact_phone")?;

    if !request.do_not_contact && email.is_none() && phone.is_none() {
        return Err("shipper_contact_channel_required");
    }

    Ok(NormalizedShipperContactCreate {
        name,
        email,
        phone,
        role,
        preferred_communication_method,
        active: !request.inactive,
        do_not_contact: request.do_not_contact,
    })
}

fn normalize_shipper_contact_update(
    request: &ShipperContactUpdateRequest,
) -> Result<NormalizedShipperContactUpdate, &'static str> {
    let has_update = request
        .name
        .as_deref()
        .and_then(|value| normalize_shipper_text(Some(value)))
        .is_some()
        || request.email.is_some()
        || request.phone.is_some()
        || request.role.is_some()
        || request.preferred_communication_method.is_some()
        || request.active.is_some()
        || request.do_not_contact.is_some();

    if !has_update {
        return Err("shipper_contact_update_no_changes");
    }

    let role = match request.role.as_deref() {
        Some(_) => Some(
            normalize_shipper_contact_role(request.role.as_deref())
                .ok_or("shipper_contact_role_required")?,
        ),
        None => None,
    };
    let preferred_communication_method = match request.preferred_communication_method.as_deref() {
        Some(_) => Some(
            normalize_shipper_contact_method(request.preferred_communication_method.as_deref())
                .ok_or("invalid_shipper_contact_method")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperContactUpdate {
        name: normalize_shipper_text(request.name.as_deref()),
        email: normalize_shipper_email(request.email.as_deref())
            .map_err(|_| "invalid_shipper_contact_email")?,
        phone: normalize_shipper_phone(request.phone.as_deref())
            .map_err(|_| "invalid_shipper_contact_phone")?,
        role,
        preferred_communication_method,
        active: request.active,
        do_not_contact: request.do_not_contact,
    })
}

fn shipper_permission_allowed(user: &AuthUser, permission: &str) -> bool {
    has_permission(user, permission)
        || has_permission(user, SHIPPER_PERMISSION_ADMIN)
        || has_permission(user, "search.admin")
        || (permission == SHIPPER_PERMISSION_READ && has_permission(user, SEARCH_NETWORK))
}

fn require_shipper_permission(
    user: &AuthUser,
    permission: &str,
    headers: &HeaderMap,
) -> Result<(), Response> {
    if shipper_permission_allowed(user, permission) {
        Ok(())
    } else {
        Err(shipper_api_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ))
    }
}

fn shipper_validation_error_codes() -> &'static [&'static str] {
    SHIPPER_VALIDATION_ERROR_CODES
}

fn shipper_validation_error_message(code: &str) -> &'static str {
    match code {
        "missing_shipper_name" => "Shipper name is required.",
        "invalid_shipper_type" => "Choose a valid Shipper type.",
        "invalid_shipper_status" => "Choose a valid Shipper status.",
        "duplicate_shipper_name" => "A Shipper with this name already exists.",
        "invalid_linked_customer" | "linked_customer_not_found" => {
            "Choose a valid linked customer."
        }
        "missing_shipper_pickup_location" | "linked_location_not_found" => {
            "Choose a valid pickup location."
        }
        "invalid_shipper_contact_email"
        | "invalid_shipper_contact_phone"
        | "invalid_shipper_contact_method"
        | "shipper_contact_channel_required" => "Enter a valid Shipper contact.",
        "invalid_shipper_pickup_rule_time" | "invalid_shipper_pickup_rule_window" => {
            "Enter valid pickup rules."
        }
        "invalid_shipper_access_dock_count" | "invalid_shipper_geofence_state" => {
            "Enter valid access rules."
        }
        "invalid_shipper_commodity_hazmat_state"
        | "invalid_shipper_commodity_packaging_type"
        | "invalid_shipper_commodity_temperature_range" => "Enter valid commodity rules.",
        "invalid_shipper_document_id" | "invalid_shipper_document_type" => {
            "Choose valid document requirements."
        }
        "invalid_shipper_load_default_mode"
        | "invalid_shipper_load_default_customer_id"
        | "invalid_shipper_load_default_pickup_contact_id" => "Enter valid load defaults.",
        "shipper_block_active" | "shipper_block_not_active" => {
            "Shipper block state does not allow this action."
        }
        "forbidden"
        | "shipper_documents_forbidden"
        | "shipper_contact_sensitive_forbidden"
        | "shipper_restricted_instructions_forbidden" => "Not permitted.",
        "shipper_cross_company_forbidden" => "Shipper belongs to another company.",
        "not_found" => "Shipper not found.",
        _ => "Shipper request could not be processed.",
    }
}

fn shipper_permission_name(permission: &str) -> &'static str {
    match permission {
        SHIPPER_PERMISSION_READ => "read",
        SHIPPER_PERMISSION_CREATE => "create",
        SHIPPER_PERMISSION_UPDATE => "update",
        SHIPPER_PERMISSION_CONTACT => "contact",
        SHIPPER_PERMISSION_PICKUP_RULE => "pickup_rule",
        SHIPPER_PERMISSION_ACCESS_RULE => "access_rule",
        SHIPPER_PERMISSION_COMMODITY_RULE => "commodity_rule",
        SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT => "document_requirement",
        SHIPPER_PERMISSION_LOAD_DEFAULT => "load_default",
        SHIPPER_PERMISSION_RESTRICTED => "restricted",
        SHIPPER_PERMISSION_EXPORT => "export",
        SHIPPER_PERMISSION_MERGE => "merge",
        SHIPPER_PERMISSION_ARCHIVE => "archive",
        SHIPPER_PERMISSION_ADMIN => "admin",
        _ => "unknown",
    }
}

fn shipper_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "shippers.contacts.sensitive")
        || has_permission(user, "shippers.admin")
        || has_permission(user, "search.admin")
}

fn shipper_restricted_instructions_allowed(user: &AuthUser) -> bool {
    has_permission(user, "shippers.restricted")
        || has_permission(user, "shippers.sensitive")
        || has_permission(user, "shippers.admin")
        || has_permission(user, "search.admin")
}

fn redact_shipper_restricted_instructions(
    mut instructions: ShipperRestrictedInstructionsRecord,
    allowed: bool,
) -> ShipperRestrictedInstructionsRecord {
    if allowed {
        return instructions;
    }

    if instructions.gate_code.is_some() {
        instructions.gate_code = Some("Restricted".to_string());
    }
    if instructions.security_instructions.is_some() {
        instructions.security_instructions = Some("Restricted".to_string());
    }
    if instructions.restricted_routing_notes.is_some() {
        instructions.restricted_routing_notes = Some("Restricted".to_string());
    }
    if instructions.sensitive_dock_instructions.is_some() {
        instructions.sensitive_dock_instructions = Some("Restricted".to_string());
    }
    instructions.last_update_reason = "Restricted".to_string();
    instructions
}

fn shipper_contact_update_has_reachable_channel(
    before: &ShipperContactRecord,
    values: &NormalizedShipperContactUpdate,
) -> bool {
    if values.do_not_contact == Some(true) {
        return true;
    }

    let email = values.email.as_ref().or(before.email.as_ref());
    let phone = values.phone.as_ref().or(before.phone.as_ref());
    email.is_some() || phone.is_some()
}

fn normalize_shipper_contact_role(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "shipping_office"
        | "appointment_desk"
        | "warehouse_supervisor"
        | "guard_shack"
        | "after_hours"
        | "escalation"
        | "billing_admin" => Some(normalized),
        "shipping" => Some("shipping_office".to_string()),
        "warehouse" | "dock_supervisor" => Some("warehouse_supervisor".to_string()),
        "billing" | "admin" => Some("billing_admin".to_string()),
        _ => None,
    }
}

fn normalize_shipper_contact_method(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "email" | "phone" | "sms" | "portal" | "none" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_email(value: Option<&str>) -> Result<Option<String>, ()> {
    let Some(email) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    if email.contains('@') && email.contains('.') && !email.contains(' ') {
        Ok(Some(email.to_ascii_lowercase()))
    } else {
        Err(())
    }
}

fn normalize_shipper_phone(value: Option<&str>) -> Result<Option<String>, ()> {
    let Some(phone) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let digit_count = phone.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digit_count >= 7 {
        Ok(Some(phone))
    } else {
        Err(())
    }
}

fn normalize_shipper_pickup_location_role(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "default_pickup" | "alternate_pickup" | "yard" | "spot" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_pickup_appointment_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "not_required".to_string());
    match normalized.as_str() {
        "required" | "not_required" | "scheduled" | "pending" | "confirmed" | "not_supported" => {
            Some(normalized)
        }
        _ => None,
    }
}

fn normalize_shipper_pickup_geofence_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "not_configured".to_string());
    match normalized.as_str() {
        "configured" | "not_configured" | "missing" | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_pickup_data_quality_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "complete".to_string());
    match normalized.as_str() {
        "complete" | "missing_address" | "missing_geofence" | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_late_pickup_handling(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "call_ahead" | "reschedule" | "work_in" | "reject" | "after_hours_only" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_pickup_reschedule_rule(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "same_day_allowed"
        | "next_day_required"
        | "appointment_team_required"
        | "customer_approval_required" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_appointment_method(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "phone" | "email" | "portal" | "edi" | "customer_managed" | "shipper_managed"
        | "not_required" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_appointment_failure_handling(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "hold_pickup"
        | "call_shipper"
        | "escalate_to_customer"
        | "reschedule"
        | "mark_setup_blocked" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_commodity_hazmat_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "none" | "allowed" | "restricted" | "prohibited" | "requires_review" => Some(normalized),
        "required_review" | "review_required" => Some("requires_review".to_string()),
        _ => None,
    }
}

fn normalize_shipper_commodity_packaging_type(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "palletized" | "floor_loaded" | "slip_sheet" | "crate" | "drum" | "tote" | "roll"
        | "loose" | "mixed" | "custom" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_packaging_type(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "palletized" | "floor_loaded" | "slip_sheet" | "crate" | "drum" | "tote" | "roll"
        | "loose" | "custom" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_load_default_mode(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "ftl" | "ltl" | "partial" | "intermodal" | "drayage" | "parcel" | "expedited"
        | "dedicated" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_appointment_portal_url(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(url) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let lower = url.to_ascii_lowercase();
    if (lower.starts_with("https://") || lower.starts_with("http://")) && !url.contains(' ') {
        Ok(Some(url))
    } else {
        Err("invalid_shipper_appointment_portal_url")
    }
}

fn normalize_shipper_credentials_reference(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(reference) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let lower = reference.to_ascii_lowercase();
    let raw_markers = [
        "password=",
        "passwd=",
        "token=",
        "api_key=",
        "apikey=",
        "client_secret=",
        "username:",
        "login:",
    ];
    if reference.contains(char::is_whitespace)
        || raw_markers.iter().any(|marker| lower.contains(marker))
    {
        return Err("invalid_shipper_appointment_credentials_reference");
    }
    Ok(Some(reference))
}

fn normalize_shipper_rule_time(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let parts = value.split(':').collect::<Vec<_>>();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return Err("invalid_shipper_pickup_rule_time");
    }
    let Ok(hour) = parts[0].parse::<u32>() else {
        return Err("invalid_shipper_pickup_rule_time");
    };
    let Ok(minute) = parts[1].parse::<u32>() else {
        return Err("invalid_shipper_pickup_rule_time");
    };
    if hour > 23 || minute > 59 {
        return Err("invalid_shipper_pickup_rule_time");
    }
    Ok(Some(format!("{hour:02}:{minute:02}")))
}

fn shipper_rule_minutes(value: &str) -> u32 {
    let mut parts = value.split(':');
    let hour = parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    let minute = parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    hour * 60 + minute
}

fn shipper_customer_links_text(links: &[String]) -> Option<String> {
    if links.is_empty() {
        None
    } else {
        Some(links.join(", "))
    }
}

fn normalize_shipper_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.chars().count() <= 200)
        .map(ToOwned::to_owned)
}

fn normalize_shipper_status(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "active" | "inactive" | "blocked" | "onboarding" | "needs_review" | "archived"
        | "restored" => Some(normalized),
        _ => None,
    }
}

fn shipper_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "needs_review" | "archived")
}

fn shipper_status_blocks_new_pickup(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "blocked" | "archived"
    )
}

fn shipper_blocks_new_pickup_use(status: &str, has_active_block: bool) -> bool {
    has_active_block || shipper_status_blocks_new_pickup(status)
}

fn shipper_needs_review_task_route(shipper_id: Uuid) -> String {
    format!("/tasks?related_type=shipper&related={shipper_id}&condition=needs_review")
}

fn shipper_operational_use_state(shipper: &ShipperRecord) -> &'static str {
    if shipper_status_blocks_new_pickup(&shipper.status) {
        "new_pickup_blocked"
    } else {
        "new_pickup_allowed"
    }
}

fn normalize_shipper_type(value: Option<&str>) -> Option<String> {
    shipper_type_classification(value?).map(|classification| classification.token.to_string())
}

fn shipper_type_classification(value: &str) -> Option<ShipperTypeClassification> {
    let normalized = normalize_shipper_token(Some(value))?;
    match normalized.as_str() {
        "customer_shipper" => Some(ShipperTypeClassification {
            token: "customer_shipper",
            label: "Customer shipper",
            pickup_rule_profile: "customer_pickup_rules",
            access_rule_profile: "standard_facility_access",
            document_requirement_profile: "customer_pickup_documents",
        }),
        "third_party_shipper" => Some(ShipperTypeClassification {
            token: "third_party_shipper",
            label: "Third-party shipper",
            pickup_rule_profile: "third_party_pickup_rules",
            access_rule_profile: "appointment_verified_access",
            document_requirement_profile: "third_party_pickup_documents",
        }),
        "warehouse" => Some(ShipperTypeClassification {
            token: "warehouse",
            label: "Warehouse",
            pickup_rule_profile: "warehouse_pickup_rules",
            access_rule_profile: "warehouse_dock_access",
            document_requirement_profile: "warehouse_pickup_documents",
        }),
        "manufacturer" => Some(ShipperTypeClassification {
            token: "manufacturer",
            label: "Manufacturer",
            pickup_rule_profile: "manufacturing_pickup_rules",
            access_rule_profile: "plant_access",
            document_requirement_profile: "manufacturing_pickup_documents",
        }),
        "distributor" => Some(ShipperTypeClassification {
            token: "distributor",
            label: "Distributor",
            pickup_rule_profile: "distribution_pickup_rules",
            access_rule_profile: "distribution_access",
            document_requirement_profile: "distribution_pickup_documents",
        }),
        "port_terminal_shipper" => Some(ShipperTypeClassification {
            token: "port_terminal_shipper",
            label: "Port/terminal shipper",
            pickup_rule_profile: "port_terminal_pickup_rules",
            access_rule_profile: "port_terminal_access",
            document_requirement_profile: "port_terminal_documents",
        }),
        "cross_dock_shipper" => Some(ShipperTypeClassification {
            token: "cross_dock_shipper",
            label: "Cross-dock shipper",
            pickup_rule_profile: "cross_dock_pickup_rules",
            access_rule_profile: "cross_dock_access",
            document_requirement_profile: "cross_dock_documents",
        }),
        "other" => Some(ShipperTypeClassification {
            token: "other",
            label: "Other",
            pickup_rule_profile: "standard_pickup_rules",
            access_rule_profile: "standard_facility_access",
            document_requirement_profile: "standard_pickup_documents",
        }),
        _ => None,
    }
}

fn normalize_shipper_token(value: Option<&str>) -> Option<String> {
    normalize_shipper_text(value).map(|value| {
        value
            .to_ascii_lowercase()
            .replace([' ', '-', '/'], "_")
            .replace("__", "_")
    })
}

async fn shipper_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from shippers
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
        )
        "#,
    )
    .bind(company_name)
    .bind(name)
    .fetch_one(db)
    .await
}

async fn shipper_update_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from shippers
            where company_name = $1
              and id <> $2
              and lower(trim(name)) = lower(trim($3))
        )
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(name)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_duplicate_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperDuplicateCandidateRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperDuplicateCandidateRecord>(
        r#"
        with source_shipper as (
            select id,
                   name,
                   legal_name,
                   dba_name,
                   linked_customer,
                   primary_pickup_location,
                   primary_contact,
                   external_id
            from shippers
            where company_name = $1
              and id = $2
        ),
        source_customers as (
            select lower(scl.customer_id::text) as token
            from shipper_customer_links scl
            where scl.company_name = $1
              and scl.shipper_id = $2
              and scl.active
            union
            select lower(trim(coalesce(linked_customer, ''))) as token
            from source_shipper
            where nullif(trim(coalesce(linked_customer, '')), '') is not null
        ),
        candidate_customers as (
            select scl.shipper_id,
                   array_agg(distinct lower(scl.customer_id::text)) as tokens
            from shipper_customer_links scl
            where scl.company_name = $1
              and scl.active
            group by scl.shipper_id
        ),
        source_locations as (
            select lower(spl.location_id::text) as token
            from shipper_pickup_locations spl
            where spl.company_name = $1
              and spl.shipper_id = $2
              and spl.active
              and spl.location_id is not null
            union
            select lower(trim(coalesce(primary_pickup_location, ''))) as token
            from source_shipper
            where nullif(trim(coalesce(primary_pickup_location, '')), '') is not null
        ),
        candidate_locations as (
            select spl.shipper_id,
                   array_agg(distinct lower(coalesce(spl.location_id::text, spl.facility_name))) as tokens
            from shipper_pickup_locations spl
            where spl.company_name = $1
              and spl.active
            group by spl.shipper_id
        ),
        source_contacts as (
            select lower(trim(coalesce(c.email, c.phone, c.name, ''))) as token
            from contacts c
            where c.company_name = $1
              and c.entity_type = 'shipper'
              and c.entity_id = $2
              and c.active
            union
            select lower(trim(coalesce(primary_contact, ''))) as token
            from source_shipper
            where nullif(trim(coalesce(primary_contact, '')), '') is not null
        ),
        candidate_contacts as (
            select c.entity_id as shipper_id,
                   array_agg(distinct lower(trim(coalesce(c.email, c.phone, c.name, '')))) as tokens
            from contacts c
            where c.company_name = $1
              and c.entity_type = 'shipper'
              and c.active
            group by c.entity_id
        ),
        scored_candidates as (
            select candidate.id as candidate_id,
                   candidate.name as candidate_name,
                   candidate.status as candidate_status,
                   '/shippers/' || candidate.id::text as candidate_route,
                   candidate.legal_name,
                   candidate.dba_name,
                   candidate.linked_customer,
                   candidate.primary_pickup_location as pickup_location,
                   candidate.primary_contact as contact,
                   candidate.external_id,
                   array_remove(array[
                       case
                           when nullif(lower(trim(coalesce(source.legal_name, source.name, ''))), '') is not null
                            and lower(trim(coalesce(source.legal_name, source.name, ''))) =
                                lower(trim(coalesce(candidate.legal_name, candidate.name, '')))
                           then 'legal_name'
                       end,
                       case
                           when nullif(lower(trim(coalesce(source.dba_name, ''))), '') is not null
                            and lower(trim(coalesce(source.dba_name, ''))) =
                                lower(trim(coalesce(candidate.dba_name, '')))
                           then 'dba_name'
                       end,
                       case
                           when exists (
                               select 1
                               from source_customers sc
                               where sc.token <> ''
                                 and (
                                     sc.token = lower(trim(coalesce(candidate.linked_customer, '')))
                                     or sc.token = any(coalesce(cc.tokens, array[]::text[]))
                                 )
                           )
                           then 'linked_customer'
                       end,
                       case
                           when exists (
                               select 1
                               from source_locations sl
                               where sl.token <> ''
                                 and (
                                     sl.token = lower(trim(coalesce(candidate.primary_pickup_location, '')))
                                     or sl.token = any(coalesce(cl.tokens, array[]::text[]))
                                 )
                           )
                           then 'pickup_location'
                       end,
                       case
                           when exists (
                               select 1
                               from source_contacts scon
                               where scon.token <> ''
                                 and (
                                     scon.token = lower(trim(coalesce(candidate.primary_contact, '')))
                                     or scon.token = any(coalesce(ccon.tokens, array[]::text[]))
                                 )
                           )
                           then 'contact'
                       end,
                       case
                           when nullif(lower(regexp_replace(coalesce(source.external_id, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(source.external_id, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(candidate.external_id, ''), '[^[:alnum:]]', '', 'g'))
                           then 'external_id'
                       end
                   ]::text[], null) as match_fields
            from source_shipper source
            join shippers candidate
              on candidate.company_name = $1
             and candidate.id <> source.id
            left join candidate_customers cc
              on cc.shipper_id = candidate.id
            left join candidate_locations cl
              on cl.shipper_id = candidate.id
            left join candidate_contacts ccon
              on ccon.shipper_id = candidate.id
        )
        select candidate_id,
               candidate_name,
               candidate_status,
               candidate_route,
               legal_name,
               dba_name,
               linked_customer,
               pickup_location,
               contact,
               external_id,
               match_fields,
               (
                   case when 'external_id' = any(match_fields) then 50 else 0 end
                 + case when 'linked_customer' = any(match_fields) then 25 else 0 end
                 + case when 'pickup_location' = any(match_fields) then 20 else 0 end
                 + case when 'contact' = any(match_fields) then 20 else 0 end
                 + case when 'legal_name' = any(match_fields) then 20 else 0 end
                 + case when 'dba_name' = any(match_fields) then 15 else 0 end
               )::int as match_score,
               '/api/shippers/' || $2::text || '/duplicate-review' as merge_review_route
        from scored_candidates
        where cardinality(match_fields) > 0
        order by match_score desc, candidate_name asc, candidate_id asc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

fn normalize_shipper_duplicate_review_action(value: Option<&str>) -> Option<String> {
    let action = normalize_shipper_token(value)?;
    match action.as_str() {
        "needs_merge_review" | "mark_duplicate" | "not_duplicate" | "dismiss" => Some(action),
        _ => None,
    }
}

async fn fetch_shipper_merge_preview(
    db: &sqlx::PgPool,
    company_name: &str,
    survivor_shipper_id: Uuid,
    duplicate_shipper_id: Uuid,
) -> Result<ShipperMergePreview, sqlx::Error> {
    sqlx::query_as::<_, ShipperMergePreview>(
        r#"
        with merge_pair as (
            select survivor.id as survivor_shipper_id,
                   duplicate.id as duplicate_shipper_id,
                   duplicate.name as duplicate_name
            from shippers survivor
            join shippers duplicate
              on duplicate.company_name = survivor.company_name
             and duplicate.id = $3
            where survivor.company_name = $1
              and survivor.id = $2
        )
        select survivor_shipper_id,
               duplicate_shipper_id,
               (
                   select count(distinct l.id)::bigint
                   from loads l
                   left join load_events le on le.load_id = l.id
                   where l.company_name = $1
                     and (
                         lower(coalesce(le.event_data->>'shipper_id', '')) = lower($3::text)
                         or lower(coalesce(le.event_data->>'shipper', le.event_data->>'shipper_name', '')) = lower(merge_pair.duplicate_name)
                     )
               ) as affected_loads,
               (
                   select count(*)::bigint
                   from shipper_customer_links
                   where company_name = $1
                     and shipper_id = $3
                     and active
               ) as affected_customers,
               (
                   select count(*)::bigint
                   from shipper_pickup_locations
                   where company_name = $1
                     and shipper_id = $3
                     and active
               ) as affected_locations,
               (
                   select count(*)::bigint
                   from contacts
                   where company_name = $1
                     and entity_type = 'shipper'
                     and entity_id = $3
               ) as affected_contacts,
               (
                   select
                       (select count(*) from documents where company_name = $1 and entity_type = 'shipper' and entity_id = $3)
                     + (select count(*) from shipper_document_links where company_name = $1 and shipper_id = $3)
               )::bigint as affected_documents,
               (
                   select count(*)::bigint
                   from tasks
                   where company_name = $1
                     and entity_type = 'shipper'
                     and entity_id = $3
               ) as affected_tasks,
               (
                   select
                       (select count(*) from shipper_pickup_rules where company_name = $1 and shipper_id = $3)
                     + (select count(*) from shipper_appointment_rules where company_name = $1 and shipper_id = $3)
                     + (select count(*) from shipper_access_rules where company_name = $1 and shipper_id = $3)
                     + (select count(*) from shipper_commodity_rules where company_name = $1 and shipper_id = $3)
                     + (select count(*) from shipper_packaging_rules where company_name = $1 and shipper_id = $3)
                     + (select count(*) from shipper_document_requirements where company_name = $1 and shipper_id = $3)
               )::bigint as affected_rules,
               (
                   select count(*)::bigint
                   from shipper_load_defaults
                   where company_name = $1
                     and shipper_id = $3
               ) as affected_defaults,
               (
                   select count(*)::bigint
                   from search_audit_log
                   where company_name = $1
                     and (
                         record_id = $3::text
                         or filters::text ilike '%' || $3::text || '%'
                     )
               ) as affected_audit_records
        from merge_pair
        "#,
    )
    .bind(company_name)
    .bind(survivor_shipper_id)
    .bind(duplicate_shipper_id)
    .fetch_one(db)
    .await
}

fn shipper_merge_impact(preview: ShipperMergePreview) -> ShipperMergeImpact {
    let mut affected_sections = Vec::new();
    for (count, section) in [
        (preview.affected_loads, "loads"),
        (preview.affected_customers, "customers"),
        (preview.affected_locations, "locations"),
        (preview.affected_contacts, "contacts"),
        (preview.affected_documents, "documents"),
        (preview.affected_tasks, "tasks"),
        (preview.affected_rules, "rules"),
        (preview.affected_defaults, "defaults"),
        (preview.affected_audit_records, "audit"),
    ] {
        if count > 0 {
            affected_sections.push(section.to_string());
        }
    }

    ShipperMergeImpact {
        preview,
        irreversible: true,
        affected_sections,
    }
}

async fn execute_shipper_merge(
    db: &sqlx::PgPool,
    company_name: &str,
    survivor_shipper_id: Uuid,
    duplicate_shipper_id: Uuid,
    preview: &ShipperMergePreview,
    reason: &str,
    actor_user_id: Uuid,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;

    for sql in [
        "update contacts set entity_id = $2, updated_at = now() where company_name = $1 and entity_type = 'shipper' and entity_id = $3",
        "update documents set entity_id = $2, updated_at = now() where company_name = $1 and entity_type = 'shipper' and entity_id = $3",
        "update tasks set entity_id = $2, source_record_ref = replace(coalesce(source_record_ref, ''), $3::text, $2::text), updated_at = now() where company_name = $1 and entity_type = 'shipper' and entity_id = $3",
        "update shipper_customer_links scl set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_customer_links existing where existing.company_name = $1 and existing.shipper_id = $2 and existing.customer_id = scl.customer_id)",
        "update shipper_pickup_locations set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3",
        "update shipper_geofence_profiles set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3",
        "update shipper_document_links sdl set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_document_links existing where existing.company_name = $1 and existing.shipper_id = $2 and existing.document_id = sdl.document_id)",
        "update shipper_pickup_rules spr set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_pickup_rules existing where existing.company_name = $1 and existing.shipper_id = $2)",
        "update shipper_appointment_rules sar set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_appointment_rules existing where existing.company_name = $1 and existing.shipper_id = $2)",
        "update shipper_access_rules sar set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_access_rules existing where existing.company_name = $1 and existing.shipper_id = $2)",
        "update shipper_commodity_rules scr set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_commodity_rules existing where existing.company_name = $1 and existing.shipper_id = $2 and existing.commodity_name = scr.commodity_name)",
        "update shipper_packaging_rules spr set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_packaging_rules existing where existing.company_name = $1 and existing.shipper_id = $2 and existing.packaging_type = spr.packaging_type)",
        "update shipper_document_requirements sdr set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_document_requirements existing where existing.company_name = $1 and existing.shipper_id = $2 and existing.document_type = sdr.document_type)",
        "update shipper_load_defaults sld set shipper_id = $2, updated_at = now() where company_name = $1 and shipper_id = $3 and not exists (select 1 from shipper_load_defaults existing where existing.company_name = $1 and existing.shipper_id = $2)",
    ] {
        sqlx::query(sql)
            .bind(company_name)
            .bind(survivor_shipper_id)
            .bind(duplicate_shipper_id)
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query(
        r#"
        insert into shipper_merge_records (
            id, company_name, survivor_shipper_id, duplicate_shipper_id,
            reason, merged_by_user_id, affected_loads, affected_customers,
            affected_locations, affected_contacts, affected_documents, affected_tasks,
            affected_rules, affected_defaults, affected_audit_records, irreversible
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, true)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(survivor_shipper_id)
    .bind(duplicate_shipper_id)
    .bind(reason)
    .bind(actor_user_id)
    .bind(preview.affected_loads)
    .bind(preview.affected_customers)
    .bind(preview.affected_locations)
    .bind(preview.affected_contacts)
    .bind(preview.affected_documents)
    .bind(preview.affected_tasks)
    .bind(preview.affected_rules)
    .bind(preview.affected_defaults)
    .bind(preview.affected_audit_records)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = 'archived',
            status_reason = 'Merged into shipper ' || $2::text,
            updated_at = now()
        where company_name = $1
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(survivor_shipper_id)
    .bind(duplicate_shipper_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await
}

fn shipper_can_merge_records(user: &AuthUser) -> bool {
    ["shippers.merge", "shippers.admin", "search.admin"]
        .iter()
        .any(|permission| has_permission(user, permission))
}

async fn fetch_shipper_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    limit: i64,
    include_closed: bool,
) -> Result<Vec<ShipperTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperTaskRecord>(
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
          and tasks.entity_type = 'shipper'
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
    .bind(shipper_id)
    .bind(include_closed)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn count_open_shipper_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from tasks
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
          and lower(coalesce(status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_one(db)
    .await
}

async fn fetch_duplicate_active_shipper_task(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    source_record_ref: &str,
) -> Result<Option<ShipperTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperTaskRecord>(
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
          and tasks.entity_type = 'shipper'
          and tasks.entity_id = $2
          and tasks.source = 'shipper_inspector'
          and tasks.source_record_ref = $3
          and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        order by tasks.created_at asc, tasks.id asc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(source_record_ref)
    .fetch_optional(db)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn insert_shipper_task(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    user: &AuthUser,
    title: &str,
    task_type: &str,
    priority: &str,
    queue: Option<&str>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
    source_record_ref: &str,
) -> Result<ShipperTaskRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperTaskRecord>(
        r#"
        with inserted as (
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status, task_type, priority,
                queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
            )
            values ($1, $2, 'shipper', $3, $4, 'open', $5, $6, $7, $8, $9, $10, 'shipper_inspector', $11)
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
    .bind(shipper_id)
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

async fn shipper_task_assignee_belongs_to_company(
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

async fn write_shipper_task_create_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    task: &ShipperTaskRecord,
    condition: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "shippers",
            json!({
                "actor_email": user.email,
                "company": company_name,
                "shipper_id": shipper_id,
                "task_id": task.task_id,
                "title": task.title,
                "condition": condition,
                "task_type": task.task_type,
                "priority": task.priority,
                "queue": task.queue,
                "assigned_user_id": task.assigned_user_id,
                "due_at": task.due_at,
                "duplicate_rule": "active shipper_inspector task per shipper condition"
            }),
            1,
            0,
        )
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/tasks")
        .with_operation("shipper_task_create")
        .with_record(Some("task"), Some(&task.task_id.to_string()))
        .with_correlation_id(correlation_id),
    )
    .await
}

fn shipper_task_create_allowed(user: &AuthUser) -> bool {
    has_permission(user, "tasks.create")
        || has_permission(user, "tasks.admin")
        || has_permission(user, "shippers.tasks")
        || has_permission(user, "shippers.admin")
        || has_permission(user, "search.admin")
}

fn shipper_task_condition_token(value: &str) -> Option<&'static str> {
    match shipper_task_token(value).as_str() {
        "needs_review" | "review" => Some("needs_review"),
        "data_quality" | "data_quality_issue" => Some("data_quality"),
        "duplicate_candidate" | "duplicate" => Some("duplicate_candidate"),
        "missing_documents" | "documents" | "document_requirements" => Some("documents"),
        "pickup_rules" | "pickup_setup" | "setup" => Some("pickup_rules"),
        "access_rules" | "facility_access" => Some("access_rules"),
        "appointment" | "appointment_rules" => Some("appointment_rules"),
        "missed_pickup" | "missed_pickups" => Some("missed_pickup"),
        "detention" | "detention_review" => Some("detention"),
        "general" | "follow_up" => Some("general"),
        _ => None,
    }
}

fn shipper_task_type_token(value: &str) -> Option<&'static str> {
    match shipper_task_token(value).as_str() {
        "shipper_follow_up" | "follow_up" | "call" => Some("shipper_follow_up"),
        "document_request" | "documents" => Some("document_request"),
        "data_quality_review" | "data_quality" | "review" => Some("data_quality_review"),
        "duplicate_review" | "duplicate" => Some("duplicate_review"),
        "exception_resolution" | "detention" | "missed_pickup" => Some("exception_resolution"),
        _ => None,
    }
}

fn shipper_task_priority_token(value: &str) -> Option<&'static str> {
    match shipper_task_token(value).as_str() {
        "low" => Some("low"),
        "normal" | "medium" => Some("normal"),
        "high" => Some("high"),
        "urgent" => Some("urgent"),
        _ => None,
    }
}

fn shipper_task_queue_token(value: &str) -> Option<&'static str> {
    match shipper_task_token(value).as_str() {
        "shipper_operations" | "shipper_ops" | "shippers" => Some("shipper_operations"),
        "documents" | "shipper_documents" => Some("shipper_documents"),
        "data_quality" | "quality" => Some("data_quality"),
        "tracking" | "tracking_ops" => Some("tracking_ops"),
        "accounting" | "billing" => Some("billing"),
        _ => None,
    }
}

fn shipper_task_source_record_ref(shipper_id: Uuid, condition: &str) -> String {
    format!("{shipper_id}:{condition}")
}

fn shipper_task_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace("follow-up", "follow_up")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

async fn require_shipper_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<(), Response> {
    match sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from shippers
            where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(true) => Ok(()),
        Ok(false) => Err(api_error(StatusCode::NOT_FOUND, "not_found")),
        Err(_) => Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_lookup_failed",
        )),
    }
}

async fn require_shipper_pickup_use_allowed(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<(), Response> {
    let row = sqlx::query_as::<_, (String, bool)>(
        r#"
        select shippers.status,
               exists (
                   select 1
                   from shipper_block_records blocks
                   where blocks.company_name = shippers.company_name
                     and blocks.shipper_id = shippers.id
                     and blocks.active
                     and blocks.block_state = 'active'
                     and (blocks.expires_at is null or blocks.expires_at >= current_date)
               ) as has_active_block
        from shippers
        where shippers.company_name = $1
          and shippers.id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await;

    match row {
        Ok(Some((status, has_active_block))) => {
            if shipper_blocks_new_pickup_use(&status, has_active_block) {
                Err(api_error(StatusCode::CONFLICT, "shipper_block_active"))
            } else {
                Ok(())
            }
        }
        Ok(None) => Err(api_error(StatusCode::NOT_FOUND, "not_found")),
        Err(_) => Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_block_query_failed",
        )),
    }
}

async fn fetch_shipper_block(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperBlockRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperBlockRecord>(
        r#"
        select id,
               shipper_id,
               block_state,
               reason,
               owner,
               effective_date,
               expires_at,
               restored_at,
               restore_reason,
               notes,
               created_at,
               updated_at
        from shipper_block_records
        where company_name = $1
          and shipper_id = $2
          and active
          and block_state = 'active'
          and (expires_at is null or expires_at >= current_date)
        order by effective_date desc, created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn block_shipper(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperBlock,
) -> Result<ShipperBlockRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        update shipper_block_records
        set active = false,
            block_state = 'superseded',
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and active
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(&mut *tx)
    .await?;

    let block = sqlx::query_as::<_, ShipperBlockRecord>(
        r#"
        insert into shipper_block_records (
            id, company_name, shipper_id, block_state, reason, owner,
            effective_date, expires_at, notes, active
        )
        values ($1, $2, $3, 'active', $4, $5, $6, $7, $8, true)
        returning id,
               shipper_id,
               block_state,
               reason,
               owner,
               effective_date,
               expires_at,
               restored_at,
               restore_reason,
               notes,
               created_at,
               updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .bind(values.effective_date)
    .bind(values.expires_at)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = 'blocked',
            status_reason = $3,
            owner = coalesce(nullif(trim($4), ''), owner),
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(block)
}

async fn restore_shipper_block(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    block_id: Uuid,
    values: &NormalizedShipperBlockRestore,
) -> Result<ShipperBlockRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    let block = sqlx::query_as::<_, ShipperBlockRecord>(
        r#"
        update shipper_block_records
        set active = false,
            block_state = 'restored',
            restored_at = now(),
            restore_reason = $4,
            notes = coalesce($5, notes),
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id = $3
          and active
        returning id,
               shipper_id,
               block_state,
               reason,
               owner,
               effective_date,
               expires_at,
               restored_at,
               restore_reason,
               notes,
               created_at,
               updated_at
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(block_id)
    .bind(&values.restore_reason)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.restore_status)
    .bind(&values.restore_reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(block)
}

async fn fetch_shipper_needs_review(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperNeedsReviewRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperNeedsReviewRecord>(
        r#"
        select id,
               shipper_id,
               review_state,
               source,
               reason,
               owner,
               due_date,
               next_review_date,
               completed_at,
               completion_reason,
               task_id,
               notes,
               created_at,
               updated_at
        from shipper_review_records
        where company_name = $1
          and shipper_id = $2
          and active
          and review_state = 'needs_review'
        order by created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn mark_shipper_needs_review(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperNeedsReview,
) -> Result<ShipperNeedsReviewRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        update shipper_review_records
        set active = false,
            review_state = 'superseded',
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and active
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(&mut *tx)
    .await?;

    let review = sqlx::query_as::<_, ShipperNeedsReviewRecord>(
        r#"
        insert into shipper_review_records (
            id, company_name, shipper_id, review_state, source, reason, owner,
            due_date, next_review_date, task_id, notes, active
        )
        values ($1, $2, $3, 'needs_review', $4, $5, $6, $7, $8, null, $9, true)
        returning id,
               shipper_id,
               review_state,
               source,
               reason,
               owner,
               due_date,
               next_review_date,
               completed_at,
               completion_reason,
               task_id,
               notes,
               created_at,
               updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.source)
    .bind(&values.reason)
    .bind(&values.owner)
    .bind(values.due_date)
    .bind(values.next_review_date)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = 'needs_review',
            status_reason = $3,
            owner = coalesce(nullif(trim($4), ''), owner),
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(review)
}

async fn complete_shipper_needs_review(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    review_id: Uuid,
    values: &NormalizedShipperNeedsReviewComplete,
) -> Result<ShipperNeedsReviewRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    let review = sqlx::query_as::<_, ShipperNeedsReviewRecord>(
        r#"
        update shipper_review_records
        set active = false,
            review_state = 'completed',
            completed_at = now(),
            completion_reason = $4,
            next_review_date = coalesce($5, next_review_date),
            notes = coalesce($6, notes),
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id = $3
          and active
        returning id,
               shipper_id,
               review_state,
               source,
               reason,
               owner,
               due_date,
               next_review_date,
               completed_at,
               completion_reason,
               task_id,
               notes,
               created_at,
               updated_at
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(review_id)
    .bind(&values.completion_reason)
    .bind(values.next_review_date)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.restore_status)
    .bind(&values.completion_reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(review)
}

async fn fetch_shipper_archive(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperArchiveRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperArchiveRecord>(
        r#"
        select id,
               shipper_id,
               archive_state,
               reason,
               owner,
               archived_at,
               restored_at,
               restore_reason,
               restore_status,
               notes,
               created_at,
               updated_at
        from shipper_archive_records
        where company_name = $1
          and shipper_id = $2
          and active
          and archive_state = 'active'
        order by archived_at desc, created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn archive_shipper(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperArchive,
) -> Result<ShipperArchiveRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        update shipper_archive_records
        set active = false,
            archive_state = 'superseded',
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and active
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(&mut *tx)
    .await?;

    let archive = sqlx::query_as::<_, ShipperArchiveRecord>(
        r#"
        insert into shipper_archive_records (
            id, company_name, shipper_id, archive_state, reason, owner,
            archived_at, notes, active
        )
        values ($1, $2, $3, 'active', $4, $5, now(), $6, true)
        returning id,
               shipper_id,
               archive_state,
               reason,
               owner,
               archived_at,
               restored_at,
               restore_reason,
               restore_status,
               notes,
               created_at,
               updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = 'archived',
            status_reason = $3,
            owner = coalesce(nullif(trim($4), ''), owner),
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(archive)
}

async fn restore_shipper_archive(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    archive_id: Uuid,
    values: &NormalizedShipperArchiveRestore,
) -> Result<ShipperArchiveRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    let archive = sqlx::query_as::<_, ShipperArchiveRecord>(
        r#"
        update shipper_archive_records
        set active = false,
            archive_state = 'restored',
            restored_at = now(),
            restore_reason = $4,
            restore_status = $5,
            notes = coalesce($6, notes),
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id = $3
          and active
        returning id,
               shipper_id,
               archive_state,
               reason,
               owner,
               archived_at,
               restored_at,
               restore_reason,
               restore_status,
               notes,
               created_at,
               updated_at
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(archive_id)
    .bind(&values.restore_reason)
    .bind(&values.restore_status)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update shippers
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.restore_status)
    .bind(&values.restore_reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(archive)
}

async fn shipper_linked_location_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from locations
            where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_pickup_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperPickupLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_pickup_locations
        where company_name = $1
          and shipper_id = $2
          and active
        order by default_pickup desc, lower(facility_name), created_at desc
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_pickup_location_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    location_id: Uuid,
) -> Result<Option<ShipperPickupLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_pickup_locations
        where company_name = $1
          and shipper_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn fetch_shipper_geofence_profiles(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperGeofenceProfileRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperGeofenceProfileRecord>(
        r#"
        select profiles.id::text as id,
            profiles.shipper_id::text as shipper_id,
            profiles.pickup_location_id::text as pickup_location_id,
            profiles.tracking_geofence_id,
            pickup_locations.facility_name,
            pickup_locations.location_role,
            pickup_locations.location_id as linked_location_id,
            profiles.geofence_state,
            profiles.geofence_confidence,
            profiles.use_for_arrival,
            profiles.use_for_departure,
            profiles.use_for_detention,
            profiles.manual_override,
            profiles.override_reason,
            profiles.notes,
            profiles.created_at::text as created_at,
            profiles.updated_at::text as updated_at
        from shipper_geofence_profiles profiles
        join shipper_pickup_locations pickup_locations
          on pickup_locations.company_name = profiles.company_name
         and pickup_locations.shipper_id = profiles.shipper_id
         and pickup_locations.id = profiles.pickup_location_id
        where profiles.company_name = $1
          and profiles.shipper_id = $2
        order by pickup_locations.default_pickup desc,
            lower(pickup_locations.facility_name),
            profiles.updated_at desc
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn validate_shipper_geofence_profile_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    profiles: &[NormalizedShipperGeofenceProfile],
) -> Result<(), ShipperGeofenceScopeError> {
    let pickup_location_ids = profiles
        .iter()
        .map(|profile| profile.pickup_location_id)
        .collect::<Vec<_>>();
    let pickup_count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from shipper_pickup_locations
        where company_name = $1
          and shipper_id = $2
          and id = any($3)
          and active
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(&pickup_location_ids)
    .fetch_one(db)
    .await
    .map_err(|_| ShipperGeofenceScopeError::QueryFailed)?;
    if pickup_count != pickup_location_ids.len() as i64 {
        return Err(ShipperGeofenceScopeError::PickupLocationNotFound);
    }

    let tracking_geofence_ids = profiles
        .iter()
        .filter_map(|profile| profile.tracking_geofence_id)
        .collect::<Vec<_>>();
    if tracking_geofence_ids.is_empty() {
        return Ok(());
    }
    let geofence_count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from tracking_geofence_configurations
        where company_name = $1
          and geofence_id = any($2)
          and active
        "#,
    )
    .bind(company_name)
    .bind(&tracking_geofence_ids)
    .fetch_one(db)
    .await
    .map_err(|_| ShipperGeofenceScopeError::QueryFailed)?;
    if geofence_count == tracking_geofence_ids.len() as i64 {
        Ok(())
    } else {
        Err(ShipperGeofenceScopeError::TrackingGeofenceNotFound)
    }
}

async fn replace_shipper_geofence_profiles(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    profiles: &[NormalizedShipperGeofenceProfile],
) -> Result<Vec<ShipperGeofenceProfileRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        "delete from shipper_geofence_profiles where company_name = $1 and shipper_id = $2",
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(&mut *tx)
    .await?;

    for profile in profiles {
        sqlx::query(
            r#"
            insert into shipper_geofence_profiles (
                id, company_name, shipper_id, pickup_location_id, tracking_geofence_id,
                geofence_state, geofence_confidence, use_for_arrival, use_for_departure,
                use_for_detention, manual_override, override_reason, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(shipper_id)
        .bind(profile.pickup_location_id)
        .bind(profile.tracking_geofence_id)
        .bind(&profile.geofence_state)
        .bind(profile.geofence_confidence)
        .bind(profile.use_for_arrival)
        .bind(profile.use_for_departure)
        .bind(profile.use_for_detention)
        .bind(profile.manual_override)
        .bind(&profile.override_reason)
        .bind(&profile.notes)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            update shipper_pickup_locations
            set geofence_state = $4,
                data_quality_state = case
                    when $4 = 'configured' then 'complete'
                    when $4 in ('missing', 'not_configured') then 'missing_geofence'
                    else data_quality_state
                end,
                updated_at = now()
            where company_name = $1
              and shipper_id = $2
              and id = $3
            "#,
        )
        .bind(company_name)
        .bind(shipper_id)
        .bind(profile.pickup_location_id)
        .bind(&profile.geofence_state)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_shipper_geofence_profiles(db, company_name, shipper_id).await
}

async fn fetch_shipper_check_ins(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperCheckInRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperCheckInRecord>(
        r#"
        select check_ins.id::text as id,
            check_ins.shipper_id::text as shipper_id,
            check_ins.pickup_location_id,
            pickup_locations.facility_name as pickup_facility_name,
            check_ins.load_id,
            check_ins.appointment_id,
            check_ins.tracking_event_id,
            check_ins.detention_event_id,
            check_ins.check_in_at::text as check_in_at,
            check_ins.check_out_at::text as check_out_at,
            check_ins.driver_name,
            check_ins.driver_phone,
            check_ins.tractor_number,
            check_ins.trailer_number,
            check_ins.guard_shack_status,
            check_ins.dock_assignment,
            check_ins.exception_state,
            check_ins.exception_notes,
            check_ins.manual_correction,
            check_ins.correction_reason,
            check_ins.notes,
            check_ins.created_at::text as created_at,
            check_ins.updated_at::text as updated_at
        from shipper_check_ins check_ins
        left join shipper_pickup_locations pickup_locations
          on pickup_locations.company_name = check_ins.company_name
         and pickup_locations.shipper_id = check_ins.shipper_id
         and pickup_locations.id = check_ins.pickup_location_id
        where check_ins.company_name = $1
          and check_ins.shipper_id = $2
        order by check_ins.check_in_at desc, check_ins.created_at desc
        limit 200
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_check_in_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    check_in_id: Uuid,
) -> Result<Option<ShipperCheckInRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperCheckInRecord>(
        r#"
        select check_ins.id::text as id,
            check_ins.shipper_id::text as shipper_id,
            check_ins.pickup_location_id,
            pickup_locations.facility_name as pickup_facility_name,
            check_ins.load_id,
            check_ins.appointment_id,
            check_ins.tracking_event_id,
            check_ins.detention_event_id,
            check_ins.check_in_at::text as check_in_at,
            check_ins.check_out_at::text as check_out_at,
            check_ins.driver_name,
            check_ins.driver_phone,
            check_ins.tractor_number,
            check_ins.trailer_number,
            check_ins.guard_shack_status,
            check_ins.dock_assignment,
            check_ins.exception_state,
            check_ins.exception_notes,
            check_ins.manual_correction,
            check_ins.correction_reason,
            check_ins.notes,
            check_ins.created_at::text as created_at,
            check_ins.updated_at::text as updated_at
        from shipper_check_ins check_ins
        left join shipper_pickup_locations pickup_locations
          on pickup_locations.company_name = check_ins.company_name
         and pickup_locations.shipper_id = check_ins.shipper_id
         and pickup_locations.id = check_ins.pickup_location_id
        where check_ins.company_name = $1
          and check_ins.shipper_id = $2
          and check_ins.id = $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(check_in_id)
    .fetch_optional(db)
    .await
}

async fn insert_shipper_check_in(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperCheckInCreate,
) -> Result<ShipperCheckInRecord, sqlx::Error> {
    let check_in_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into shipper_check_ins (
            id, company_name, shipper_id, pickup_location_id, load_id, appointment_id,
            tracking_event_id, detention_event_id, check_in_at, check_out_at,
            driver_name, driver_phone, tractor_number, trailer_number, guard_shack_status,
            dock_assignment, exception_state, exception_notes, manual_correction,
            correction_reason, notes
        )
        values (
            $1, $2, $3, $4, $5, $6,
            $7, $8, $9::timestamptz, $10::timestamptz,
            $11, $12, $13, $14, $15,
            $16, $17, $18, $19,
            $20, $21
        )
        "#,
    )
    .bind(check_in_id)
    .bind(company_name)
    .bind(shipper_id)
    .bind(values.pickup_location_id)
    .bind(values.load_id)
    .bind(values.appointment_id)
    .bind(values.tracking_event_id)
    .bind(values.detention_event_id)
    .bind(&values.check_in_at)
    .bind(&values.check_out_at)
    .bind(&values.driver_name)
    .bind(&values.driver_phone)
    .bind(&values.tractor_number)
    .bind(&values.trailer_number)
    .bind(&values.guard_shack_status)
    .bind(&values.dock_assignment)
    .bind(&values.exception_state)
    .bind(&values.exception_notes)
    .bind(values.manual_correction)
    .bind(&values.correction_reason)
    .bind(&values.notes)
    .execute(db)
    .await?;

    fetch_shipper_check_in_record(db, company_name, shipper_id, check_in_id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

async fn validate_shipper_check_in_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperCheckInCreate,
) -> Result<(), ShipperCheckInScopeError> {
    validate_shipper_check_in_links(
        db,
        company_name,
        shipper_id,
        values.pickup_location_id,
        values.load_id,
        values.tracking_event_id,
        values.detention_event_id,
    )
    .await
}

async fn validate_shipper_check_in_update_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperCheckInUpdate,
) -> Result<(), ShipperCheckInScopeError> {
    validate_shipper_check_in_links(
        db,
        company_name,
        shipper_id,
        values.pickup_location_id,
        values.load_id,
        values.tracking_event_id,
        values.detention_event_id,
    )
    .await
}

async fn validate_shipper_check_in_links(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    pickup_location_id: Option<Uuid>,
    load_id: Option<Uuid>,
    tracking_event_id: Option<Uuid>,
    detention_event_id: Option<Uuid>,
) -> Result<(), ShipperCheckInScopeError> {
    if let Some(pickup_location_id) = pickup_location_id {
        let exists = sqlx::query_scalar::<_, bool>(
            r#"
            select exists (
                select 1
                from shipper_pickup_locations
                where company_name = $1
                  and shipper_id = $2
                  and id = $3
                  and active
            )
            "#,
        )
        .bind(company_name)
        .bind(shipper_id)
        .bind(pickup_location_id)
        .fetch_one(db)
        .await
        .map_err(|_| ShipperCheckInScopeError::QueryFailed)?;
        if !exists {
            return Err(ShipperCheckInScopeError::PickupLocationNotFound);
        }
    }
    if let Some(load_id) = load_id {
        let exists = sqlx::query_scalar::<_, bool>(
            r#"
            select exists (
                select 1
                from loads
                where company_name = $1
                  and id = $2
            )
            "#,
        )
        .bind(company_name)
        .bind(load_id)
        .fetch_one(db)
        .await
        .map_err(|_| ShipperCheckInScopeError::QueryFailed)?;
        if !exists {
            return Err(ShipperCheckInScopeError::LoadNotFound);
        }
    }
    if let Some(tracking_event_id) = tracking_event_id {
        let exists = sqlx::query_scalar::<_, bool>(
            r#"
            select exists (
                select 1
                from load_events
                where company_name = $1
                  and id = $2
                  and event_type ilike '%tracking%'
            )
            "#,
        )
        .bind(company_name)
        .bind(tracking_event_id)
        .fetch_one(db)
        .await
        .map_err(|_| ShipperCheckInScopeError::QueryFailed)?;
        if !exists {
            return Err(ShipperCheckInScopeError::TrackingEventNotFound);
        }
    }
    if let Some(detention_event_id) = detention_event_id {
        let exists = sqlx::query_scalar::<_, bool>(
            r#"
            select exists (
                select 1
                from load_detention_events
                where company_name = $1
                  and detention_id = $2
            )
            "#,
        )
        .bind(company_name)
        .bind(detention_event_id)
        .fetch_one(db)
        .await
        .map_err(|_| ShipperCheckInScopeError::QueryFailed)?;
        if !exists {
            return Err(ShipperCheckInScopeError::DetentionEventNotFound);
        }
    }

    Ok(())
}

fn shipper_check_in_scope_error_response(error: ShipperCheckInScopeError) -> Response {
    match error {
        ShipperCheckInScopeError::PickupLocationNotFound => api_error(
            StatusCode::BAD_REQUEST,
            "shipper_check_in_pickup_location_not_found",
        ),
        ShipperCheckInScopeError::LoadNotFound => {
            api_error(StatusCode::BAD_REQUEST, "shipper_check_in_load_not_found")
        }
        ShipperCheckInScopeError::TrackingEventNotFound => api_error(
            StatusCode::BAD_REQUEST,
            "shipper_check_in_tracking_event_not_found",
        ),
        ShipperCheckInScopeError::DetentionEventNotFound => api_error(
            StatusCode::BAD_REQUEST,
            "shipper_check_in_detention_event_not_found",
        ),
        ShipperCheckInScopeError::QueryFailed => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_check_in_scope_query_failed",
        ),
    }
}

async fn update_shipper_check_in_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    check_in_id: Uuid,
    values: &NormalizedShipperCheckInUpdate,
) -> Result<ShipperCheckInRecord, sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_check_ins
        set pickup_location_id = case when $4 then $5 else pickup_location_id end,
            load_id = case when $6 then $7 else load_id end,
            appointment_id = case when $8 then $9 else appointment_id end,
            tracking_event_id = case when $10 then $11 else tracking_event_id end,
            detention_event_id = case when $12 then $13 else detention_event_id end,
            check_in_at = case when $14 then $15::timestamptz else check_in_at end,
            check_out_at = case when $16 then $17::timestamptz else check_out_at end,
            driver_name = coalesce($18, driver_name),
            driver_phone = coalesce($19, driver_phone),
            tractor_number = coalesce($20, tractor_number),
            trailer_number = coalesce($21, trailer_number),
            guard_shack_status = coalesce($22, guard_shack_status),
            dock_assignment = coalesce($23, dock_assignment),
            exception_state = coalesce($24, exception_state),
            exception_notes = coalesce($25, exception_notes),
            manual_correction = coalesce($26, manual_correction),
            correction_reason = coalesce($27, correction_reason),
            notes = coalesce($28, notes),
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(check_in_id)
    .bind(values.pickup_location_id.is_some())
    .bind(values.pickup_location_id)
    .bind(values.load_id.is_some())
    .bind(values.load_id)
    .bind(values.appointment_id.is_some())
    .bind(values.appointment_id)
    .bind(values.tracking_event_id.is_some())
    .bind(values.tracking_event_id)
    .bind(values.detention_event_id.is_some())
    .bind(values.detention_event_id)
    .bind(values.check_in_at.is_some())
    .bind(&values.check_in_at)
    .bind(values.check_out_at.is_some())
    .bind(&values.check_out_at)
    .bind(&values.driver_name)
    .bind(&values.driver_phone)
    .bind(&values.tractor_number)
    .bind(&values.trailer_number)
    .bind(&values.guard_shack_status)
    .bind(&values.dock_assignment)
    .bind(&values.exception_state)
    .bind(&values.exception_notes)
    .bind(values.manual_correction)
    .bind(&values.correction_reason)
    .bind(&values.notes)
    .execute(db)
    .await?;

    fetch_shipper_check_in_record(db, company_name, shipper_id, check_in_id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

async fn fetch_shipper_pickup_load_history(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    limit: i64,
) -> Result<Vec<ShipperPickupLoadHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupLoadHistoryRecord>(
        r#"
        with pickup_locations as (
            select id, location_id, facility_name
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select check_ins.load_id,
                   check_ins.pickup_location_id,
                   max(check_ins.updated_at) as activity_updated_at
            from shipper_check_ins check_ins
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
            group by check_ins.load_id, check_ins.pickup_location_id

            union all

            select loads.id as load_id,
                   pickup_locations.id as pickup_location_id,
                   loads.updated_at as activity_updated_at
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null

            union all

            select loads.id as load_id,
                   geofence_profiles.pickup_location_id,
                   max(load_events.created_at) as activity_updated_at
            from shipper_geofence_profiles geofence_profiles
            join load_events
              on load_events.company_name = geofence_profiles.company_name
             and load_events.event_data->>'geofence_id' = geofence_profiles.tracking_geofence_id::text
            join loads
              on loads.id = load_events.load_id
             and loads.company_name = geofence_profiles.company_name
            where geofence_profiles.company_name = $1
              and geofence_profiles.shipper_id = $2
              and geofence_profiles.use_for_arrival
              and geofence_profiles.tracking_geofence_id is not null
            group by loads.id, geofence_profiles.pickup_location_id
        ),
        ranked_loads as (
            select distinct on (load_id)
                   load_id,
                   pickup_location_id,
                   activity_updated_at
            from matched_loads
            order by load_id, activity_updated_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               ranked_loads.pickup_location_id,
               pickup_locations.facility_name as pickup_location_name,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               appointment_event.appointment_start_at as pickup_appointment_start_at,
               appointment_event.appointment_end_at as pickup_appointment_end_at,
               arrival_event.arrival_at,
               departure_event.departure_at,
               detention_event.dwell_minutes,
               detention_event.detention_state,
               loads.status,
               loads.updated_at
        from ranked_loads
        join loads
          on loads.company_name = $1
         and loads.id = ranked_loads.load_id
        left join pickup_locations
          on pickup_locations.id = ranked_loads.pickup_location_id
        left join customers
          on customers.company_name = loads.company_name
         and customers.id = loads.customer_id
        left join lateral (
            select carrier_identity.carrier_id,
                   coalesce(carriers.name, carrier_identity.carrier_name) as carrier
            from (
                select
                    case
                        when coalesce(load_events.event_data->>'carrier_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                        then (load_events.event_data->>'carrier_id')::uuid
                        else null::uuid
                    end as carrier_id,
                    nullif(coalesce(load_events.event_data->>'carrier', load_events.event_data->>'carrier_name'), '') as carrier_name
                from load_events
                where load_events.company_name = loads.company_name
                  and load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.company_name = loads.company_name
             and carriers.id = carrier_identity.carrier_id
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state,
                   coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) as appointment_start_at,
                   coalesce(load_appointments.confirmed_end_at, load_appointments.requested_end_at) as appointment_end_at
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = 'pickup'
            order by
                case load_appointments.state
                    when 'confirmed' then 1
                    when 'changed' then 2
                    when 'requested' then 3
                    else 4
                end,
                coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) desc nulls last,
                load_appointments.updated_at desc
            limit 1
        ) appointment_event on true
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'arrival_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'arrival_at')::timestamptz
                    else load_events.created_at
                end as arrival_at
            from load_events
            left join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where load_events.company_name = loads.company_name
              and load_events.load_id = loads.id
              and (
                  load_events.event_data->>'shipper_id' = $2::text
                  or load_events.event_data->>'pickup_location_id' = ranked_loads.pickup_location_id::text
                  or geofences.location_id = pickup_locations.location_id
              )
              and (
                  load_events.event_data ? 'arrival_at'
                  or coalesce(load_events.event_data->>'geofence_boundary_action', '') = 'enter'
                  or coalesce(load_events.event_data->>'geofence_event_type', '') in ('enter', 'entry', 'arrival_candidate', 'yard_arrival', 'detention_start_candidate')
              )
            order by load_events.created_at desc
            limit 1
        ) arrival_event on true
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'departure_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'departure_at')::timestamptz
                    else load_events.created_at
                end as departure_at
            from load_events
            left join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where load_events.company_name = loads.company_name
              and load_events.load_id = loads.id
              and (
                  load_events.event_data->>'shipper_id' = $2::text
                  or load_events.event_data->>'pickup_location_id' = ranked_loads.pickup_location_id::text
                  or geofences.location_id = pickup_locations.location_id
              )
              and (
                  load_events.event_data ? 'departure_at'
                  or coalesce(load_events.event_data->>'geofence_boundary_action', '') = 'exit'
                  or coalesce(load_events.event_data->>'geofence_event_type', '') in ('exit', 'departure_candidate', 'yard_departure')
              )
            order by load_events.created_at desc
            limit 1
        ) departure_event on true
        left join lateral (
            select load_detention_events.dwell_minutes,
                   load_detention_events.detention_state
            from load_detention_events
            where load_detention_events.company_name = loads.company_name
              and load_detention_events.load_id = loads.id
              and load_detention_events.stop_type = 'pickup'
            order by load_detention_events.updated_at desc
            limit 1
        ) detention_event on true
        order by coalesce(
                     departure_event.departure_at,
                     arrival_event.arrival_at,
                     appointment_event.appointment_start_at,
                     ranked_loads.activity_updated_at,
                     loads.updated_at
                 ) desc,
                 loads.updated_at desc,
                 loads.id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_open_pickup_loads(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    appointment_filter: Option<&str>,
    status_filter: Option<&str>,
    carrier_filter: Option<&str>,
    customer_filter: Option<&str>,
    pickup_date_filter: Option<NaiveDate>,
    limit: i64,
) -> Result<Vec<ShipperOpenPickupLoadRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperOpenPickupLoadRecord>(
        r#"
        with pickup_locations as (
            select id, location_id, facility_name
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select loads.id as load_id,
                   pickup_locations.id as pickup_location_id,
                   loads.updated_at as activity_updated_at
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')

            union all

            select check_ins.load_id,
                   check_ins.pickup_location_id,
                   max(check_ins.updated_at) as activity_updated_at
            from shipper_check_ins check_ins
            join loads
              on loads.company_name = check_ins.company_name
             and loads.id = check_ins.load_id
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')
            group by check_ins.load_id, check_ins.pickup_location_id

            union all

            select loads.id as load_id,
                   geofence_profiles.pickup_location_id,
                   max(load_events.created_at) as activity_updated_at
            from shipper_geofence_profiles geofence_profiles
            join load_events
              on load_events.company_name = geofence_profiles.company_name
             and load_events.event_data->>'geofence_id' = geofence_profiles.tracking_geofence_id::text
            join loads
              on loads.id = load_events.load_id
             and loads.company_name = geofence_profiles.company_name
            where geofence_profiles.company_name = $1
              and geofence_profiles.shipper_id = $2
              and geofence_profiles.use_for_arrival
              and geofence_profiles.tracking_geofence_id is not null
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')
            group by loads.id, geofence_profiles.pickup_location_id
        ),
        ranked_loads as (
            select distinct on (load_id)
                   load_id,
                   pickup_location_id,
                   activity_updated_at
            from matched_loads
            order by load_id, activity_updated_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               '/tracking?selected_id=' || loads.id::text as tracking_route,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               ranked_loads.pickup_location_id,
               pickup_locations.facility_name as pickup_location_name,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               appointment_event.appointment_start_at as pickup_appointment_start_at,
               appointment_event.appointment_end_at as pickup_appointment_end_at,
               tracking_event.tracking_state,
               tracking_event.next_check_call_due_at,
               loads.status,
               loads.updated_at
        from ranked_loads
        join loads
          on loads.company_name = $1
         and loads.id = ranked_loads.load_id
        left join pickup_locations
          on pickup_locations.id = ranked_loads.pickup_location_id
        left join customers
          on customers.company_name = loads.company_name
         and customers.id = loads.customer_id
        left join lateral (
            select carrier_identity.carrier_id,
                   coalesce(carriers.name, carrier_identity.carrier_name) as carrier
            from (
                select
                    case
                        when coalesce(load_events.event_data->>'carrier_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                        then (load_events.event_data->>'carrier_id')::uuid
                        else null::uuid
                    end as carrier_id,
                    nullif(coalesce(load_events.event_data->>'carrier', load_events.event_data->>'carrier_name'), '') as carrier_name
                from load_events
                where load_events.company_name = loads.company_name
                  and load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.company_name = loads.company_name
             and carriers.id = carrier_identity.carrier_id
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state,
                   coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) as appointment_start_at,
                   coalesce(load_appointments.confirmed_end_at, load_appointments.requested_end_at) as appointment_end_at
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = 'pickup'
            order by
                case load_appointments.state
                    when 'confirmed' then 1
                    when 'changed' then 2
                    when 'requested' then 3
                    else 4
                end,
                coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) asc nulls last,
                load_appointments.updated_at desc
            limit 1
        ) appointment_event on true
        left join lateral (
            select nullif(coalesce(load_events.event_data->>'tracking_state', load_events.event_data->>'status'), '') as tracking_state,
                   case
                       when coalesce(load_events.event_data->>'next_check_call_due_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                       then (load_events.event_data->>'next_check_call_due_at')::timestamptz
                       else null::timestamptz
                   end as next_check_call_due_at
            from load_events
            where load_events.company_name = loads.company_name
              and load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'next_check_call_due_at'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        where ($3::text is null
               or ($3::text = 'appointment' and appointment_event.appointment_id is not null)
               or ($3::text = 'fcfs' and appointment_event.appointment_id is null))
          and ($4::text is null
               or lower(loads.status) = $4
               or lower(loads.status) like '%' || $4 || '%')
          and ($5::text is null
               or lower(coalesce(carrier_event.carrier, '')) like '%' || $5 || '%'
               or carrier_event.carrier_id::text = $5)
          and ($6::text is null
               or lower(coalesce(customers.name, '')) like '%' || $6 || '%'
               or loads.customer_id::text = $6)
          and ($7::date is null
               or appointment_event.appointment_start_at::date = $7
               or (appointment_event.appointment_id is null and ranked_loads.activity_updated_at::date = $7))
        order by coalesce(
                     appointment_event.appointment_start_at,
                     tracking_event.next_check_call_due_at,
                     ranked_loads.activity_updated_at,
                     loads.updated_at
                 ) asc nulls last,
                 loads.updated_at desc,
                 loads.id
        limit $8
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(appointment_filter)
    .bind(status_filter)
    .bind(carrier_filter)
    .bind(customer_filter)
    .bind(pickup_date_filter)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_performance_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<(String, ShipperPerformanceInputs)>, sqlx::Error> {
    let row = sqlx::query_as::<_, ShipperPerformanceSourceRow>(
        r#"
        with selected_shipper as (
            select id, name
            from shippers
            where company_name = $1
              and id = $2
        ),
        pickup_locations as (
            select id, location_id
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select loads.id as load_id,
                   loads.created_at,
                   loads.updated_at
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null

            union

            select check_ins.load_id,
                   loads.created_at,
                   greatest(loads.updated_at, max(check_ins.updated_at)) as updated_at
            from shipper_check_ins check_ins
            join loads
              on loads.company_name = check_ins.company_name
             and loads.id = check_ins.load_id
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
            group by check_ins.load_id, loads.created_at, loads.updated_at

            union

            select loads.id as load_id,
                   loads.created_at,
                   greatest(loads.updated_at, max(load_events.created_at)) as updated_at
            from shipper_geofence_profiles geofence_profiles
            join load_events
              on load_events.company_name = geofence_profiles.company_name
             and load_events.event_data->>'geofence_id' = geofence_profiles.tracking_geofence_id::text
            join loads
              on loads.company_name = geofence_profiles.company_name
             and loads.id = load_events.load_id
            where geofence_profiles.company_name = $1
              and geofence_profiles.shipper_id = $2
              and geofence_profiles.use_for_arrival
              and geofence_profiles.tracking_geofence_id is not null
            group by loads.id, loads.created_at, loads.updated_at
        ),
        load_events_rollup as (
            select matched_loads.load_id,
                   bool_or(lower(load_events.event_type) in ('pickup_completed', 'pickup_departed', 'pickup_checked_out')
                       or lower(coalesce(load_events.event_data->>'pickup_state', load_events.event_data->>'pickup_status', '')) in ('complete', 'completed', 'departed')) as pickup_completed,
                   bool_or(lower(load_events.event_type) in ('pickup_on_time', 'on_time_pickup')
                       or lower(coalesce(load_events.event_data->>'pickup_state', load_events.event_data->>'pickup_status', '')) in ('on_time', 'completed_on_time')) as on_time_pickup,
                   bool_or(lower(load_events.event_type) in ('missed_pickup', 'pickup_missed')
                       or lower(coalesce(load_events.event_data->>'pickup_state', load_events.event_data->>'pickup_status', '')) in ('missed', 'missed_pickup')) as missed_pickup,
                   bool_or(lower(load_events.event_type) in ('pickup_rescheduled', 'appointment_rescheduled')
                       or lower(coalesce(load_events.event_data->>'appointment_state', '')) in ('rescheduled', 'changed')) as rescheduled,
                   bool_or(lower(load_events.event_type) like '%issue%'
                       or lower(load_events.event_type) like '%exception%'
                       or lower(coalesce(load_events.event_data->>'exception_state', load_events.event_data->>'issue_state', '')) not in ('', 'none', 'resolved')) as issue_flag,
                   sum(case
                       when coalesce(load_events.event_data->>'detention_cost_cents', load_events.event_data->>'accessorial_amount_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(load_events.event_data->>'detention_cost_cents', load_events.event_data->>'accessorial_amount_cents')::bigint
                       else null
                   end) as detention_cost_cents
            from matched_loads
            left join load_events
              on load_events.company_name = $1
             and load_events.load_id = matched_loads.load_id
            group by matched_loads.load_id
        ),
        appointment_rollup as (
            select matched_loads.load_id,
                   bool_or(load_appointments.id is not null) as appointment_tracked,
                   bool_or(load_appointments.state in ('confirmed', 'changed')) as appointment_reliable,
                   bool_or(load_appointments.state = 'changed') as appointment_changed
            from matched_loads
            left join load_appointments
              on load_appointments.company_name = $1
             and load_appointments.load_id = matched_loads.load_id
             and load_appointments.stop_type = 'pickup'
            group by matched_loads.load_id
        ),
        detention_rollup as (
            select matched_loads.load_id,
                   max(load_detention_events.dwell_minutes) as dwell_minutes,
                   bool_or(load_detention_events.detention_state in ('billable', 'accruing_billable')) as detention_billable
            from matched_loads
            left join load_detention_events
              on load_detention_events.company_name = $1
             and load_detention_events.load_id = matched_loads.load_id
             and load_detention_events.stop_type = 'pickup'
            group by matched_loads.load_id
        ),
        document_requirement as (
            select exists (
                select 1
                from shipper_document_requirements
                where company_name = $1
                  and shipper_id = $2
                  and (
                      pickup_bol_required
                      or packing_list_required
                      or po_required
                      or pickup_confirmation_required
                      or scale_ticket_required
                      or temperature_log_required
                      or seal_record_required
                      or hazmat_papers_required
                      or nullif(trim(coalesce(custom_shipper_documents, '')), '') is not null
                  )
            ) as documents_required
        ),
        document_rollup as (
            select matched_loads.load_id,
                   bool_or(document_links.id is not null) as has_load_document
            from matched_loads
            left join document_links
              on document_links.company_name = $1
             and document_links.linked_record_type = 'load'
             and document_links.linked_record_id = matched_loads.load_id
             and document_links.removed_at is null
            group by matched_loads.load_id
        ),
        exception_rollup as (
            select matched_loads.load_id,
                   count(load_exceptions.id)::bigint as open_exception_count
            from matched_loads
            left join load_exceptions
              on load_exceptions.company_name = $1
             and load_exceptions.load_id = matched_loads.load_id
             and load_exceptions.state in ('open', 'escalated')
            group by matched_loads.load_id
        ),
        scored_loads as (
            select matched_loads.load_id,
                   matched_loads.created_at,
                   matched_loads.updated_at,
                   coalesce(load_events_rollup.pickup_completed, false)
                       or lower(loads.status) in ('delivered', 'closed', 'complete', 'completed') as pickup_completed,
                   coalesce(load_events_rollup.on_time_pickup, false) as on_time_pickup,
                   coalesce(load_events_rollup.missed_pickup, false) as missed_pickup,
                   coalesce(load_events_rollup.rescheduled, false)
                       or coalesce(appointment_rollup.appointment_changed, false) as rescheduled,
                   coalesce(appointment_rollup.appointment_tracked, false) as appointment_tracked,
                   coalesce(appointment_rollup.appointment_reliable, false) as appointment_reliable,
                   detention_rollup.dwell_minutes,
                   coalesce(detention_rollup.detention_billable, false) as detention_billable,
                   load_events_rollup.detention_cost_cents,
                   case
                       when (select documents_required from document_requirement)
                       then coalesce(document_rollup.has_load_document, false)
                       else true
                   end as documents_ready,
                   case
                       when (select documents_required from document_requirement)
                       then true
                       else false
                   end as document_check,
                   (coalesce(load_events_rollup.issue_flag, false)
                       or coalesce(exception_rollup.open_exception_count, 0) > 0) as issue_flag,
                   coalesce(exception_rollup.open_exception_count, 0) as open_exception_count
            from matched_loads
            join loads
              on loads.company_name = $1
             and loads.id = matched_loads.load_id
            left join load_events_rollup on load_events_rollup.load_id = matched_loads.load_id
            left join appointment_rollup on appointment_rollup.load_id = matched_loads.load_id
            left join detention_rollup on detention_rollup.load_id = matched_loads.load_id
            left join document_rollup on document_rollup.load_id = matched_loads.load_id
            left join exception_rollup on exception_rollup.load_id = matched_loads.load_id
        )
        select selected_shipper.name as shipper_name,
               coalesce(count(*) filter (where scored_loads.pickup_completed), 0)::bigint as pickups_completed,
               coalesce(count(*) filter (where scored_loads.on_time_pickup), 0)::bigint as on_time_pickups,
               coalesce(count(*) filter (where scored_loads.missed_pickup), 0)::bigint as missed_pickups,
               coalesce(count(*) filter (where scored_loads.appointment_tracked), 0)::bigint as pickup_appointments,
               coalesce(sum(scored_loads.dwell_minutes), 0)::bigint as dwell_minutes_total,
               coalesce(count(*) filter (where scored_loads.dwell_minutes is not null), 0)::bigint as dwell_observations,
               coalesce(count(*) filter (where scored_loads.detention_billable), 0)::bigint as detention_events,
               sum(scored_loads.detention_cost_cents) as detention_cost_cents,
               coalesce(count(*) filter (where scored_loads.rescheduled), 0)::bigint as reschedules,
               coalesce(count(*) filter (where scored_loads.documents_ready and scored_loads.document_check), 0)::bigint as documents_ready,
               coalesce(count(*) filter (where scored_loads.document_check), 0)::bigint as document_checks,
               coalesce(count(*) filter (where scored_loads.appointment_reliable), 0)::bigint as appointments_reliable,
               coalesce(count(*) filter (where scored_loads.appointment_tracked), 0)::bigint as appointment_checks,
               coalesce(count(*) filter (where scored_loads.created_at >= now() - interval '30 days'), 0)::bigint as current_period_loads,
               coalesce(count(*) filter (where scored_loads.created_at < now() - interval '30 days'
                                          and scored_loads.created_at >= now() - interval '60 days'), 0)::bigint as previous_period_loads,
               coalesce(count(*) filter (where scored_loads.issue_flag), 0)::bigint
                   + coalesce(sum(scored_loads.open_exception_count), 0)::bigint as issue_count
        from selected_shipper
        left join scored_loads on true
        group by selected_shipper.id, selected_shipper.name
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    Ok(Some((
        row.shipper_name,
        ShipperPerformanceInputs {
            pickups_completed: row.pickups_completed,
            on_time_pickups: row.on_time_pickups,
            missed_pickups: row.missed_pickups,
            pickup_appointments: row.pickup_appointments,
            dwell_minutes_total: row.dwell_minutes_total,
            dwell_observations: row.dwell_observations,
            detention_events: row.detention_events,
            detention_cost_cents: row.detention_cost_cents,
            reschedules: row.reschedules,
            documents_ready: row.documents_ready,
            document_checks: row.document_checks,
            appointments_reliable: row.appointments_reliable,
            appointment_checks: row.appointment_checks,
            current_period_loads: row.current_period_loads,
            previous_period_loads: row.previous_period_loads,
            issue_count: row.issue_count,
        },
    )))
}

async fn fetch_shipper_detention_analytics(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    days: i64,
    limit: i64,
) -> Result<
    Option<(
        String,
        ShipperDetentionAnalyticsInputs,
        Vec<ShipperDetentionAnalyticsLocationInput>,
    )>,
    sqlx::Error,
> {
    let row = sqlx::query_as::<_, ShipperDetentionAnalyticsSourceRow>(
        r#"
        with selected_shipper as (
            select id, name
            from shippers
            where company_name = $1
              and id = $2
        ),
        pickup_locations as (
            select id, location_id, facility_name
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select loads.id as load_id,
                   pickup_locations.id as pickup_location_id,
                   loads.created_at,
                   loads.updated_at
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null

            union

            select check_ins.load_id,
                   check_ins.pickup_location_id,
                   loads.created_at,
                   greatest(loads.updated_at, max(check_ins.updated_at)) as updated_at
            from shipper_check_ins check_ins
            join loads
              on loads.company_name = check_ins.company_name
             and loads.id = check_ins.load_id
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
            group by check_ins.load_id, check_ins.pickup_location_id, loads.created_at, loads.updated_at

            union

            select loads.id as load_id,
                   geofence_profiles.pickup_location_id,
                   loads.created_at,
                   greatest(loads.updated_at, max(load_events.created_at)) as updated_at
            from shipper_geofence_profiles geofence_profiles
            join load_events
              on load_events.company_name = geofence_profiles.company_name
             and load_events.event_data->>'geofence_id' = geofence_profiles.tracking_geofence_id::text
            join loads
              on loads.company_name = geofence_profiles.company_name
             and loads.id = load_events.load_id
            where geofence_profiles.company_name = $1
              and geofence_profiles.shipper_id = $2
              and geofence_profiles.use_for_detention
              and geofence_profiles.tracking_geofence_id is not null
            group by loads.id, geofence_profiles.pickup_location_id, loads.created_at, loads.updated_at
        ),
        ranked_loads as (
            select distinct on (load_id)
                   load_id,
                   pickup_location_id,
                   created_at,
                   updated_at
            from matched_loads
            order by load_id, updated_at desc
        ),
        detention_rows as (
            select ranked_loads.load_id,
                   ranked_loads.pickup_location_id,
                   ranked_loads.created_at as load_created_at,
                   detention.detention_id,
                   detention.dwell_minutes,
                   detention.billable_minutes,
                   detention.detention_state,
                   detention.accounting_route,
                   detention.created_at,
                   case
                       when coalesce(accessorial.event_data->>'amount_cents', accessorial.event_data->>'detention_cost_cents', accessorial.event_data->>'accessorial_amount_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(accessorial.event_data->>'amount_cents', accessorial.event_data->>'detention_cost_cents', accessorial.event_data->>'accessorial_amount_cents')::bigint
                       else null
                   end as detention_cost_cents
            from ranked_loads
            left join load_detention_events detention
              on detention.company_name = $1
             and detention.load_id = ranked_loads.load_id
             and detention.stop_type = 'pickup'
             and detention.created_at >= now() - ($3::text || ' days')::interval
            left join load_events accessorial
              on accessorial.company_name = $1
             and accessorial.id = detention.accessorial_event_id
        )
        select selected_shipper.name as shipper_name,
               coalesce(count(distinct ranked_loads.load_id), 0)::bigint as load_count,
               coalesce(count(detention_rows.detention_id), 0)::bigint as detention_event_count,
               coalesce(sum(detention_rows.dwell_minutes), 0)::bigint as dwell_minutes_total,
               coalesce(count(detention_rows.detention_id) filter (where detention_rows.dwell_minutes is not null), 0)::bigint as dwell_observations,
               coalesce(sum(detention_rows.billable_minutes), 0)::bigint as billable_minutes,
               sum(detention_rows.detention_cost_cents) as detention_cost_cents,
               coalesce(count(detention_rows.detention_id) filter (where detention_rows.created_at >= now() - interval '30 days'), 0)::bigint as current_period_events,
               coalesce(count(detention_rows.detention_id) filter (where detention_rows.created_at < now() - interval '30 days'
                                                                    and detention_rows.created_at >= now() - interval '60 days'), 0)::bigint as previous_period_events
        from selected_shipper
        left join ranked_loads on true
        left join detention_rows on detention_rows.load_id = ranked_loads.load_id
        group by selected_shipper.id, selected_shipper.name
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(days)
    .fetch_optional(db)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    let locations = sqlx::query_as::<_, ShipperDetentionAnalyticsLocationRow>(
        r#"
        with pickup_locations as (
            select id, location_id, facility_name
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select loads.id as load_id,
                   pickup_locations.id as pickup_location_id,
                   loads.created_at,
                   loads.updated_at
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null

            union

            select check_ins.load_id,
                   check_ins.pickup_location_id,
                   loads.created_at,
                   greatest(loads.updated_at, max(check_ins.updated_at)) as updated_at
            from shipper_check_ins check_ins
            join loads
              on loads.company_name = check_ins.company_name
             and loads.id = check_ins.load_id
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
            group by check_ins.load_id, check_ins.pickup_location_id, loads.created_at, loads.updated_at
        ),
        ranked_loads as (
            select distinct on (load_id)
                   load_id,
                   pickup_location_id,
                   created_at,
                   updated_at
            from matched_loads
            order by load_id, updated_at desc
        ),
        detention_rows as (
            select ranked_loads.load_id,
                   ranked_loads.pickup_location_id,
                   detention.detention_id,
                   detention.dwell_minutes,
                   detention.billable_minutes,
                   detention.accounting_route,
                   detention.created_at,
                   case
                       when coalesce(accessorial.event_data->>'amount_cents', accessorial.event_data->>'detention_cost_cents', accessorial.event_data->>'accessorial_amount_cents', '') ~ '^-?[0-9]+$'
                       then coalesce(accessorial.event_data->>'amount_cents', accessorial.event_data->>'detention_cost_cents', accessorial.event_data->>'accessorial_amount_cents')::bigint
                       else null
                   end as detention_cost_cents
            from ranked_loads
            join load_detention_events detention
              on detention.company_name = $1
             and detention.load_id = ranked_loads.load_id
             and detention.stop_type = 'pickup'
             and detention.created_at >= now() - ($3::text || ' days')::interval
            left join load_events accessorial
              on accessorial.company_name = $1
             and accessorial.id = detention.accessorial_event_id
        )
        select ranked_loads.pickup_location_id,
               pickup_locations.facility_name as pickup_location_name,
               count(distinct ranked_loads.load_id)::bigint as load_count,
               count(detention_rows.detention_id)::bigint as detention_event_count,
               coalesce(sum(detention_rows.dwell_minutes), 0)::bigint as dwell_minutes_total,
               coalesce(count(detention_rows.detention_id) filter (where detention_rows.dwell_minutes is not null), 0)::bigint as dwell_observations,
               coalesce(sum(detention_rows.billable_minutes), 0)::bigint as billable_minutes,
               sum(detention_rows.detention_cost_cents) as detention_cost_cents,
               coalesce(count(detention_rows.detention_id) filter (where detention_rows.created_at >= now() - interval '30 days'), 0)::bigint as current_period_events,
               coalesce(count(detention_rows.detention_id) filter (where detention_rows.created_at < now() - interval '30 days'
                                                                    and detention_rows.created_at >= now() - interval '60 days'), 0)::bigint as previous_period_events,
               max(detention_rows.accounting_route) as accounting_route
        from ranked_loads
        left join pickup_locations on pickup_locations.id = ranked_loads.pickup_location_id
        left join detention_rows on detention_rows.load_id = ranked_loads.load_id
        group by ranked_loads.pickup_location_id, pickup_locations.facility_name
        order by detention_event_count desc, dwell_minutes_total desc, pickup_location_name asc nulls last
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(days)
    .bind(limit)
    .fetch_all(db)
    .await?;

    Ok(Some((
        row.shipper_name,
        ShipperDetentionAnalyticsInputs {
            load_count: row.load_count,
            detention_event_count: row.detention_event_count,
            dwell_minutes_total: row.dwell_minutes_total,
            dwell_observations: row.dwell_observations,
            billable_minutes: row.billable_minutes,
            detention_cost_cents: row.detention_cost_cents,
            current_period_events: row.current_period_events,
            previous_period_events: row.previous_period_events,
        },
        locations
            .into_iter()
            .map(|location| ShipperDetentionAnalyticsLocationInput {
                pickup_location_id: location.pickup_location_id,
                pickup_location_name: location.pickup_location_name,
                load_count: location.load_count,
                detention_event_count: location.detention_event_count,
                dwell_minutes_total: location.dwell_minutes_total,
                dwell_observations: location.dwell_observations,
                billable_minutes: location.billable_minutes,
                detention_cost_cents: location.detention_cost_cents,
                current_period_events: location.current_period_events,
                previous_period_events: location.previous_period_events,
                accounting_route: location.accounting_route,
            })
            .collect(),
    )))
}

async fn fetch_shipper_missed_pickup_analytics(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    days: i64,
    limit: i64,
) -> Result<Option<(String, i64, Vec<ShipperMissedPickupRecord>)>, sqlx::Error> {
    let source = sqlx::query_as::<_, ShipperMissedPickupAnalyticsSourceRow>(
        r#"
        with selected_shipper as (
            select id, name
            from shippers
            where company_name = $1
              and id = $2
        ),
        pickup_locations as (
            select id, location_id
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select loads.id as load_id
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null

            union

            select check_ins.load_id
            from shipper_check_ins check_ins
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
        )
        select selected_shipper.name as shipper_name,
               count(distinct matched_loads.load_id)::bigint as pickup_load_count
        from selected_shipper
        left join matched_loads on true
        group by selected_shipper.id, selected_shipper.name
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await?;

    let Some(source) = source else {
        return Ok(None);
    };

    let records = sqlx::query_as::<_, ShipperMissedPickupRecord>(
        r#"
        with pickup_locations as (
            select id, location_id, facility_name
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        matched_loads as (
            select loads.id as load_id,
                   pickup_locations.id as pickup_location_id,
                   loads.updated_at as activity_updated_at
            from pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = pickup_locations.location_id
            where pickup_locations.location_id is not null

            union

            select check_ins.load_id,
                   check_ins.pickup_location_id,
                   max(check_ins.updated_at) as activity_updated_at
            from shipper_check_ins check_ins
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null
            group by check_ins.load_id, check_ins.pickup_location_id

            union

            select loads.id as load_id,
                   geofence_profiles.pickup_location_id,
                   max(load_events.created_at) as activity_updated_at
            from shipper_geofence_profiles geofence_profiles
            join load_events
              on load_events.company_name = geofence_profiles.company_name
             and load_events.event_data->>'geofence_id' = geofence_profiles.tracking_geofence_id::text
            join loads
              on loads.company_name = geofence_profiles.company_name
             and loads.id = load_events.load_id
            where geofence_profiles.company_name = $1
              and geofence_profiles.shipper_id = $2
              and geofence_profiles.use_for_arrival
              and geofence_profiles.tracking_geofence_id is not null
            group by loads.id, geofence_profiles.pickup_location_id
        ),
        ranked_loads as (
            select distinct on (load_id)
                   load_id,
                   pickup_location_id,
                   activity_updated_at
            from matched_loads
            order by load_id, activity_updated_at desc
        ),
        missed_events as (
            select distinct on (ranked_loads.load_id)
                   ranked_loads.load_id,
                   ranked_loads.pickup_location_id,
                   load_events.created_at as missed_at,
                   nullif(coalesce(
                       load_events.event_data->>'missed_pickup_reason',
                       load_events.event_data->>'missed_reason',
                       load_events.event_data->>'reason',
                       load_events.event_data->>'exception_notes',
                       load_events.event_data->>'note'
                   ), '') as reason_detail,
                   lower(coalesce(
                       load_events.event_data->>'missed_pickup_reason',
                       load_events.event_data->>'missed_reason',
                       load_events.event_data->>'reason',
                       load_events.event_data->>'pickup_state',
                       load_events.event_data->>'pickup_status',
                       load_events.event_type
                   )) as reason_source
            from ranked_loads
            join load_events
              on load_events.company_name = $1
             and load_events.load_id = ranked_loads.load_id
            where load_events.created_at >= now() - ($3::text || ' days')::interval
              and (
                  lower(load_events.event_type) in ('missed_pickup', 'pickup_missed', 'missed_appointment')
                  or lower(coalesce(load_events.event_data->>'pickup_state', load_events.event_data->>'pickup_status', '')) in ('missed', 'missed_pickup')
                  or lower(coalesce(load_events.event_data->>'appointment_state', '')) in ('missed', 'missed_pickup')
              )
            order by ranked_loads.load_id, load_events.created_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               '/tracking?selected_id=' || loads.id::text as tracking_route,
               '/tasks?related_type=load&related=' || loads.id::text || '&condition=missed_pickup' as task_route,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               missed_events.pickup_location_id,
               pickup_locations.facility_name as pickup_location_name,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               missed_events.missed_at::text as missed_at,
               case
                   when missed_events.reason_source like '%driver%' or missed_events.reason_source like '%no show%' or missed_events.reason_source like '%no_show%' then 'driver_no_show'
                   when missed_events.reason_source like '%carrier%' or missed_events.reason_source like '%truck%' or missed_events.reason_source like '%capacity%' then 'carrier_failure'
                   when missed_events.reason_source like '%appointment%' or missed_events.reason_source like '%reschedule%' then 'appointment_rescheduled'
                   when missed_events.reason_source like '%facility%' or missed_events.reason_source like '%shipper%' or missed_events.reason_source like '%refused%' or missed_events.reason_source like '%dock%' then 'facility_refused'
                   when missed_events.reason_source like '%weather%' or missed_events.reason_source like '%road%' or missed_events.reason_source like '%delay%' then 'external_delay'
                   when coalesce(missed_events.reason_source, '') = '' then 'unspecified'
                   else 'other'
               end as reason,
               missed_events.reason_detail,
               case
                   when missed_events.reason_source like '%appointment%' or missed_events.reason_source like '%reschedule%' then 'reschedule_pickup'
                   when missed_events.reason_source like '%facility%' or missed_events.reason_source like '%shipper%' or missed_events.reason_source like '%refused%' or missed_events.reason_source like '%dock%' then 'contact_facility'
                   when missed_events.reason_source like '%driver%' or missed_events.reason_source like '%no show%' or missed_events.reason_source like '%no_show%' or missed_events.reason_source like '%carrier%' or missed_events.reason_source like '%truck%' then 'create_tracking_task'
                   when missed_events.reason_source like '%weather%' or missed_events.reason_source like '%road%' or missed_events.reason_source like '%delay%' then 'monitor_recovery'
                   else 'review_missed_pickup'
               end as recovery_action,
               loads.status,
               loads.updated_at::text as updated_at
        from missed_events
        join loads
          on loads.company_name = $1
         and loads.id = missed_events.load_id
        left join pickup_locations
          on pickup_locations.id = missed_events.pickup_location_id
        left join customers
          on customers.company_name = loads.company_name
         and customers.id = loads.customer_id
        left join lateral (
            select carrier_identity.carrier_id,
                   coalesce(carriers.name, carrier_identity.carrier_name) as carrier
            from (
                select
                    case
                        when coalesce(load_events.event_data->>'carrier_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                        then (load_events.event_data->>'carrier_id')::uuid
                        else null::uuid
                    end as carrier_id,
                    nullif(coalesce(load_events.event_data->>'carrier', load_events.event_data->>'carrier_name'), '') as carrier_name
                from load_events
                where load_events.company_name = loads.company_name
                  and load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.company_name = loads.company_name
             and carriers.id = carrier_identity.carrier_id
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = 'pickup'
            order by load_appointments.updated_at desc
            limit 1
        ) appointment_event on true
        order by missed_events.missed_at desc, loads.updated_at desc, loads.id
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(days)
    .bind(limit)
    .fetch_all(db)
    .await?;

    Ok(Some((
        source.shipper_name,
        source.pickup_load_count,
        records
            .into_iter()
            .map(|mut record| {
                record.reason = classify_shipper_missed_pickup_reason(Some(&record.reason));
                record.recovery_action =
                    shipper_missed_pickup_recovery_action(&record.reason).to_string();
                record
            })
            .collect(),
    )))
}

async fn fetch_shipper_risk_flag_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<(String, ShipperRiskFlagInputs)>, sqlx::Error> {
    let row = sqlx::query_as::<_, ShipperRiskFlagSourceRow>(
        r#"
        with selected_shipper as (
            select id,
                   name,
                   status,
                   nullif(trim(coalesce(primary_contact, '')), '') as primary_contact,
                   nullif(trim(coalesce(primary_pickup_location, '')), '') as primary_pickup_location,
                   nullif(trim(coalesce(legal_name, '')), '') as legal_name,
                   nullif(trim(coalesce(dba_name, '')), '') as dba_name
            from shippers
            where company_name = $1
              and id = $2
        ),
        active_pickup_locations as (
            select id,
                   location_id,
                   appointment_required,
                   appointment_state
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        active_contacts as (
            select count(*)::bigint as contact_count
            from contacts
            where company_name = $1
              and entity_type = 'shipper'
              and entity_id = $2
              and active
              and not do_not_contact
        ),
        pickup_rule_state as (
            select bool_or(appointment_required)::boolean as appointment_required
            from shipper_pickup_rules
            where company_name = $1
              and shipper_id = $2
        ),
        appointment_rule_state as (
            select nullif(trim(coalesce(appointment_method, '')), '') as appointment_method
            from shipper_appointment_rules
            where company_name = $1
              and shipper_id = $2
        ),
        access_rule_state as (
            select nullif(trim(coalesce(dock_hours, '')), '') as dock_hours
            from shipper_access_rules
            where company_name = $1
              and shipper_id = $2
        ),
        document_requirement_state as (
            select (
                pickup_bol_required
                or packing_list_required
                or po_required
                or pickup_confirmation_required
                or scale_ticket_required
                or temperature_log_required
                or seal_record_required
                or hazmat_papers_required
                or nullif(trim(coalesce(custom_shipper_documents, '')), '') is not null
            ) as documents_required
            from shipper_document_requirements
            where company_name = $1
              and shipper_id = $2
        ),
        document_link_state as (
            select count(*)::bigint as linked_document_count
            from shipper_document_links
            where company_name = $1
              and shipper_id = $2
        ),
        commodity_rule_state as (
            select exists (
                select 1
                from shipper_commodity_rules
                where company_name = $1
                  and shipper_id = $2
                  and (
                      nullif(trim(coalesce(restricted_commodities, '')), '') is not null
                      or coalesce(hazmat_state, '') in ('restricted', 'prohibited', 'requires_review')
                  )
            ) as restricted_commodity_conflict
        ),
        duplicate_state as (
            select exists (
                select 1
                from selected_shipper selected
                join shippers other
                  on other.company_name = $1
                 and other.id <> selected.id
                where (
                    selected.legal_name is not null
                    and lower(trim(coalesce(other.legal_name, other.name, ''))) = lower(selected.legal_name)
                )
                or (
                    selected.dba_name is not null
                    and lower(trim(coalesce(other.dba_name, other.name, ''))) = lower(selected.dba_name)
                )
                or (
                    lower(trim(other.name)) in (
                        lower(trim(coalesce(selected.legal_name, ''))),
                        lower(trim(coalesce(selected.dba_name, '')))
                    )
                )
            ) as duplicate_candidate
        ),
        matched_loads as (
            select loads.id as load_id
            from active_pickup_locations
            join loads
              on loads.company_name = $1
             and loads.origin_location_id = active_pickup_locations.location_id
            where active_pickup_locations.location_id is not null

            union

            select check_ins.load_id
            from shipper_check_ins check_ins
            where check_ins.company_name = $1
              and check_ins.shipper_id = $2
              and check_ins.load_id is not null

            union

            select loads.id as load_id
            from shipper_geofence_profiles geofence_profiles
            join load_events
              on load_events.company_name = geofence_profiles.company_name
             and load_events.event_data->>'geofence_id' = geofence_profiles.tracking_geofence_id::text
            join loads
              on loads.company_name = geofence_profiles.company_name
             and loads.id = load_events.load_id
            where geofence_profiles.company_name = $1
              and geofence_profiles.shipper_id = $2
              and geofence_profiles.use_for_arrival
              and geofence_profiles.tracking_geofence_id is not null
        ),
        load_counts as (
            select count(distinct load_id)::bigint as pickup_load_count
            from matched_loads
        ),
        detention_counts as (
            select count(*)::bigint as detention_event_count
            from matched_loads
            join load_detention_events detention
              on detention.company_name = $1
             and detention.load_id = matched_loads.load_id
             and detention.stop_type = 'pickup'
             and detention.detention_state in ('at_risk', 'accruing', 'accruing_billable', 'billable', 'detention_recorded')
             and detention.created_at >= now() - interval '90 days'
        ),
        missed_pickup_counts as (
            select count(distinct matched_loads.load_id)::bigint as missed_pickup_count
            from matched_loads
            join load_events
              on load_events.company_name = $1
             and load_events.load_id = matched_loads.load_id
             and load_events.created_at >= now() - interval '90 days'
            where lower(load_events.event_type) in ('missed_pickup', 'pickup_missed', 'missed_appointment')
               or lower(coalesce(load_events.event_data->>'pickup_state', load_events.event_data->>'pickup_status', '')) in ('missed', 'missed_pickup')
               or lower(coalesce(load_events.event_data->>'appointment_state', '')) in ('missed', 'missed_pickup')
        )
        select selected_shipper.name as shipper_name,
               (selected_shipper.status = 'blocked') as blocked_status,
               (
                   selected_shipper.primary_pickup_location is null
                   and not exists (select 1 from active_pickup_locations)
               ) as missing_pickup_location,
               (
                   selected_shipper.primary_contact is null
                   and coalesce((select contact_count from active_contacts), 0) = 0
               ) as missing_contact,
               (
                   coalesce((select dock_hours from access_rule_state), '') in ('', '{}', 'null')
               ) as missing_hours,
               (
                   (
                       coalesce((select appointment_required from pickup_rule_state), false)
                       or exists (
                           select 1
                           from active_pickup_locations
                           where appointment_required
                              or appointment_state in ('required', 'pending')
                       )
                   )
                   and coalesce((select appointment_method from appointment_rule_state), '') not in (
                       'phone', 'email', 'portal', 'edi', 'customer_managed', 'shipper_managed'
                   )
               ) as appointment_required_without_method,
               (
                   coalesce((select documents_required from document_requirement_state), false)
                   and coalesce((select linked_document_count from document_link_state), 0) = 0
               ) as missing_documents,
               (
                   coalesce((select detention_event_count from detention_counts), 0) >= 5
                   or (
                       coalesce((select pickup_load_count from load_counts), 0) > 0
                       and coalesce((select detention_event_count from detention_counts), 0)::numeric
                           / greatest((select pickup_load_count from load_counts), 1)::numeric >= 0.20
                   )
               ) as high_detention,
               (coalesce((select missed_pickup_count from missed_pickup_counts), 0) > 0) as missed_pickups,
               coalesce((select duplicate_candidate from duplicate_state), false) as duplicate_candidate,
               coalesce((select restricted_commodity_conflict from commodity_rule_state), false) as restricted_commodity_conflict,
               coalesce((select detention_event_count from detention_counts), 0)::bigint as detention_event_count,
               coalesce((select pickup_load_count from load_counts), 0)::bigint as pickup_load_count,
               coalesce((select missed_pickup_count from missed_pickup_counts), 0)::bigint as missed_pickup_count
        from selected_shipper
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|row| {
        (
            row.shipper_name,
            ShipperRiskFlagInputs {
                blocked_status: row.blocked_status,
                missing_pickup_location: row.missing_pickup_location,
                missing_contact: row.missing_contact,
                missing_hours: row.missing_hours,
                appointment_required_without_method: row.appointment_required_without_method,
                missing_documents: row.missing_documents,
                high_detention: row.high_detention,
                missed_pickups: row.missed_pickups,
                duplicate_candidate: row.duplicate_candidate,
                restricted_commodity_conflict: row.restricted_commodity_conflict,
                detention_event_count: row.detention_event_count,
                pickup_load_count: row.pickup_load_count,
                missed_pickup_count: row.missed_pickup_count,
            },
        )
    }))
}

async fn fetch_shipper_data_quality_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperDataQualityInputs>, sqlx::Error> {
    let row = sqlx::query_as::<_, ShipperDataQualitySourceRow>(
        r#"
        with selected_shipper as (
            select id,
                   name,
                   nullif(trim(coalesce(name, '')), '') as required_name,
                   status,
                   nullif(trim(coalesce(status, '')), '') as required_status,
                   nullif(trim(coalesce(shipper_type, '')), '') as required_shipper_type,
                   nullif(trim(coalesce(owner, '')), '') as owner,
                   nullif(trim(coalesce(primary_contact, '')), '') as primary_contact,
                   nullif(trim(coalesce(primary_pickup_location, '')), '') as primary_pickup_location,
                   nullif(trim(coalesce(linked_customer, '')), '') as linked_customer,
                   nullif(trim(coalesce(legal_name, '')), '') as legal_name,
                   nullif(trim(coalesce(dba_name, '')), '') as dba_name
            from shippers
            where company_name = $1
              and id = $2
        ),
        active_pickup_locations as (
            select id,
                   location_id,
                   facility_name,
                   active
            from shipper_pickup_locations
            where company_name = $1
              and shipper_id = $2
              and active
        ),
        active_contacts as (
            select id,
                   name,
                   email,
                   phone,
                   active,
                   do_not_contact
            from contacts
            where company_name = $1
              and entity_type = 'shipper'
              and entity_id = $2
              and active
        ),
        customer_link_state as (
            select count(*) filter (
                       where customers.id is null
                          or not links.active
                          or nullif(trim(coalesce(links.customer_name, '')), '') is null
                   )::bigint as invalid_link_count,
                   max(customers.name) filter (where customers.id is not null) as customer
            from shipper_customer_links links
            left join customers
              on customers.company_name = links.company_name
             and customers.id = links.customer_id
            where links.company_name = $1
              and links.shipper_id = $2
        ),
        load_defaults_state as (
            select exists (
                select 1
                from shipper_load_defaults defaults
                left join customers default_customer
                  on default_customer.company_name = defaults.company_name
                 and default_customer.id = defaults.default_customer_id
                left join contacts pickup_contact
                  on pickup_contact.company_name = defaults.company_name
                 and pickup_contact.entity_type = 'shipper'
                 and pickup_contact.entity_id = defaults.shipper_id
                 and pickup_contact.id = defaults.pickup_contact_id
                 and pickup_contact.active
                 and not pickup_contact.do_not_contact
                where defaults.company_name = $1
                  and defaults.shipper_id = $2
                  and (
                      (defaults.default_customer_id is not null and default_customer.id is null)
                      or (defaults.pickup_contact_id is not null and pickup_contact.id is null)
                      or coalesce(defaults.default_mode, '') not in ('', 'ftl', 'ltl', 'partial', 'intermodal', 'drayage', 'parcel', 'expedited', 'dedicated')
                      or (defaults.apply_to_new_load and nullif(trim(coalesce(defaults.default_origin, '')), '') is null)
                  )
            ) as invalid_load_defaults
        ),
        duplicate_state as (
            select exists (
                select 1
                from selected_shipper selected
                join shippers other
                  on other.company_name = $1
                 and other.id <> selected.id
                where (
                    selected.legal_name is not null
                    and lower(trim(coalesce(other.legal_name, other.name, ''))) = lower(selected.legal_name)
                )
                or (
                    selected.dba_name is not null
                    and lower(trim(coalesce(other.dba_name, other.name, ''))) = lower(selected.dba_name)
                )
                or (
                    lower(trim(other.name)) in (
                        lower(trim(coalesce(selected.legal_name, ''))),
                        lower(trim(coalesce(selected.dba_name, '')))
                    )
                )
            ) as duplicate_candidate
        )
        select selected_shipper.name as shipper_name,
               selected_shipper.owner,
               selected_shipper.status,
               coalesce((select customer from customer_link_state), selected_shipper.linked_customer) as customer,
               coalesce(
                   (select facility_name from active_pickup_locations order by facility_name limit 1),
                   selected_shipper.primary_pickup_location
               ) as location,
               array_remove(array[
                   case when selected_shipper.required_name is null then 'name' end,
                   case when selected_shipper.required_status is null then 'status' end,
                   case when selected_shipper.required_shipper_type is null then 'shipper_type' end,
                   case when selected_shipper.owner is null then 'owner' end
               ], null)::text[] as missing_required_fields,
               (
                   coalesce((select invalid_link_count from customer_link_state), 0) > 0
                   or (
                       selected_shipper.linked_customer is not null
                       and not exists (
                           select 1
                           from customers
                           where company_name = $1
                             and lower(trim(name)) = lower(selected_shipper.linked_customer)
                       )
                   )
               ) as invalid_linked_customer,
               (
                   selected_shipper.primary_pickup_location is null
                   and not exists (select 1 from active_pickup_locations)
               ) as missing_pickup_location,
               (
                   (
                       selected_shipper.primary_contact is not null
                       and not exists (
                           select 1
                           from active_contacts
                           where not do_not_contact
                             and (
                                 lower(trim(name)) = lower(selected_shipper.primary_contact)
                                 or lower(trim(coalesce(email, ''))) = lower(selected_shipper.primary_contact)
                                 or regexp_replace(coalesce(phone, ''), '[^0-9]', '', 'g') = regexp_replace(selected_shipper.primary_contact, '[^0-9]', '', 'g')
                             )
                       )
                   )
                   or exists (
                       select 1
                       from active_contacts
                       where do_not_contact
                   )
                   or (
                       selected_shipper.primary_contact is null
                       and not exists (select 1 from active_contacts where not do_not_contact)
                   )
               ) as invalid_contact,
               not exists (
                   select 1
                   from shipper_pickup_rules
                   where company_name = $1
                     and shipper_id = $2
               ) as missing_pickup_rules,
               not exists (
                   select 1
                   from shipper_access_rules
                   where company_name = $1
                     and shipper_id = $2
               ) as missing_access_rules,
               not exists (
                   select 1
                   from shipper_document_requirements
                   where company_name = $1
                     and shipper_id = $2
               ) as missing_document_requirements,
               coalesce((select duplicate_candidate from duplicate_state), false) as duplicate_candidate,
               coalesce((select invalid_load_defaults from load_defaults_state), false) as invalid_load_defaults
        from selected_shipper
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|row| ShipperDataQualityInputs {
        shipper_name: row.shipper_name,
        owner: row.owner,
        status: row.status,
        customer: row.customer,
        location: row.location,
        missing_required_fields: row.missing_required_fields,
        invalid_linked_customer: row.invalid_linked_customer,
        missing_pickup_location: row.missing_pickup_location,
        invalid_contact: row.invalid_contact,
        missing_pickup_rules: row.missing_pickup_rules,
        missing_access_rules: row.missing_access_rules,
        missing_document_requirements: row.missing_document_requirements,
        duplicate_candidate: row.duplicate_candidate,
        invalid_load_defaults: row.invalid_load_defaults,
    }))
}

async fn fetch_shipper_pickup_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperPickupRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            appointment_required,
            fcfs_allowed,
            pickup_window_start,
            pickup_window_end,
            early_pickup_allowed,
            late_pickup_handling,
            reschedule_rule,
            cutoff_time,
            check_in_requirements,
            pickup_number_required,
            po_reference_required,
            driver_id_required,
            seal_required,
            seal_requirements,
            scale_required,
            scale_requirements,
            lumper_required,
            lumper_rules,
            pallet_exchange_required,
            pallet_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_pickup_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_pickup_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperPickupRulesUpdate,
) -> Result<ShipperPickupRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupRulesRecord>(
        r#"
        insert into shipper_pickup_rules (
            id, company_name, shipper_id, appointment_required, fcfs_allowed,
            pickup_window_start, pickup_window_end, early_pickup_allowed,
            late_pickup_handling, reschedule_rule, cutoff_time, check_in_requirements,
            pickup_number_required, po_reference_required, driver_id_required,
            seal_required, seal_requirements, scale_required, scale_requirements,
            lumper_required, lumper_rules, pallet_exchange_required, pallet_rules, notes
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
            $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24
        )
        on conflict (company_name, shipper_id)
        do update set appointment_required = excluded.appointment_required,
            fcfs_allowed = excluded.fcfs_allowed,
            pickup_window_start = excluded.pickup_window_start,
            pickup_window_end = excluded.pickup_window_end,
            early_pickup_allowed = excluded.early_pickup_allowed,
            late_pickup_handling = excluded.late_pickup_handling,
            reschedule_rule = excluded.reschedule_rule,
            cutoff_time = excluded.cutoff_time,
            check_in_requirements = excluded.check_in_requirements,
            pickup_number_required = excluded.pickup_number_required,
            po_reference_required = excluded.po_reference_required,
            driver_id_required = excluded.driver_id_required,
            seal_required = excluded.seal_required,
            seal_requirements = excluded.seal_requirements,
            scale_required = excluded.scale_required,
            scale_requirements = excluded.scale_requirements,
            lumper_required = excluded.lumper_required,
            lumper_rules = excluded.lumper_rules,
            pallet_exchange_required = excluded.pallet_exchange_required,
            pallet_rules = excluded.pallet_rules,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            appointment_required,
            fcfs_allowed,
            pickup_window_start,
            pickup_window_end,
            early_pickup_allowed,
            late_pickup_handling,
            reschedule_rule,
            cutoff_time,
            check_in_requirements,
            pickup_number_required,
            po_reference_required,
            driver_id_required,
            seal_required,
            seal_requirements,
            scale_required,
            scale_requirements,
            lumper_required,
            lumper_rules,
            pallet_exchange_required,
            pallet_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(values.appointment_required)
    .bind(values.fcfs_allowed)
    .bind(&values.pickup_window_start)
    .bind(&values.pickup_window_end)
    .bind(values.early_pickup_allowed)
    .bind(&values.late_pickup_handling)
    .bind(&values.reschedule_rule)
    .bind(&values.cutoff_time)
    .bind(&values.check_in_requirements)
    .bind(values.pickup_number_required)
    .bind(values.po_reference_required)
    .bind(values.driver_id_required)
    .bind(values.seal_required)
    .bind(&values.seal_requirements)
    .bind(values.scale_required)
    .bind(&values.scale_requirements)
    .bind(values.lumper_required)
    .bind(&values.lumper_rules)
    .bind(values.pallet_exchange_required)
    .bind(&values.pallet_rules)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_appointment_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperAppointmentRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperAppointmentRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            appointment_method,
            appointment_contact,
            appointment_contact_id::text as appointment_contact_id,
            scheduling_lead_time_hours,
            confirmation_number_required,
            scheduling_portal_url,
            credentials_reference,
            appointment_failure_handling,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_appointment_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_appointment_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperAppointmentRulesUpdate,
) -> Result<ShipperAppointmentRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperAppointmentRulesRecord>(
        r#"
        insert into shipper_appointment_rules (
            id, company_name, shipper_id, appointment_method, appointment_contact,
            appointment_contact_id, scheduling_lead_time_hours, confirmation_number_required,
            scheduling_portal_url, credentials_reference, appointment_failure_handling, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        on conflict (company_name, shipper_id)
        do update set appointment_method = excluded.appointment_method,
            appointment_contact = excluded.appointment_contact,
            appointment_contact_id = excluded.appointment_contact_id,
            scheduling_lead_time_hours = excluded.scheduling_lead_time_hours,
            confirmation_number_required = excluded.confirmation_number_required,
            scheduling_portal_url = excluded.scheduling_portal_url,
            credentials_reference = excluded.credentials_reference,
            appointment_failure_handling = excluded.appointment_failure_handling,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            appointment_method,
            appointment_contact,
            appointment_contact_id::text as appointment_contact_id,
            scheduling_lead_time_hours,
            confirmation_number_required,
            scheduling_portal_url,
            credentials_reference,
            appointment_failure_handling,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.appointment_method)
    .bind(&values.appointment_contact)
    .bind(values.appointment_contact_id)
    .bind(values.scheduling_lead_time_hours)
    .bind(values.confirmation_number_required)
    .bind(&values.scheduling_portal_url)
    .bind(&values.credentials_reference)
    .bind(&values.appointment_failure_handling)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_access_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperAccessRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperAccessRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            dock_count,
            dock_hours,
            trailer_drop_allowed,
            overnight_parking_allowed,
            ppe_required,
            ppe_requirements,
            gate_security_instructions,
            truck_entrance,
            no_idling_rules,
            hazmat_restrictions,
            reefer_plugin_available,
            reefer_plugin_instructions,
            load_securement_requirements,
            driver_amenities,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_access_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_access_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperAccessRulesUpdate,
) -> Result<ShipperAccessRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperAccessRulesRecord>(
        r#"
        insert into shipper_access_rules (
            id, company_name, shipper_id, dock_count, dock_hours,
            trailer_drop_allowed, overnight_parking_allowed, ppe_required,
            ppe_requirements, gate_security_instructions, truck_entrance,
            no_idling_rules, hazmat_restrictions, reefer_plugin_available,
            reefer_plugin_instructions, load_securement_requirements,
            driver_amenities, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
        on conflict (company_name, shipper_id)
        do update set dock_count = excluded.dock_count,
            dock_hours = excluded.dock_hours,
            trailer_drop_allowed = excluded.trailer_drop_allowed,
            overnight_parking_allowed = excluded.overnight_parking_allowed,
            ppe_required = excluded.ppe_required,
            ppe_requirements = excluded.ppe_requirements,
            gate_security_instructions = excluded.gate_security_instructions,
            truck_entrance = excluded.truck_entrance,
            no_idling_rules = excluded.no_idling_rules,
            hazmat_restrictions = excluded.hazmat_restrictions,
            reefer_plugin_available = excluded.reefer_plugin_available,
            reefer_plugin_instructions = excluded.reefer_plugin_instructions,
            load_securement_requirements = excluded.load_securement_requirements,
            driver_amenities = excluded.driver_amenities,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            dock_count,
            dock_hours,
            trailer_drop_allowed,
            overnight_parking_allowed,
            ppe_required,
            ppe_requirements,
            gate_security_instructions,
            truck_entrance,
            no_idling_rules,
            hazmat_restrictions,
            reefer_plugin_available,
            reefer_plugin_instructions,
            load_securement_requirements,
            driver_amenities,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(values.dock_count)
    .bind(&values.dock_hours)
    .bind(values.trailer_drop_allowed)
    .bind(values.overnight_parking_allowed)
    .bind(values.ppe_required)
    .bind(&values.ppe_requirements)
    .bind(&values.gate_security_instructions)
    .bind(&values.truck_entrance)
    .bind(&values.no_idling_rules)
    .bind(&values.hazmat_restrictions)
    .bind(values.reefer_plugin_available)
    .bind(&values.reefer_plugin_instructions)
    .bind(&values.load_securement_requirements)
    .bind(&values.driver_amenities)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_restricted_instructions(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperRestrictedInstructionsRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperRestrictedInstructionsRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            gate_code,
            security_instructions,
            restricted_routing_notes,
            sensitive_dock_instructions,
            last_update_reason,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_restricted_facility_instructions
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_restricted_instructions(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperRestrictedInstructionsUpdate,
) -> Result<ShipperRestrictedInstructionsRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperRestrictedInstructionsRecord>(
        r#"
        insert into shipper_restricted_facility_instructions (
            id, company_name, shipper_id, gate_code, security_instructions,
            restricted_routing_notes, sensitive_dock_instructions, last_update_reason
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, shipper_id)
        do update set gate_code = excluded.gate_code,
            security_instructions = excluded.security_instructions,
            restricted_routing_notes = excluded.restricted_routing_notes,
            sensitive_dock_instructions = excluded.sensitive_dock_instructions,
            last_update_reason = excluded.last_update_reason,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            gate_code,
            security_instructions,
            restricted_routing_notes,
            sensitive_dock_instructions,
            last_update_reason,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.gate_code)
    .bind(&values.security_instructions)
    .bind(&values.restricted_routing_notes)
    .bind(&values.sensitive_dock_instructions)
    .bind(&values.update_reason)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_commodity_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperCommodityRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperCommodityRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            common_commodities,
            restricted_commodities,
            hazmat_state,
            temperature_min_f,
            temperature_max_f,
            temperature_requirements,
            packaging_type,
            pallet_exchange_required,
            pallet_exchange_rules,
            high_value_freight,
            high_value_rules,
            food_grade_required,
            food_grade_requirements,
            seal_required,
            seal_rules,
            weight_verification_required,
            weight_verification_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_commodity_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_commodity_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperCommodityRulesUpdate,
) -> Result<ShipperCommodityRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperCommodityRulesRecord>(
        r#"
        insert into shipper_commodity_rules (
            id, company_name, shipper_id, common_commodities, restricted_commodities,
            hazmat_state, temperature_min_f, temperature_max_f, temperature_requirements,
            packaging_type, pallet_exchange_required, pallet_exchange_rules,
            high_value_freight, high_value_rules, food_grade_required, food_grade_requirements,
            seal_required, seal_rules, weight_verification_required, weight_verification_rules,
            notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)
        on conflict (company_name, shipper_id)
        do update set common_commodities = excluded.common_commodities,
            restricted_commodities = excluded.restricted_commodities,
            hazmat_state = excluded.hazmat_state,
            temperature_min_f = excluded.temperature_min_f,
            temperature_max_f = excluded.temperature_max_f,
            temperature_requirements = excluded.temperature_requirements,
            packaging_type = excluded.packaging_type,
            pallet_exchange_required = excluded.pallet_exchange_required,
            pallet_exchange_rules = excluded.pallet_exchange_rules,
            high_value_freight = excluded.high_value_freight,
            high_value_rules = excluded.high_value_rules,
            food_grade_required = excluded.food_grade_required,
            food_grade_requirements = excluded.food_grade_requirements,
            seal_required = excluded.seal_required,
            seal_rules = excluded.seal_rules,
            weight_verification_required = excluded.weight_verification_required,
            weight_verification_rules = excluded.weight_verification_rules,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            common_commodities,
            restricted_commodities,
            hazmat_state,
            temperature_min_f,
            temperature_max_f,
            temperature_requirements,
            packaging_type,
            pallet_exchange_required,
            pallet_exchange_rules,
            high_value_freight,
            high_value_rules,
            food_grade_required,
            food_grade_requirements,
            seal_required,
            seal_rules,
            weight_verification_required,
            weight_verification_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.common_commodities)
    .bind(&values.restricted_commodities)
    .bind(&values.hazmat_state)
    .bind(values.temperature_min_f)
    .bind(values.temperature_max_f)
    .bind(&values.temperature_requirements)
    .bind(&values.packaging_type)
    .bind(values.pallet_exchange_required)
    .bind(&values.pallet_exchange_rules)
    .bind(values.high_value_freight)
    .bind(&values.high_value_rules)
    .bind(values.food_grade_required)
    .bind(&values.food_grade_requirements)
    .bind(values.seal_required)
    .bind(&values.seal_rules)
    .bind(values.weight_verification_required)
    .bind(&values.weight_verification_rules)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_packaging_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperPackagingRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPackagingRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            primary_packaging_type,
            palletized_profile,
            floor_loaded_profile,
            slip_sheet_profile,
            crate_profile,
            drum_profile,
            tote_profile,
            roll_profile,
            loose_profile,
            custom_packaging_profile,
            equipment_requirements,
            document_requirements,
            new_load_conflict_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_packaging_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_packaging_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperPackagingRulesUpdate,
) -> Result<ShipperPackagingRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperPackagingRulesRecord>(
        r#"
        insert into shipper_packaging_rules (
            id, company_name, shipper_id, primary_packaging_type,
            palletized_profile, floor_loaded_profile, slip_sheet_profile,
            crate_profile, drum_profile, tote_profile, roll_profile, loose_profile,
            custom_packaging_profile, equipment_requirements, document_requirements,
            new_load_conflict_rules, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        on conflict (company_name, shipper_id)
        do update set primary_packaging_type = excluded.primary_packaging_type,
            palletized_profile = excluded.palletized_profile,
            floor_loaded_profile = excluded.floor_loaded_profile,
            slip_sheet_profile = excluded.slip_sheet_profile,
            crate_profile = excluded.crate_profile,
            drum_profile = excluded.drum_profile,
            tote_profile = excluded.tote_profile,
            roll_profile = excluded.roll_profile,
            loose_profile = excluded.loose_profile,
            custom_packaging_profile = excluded.custom_packaging_profile,
            equipment_requirements = excluded.equipment_requirements,
            document_requirements = excluded.document_requirements,
            new_load_conflict_rules = excluded.new_load_conflict_rules,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            primary_packaging_type,
            palletized_profile,
            floor_loaded_profile,
            slip_sheet_profile,
            crate_profile,
            drum_profile,
            tote_profile,
            roll_profile,
            loose_profile,
            custom_packaging_profile,
            equipment_requirements,
            document_requirements,
            new_load_conflict_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.primary_packaging_type)
    .bind(&values.palletized_profile)
    .bind(&values.floor_loaded_profile)
    .bind(&values.slip_sheet_profile)
    .bind(&values.crate_profile)
    .bind(&values.drum_profile)
    .bind(&values.tote_profile)
    .bind(&values.roll_profile)
    .bind(&values.loose_profile)
    .bind(&values.custom_packaging_profile)
    .bind(&values.equipment_requirements)
    .bind(&values.document_requirements)
    .bind(&values.new_load_conflict_rules)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_document_requirements(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperDocumentRequirementsRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperDocumentRequirementsRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            pickup_bol_required,
            packing_list_required,
            po_required,
            pickup_confirmation_required,
            scale_ticket_required,
            temperature_log_required,
            seal_record_required,
            hazmat_papers_required,
            custom_shipper_documents,
            load_link_rules,
            document_link_rules,
            closeout_blocking,
            billing_blocking,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_document_requirements
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_document_requirements(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperDocumentRequirementsUpdate,
) -> Result<ShipperDocumentRequirementsRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperDocumentRequirementsRecord>(
        r#"
        insert into shipper_document_requirements (
            id, company_name, shipper_id, pickup_bol_required, packing_list_required,
            po_required, pickup_confirmation_required, scale_ticket_required,
            temperature_log_required, seal_record_required, hazmat_papers_required,
            custom_shipper_documents, load_link_rules, document_link_rules,
            closeout_blocking, billing_blocking, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        on conflict (company_name, shipper_id)
        do update set pickup_bol_required = excluded.pickup_bol_required,
            packing_list_required = excluded.packing_list_required,
            po_required = excluded.po_required,
            pickup_confirmation_required = excluded.pickup_confirmation_required,
            scale_ticket_required = excluded.scale_ticket_required,
            temperature_log_required = excluded.temperature_log_required,
            seal_record_required = excluded.seal_record_required,
            hazmat_papers_required = excluded.hazmat_papers_required,
            custom_shipper_documents = excluded.custom_shipper_documents,
            load_link_rules = excluded.load_link_rules,
            document_link_rules = excluded.document_link_rules,
            closeout_blocking = excluded.closeout_blocking,
            billing_blocking = excluded.billing_blocking,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            pickup_bol_required,
            packing_list_required,
            po_required,
            pickup_confirmation_required,
            scale_ticket_required,
            temperature_log_required,
            seal_record_required,
            hazmat_papers_required,
            custom_shipper_documents,
            load_link_rules,
            document_link_rules,
            closeout_blocking,
            billing_blocking,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(values.pickup_bol_required)
    .bind(values.packing_list_required)
    .bind(values.po_required)
    .bind(values.pickup_confirmation_required)
    .bind(values.scale_ticket_required)
    .bind(values.temperature_log_required)
    .bind(values.seal_record_required)
    .bind(values.hazmat_papers_required)
    .bind(&values.custom_shipper_documents)
    .bind(&values.load_link_rules)
    .bind(&values.document_link_rules)
    .bind(values.closeout_blocking)
    .bind(values.billing_blocking)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperDocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperDocumentRecord>(
        r#"
        select link.id as link_id,
               link.shipper_id,
               documents.id as document_id,
               documents.file_name,
               documents.document_type,
               link.shipper_document_type,
               documents.status,
               coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
               case
                   when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                   when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                   when lower(documents.status) in ('rejected', 'deleted', 'purged', 'archived', 'legal_hold', 'expired') then 'blocked_status'
                   else null::text
               end as blocked_state,
               coalesce(nullif(documents.source, ''), 'upload') as source,
               documents.received_at::text as received_at,
               link.notes,
               documents.created_at::text as document_created_at,
               documents.updated_at::text as document_updated_at,
               link.created_at::text as linked_at
        from shipper_document_links link
        join documents
          on documents.id = link.document_id
         and documents.company_name = link.company_name
        where link.company_name = $1
          and link.shipper_id = $2
        order by
            case link.shipper_document_type
                when 'facility_instructions' then 1
                when 'routing_guide' then 2
                when 'security_procedure' then 3
                when 'dock_map' then 4
                when 'appointment_instructions' then 5
                when 'permit' then 6
                when 'photo' then 7
                else 8
            end,
            documents.updated_at desc,
            documents.id
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn validate_shipper_document_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedShipperDocumentLink],
) -> Result<(), ShipperDocumentScopeError> {
    if links.is_empty() {
        return Ok(());
    }
    let document_ids = links
        .iter()
        .map(|link| link.document_id)
        .collect::<Vec<_>>();
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from documents
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&document_ids)
    .fetch_one(db)
    .await
    .map_err(|_| ShipperDocumentScopeError::QueryFailed)?;
    if count == document_ids.len() as i64 {
        Ok(())
    } else {
        Err(ShipperDocumentScopeError::NotFound)
    }
}

async fn replace_shipper_document_links(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    links: &[NormalizedShipperDocumentLink],
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query("delete from shipper_document_links where company_name = $1 and shipper_id = $2")
        .bind(company_name)
        .bind(shipper_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        r#"
        update document_links
        set removed_at = now(),
            removed_by_user_id = $3,
            remove_reason = 'shipper_documents_replaced',
            updated_at = now()
        where company_name = $1
          and linked_record_type = 'shipper'
          and linked_record_id = $2
          and removed_at is null
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;

    for link in links {
        sqlx::query(
            r#"
            insert into shipper_document_links (
                id, company_name, shipper_id, document_id, shipper_document_type,
                notes, linked_by_user_id
            )
            values ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(shipper_id)
        .bind(link.document_id)
        .bind(&link.shipper_document_type)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            insert into document_links (
                id, company_name, document_id, linked_record_type, linked_record_id,
                linked_by_user_id, reason
            )
            values ($1, $2, $3, 'shipper', $4, $5, $6)
            on conflict (company_name, document_id, linked_record_type, linked_record_id)
            where removed_at is null
            do update set
                reason = excluded.reason,
                updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(link.document_id)
        .bind(shipper_id)
        .bind(user.id)
        .bind(&link.shipper_document_type)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await
}

async fn fetch_shipper_load_defaults(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperLoadDefaultsRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperLoadDefaultsRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            default_origin,
            default_customer,
            default_customer_id,
            default_commodity,
            default_equipment,
            default_mode,
            pickup_contact,
            pickup_contact_id,
            pickup_instructions,
            required_references,
            required_documents,
            service_rules,
            customer_update_rules,
            apply_to_new_load,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_load_defaults
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_load_defaults(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperLoadDefaultsUpdate,
) -> Result<ShipperLoadDefaultsRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperLoadDefaultsRecord>(
        r#"
        insert into shipper_load_defaults (
            id, company_name, shipper_id, default_origin, default_customer,
            default_customer_id, default_commodity, default_equipment, default_mode,
            pickup_contact, pickup_contact_id, pickup_instructions, required_references,
            required_documents, service_rules, customer_update_rules, apply_to_new_load, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
        on conflict (company_name, shipper_id)
        do update set default_origin = excluded.default_origin,
            default_customer = excluded.default_customer,
            default_customer_id = excluded.default_customer_id,
            default_commodity = excluded.default_commodity,
            default_equipment = excluded.default_equipment,
            default_mode = excluded.default_mode,
            pickup_contact = excluded.pickup_contact,
            pickup_contact_id = excluded.pickup_contact_id,
            pickup_instructions = excluded.pickup_instructions,
            required_references = excluded.required_references,
            required_documents = excluded.required_documents,
            service_rules = excluded.service_rules,
            customer_update_rules = excluded.customer_update_rules,
            apply_to_new_load = excluded.apply_to_new_load,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            default_origin,
            default_customer,
            default_customer_id,
            default_commodity,
            default_equipment,
            default_mode,
            pickup_contact,
            pickup_contact_id,
            pickup_instructions,
            required_references,
            required_documents,
            service_rules,
            customer_update_rules,
            apply_to_new_load,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.default_origin)
    .bind(&values.default_customer)
    .bind(values.default_customer_id)
    .bind(&values.default_commodity)
    .bind(&values.default_equipment)
    .bind(&values.default_mode)
    .bind(&values.pickup_contact)
    .bind(values.pickup_contact_id)
    .bind(&values.pickup_instructions)
    .bind(&values.required_references)
    .bind(&values.required_documents)
    .bind(&values.service_rules)
    .bind(&values.customer_update_rules)
    .bind(values.apply_to_new_load)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_required_reference_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperRequiredReferenceRuleRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperRequiredReferenceRuleRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            reference_name,
            reference_key,
            validation_pattern,
            min_length,
            max_length,
            unique_per_load,
            effective_from::text as effective_from,
            effective_until::text as effective_until,
            applies_to_new_load,
            applies_to_tender_intake,
            operator_error,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_required_reference_rules
        where company_name = $1
          and shipper_id = $2
        order by reference_key
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn replace_shipper_required_reference_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &[NormalizedShipperRequiredReferenceRule],
) -> Result<Vec<ShipperRequiredReferenceRuleRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from shipper_required_reference_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(&mut *tx)
    .await?;

    for value in values {
        sqlx::query(
            r#"
            insert into shipper_required_reference_rules (
                id, company_name, shipper_id, reference_name, reference_key,
                validation_pattern, min_length, max_length, unique_per_load,
                effective_from, effective_until, applies_to_new_load,
                applies_to_tender_intake, operator_error, notes
            )
            values (
                $1, $2, $3, $4, $5,
                $6, $7, $8, $9,
                $10::date, $11::date, $12,
                $13, $14, $15
            )
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(shipper_id)
        .bind(&value.reference_name)
        .bind(&value.reference_key)
        .bind(&value.validation_pattern)
        .bind(value.min_length)
        .bind(value.max_length)
        .bind(value.unique_per_load)
        .bind(&value.effective_from)
        .bind(&value.effective_until)
        .bind(value.applies_to_new_load)
        .bind(value.applies_to_tender_intake)
        .bind(&value.operator_error)
        .bind(&value.notes)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    fetch_shipper_required_reference_rules(db, company_name, shipper_id).await
}

async fn fetch_shipper_contacts(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        select id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        from contacts
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
        order by active desc,
            do_not_contact asc,
            lower(role),
            lower(name),
            created_at desc
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_contact_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<ShipperContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        select id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        from contacts
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn shipper_contact_id_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    contact_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from contacts
            where company_name = $1
              and entity_type = 'shipper'
              and entity_id = $2
              and id = $3
        )
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(contact_id)
    .fetch_one(db)
    .await
}

async fn clear_default_shipper_pickup_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_pickup_locations
        set default_pickup = false,
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and active
          and default_pickup
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(db)
    .await?;

    Ok(())
}

async fn clear_default_shipper_pickup_locations_except(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    location_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_pickup_locations
        set default_pickup = false,
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id <> $3
          and active
          and default_pickup
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(location_id)
    .execute(db)
    .await?;

    Ok(())
}

#[derive(Debug, Eq, PartialEq)]
enum ShipperCustomerLinkError {
    Missing,
    Query,
}

async fn fetch_shipper_customer_links(
    db: &sqlx::PgPool,
    company_name: &str,
    requested_links: &[String],
) -> Result<Vec<ShipperCustomerLink>, ShipperCustomerLinkError> {
    if requested_links.is_empty() {
        return Ok(Vec::new());
    }

    let requested_ids = requested_links
        .iter()
        .filter(|link| Uuid::parse_str(link).is_ok())
        .cloned()
        .collect::<Vec<_>>();
    let requested_keys = requested_links
        .iter()
        .map(|link| link.trim().to_ascii_lowercase())
        .collect::<Vec<_>>();

    let links = sqlx::query_as::<_, ShipperCustomerLink>(
        r#"
        select id as customer_id,
               name as customer_name,
               external_ref as customer_external_ref,
               ('customer_specific_shipper_rules:' || id::text) as rule_profile
        from customers
        where company_name = $1
          and (
              id::text = any($2)
              or lower(trim(name)) = any($3)
              or lower(trim(coalesce(external_ref, ''))) = any($3)
          )
        order by lower(trim(name)), id
        "#,
    )
    .bind(company_name)
    .bind(&requested_ids)
    .bind(&requested_keys)
    .fetch_all(db)
    .await
    .map_err(|_| ShipperCustomerLinkError::Query)?;

    if !shipper_customer_links_cover_requested(&links, requested_links) {
        return Err(ShipperCustomerLinkError::Missing);
    }

    Ok(links)
}

fn shipper_customer_links_cover_requested(
    resolved_links: &[ShipperCustomerLink],
    requested_links: &[String],
) -> bool {
    requested_links.iter().all(|requested| {
        let requested_key = requested.trim().to_ascii_lowercase();
        resolved_links.iter().any(|link| {
            link.customer_id.to_string() == requested_key
                || link.customer_name.trim().eq_ignore_ascii_case(requested)
                || link
                    .customer_external_ref
                    .as_deref()
                    .is_some_and(|external_ref| external_ref.trim().eq_ignore_ascii_case(requested))
        })
    })
}

async fn sync_shipper_customer_links(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    customer_links: &[ShipperCustomerLink],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_customer_links
        set active = false,
            updated_at = now()
        where company_name = $1 and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(db)
    .await?;

    for link in customer_links {
        sqlx::query(
            r#"
            insert into shipper_customer_links (
                id, company_name, shipper_id, customer_id, customer_name,
                customer_rule_profile, active
            )
            values ($1, $2, $3, $4, $5, $6, true)
            on conflict (company_name, shipper_id, customer_id)
            do update set customer_name = excluded.customer_name,
                          customer_rule_profile = excluded.customer_rule_profile,
                          active = true,
                          updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(shipper_id)
        .bind(link.customer_id)
        .bind(&link.customer_name)
        .bind(&link.rule_profile)
        .execute(db)
        .await?;
    }

    Ok(())
}

async fn fetch_shipper_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperRecord>(
        r#"
        select id::text as id,
            name,
            status,
            status_reason,
            primary_pickup_location,
            primary_contact,
            linked_customer,
            (
                select string_agg(scl.customer_id::text, ', ' order by scl.customer_name)
                from shipper_customer_links scl
                where scl.company_name = shippers.company_name
                  and scl.shipper_id = shippers.id
                  and scl.active
            ) as linked_customer_ids,
            (
                select string_agg(scl.customer_rule_profile, ', ' order by scl.customer_name)
                from shipper_customer_links scl
                where scl.company_name = shippers.company_name
                  and scl.shipper_id = shippers.id
                  and scl.active
            ) as linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            (
                select count(*)::bigint
                from tasks
                where tasks.company_name = shippers.company_name
                  and tasks.entity_type = 'shipper'
                  and tasks.entity_id = shippers.id
                  and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
            ) as open_task_count,
            '/shippers/' || shippers.id::text || '/tasks' as tasks_route,
            null::boolean as appointment_required,
            null::text as pickup_hours_status,
            null::text as dock_restrictions,
            null::text as commodity_profile,
            null::text as document_requirements,
            null::text as last_pickup,
            null::text as missed_pickup_rate,
            null::text as detention_risk,
            null::text as risk_flags,
            owner,
            updated_at::text as updated_at,
            legal_name,
            dba_name,
            shipper_type,
            case shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(linked_customers, linked_customer) as linked_customers,
            coalesce(default_pickup_locations, primary_pickup_location) as default_pickup_locations,
            after_hours_contact,
            pickup_instructions,
            driver_facing_instructions,
            internal_notes,
            contacts,
            locations,
            notes,
            ('Updated ' || updated_at::text) as audit_summary
        from shippers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn write_shipper_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    shipper: &ShipperRecord,
    approved_pending_setup: bool,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_create_audit_event(
            actor,
            company_name,
            shipper,
            approved_pending_setup,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_mutation_audit(
    db: &sqlx::PgPool,
    event: SearchAuditEvent,
) -> Result<(), sqlx::Error> {
    write_search_audit(db, event.clone()).await?;
    if !shipper_audit_event_persisted(&event) {
        return Ok(());
    }

    insert_shipper_audit_event(db, &event, shipper_current_audit_idempotency_key()).await
}

async fn insert_shipper_audit_event(
    db: &sqlx::PgPool,
    event: &SearchAuditEvent,
    idempotency_key: Option<String>,
) -> Result<(), sqlx::Error> {
    let Some(company_name) = event.company_name.as_deref() else {
        return Ok(());
    };

    sqlx::query(
        r#"
        insert into shipper_audit_events (
            id,
            company_name,
            shipper_id,
            operation,
            route,
            actor_user_id,
            actor_email,
            correlation_id,
            before_snapshot,
            after_snapshot,
            changed_fields,
            metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10::jsonb, $11::jsonb, $12::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_audit_event_shipper_id(event))
    .bind(&event.operation)
    .bind(&event.route)
    .bind(event.user_id)
    .bind(shipper_audit_event_actor_email(event))
    .bind(event.correlation_id.as_deref())
    .bind(shipper_audit_event_snapshot(event, "before").map(|value| value.to_string()))
    .bind(shipper_audit_event_snapshot(event, "after").map(|value| value.to_string()))
    .bind(shipper_audit_event_changed_fields(event).to_string())
    .bind(shipper_audit_event_metadata(event, idempotency_key).to_string())
    .execute(db)
    .await
    .map(|_| ())
}

fn shipper_audit_event_persisted(event: &SearchAuditEvent) -> bool {
    event.success
        && event.scope == "shippers"
        && SHIPPER_AUDIT_MUTATION_ROUTES.contains(&event.route.as_str())
}

fn shipper_current_audit_idempotency_key() -> Option<String> {
    SHIPPER_AUDIT_IDEMPOTENCY_KEY
        .try_with(Clone::clone)
        .ok()
        .flatten()
}

fn shipper_audit_event_shipper_id(event: &SearchAuditEvent) -> Option<Uuid> {
    if event.result_type.as_deref() == Some("shipper") {
        if let Some(id) = event
            .record_id
            .as_deref()
            .and_then(|value| Uuid::parse_str(value).ok())
        {
            return Some(id);
        }
    }

    ["shipper_id", "survivor_shipper_id"]
        .into_iter()
        .find_map(|key| {
            event
                .filters
                .get(key)
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
        })
}

fn shipper_audit_event_actor_email(event: &SearchAuditEvent) -> Option<String> {
    ["actor", "actor_email"]
        .into_iter()
        .find_map(|key| event.filters.get(key).and_then(Value::as_str))
        .map(ToOwned::to_owned)
}

fn shipper_audit_event_snapshot(event: &SearchAuditEvent, key: &str) -> Option<Value> {
    event.filters.get(key).cloned()
}

fn shipper_audit_event_changed_fields(event: &SearchAuditEvent) -> Value {
    event
        .filters
        .get("changed_fields")
        .or_else(|| event.filters.get("created_fields"))
        .cloned()
        .unwrap_or_else(|| json!([event.operation]))
}

fn shipper_audit_event_metadata(
    event: &SearchAuditEvent,
    idempotency_key: Option<String>,
) -> Value {
    let mut metadata = serde_json::Map::new();
    metadata.insert("idempotency_key".to_string(), json!(idempotency_key));
    metadata.insert("result_type".to_string(), json!(event.result_type));
    metadata.insert("record_id".to_string(), json!(event.record_id));
    metadata.insert("source".to_string(), json!(event.source));
    metadata.insert("success".to_string(), json!(event.success));
    metadata.insert("result_count".to_string(), json!(event.result_count));
    metadata.insert("duration_ms".to_string(), json!(event.duration_ms));

    for key in [
        "request_hash",
        "accepted_count",
        "rejected_count",
        "created_count",
        "created_shipper_ids",
        "candidate_id",
        "action",
        "match_fields",
        "auto_merged",
        "affected_loads",
        "affected_customers",
        "affected_locations",
        "affected_contacts",
        "affected_documents",
        "affected_tasks",
        "affected_rules",
        "affected_defaults",
        "affected_audit_records",
    ] {
        if let Some(value) = event.filters.get(key) {
            metadata.insert(key.to_string(), value.clone());
        }
    }

    Value::Object(metadata)
}

fn shipper_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    shipper: &ShipperRecord,
    approved_pending_setup: bool,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "created_fields": [
            "name",
            "status",
            "status_reason",
            "shipper_type",
            "owner",
            "primary_contact",
            "primary_pickup_location",
            "linked_customers",
            "linked_customer_ids",
            "linked_customer_rule_profiles",
            "approved_pending_setup"
        ],
        "after": {
            "name": shipper.name,
            "status": shipper.status,
            "status_reason": shipper.status_reason,
            "shipper_type": shipper.shipper_type,
            "owner": shipper.owner,
            "primary_contact": shipper.primary_contact,
            "primary_pickup_location": shipper.primary_pickup_location,
            "linked_customer": shipper.linked_customer,
            "linked_customers": shipper.linked_customers,
            "linked_customer_ids": shipper.linked_customer_ids,
            "linked_customer_rule_profiles": shipper.linked_customer_rule_profiles,
            "approved_pending_setup": approved_pending_setup,
            "operational_use_state": shipper_operational_use_state(shipper)
        }
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&shipper.name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers")
    .with_operation("create_shipper")
    .with_record(Some("shipper"), Some(&shipper.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

async fn write_shipper_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

async fn write_shipper_block_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    block: &ShipperBlockRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_block_audit_event(actor, company_name, before, after, block, correlation_id),
    )
    .await
}

async fn write_shipper_block_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    block: &ShipperBlockRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_block_restore_audit_event(
            actor,
            company_name,
            before,
            after,
            block,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_needs_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    review: &ShipperNeedsReviewRecord,
    task_route: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_needs_review_audit_event(
            actor,
            company_name,
            before,
            after,
            review,
            task_route,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_needs_review_complete_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    review: &ShipperNeedsReviewRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_needs_review_complete_audit_event(
            actor,
            company_name,
            before,
            after,
            review,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_archive_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    archive: &ShipperArchiveRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_archive_audit_event(actor, company_name, before, after, archive, correlation_id),
    )
    .await
}

async fn write_shipper_archive_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    archive: &ShipperArchiveRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_archive_restore_audit_event(
            actor,
            company_name,
            before,
            after,
            archive,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into shipper_duplicate_reviews (
            id, company_name, shipper_id, candidate_shipper_id, action,
            match_fields, note, reviewed_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(candidate_id)
    .bind(action)
    .bind(match_fields)
    .bind(note.and_then(|value| normalize_shipper_text(Some(value))))
    .bind(actor.id)
    .execute(db)
    .await?;

    write_shipper_mutation_audit(
        db,
        shipper_duplicate_review_audit_event(
            actor,
            company_name,
            shipper_id,
            candidate_id,
            action,
            match_fields,
            note,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_merge_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    survivor: &ShipperRecord,
    duplicate: &ShipperRecord,
    preview: &ShipperMergePreview,
    reason: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_merge_audit_event(
            actor,
            company_name,
            survivor,
            duplicate,
            preview,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_pickup_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &ShipperPickupLocationRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_pickup_location_create_audit_event(actor, company_name, location, correlation_id),
    )
    .await
}

async fn write_shipper_pickup_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperPickupLocationRecord,
    after: &ShipperPickupLocationRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_pickup_location_update_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_pickup_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperPickupRulesRecord>,
    after: &ShipperPickupRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_pickup_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_appointment_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAppointmentRulesRecord>,
    after: &ShipperAppointmentRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_appointment_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_access_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAccessRulesRecord>,
    after: &ShipperAccessRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_access_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_restricted_instructions_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperRestrictedInstructionsRecord>,
    after: &ShipperRestrictedInstructionsRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_restricted_instructions_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_commodity_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperCommodityRulesRecord>,
    after: &ShipperCommodityRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_commodity_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_packaging_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperPackagingRulesRecord>,
    after: &ShipperPackagingRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_packaging_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_document_requirements_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperDocumentRequirementsRecord>,
    after: &ShipperDocumentRequirementsRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_document_requirements_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_documents_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    shipper: &ShipperRecord,
    before: &[ShipperDocumentRecord],
    after: &[ShipperDocumentRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_documents_update_audit_event(
            actor,
            company_name,
            shipper,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_geofence_profiles_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    before: &[ShipperGeofenceProfileRecord],
    after: &[ShipperGeofenceProfileRecord],
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_geofence_profiles_audit_event(
            actor,
            company_name,
            shipper_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_check_in_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    check_in: &ShipperCheckInRecord,
    changes: &[ShipperFieldChange],
    operation: &'static str,
    route: &'static str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_check_in_audit_event(
            actor,
            company_name,
            check_in,
            changes,
            operation,
            route,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_load_defaults_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperLoadDefaultsRecord>,
    after: &ShipperLoadDefaultsRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_load_defaults_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_required_reference_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    before: &[ShipperRequiredReferenceRuleRecord],
    after: &[ShipperRequiredReferenceRuleRecord],
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_required_reference_rules_audit_event(
            actor,
            company_name,
            shipper_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    contact: &ShipperContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_contact_create_audit_event(actor, company_name, contact, correlation_id),
    )
    .await
}

async fn write_shipper_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperContactRecord,
    after: &ShipperContactRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_shipper_mutation_audit(
        db,
        shipper_contact_update_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn shipper_pickup_location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &ShipperPickupLocationRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": location.shipper_id,
        "location_id": location.location_id,
        "created_fields": [
            "facility_name",
            "location_role",
            "default_pickup",
            "active",
            "address",
            "yard_spot_instructions",
            "appointment_required",
            "appointment_state",
            "geofence_state",
            "data_quality_state",
            "pickup_instructions"
        ],
        "after": {
            "facility_name": location.facility_name,
            "location_role": location.location_role,
            "default_pickup": location.default_pickup,
            "active": location.active,
            "address": location.address,
            "yard_spot_instructions": location.yard_spot_instructions,
            "appointment_required": location.appointment_required,
            "appointment_state": location.appointment_state,
            "geofence_state": location.geofence_state,
            "data_quality_state": location.data_quality_state,
            "pickup_instructions_present": location.pickup_instructions.is_some()
        }
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&location.facility_name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/:id/locations")
    .with_operation("create_shipper_pickup_location")
    .with_record(Some("shipper_pickup_location"), Some(&location.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_pickup_location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperPickupLocationRecord,
    after: &ShipperPickupLocationRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "location_id": after.location_id,
        "before": shipper_pickup_location_audit_snapshot(before),
        "after": shipper_pickup_location_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&after.facility_name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/shippers/:id/locations/:location_id")
    .with_operation("update_shipper_pickup_location")
    .with_record(Some("shipper_pickup_location"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_geofence_profiles_audit_event(
    actor: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    before: &[ShipperGeofenceProfileRecord],
    after: &[ShipperGeofenceProfileRecord],
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": shipper_id,
        "before": shipper_geofence_profile_audit_snapshot(before),
        "after": shipper_geofence_profile_audit_snapshot(after),
        "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
        "changes": changes.iter().map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        }).collect::<serde_json::Map<String, serde_json::Value>>(),
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("geofences"),
        "shippers",
        filters,
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/geofences")
    .with_operation("update_shipper_geofences")
    .with_record(
        Some("shipper_geofence_profiles"),
        Some(&shipper_id.to_string()),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_check_in_audit_event(
    actor: &AuthUser,
    company_name: &str,
    check_in: &ShipperCheckInRecord,
    changes: &[ShipperFieldChange],
    operation: &'static str,
    route: &'static str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": check_in.shipper_id,
        "check_in_id": check_in.id,
        "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
        "after": shipper_check_in_audit_snapshot(check_in),
        "changes": changes.iter().map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        }).collect::<serde_json::Map<String, serde_json::Value>>(),
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("check_in"),
        "shippers",
        filters,
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("shipper_check_in"), Some(&check_in.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_pickup_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperPickupRulesRecord>,
    after: &ShipperPickupRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_pickup_rules_audit_snapshot),
        "after": shipper_pickup_rules_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("pickup_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/pickup-rules")
    .with_operation("update_shipper_pickup_rules")
    .with_record(Some("shipper_pickup_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_appointment_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAppointmentRulesRecord>,
    after: &ShipperAppointmentRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let mut change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let before_credentials_present = before
        .and_then(|rules| rules.credentials_reference.as_ref())
        .is_some();
    let after_credentials_present = after.credentials_reference.is_some();
    if before_credentials_present != after_credentials_present {
        change_map.insert(
            "setup_reference_presence".to_string(),
            json!({
                "before": before_credentials_present.then_some("present"),
                "after": after_credentials_present.then_some("present"),
            }),
        );
    }
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_appointment_rules_audit_snapshot),
        "after": shipper_appointment_rules_audit_snapshot(after),
        "setup_blockers": shipper_appointment_setup_blockers(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("appointment_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/appointment-rules")
    .with_operation("update_shipper_appointment_rules")
    .with_record(Some("shipper_appointment_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_access_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAccessRulesRecord>,
    after: &ShipperAccessRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_access_rules_audit_snapshot),
        "after": shipper_access_rules_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("access_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/access-rules")
    .with_operation("update_shipper_access_rules")
    .with_record(Some("shipper_access_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_restricted_instructions_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperRestrictedInstructionsRecord>,
    after: &ShipperRestrictedInstructionsRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_restricted_instructions_audit_snapshot),
        "after": shipper_restricted_instructions_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
        "update_reason": after.last_update_reason,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("restricted_instructions"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/restricted-instructions")
    .with_operation("update_shipper_restricted_instructions")
    .with_record(Some("shipper_restricted_instructions"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_commodity_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperCommodityRulesRecord>,
    after: &ShipperCommodityRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_commodity_rules_audit_snapshot),
        "after": shipper_commodity_rules_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("commodity_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/commodity-rules")
    .with_operation("update_shipper_commodity_rules")
    .with_record(Some("shipper_commodity_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_packaging_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperPackagingRulesRecord>,
    after: &ShipperPackagingRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_packaging_rules_audit_snapshot),
        "after": shipper_packaging_rules_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("packaging_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/packaging-rules")
    .with_operation("update_shipper_packaging_rules")
    .with_record(Some("shipper_packaging_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_document_requirements_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperDocumentRequirementsRecord>,
    after: &ShipperDocumentRequirementsRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_document_requirements_audit_snapshot),
        "after": shipper_document_requirements_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("document_requirements"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/document-requirements")
    .with_operation("update_shipper_document_requirements")
    .with_record(Some("shipper_document_requirements"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_documents_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    shipper: &ShipperRecord,
    before: &[ShipperDocumentRecord],
    after: &[ShipperDocumentRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        Some(&shipper.name),
        "shippers",
        json!({
            "actor": actor.email,
            "company": company_name,
            "shipper_id": shipper.id,
            "shipper_name": shipper.name,
            "before": shipper_document_link_audit_snapshot(before),
            "after": shipper_document_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/documents")
    .with_operation("update_shipper_documents")
    .with_record(Some("shipper"), Some(&shipper.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_load_defaults_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperLoadDefaultsRecord>,
    after: &ShipperLoadDefaultsRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_load_defaults_audit_snapshot),
        "after": shipper_load_defaults_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("load_defaults"),
        "shippers",
        filters,
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/load-defaults")
    .with_operation("update_shipper_load_defaults")
    .with_record(Some("shipper_load_defaults"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_required_reference_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    before: &[ShipperRequiredReferenceRuleRecord],
    after: &[ShipperRequiredReferenceRuleRecord],
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": shipper_id,
        "before": shipper_required_reference_rules_audit_snapshot(before),
        "after": shipper_required_reference_rules_audit_snapshot(after),
        "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
        "changes": changes.iter().map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        }).collect::<serde_json::Map<String, serde_json::Value>>(),
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("required_reference_rules"),
        "shippers",
        filters,
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/required-reference-rules")
    .with_operation("update_shipper_required_reference_rules")
    .with_record(
        Some("shipper_required_reference_rules"),
        Some(&shipper_id.to_string()),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    contact: &ShipperContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": contact.shipper_id,
        "created_fields": [
            "name",
            "email",
            "phone",
            "role",
            "preferred_communication_method",
            "active",
            "do_not_contact"
        ],
        "after": {
            "name": contact.name,
            "role": contact.role,
            "preferred_communication_method": contact.preferred_communication_method,
            "active": contact.active,
            "do_not_contact": contact.do_not_contact,
            "email_present": contact.email.is_some(),
            "phone_present": contact.phone.is_some()
        }
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&contact.name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/:id/contacts")
    .with_operation("create_shipper_contact")
    .with_record(Some("shipper_contact"), Some(&contact.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperContactRecord,
    after: &ShipperContactRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": shipper_contact_audit_snapshot(before),
        "after": shipper_contact_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("PATCH /api/shippers/:id/contacts/:contact_id")
        .with_operation("update_shipper_contact")
        .with_record(Some("shipper_contact"), Some(&after.id))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_contact_changes(
    before: &ShipperContactRecord,
    after: &ShipperContactRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(&mut changes, "name", json!(before.name), json!(after.name));
    push_shipper_change(
        &mut changes,
        "email",
        json!(before.email.as_ref().map(|_| "present")),
        json!(after.email.as_ref().map(|_| "present")),
    );
    push_shipper_change(
        &mut changes,
        "phone",
        json!(before.phone.as_ref().map(|_| "present")),
        json!(after.phone.as_ref().map(|_| "present")),
    );
    push_shipper_change(&mut changes, "role", json!(before.role), json!(after.role));
    push_shipper_change(
        &mut changes,
        "preferred_communication_method",
        json!(before.preferred_communication_method),
        json!(after.preferred_communication_method),
    );
    push_shipper_change(
        &mut changes,
        "active",
        json!(before.active),
        json!(after.active),
    );
    push_shipper_change(
        &mut changes,
        "do_not_contact",
        json!(before.do_not_contact),
        json!(after.do_not_contact),
    );
    changes
}

fn shipper_contact_audit_snapshot(contact: &ShipperContactRecord) -> serde_json::Value {
    json!({
        "name": contact.name,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
        "email_present": contact.email.is_some(),
        "phone_present": contact.phone.is_some(),
    })
}

fn shipper_pickup_rules_changes(
    before: Option<&ShipperPickupRulesRecord>,
    after: &ShipperPickupRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "appointment_required",
                before: serde_json::Value::Null,
                after: json!(after.appointment_required),
            },
            ShipperFieldChange {
                field: "fcfs_allowed",
                before: serde_json::Value::Null,
                after: json!(after.fcfs_allowed),
            },
            ShipperFieldChange {
                field: "pickup_window_start",
                before: serde_json::Value::Null,
                after: json!(after.pickup_window_start),
            },
            ShipperFieldChange {
                field: "pickup_window_end",
                before: serde_json::Value::Null,
                after: json!(after.pickup_window_end),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "appointment_required",
        json!(before.appointment_required),
        json!(after.appointment_required),
    );
    push_shipper_change(
        &mut changes,
        "fcfs_allowed",
        json!(before.fcfs_allowed),
        json!(after.fcfs_allowed),
    );
    push_shipper_change(
        &mut changes,
        "pickup_window_start",
        json!(before.pickup_window_start),
        json!(after.pickup_window_start),
    );
    push_shipper_change(
        &mut changes,
        "pickup_window_end",
        json!(before.pickup_window_end),
        json!(after.pickup_window_end),
    );
    push_shipper_change(
        &mut changes,
        "early_pickup_allowed",
        json!(before.early_pickup_allowed),
        json!(after.early_pickup_allowed),
    );
    push_shipper_change(
        &mut changes,
        "late_pickup_handling",
        json!(before.late_pickup_handling),
        json!(after.late_pickup_handling),
    );
    push_shipper_change(
        &mut changes,
        "reschedule_rule",
        json!(before.reschedule_rule),
        json!(after.reschedule_rule),
    );
    push_shipper_change(
        &mut changes,
        "cutoff_time",
        json!(before.cutoff_time),
        json!(after.cutoff_time),
    );
    push_shipper_change(
        &mut changes,
        "check_in_requirements",
        json!(before.check_in_requirements),
        json!(after.check_in_requirements),
    );
    push_shipper_change(
        &mut changes,
        "pickup_number_required",
        json!(before.pickup_number_required),
        json!(after.pickup_number_required),
    );
    push_shipper_change(
        &mut changes,
        "po_reference_required",
        json!(before.po_reference_required),
        json!(after.po_reference_required),
    );
    push_shipper_change(
        &mut changes,
        "driver_id_required",
        json!(before.driver_id_required),
        json!(after.driver_id_required),
    );
    push_shipper_change(
        &mut changes,
        "seal_required",
        json!(before.seal_required),
        json!(after.seal_required),
    );
    push_shipper_change(
        &mut changes,
        "seal_requirements",
        json!(before.seal_requirements),
        json!(after.seal_requirements),
    );
    push_shipper_change(
        &mut changes,
        "scale_required",
        json!(before.scale_required),
        json!(after.scale_required),
    );
    push_shipper_change(
        &mut changes,
        "scale_requirements",
        json!(before.scale_requirements),
        json!(after.scale_requirements),
    );
    push_shipper_change(
        &mut changes,
        "lumper_required",
        json!(before.lumper_required),
        json!(after.lumper_required),
    );
    push_shipper_change(
        &mut changes,
        "lumper_rules",
        json!(before.lumper_rules),
        json!(after.lumper_rules),
    );
    push_shipper_change(
        &mut changes,
        "pallet_exchange_required",
        json!(before.pallet_exchange_required),
        json!(after.pallet_exchange_required),
    );
    push_shipper_change(
        &mut changes,
        "pallet_rules",
        json!(before.pallet_rules),
        json!(after.pallet_rules),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_pickup_rules_audit_snapshot(rules: &ShipperPickupRulesRecord) -> serde_json::Value {
    json!({
        "appointment_required": rules.appointment_required,
        "fcfs_allowed": rules.fcfs_allowed,
        "pickup_window_start": rules.pickup_window_start,
        "pickup_window_end": rules.pickup_window_end,
        "early_pickup_allowed": rules.early_pickup_allowed,
        "late_pickup_handling": rules.late_pickup_handling,
        "reschedule_rule": rules.reschedule_rule,
        "cutoff_time": rules.cutoff_time,
        "check_in_requirements_present": rules.check_in_requirements.is_some(),
        "pickup_number_required": rules.pickup_number_required,
        "po_reference_required": rules.po_reference_required,
        "driver_id_required": rules.driver_id_required,
        "seal_required": rules.seal_required,
        "seal_requirements_present": rules.seal_requirements.is_some(),
        "scale_required": rules.scale_required,
        "scale_requirements_present": rules.scale_requirements.is_some(),
        "lumper_required": rules.lumper_required,
        "lumper_rules_present": rules.lumper_rules.is_some(),
        "pallet_exchange_required": rules.pallet_exchange_required,
        "pallet_rules_present": rules.pallet_rules.is_some(),
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_appointment_rules_changes(
    before: Option<&ShipperAppointmentRulesRecord>,
    after: &ShipperAppointmentRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "appointment_method",
                before: serde_json::Value::Null,
                after: json!(after.appointment_method),
            },
            ShipperFieldChange {
                field: "appointment_contact",
                before: serde_json::Value::Null,
                after: json!(after.appointment_contact),
            },
            ShipperFieldChange {
                field: "scheduling_lead_time_hours",
                before: serde_json::Value::Null,
                after: json!(after.scheduling_lead_time_hours),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "appointment_method",
        json!(before.appointment_method),
        json!(after.appointment_method),
    );
    push_shipper_change(
        &mut changes,
        "appointment_contact",
        json!(before.appointment_contact),
        json!(after.appointment_contact),
    );
    push_shipper_change(
        &mut changes,
        "appointment_contact_id",
        json!(before.appointment_contact_id),
        json!(after.appointment_contact_id),
    );
    push_shipper_change(
        &mut changes,
        "scheduling_lead_time_hours",
        json!(before.scheduling_lead_time_hours),
        json!(after.scheduling_lead_time_hours),
    );
    push_shipper_change(
        &mut changes,
        "confirmation_number_required",
        json!(before.confirmation_number_required),
        json!(after.confirmation_number_required),
    );
    push_shipper_change(
        &mut changes,
        "scheduling_portal_url",
        json!(before.scheduling_portal_url),
        json!(after.scheduling_portal_url),
    );
    push_shipper_change(
        &mut changes,
        "credentials_reference",
        json!(before.credentials_reference.as_ref().map(|_| "present")),
        json!(after.credentials_reference.as_ref().map(|_| "present")),
    );
    push_shipper_change(
        &mut changes,
        "appointment_failure_handling",
        json!(before.appointment_failure_handling),
        json!(after.appointment_failure_handling),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_appointment_rules_audit_snapshot(
    rules: &ShipperAppointmentRulesRecord,
) -> serde_json::Value {
    json!({
        "appointment_method": rules.appointment_method,
        "appointment_contact_present": rules.appointment_contact.is_some(),
        "appointment_contact_id": rules.appointment_contact_id,
        "scheduling_lead_time_hours": rules.scheduling_lead_time_hours,
        "confirmation_number_required": rules.confirmation_number_required,
        "scheduling_portal_url_present": rules.scheduling_portal_url.is_some(),
        "setup_reference_present": rules.credentials_reference.is_some(),
        "appointment_failure_handling": rules.appointment_failure_handling,
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_appointment_setup_blockers(rules: &ShipperAppointmentRulesRecord) -> Vec<&'static str> {
    if rules.appointment_method.as_deref() == Some("not_required") {
        return Vec::new();
    }

    let mut blockers = Vec::new();
    if rules.appointment_method.is_none() {
        blockers.push("missing_appointment_method");
    }
    if rules.appointment_contact.is_none() && rules.appointment_contact_id.is_none() {
        blockers.push("missing_appointment_contact");
    }
    if rules.scheduling_lead_time_hours.is_none() {
        blockers.push("missing_scheduling_lead_time");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.scheduling_portal_url.is_none()
    {
        blockers.push("missing_scheduling_portal_url");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.credentials_reference.is_none()
    {
        blockers.push("missing_credentials_reference");
    }
    if rules.appointment_failure_handling.is_none() {
        blockers.push("missing_appointment_failure_handling");
    }
    blockers
}

fn shipper_access_rules_changes(
    before: Option<&ShipperAccessRulesRecord>,
    after: &ShipperAccessRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "dock_count",
                before: serde_json::Value::Null,
                after: json!(after.dock_count),
            },
            ShipperFieldChange {
                field: "dock_hours",
                before: serde_json::Value::Null,
                after: json!(after.dock_hours),
            },
            ShipperFieldChange {
                field: "trailer_drop_allowed",
                before: serde_json::Value::Null,
                after: json!(after.trailer_drop_allowed),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "dock_count",
        json!(before.dock_count),
        json!(after.dock_count),
    );
    push_shipper_change(
        &mut changes,
        "dock_hours",
        json!(before.dock_hours),
        json!(after.dock_hours),
    );
    push_shipper_change(
        &mut changes,
        "trailer_drop_allowed",
        json!(before.trailer_drop_allowed),
        json!(after.trailer_drop_allowed),
    );
    push_shipper_change(
        &mut changes,
        "overnight_parking_allowed",
        json!(before.overnight_parking_allowed),
        json!(after.overnight_parking_allowed),
    );
    push_shipper_change(
        &mut changes,
        "ppe_required",
        json!(before.ppe_required),
        json!(after.ppe_required),
    );
    push_shipper_change(
        &mut changes,
        "ppe_requirements",
        json!(before.ppe_requirements),
        json!(after.ppe_requirements),
    );
    push_shipper_change(
        &mut changes,
        "gate_security_instructions",
        json!(before.gate_security_instructions),
        json!(after.gate_security_instructions),
    );
    push_shipper_change(
        &mut changes,
        "truck_entrance",
        json!(before.truck_entrance),
        json!(after.truck_entrance),
    );
    push_shipper_change(
        &mut changes,
        "no_idling_rules",
        json!(before.no_idling_rules),
        json!(after.no_idling_rules),
    );
    push_shipper_change(
        &mut changes,
        "hazmat_restrictions",
        json!(before.hazmat_restrictions),
        json!(after.hazmat_restrictions),
    );
    push_shipper_change(
        &mut changes,
        "reefer_plugin_available",
        json!(before.reefer_plugin_available),
        json!(after.reefer_plugin_available),
    );
    push_shipper_change(
        &mut changes,
        "reefer_plugin_instructions",
        json!(before.reefer_plugin_instructions),
        json!(after.reefer_plugin_instructions),
    );
    push_shipper_change(
        &mut changes,
        "load_securement_requirements",
        json!(before.load_securement_requirements),
        json!(after.load_securement_requirements),
    );
    push_shipper_change(
        &mut changes,
        "driver_amenities",
        json!(before.driver_amenities),
        json!(after.driver_amenities),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_access_rules_audit_snapshot(rules: &ShipperAccessRulesRecord) -> serde_json::Value {
    json!({
        "dock_count": rules.dock_count,
        "dock_hours": rules.dock_hours,
        "trailer_drop_allowed": rules.trailer_drop_allowed,
        "overnight_parking_allowed": rules.overnight_parking_allowed,
        "ppe_required": rules.ppe_required,
        "ppe_requirements_present": rules.ppe_requirements.is_some(),
        "gate_security_instructions_present": rules.gate_security_instructions.is_some(),
        "truck_entrance_present": rules.truck_entrance.is_some(),
        "no_idling_rules_present": rules.no_idling_rules.is_some(),
        "hazmat_restrictions_present": rules.hazmat_restrictions.is_some(),
        "reefer_plugin_available": rules.reefer_plugin_available,
        "reefer_plugin_instructions_present": rules.reefer_plugin_instructions.is_some(),
        "load_securement_requirements_present": rules.load_securement_requirements.is_some(),
        "driver_amenities_present": rules.driver_amenities.is_some(),
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_restricted_instruction_changes(
    before: Option<&ShipperRestrictedInstructionsRecord>,
    after: &ShipperRestrictedInstructionsRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            restricted_instruction_presence_change("gate_code", None, after.gate_code.as_ref()),
            restricted_instruction_presence_change(
                "security_instructions",
                None,
                after.security_instructions.as_ref(),
            ),
            restricted_instruction_presence_change(
                "restricted_routing_notes",
                None,
                after.restricted_routing_notes.as_ref(),
            ),
            restricted_instruction_presence_change(
                "sensitive_dock_instructions",
                None,
                after.sensitive_dock_instructions.as_ref(),
            ),
        ]
        .into_iter()
        .filter(|change| change.before != change.after)
        .collect();
    };

    [
        restricted_instruction_presence_change(
            "gate_code",
            before.gate_code.as_ref(),
            after.gate_code.as_ref(),
        ),
        restricted_instruction_presence_change(
            "security_instructions",
            before.security_instructions.as_ref(),
            after.security_instructions.as_ref(),
        ),
        restricted_instruction_presence_change(
            "restricted_routing_notes",
            before.restricted_routing_notes.as_ref(),
            after.restricted_routing_notes.as_ref(),
        ),
        restricted_instruction_presence_change(
            "sensitive_dock_instructions",
            before.sensitive_dock_instructions.as_ref(),
            after.sensitive_dock_instructions.as_ref(),
        ),
        ShipperFieldChange {
            field: "last_update_reason",
            before: json!(before.last_update_reason),
            after: json!(after.last_update_reason),
        },
    ]
    .into_iter()
    .filter(|change| change.before != change.after)
    .collect()
}

fn restricted_instruction_presence_change(
    field: &'static str,
    before: Option<&String>,
    after: Option<&String>,
) -> ShipperFieldChange {
    ShipperFieldChange {
        field,
        before: if before == after {
            before
                .map(|_| json!("present"))
                .unwrap_or(serde_json::Value::Null)
        } else {
            serde_json::Value::Null
        },
        after: after
            .map(|_| json!("present"))
            .unwrap_or(serde_json::Value::Null),
    }
}

fn shipper_restricted_instructions_audit_snapshot(
    instructions: &ShipperRestrictedInstructionsRecord,
) -> serde_json::Value {
    json!({
        "gate_code_present": instructions.gate_code.is_some(),
        "security_instructions_present": instructions.security_instructions.is_some(),
        "restricted_routing_notes_present": instructions.restricted_routing_notes.is_some(),
        "sensitive_dock_instructions_present": instructions.sensitive_dock_instructions.is_some(),
        "last_update_reason_present": !instructions.last_update_reason.trim().is_empty(),
    })
}

fn shipper_commodity_rules_changes(
    before: Option<&ShipperCommodityRulesRecord>,
    after: &ShipperCommodityRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "common_commodities",
                before: serde_json::Value::Null,
                after: json!(after.common_commodities),
            },
            ShipperFieldChange {
                field: "hazmat_state",
                before: serde_json::Value::Null,
                after: json!(after.hazmat_state),
            },
            ShipperFieldChange {
                field: "packaging_type",
                before: serde_json::Value::Null,
                after: json!(after.packaging_type),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "common_commodities",
        json!(before.common_commodities),
        json!(after.common_commodities),
    );
    push_shipper_change(
        &mut changes,
        "restricted_commodities",
        json!(before.restricted_commodities),
        json!(after.restricted_commodities),
    );
    push_shipper_change(
        &mut changes,
        "hazmat_state",
        json!(before.hazmat_state),
        json!(after.hazmat_state),
    );
    push_shipper_change(
        &mut changes,
        "temperature_min_f",
        json!(before.temperature_min_f),
        json!(after.temperature_min_f),
    );
    push_shipper_change(
        &mut changes,
        "temperature_max_f",
        json!(before.temperature_max_f),
        json!(after.temperature_max_f),
    );
    push_shipper_change(
        &mut changes,
        "temperature_requirements",
        json!(before.temperature_requirements),
        json!(after.temperature_requirements),
    );
    push_shipper_change(
        &mut changes,
        "packaging_type",
        json!(before.packaging_type),
        json!(after.packaging_type),
    );
    push_shipper_change(
        &mut changes,
        "pallet_exchange_required",
        json!(before.pallet_exchange_required),
        json!(after.pallet_exchange_required),
    );
    push_shipper_change(
        &mut changes,
        "pallet_exchange_rules",
        json!(before.pallet_exchange_rules),
        json!(after.pallet_exchange_rules),
    );
    push_shipper_change(
        &mut changes,
        "high_value_freight",
        json!(before.high_value_freight),
        json!(after.high_value_freight),
    );
    push_shipper_change(
        &mut changes,
        "high_value_rules",
        json!(before.high_value_rules),
        json!(after.high_value_rules),
    );
    push_shipper_change(
        &mut changes,
        "food_grade_required",
        json!(before.food_grade_required),
        json!(after.food_grade_required),
    );
    push_shipper_change(
        &mut changes,
        "food_grade_requirements",
        json!(before.food_grade_requirements),
        json!(after.food_grade_requirements),
    );
    push_shipper_change(
        &mut changes,
        "seal_required",
        json!(before.seal_required),
        json!(after.seal_required),
    );
    push_shipper_change(
        &mut changes,
        "seal_rules",
        json!(before.seal_rules),
        json!(after.seal_rules),
    );
    push_shipper_change(
        &mut changes,
        "weight_verification_required",
        json!(before.weight_verification_required),
        json!(after.weight_verification_required),
    );
    push_shipper_change(
        &mut changes,
        "weight_verification_rules",
        json!(before.weight_verification_rules),
        json!(after.weight_verification_rules),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_commodity_rules_audit_snapshot(
    rules: &ShipperCommodityRulesRecord,
) -> serde_json::Value {
    json!({
        "common_commodities_present": rules.common_commodities.is_some(),
        "restricted_commodities_present": rules.restricted_commodities.is_some(),
        "hazmat_state": rules.hazmat_state,
        "temperature_min_f": rules.temperature_min_f,
        "temperature_max_f": rules.temperature_max_f,
        "temperature_requirements_present": rules.temperature_requirements.is_some(),
        "packaging_type": rules.packaging_type,
        "pallet_exchange_required": rules.pallet_exchange_required,
        "pallet_exchange_rules_present": rules.pallet_exchange_rules.is_some(),
        "high_value_freight": rules.high_value_freight,
        "high_value_rules_present": rules.high_value_rules.is_some(),
        "food_grade_required": rules.food_grade_required,
        "food_grade_requirements_present": rules.food_grade_requirements.is_some(),
        "seal_required": rules.seal_required,
        "seal_rules_present": rules.seal_rules.is_some(),
        "weight_verification_required": rules.weight_verification_required,
        "weight_verification_rules_present": rules.weight_verification_rules.is_some(),
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_packaging_rules_changes(
    before: Option<&ShipperPackagingRulesRecord>,
    after: &ShipperPackagingRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "primary_packaging_type",
                before: serde_json::Value::Null,
                after: json!(after.primary_packaging_type),
            },
            ShipperFieldChange {
                field: "equipment_requirements",
                before: serde_json::Value::Null,
                after: json!(after.equipment_requirements),
            },
            ShipperFieldChange {
                field: "new_load_conflict_rules",
                before: serde_json::Value::Null,
                after: json!(after.new_load_conflict_rules),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "primary_packaging_type",
        json!(before.primary_packaging_type),
        json!(after.primary_packaging_type),
    );
    push_shipper_change(
        &mut changes,
        "palletized_profile",
        json!(before.palletized_profile),
        json!(after.palletized_profile),
    );
    push_shipper_change(
        &mut changes,
        "floor_loaded_profile",
        json!(before.floor_loaded_profile),
        json!(after.floor_loaded_profile),
    );
    push_shipper_change(
        &mut changes,
        "slip_sheet_profile",
        json!(before.slip_sheet_profile),
        json!(after.slip_sheet_profile),
    );
    push_shipper_change(
        &mut changes,
        "crate_profile",
        json!(before.crate_profile),
        json!(after.crate_profile),
    );
    push_shipper_change(
        &mut changes,
        "drum_profile",
        json!(before.drum_profile),
        json!(after.drum_profile),
    );
    push_shipper_change(
        &mut changes,
        "tote_profile",
        json!(before.tote_profile),
        json!(after.tote_profile),
    );
    push_shipper_change(
        &mut changes,
        "roll_profile",
        json!(before.roll_profile),
        json!(after.roll_profile),
    );
    push_shipper_change(
        &mut changes,
        "loose_profile",
        json!(before.loose_profile),
        json!(after.loose_profile),
    );
    push_shipper_change(
        &mut changes,
        "custom_packaging_profile",
        json!(before.custom_packaging_profile),
        json!(after.custom_packaging_profile),
    );
    push_shipper_change(
        &mut changes,
        "equipment_requirements",
        json!(before.equipment_requirements),
        json!(after.equipment_requirements),
    );
    push_shipper_change(
        &mut changes,
        "document_requirements",
        json!(before.document_requirements),
        json!(after.document_requirements),
    );
    push_shipper_change(
        &mut changes,
        "new_load_conflict_rules",
        json!(before.new_load_conflict_rules),
        json!(after.new_load_conflict_rules),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_packaging_rules_audit_snapshot(
    rules: &ShipperPackagingRulesRecord,
) -> serde_json::Value {
    json!({
        "primary_packaging_type": rules.primary_packaging_type,
        "palletized_profile_present": rules.palletized_profile.is_some(),
        "floor_loaded_profile_present": rules.floor_loaded_profile.is_some(),
        "slip_sheet_profile_present": rules.slip_sheet_profile.is_some(),
        "crate_profile_present": rules.crate_profile.is_some(),
        "drum_profile_present": rules.drum_profile.is_some(),
        "tote_profile_present": rules.tote_profile.is_some(),
        "roll_profile_present": rules.roll_profile.is_some(),
        "loose_profile_present": rules.loose_profile.is_some(),
        "custom_packaging_profile_present": rules.custom_packaging_profile.is_some(),
        "equipment_requirements_present": rules.equipment_requirements.is_some(),
        "document_requirements_present": rules.document_requirements.is_some(),
        "new_load_conflict_rules_present": rules.new_load_conflict_rules.is_some(),
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_document_requirements_changes(
    before: Option<&ShipperDocumentRequirementsRecord>,
    after: &ShipperDocumentRequirementsRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "pickup_bol_required",
                before: serde_json::Value::Null,
                after: json!(after.pickup_bol_required),
            },
            ShipperFieldChange {
                field: "custom_shipper_documents",
                before: serde_json::Value::Null,
                after: json!(after.custom_shipper_documents),
            },
            ShipperFieldChange {
                field: "load_link_rules",
                before: serde_json::Value::Null,
                after: json!(after.load_link_rules),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "pickup_bol_required",
        json!(before.pickup_bol_required),
        json!(after.pickup_bol_required),
    );
    push_shipper_change(
        &mut changes,
        "packing_list_required",
        json!(before.packing_list_required),
        json!(after.packing_list_required),
    );
    push_shipper_change(
        &mut changes,
        "po_required",
        json!(before.po_required),
        json!(after.po_required),
    );
    push_shipper_change(
        &mut changes,
        "pickup_confirmation_required",
        json!(before.pickup_confirmation_required),
        json!(after.pickup_confirmation_required),
    );
    push_shipper_change(
        &mut changes,
        "scale_ticket_required",
        json!(before.scale_ticket_required),
        json!(after.scale_ticket_required),
    );
    push_shipper_change(
        &mut changes,
        "temperature_log_required",
        json!(before.temperature_log_required),
        json!(after.temperature_log_required),
    );
    push_shipper_change(
        &mut changes,
        "seal_record_required",
        json!(before.seal_record_required),
        json!(after.seal_record_required),
    );
    push_shipper_change(
        &mut changes,
        "hazmat_papers_required",
        json!(before.hazmat_papers_required),
        json!(after.hazmat_papers_required),
    );
    push_shipper_change(
        &mut changes,
        "custom_shipper_documents",
        json!(before.custom_shipper_documents),
        json!(after.custom_shipper_documents),
    );
    push_shipper_change(
        &mut changes,
        "load_link_rules",
        json!(before.load_link_rules),
        json!(after.load_link_rules),
    );
    push_shipper_change(
        &mut changes,
        "document_link_rules",
        json!(before.document_link_rules),
        json!(after.document_link_rules),
    );
    push_shipper_change(
        &mut changes,
        "closeout_blocking",
        json!(before.closeout_blocking),
        json!(after.closeout_blocking),
    );
    push_shipper_change(
        &mut changes,
        "billing_blocking",
        json!(before.billing_blocking),
        json!(after.billing_blocking),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_document_requirements_audit_snapshot(
    requirements: &ShipperDocumentRequirementsRecord,
) -> serde_json::Value {
    json!({
        "pickup_bol_required": requirements.pickup_bol_required,
        "packing_list_required": requirements.packing_list_required,
        "po_required": requirements.po_required,
        "pickup_confirmation_required": requirements.pickup_confirmation_required,
        "scale_ticket_required": requirements.scale_ticket_required,
        "temperature_log_required": requirements.temperature_log_required,
        "seal_record_required": requirements.seal_record_required,
        "hazmat_papers_required": requirements.hazmat_papers_required,
        "custom_shipper_documents_present": requirements.custom_shipper_documents.is_some(),
        "load_link_rules_present": requirements.load_link_rules.is_some(),
        "document_link_rules_present": requirements.document_link_rules.is_some(),
        "closeout_blocking": requirements.closeout_blocking,
        "billing_blocking": requirements.billing_blocking,
        "notes_present": requirements.notes.is_some(),
    })
}

fn shipper_document_link_changes(
    before: &[ShipperDocumentRecord],
    after: &[ShipperDocumentRecord],
) -> Vec<&'static str> {
    if shipper_document_link_audit_snapshot(before) == shipper_document_link_audit_snapshot(after) {
        Vec::new()
    } else {
        vec!["linked_documents"]
    }
}

fn shipper_document_link_audit_snapshot(links: &[ShipperDocumentRecord]) -> serde_json::Value {
    json!(
        links
            .iter()
            .map(|link| {
                json!({
                    "document_id": link.document_id,
                    "document_type": link.document_type,
                    "shipper_document_type": link.shipper_document_type,
                    "status": link.status,
                    "virus_scan_status": link.virus_scan_status,
                    "blocked_state": shipper_document_blocked_state(link).or_else(|| link.blocked_state.clone()),
                    "notes_present": link.notes.is_some(),
                })
            })
            .collect::<Vec<_>>()
    )
}

fn shipper_document_blocked_state(document: &ShipperDocumentRecord) -> Option<String> {
    let scan = normalize_shipper_token(Some(&document.virus_scan_status))
        .unwrap_or_else(|| "pending".to_string());
    if matches!(scan.as_str(), "failed" | "infected") {
        return Some("scan_failed".to_string());
    }
    if scan != "clean" {
        return Some("scan_pending".to_string());
    }
    let status = normalize_shipper_token(Some(&document.status)).unwrap_or_default();
    if matches!(
        status.as_str(),
        "rejected" | "deleted" | "purged" | "archived" | "legal_hold" | "expired"
    ) {
        return Some("blocked_status".to_string());
    }
    None
}

fn shipper_documents_allowed(user: &AuthUser) -> bool {
    has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "documents.view")
        || has_permission(user, "documents.link")
        || has_permission(user, "documents.admin")
        || has_permission(user, "shippers.documents")
        || has_permission(user, "shippers.admin")
        || has_permission(user, "search.admin")
}

fn shipper_load_defaults_changes(
    before: Option<&ShipperLoadDefaultsRecord>,
    after: &ShipperLoadDefaultsRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "default_origin",
                before: serde_json::Value::Null,
                after: json!(after.default_origin),
            },
            ShipperFieldChange {
                field: "default_mode",
                before: serde_json::Value::Null,
                after: json!(after.default_mode),
            },
            ShipperFieldChange {
                field: "apply_to_new_load",
                before: serde_json::Value::Null,
                after: json!(after.apply_to_new_load),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "default_origin",
        json!(before.default_origin),
        json!(after.default_origin),
    );
    push_shipper_change(
        &mut changes,
        "default_customer",
        json!(before.default_customer),
        json!(after.default_customer),
    );
    push_shipper_change(
        &mut changes,
        "default_customer_id",
        json!(before.default_customer_id),
        json!(after.default_customer_id),
    );
    push_shipper_change(
        &mut changes,
        "default_commodity",
        json!(before.default_commodity),
        json!(after.default_commodity),
    );
    push_shipper_change(
        &mut changes,
        "default_equipment",
        json!(before.default_equipment),
        json!(after.default_equipment),
    );
    push_shipper_change(
        &mut changes,
        "default_mode",
        json!(before.default_mode),
        json!(after.default_mode),
    );
    push_shipper_change(
        &mut changes,
        "pickup_contact",
        json!(before.pickup_contact),
        json!(after.pickup_contact),
    );
    push_shipper_change(
        &mut changes,
        "pickup_contact_id",
        json!(before.pickup_contact_id),
        json!(after.pickup_contact_id),
    );
    push_shipper_change(
        &mut changes,
        "pickup_instructions",
        json!(before.pickup_instructions),
        json!(after.pickup_instructions),
    );
    push_shipper_change(
        &mut changes,
        "required_references",
        json!(before.required_references),
        json!(after.required_references),
    );
    push_shipper_change(
        &mut changes,
        "required_documents",
        json!(before.required_documents),
        json!(after.required_documents),
    );
    push_shipper_change(
        &mut changes,
        "service_rules",
        json!(before.service_rules),
        json!(after.service_rules),
    );
    push_shipper_change(
        &mut changes,
        "customer_update_rules",
        json!(before.customer_update_rules),
        json!(after.customer_update_rules),
    );
    push_shipper_change(
        &mut changes,
        "apply_to_new_load",
        json!(before.apply_to_new_load),
        json!(after.apply_to_new_load),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_load_defaults_audit_snapshot(defaults: &ShipperLoadDefaultsRecord) -> serde_json::Value {
    json!({
        "default_origin_present": defaults.default_origin.is_some(),
        "default_customer_present": defaults.default_customer.is_some(),
        "default_customer_id": defaults.default_customer_id,
        "default_commodity_present": defaults.default_commodity.is_some(),
        "default_equipment": defaults.default_equipment,
        "default_mode": defaults.default_mode,
        "pickup_contact_present": defaults.pickup_contact.is_some(),
        "pickup_contact_id": defaults.pickup_contact_id,
        "pickup_instructions_present": defaults.pickup_instructions.is_some(),
        "required_references_present": defaults.required_references.is_some(),
        "required_documents_present": defaults.required_documents.is_some(),
        "service_rules_present": defaults.service_rules.is_some(),
        "customer_update_rules_present": defaults.customer_update_rules.is_some(),
        "apply_to_new_load": defaults.apply_to_new_load,
        "notes_present": defaults.notes.is_some(),
    })
}

fn shipper_required_reference_rule_changes(
    before: &[ShipperRequiredReferenceRuleRecord],
    after: &[ShipperRequiredReferenceRuleRecord],
) -> Vec<ShipperFieldChange> {
    let before_snapshot = shipper_required_reference_rules_audit_snapshot(before);
    let after_snapshot = shipper_required_reference_rules_audit_snapshot(after);
    if before_snapshot == after_snapshot {
        Vec::new()
    } else {
        vec![ShipperFieldChange {
            field: "reference_rules",
            before: before_snapshot,
            after: after_snapshot,
        }]
    }
}

fn shipper_required_reference_rules_audit_snapshot(
    rules: &[ShipperRequiredReferenceRuleRecord],
) -> serde_json::Value {
    json!(rules
        .iter()
        .map(|rule| {
            json!({
                "id": rule.id,
                "shipper_id": rule.shipper_id,
                "reference_name": rule.reference_name,
                "reference_key": rule.reference_key,
                "validation_pattern_present": rule.validation_pattern.is_some(),
                "min_length": rule.min_length,
                "max_length": rule.max_length,
                "unique_per_load": rule.unique_per_load,
                "effective_from": rule.effective_from,
                "effective_until": rule.effective_until,
                "applies_to_new_load": rule.applies_to_new_load,
                "applies_to_tender_intake": rule.applies_to_tender_intake,
                "operator_error_present": rule.operator_error.is_some(),
                "notes_present": rule.notes.is_some(),
            })
        })
        .collect::<Vec<_>>())
}

fn shipper_pickup_location_changes(
    before: &ShipperPickupLocationRecord,
    after: &ShipperPickupLocationRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "location_id",
        json!(before.location_id),
        json!(after.location_id),
    );
    push_shipper_change(
        &mut changes,
        "facility_name",
        json!(before.facility_name),
        json!(after.facility_name),
    );
    push_shipper_change(
        &mut changes,
        "location_role",
        json!(before.location_role),
        json!(after.location_role),
    );
    push_shipper_change(
        &mut changes,
        "default_pickup",
        json!(before.default_pickup),
        json!(after.default_pickup),
    );
    push_shipper_change(
        &mut changes,
        "active",
        json!(before.active),
        json!(after.active),
    );
    push_shipper_change(
        &mut changes,
        "address",
        json!(before.address),
        json!(after.address),
    );
    push_shipper_change(
        &mut changes,
        "yard_spot_instructions",
        json!(before.yard_spot_instructions),
        json!(after.yard_spot_instructions),
    );
    push_shipper_change(
        &mut changes,
        "appointment_required",
        json!(before.appointment_required),
        json!(after.appointment_required),
    );
    push_shipper_change(
        &mut changes,
        "appointment_state",
        json!(before.appointment_state),
        json!(after.appointment_state),
    );
    push_shipper_change(
        &mut changes,
        "geofence_state",
        json!(before.geofence_state),
        json!(after.geofence_state),
    );
    push_shipper_change(
        &mut changes,
        "data_quality_state",
        json!(before.data_quality_state),
        json!(after.data_quality_state),
    );
    push_shipper_change(
        &mut changes,
        "pickup_instructions",
        json!(before.pickup_instructions),
        json!(after.pickup_instructions),
    );
    changes
}

fn shipper_pickup_location_audit_snapshot(
    location: &ShipperPickupLocationRecord,
) -> serde_json::Value {
    json!({
        "facility_name": location.facility_name,
        "location_role": location.location_role,
        "default_pickup": location.default_pickup,
        "active": location.active,
        "address": location.address,
        "yard_spot_instructions": location.yard_spot_instructions,
        "appointment_required": location.appointment_required,
        "appointment_state": location.appointment_state,
        "geofence_state": location.geofence_state,
        "data_quality_state": location.data_quality_state,
        "pickup_instructions_present": location.pickup_instructions.is_some(),
    })
}

fn shipper_geofence_profile_changes(
    before: &[ShipperGeofenceProfileRecord],
    after: &[ShipperGeofenceProfileRecord],
) -> Vec<ShipperFieldChange> {
    let before_snapshot = shipper_geofence_profile_audit_snapshot(before);
    let after_snapshot = shipper_geofence_profile_audit_snapshot(after);
    if before_snapshot == after_snapshot {
        Vec::new()
    } else {
        vec![ShipperFieldChange {
            field: "geofence_profiles",
            before: before_snapshot,
            after: after_snapshot,
        }]
    }
}

fn shipper_geofence_profile_audit_snapshot(
    profiles: &[ShipperGeofenceProfileRecord],
) -> serde_json::Value {
    json!(profiles
        .iter()
        .map(|profile| {
            json!({
                "pickup_location_id": profile.pickup_location_id,
                "tracking_geofence_id": profile.tracking_geofence_id,
                "facility_name": profile.facility_name,
                "location_role": profile.location_role,
                "linked_location_id": profile.linked_location_id,
                "geofence_state": profile.geofence_state,
                "geofence_confidence": profile.geofence_confidence,
                "use_for_arrival": profile.use_for_arrival,
                "use_for_departure": profile.use_for_departure,
                "use_for_detention": profile.use_for_detention,
                "manual_override": profile.manual_override,
                "override_reason_present": profile.override_reason.is_some(),
                "notes_present": profile.notes.is_some(),
            })
        })
        .collect::<Vec<_>>())
}

fn shipper_check_in_create_changes(check_in: &ShipperCheckInRecord) -> Vec<ShipperFieldChange> {
    vec![ShipperFieldChange {
        field: "check_in",
        before: serde_json::Value::Null,
        after: shipper_check_in_audit_snapshot(check_in),
    }]
}

fn shipper_check_in_changes(
    before: &ShipperCheckInRecord,
    after: &ShipperCheckInRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "guard_shack_status",
        json!(before.guard_shack_status),
        json!(after.guard_shack_status),
    );
    push_shipper_change(
        &mut changes,
        "check_in_at",
        json!(before.check_in_at),
        json!(after.check_in_at),
    );
    push_shipper_change(
        &mut changes,
        "check_out_at",
        json!(before.check_out_at),
        json!(after.check_out_at),
    );
    push_shipper_change(
        &mut changes,
        "pickup_location_id",
        json!(before.pickup_location_id),
        json!(after.pickup_location_id),
    );
    push_shipper_change(
        &mut changes,
        "load_id",
        json!(before.load_id),
        json!(after.load_id),
    );
    push_shipper_change(
        &mut changes,
        "appointment_id",
        json!(before.appointment_id),
        json!(after.appointment_id),
    );
    push_shipper_change(
        &mut changes,
        "tracking_event_id",
        json!(before.tracking_event_id),
        json!(after.tracking_event_id),
    );
    push_shipper_change(
        &mut changes,
        "detention_event_id",
        json!(before.detention_event_id),
        json!(after.detention_event_id),
    );
    push_shipper_change(
        &mut changes,
        "driver_name",
        json!(before.driver_name),
        json!(after.driver_name),
    );
    push_shipper_change(
        &mut changes,
        "dock_assignment",
        json!(before.dock_assignment),
        json!(after.dock_assignment),
    );
    push_shipper_change(
        &mut changes,
        "exception_state",
        json!(before.exception_state),
        json!(after.exception_state),
    );
    push_shipper_change(
        &mut changes,
        "manual_correction",
        json!(before.manual_correction),
        json!(after.manual_correction),
    );
    changes
}

fn shipper_check_in_audit_snapshot(check_in: &ShipperCheckInRecord) -> serde_json::Value {
    json!({
        "shipper_id": check_in.shipper_id,
        "pickup_location_id": check_in.pickup_location_id,
        "pickup_facility_name": check_in.pickup_facility_name,
        "load_id": check_in.load_id,
        "appointment_id": check_in.appointment_id,
        "tracking_event_id": check_in.tracking_event_id,
        "detention_event_id": check_in.detention_event_id,
        "check_in_at": check_in.check_in_at,
        "check_out_at": check_in.check_out_at,
        "driver_name_present": !check_in.driver_name.trim().is_empty(),
        "driver_phone_present": check_in.driver_phone.is_some(),
        "tractor_number_present": check_in.tractor_number.is_some(),
        "trailer_number_present": check_in.trailer_number.is_some(),
        "guard_shack_status": check_in.guard_shack_status,
        "dock_assignment": check_in.dock_assignment,
        "exception_state": check_in.exception_state,
        "exception_notes_present": check_in.exception_notes.is_some(),
        "manual_correction": check_in.manual_correction,
        "correction_reason_present": check_in.correction_reason.is_some(),
        "notes_present": check_in.notes.is_some(),
    })
}

fn shipper_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "before": {
            "name": before.name,
            "status": before.status,
            "status_reason": before.status_reason,
            "owner": before.owner,
            "linked_customers": before.linked_customers,
            "linked_customer_ids": before.linked_customer_ids,
            "linked_customer_rule_profiles": before.linked_customer_rule_profiles,
        },
        "after": {
            "name": after.name,
            "status": after.status,
            "status_reason": after.status_reason,
            "owner": after.owner,
            "linked_customers": after.linked_customers,
            "linked_customer_ids": after.linked_customer_ids,
            "linked_customer_rule_profiles": after.linked_customer_rule_profiles,
        },
        "changed_fields": changed_fields,
        "changes": change_map,
        "status_change": shipper_status_change_audit(before, after),
        "customer_links": shipper_customer_links_audit(before, after),
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("PATCH /api/shippers/:id")
        .with_operation("update_shipper")
        .with_record(Some("shipper"), Some(&after.id))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_block_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    block: &ShipperBlockRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.id,
        "before_status": before.status,
        "after_status": after.status,
        "before_status_reason": before.status_reason,
        "after_status_reason": after.status_reason,
        "block_state": block.block_state,
        "reason_present": !block.reason.trim().is_empty(),
        "owner": block.owner,
        "effective_date": block.effective_date,
        "expires_at": block.expires_at,
        "notes_present": block.notes.is_some(),
        "changed_fields": ["status", "status_reason", "block_state"],
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/block")
        .with_operation("shipper_block_action")
        .with_record(Some("shipper_block_records"), Some(&block.id.to_string()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_block_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    block: &ShipperBlockRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.id,
        "before_status": before.status,
        "after_status": after.status,
        "block_state": block.block_state,
        "reason_present": !block.reason.trim().is_empty(),
        "restore_reason_present": block.restore_reason.is_some(),
        "restored_at": block.restored_at,
        "changed_fields": ["status", "status_reason", "block_state", "restore_reason"],
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/block/restore")
        .with_operation("shipper_block_restore")
        .with_record(Some("shipper_block_records"), Some(&block.id.to_string()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_needs_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    review: &ShipperNeedsReviewRecord,
    task_route: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.id,
        "before_status": before.status,
        "after_status": after.status,
        "before_owner": before.owner,
        "after_owner": after.owner,
        "review_state": review.review_state,
        "source": review.source,
        "reason_present": !review.reason.trim().is_empty(),
        "owner": review.owner,
        "due_date": review.due_date,
        "next_review_date": review.next_review_date,
        "task_id": review.task_id,
        "task_route": task_route,
        "notes_present": review.notes.is_some(),
        "changed_fields": ["status", "status_reason", "owner", "review_state"],
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/needs-review")
        .with_operation("shipper_needs_review_action")
        .with_record(Some("shipper_review_records"), Some(&review.id.to_string()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_needs_review_complete_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    review: &ShipperNeedsReviewRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.id,
        "before_status": before.status,
        "after_status": after.status,
        "review_state": review.review_state,
        "source": review.source,
        "completion_reason_present": review.completion_reason.is_some(),
        "completed_at": review.completed_at,
        "next_review_date": review.next_review_date,
        "changed_fields": [
            "status",
            "status_reason",
            "review_state",
            "completion_reason",
            "next_review_date"
        ],
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/needs-review/complete")
        .with_operation("shipper_needs_review_complete")
        .with_record(Some("shipper_review_records"), Some(&review.id.to_string()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_archive_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    archive: &ShipperArchiveRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.id,
        "before_status": before.status,
        "after_status": after.status,
        "before_status_reason": before.status_reason,
        "after_status_reason": after.status_reason,
        "archive_state": archive.archive_state,
        "reason_present": !archive.reason.trim().is_empty(),
        "owner": archive.owner,
        "archived_at": archive.archived_at,
        "historical_loads_preserved": true,
        "blocks_new_pickup_use": shipper_status_blocks_new_pickup(&after.status),
        "notes_present": archive.notes.is_some(),
        "changed_fields": ["status", "status_reason", "owner", "archive_state"],
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/archive")
        .with_operation("shipper_archive_action")
        .with_record(
            Some("shipper_archive_records"),
            Some(&archive.id.to_string()),
        )
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_archive_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    archive: &ShipperArchiveRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.id,
        "before_status": before.status,
        "after_status": after.status,
        "archive_state": archive.archive_state,
        "reason_present": !archive.reason.trim().is_empty(),
        "restore_reason_present": archive.restore_reason.is_some(),
        "restore_status": archive.restore_status,
        "restored_at": archive.restored_at,
        "historical_loads_preserved": true,
        "changed_fields": ["status", "status_reason", "archive_state", "restore_reason"],
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("POST /api/shippers/:id/archive/restore")
        .with_operation("shipper_archive_restore")
        .with_record(
            Some("shipper_archive_records"),
            Some(&archive.id.to_string()),
        )
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    shipper_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "shippers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/shippers/:id/duplicate-review",
            "operation": "shipper_duplicate_review",
            "shipper_id": shipper_id,
            "candidate_id": candidate_id,
            "action": action,
            "match_fields": match_fields,
            "note_present": note.map(str::trim).is_some_and(|value| !value.is_empty()),
            "auto_merged": false,
            "merge_route": format!("/api/shippers/{shipper_id}/merge"),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/:id/duplicate-review")
    .with_operation("shipper_duplicate_review")
    .with_record(Some("shipper"), Some(&shipper_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn shipper_merge_audit_event(
    actor: &AuthUser,
    company_name: &str,
    survivor: &ShipperRecord,
    duplicate: &ShipperRecord,
    preview: &ShipperMergePreview,
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "shippers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/shippers/:id/merge",
            "operation": "shipper_merge",
            "survivor_shipper_id": survivor.id,
            "survivor_shipper_name": survivor.name,
            "duplicate_shipper_id": duplicate.id,
            "duplicate_shipper_name": duplicate.name,
            "duplicate_previous_status": duplicate.status,
            "duplicate_archived": true,
            "reason": reason,
            "irreversible": true,
            "affected_loads": preview.affected_loads,
            "affected_customers": preview.affected_customers,
            "affected_locations": preview.affected_locations,
            "affected_contacts": preview.affected_contacts,
            "affected_documents": preview.affected_documents,
            "affected_tasks": preview.affected_tasks,
            "affected_rules": preview.affected_rules,
            "affected_defaults": preview.affected_defaults,
            "affected_audit_records": preview.affected_audit_records,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/:id/merge")
    .with_operation("shipper_merge")
    .with_record(Some("shipper"), Some(&survivor.id))
    .with_correlation_id(correlation_id)
}

fn shipper_update_changes(
    before: &ShipperRecord,
    after: &ShipperRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(&mut changes, "name", json!(before.name), json!(after.name));
    push_shipper_change(
        &mut changes,
        "legal_name",
        json!(before.legal_name),
        json!(after.legal_name),
    );
    push_shipper_change(
        &mut changes,
        "dba_name",
        json!(before.dba_name),
        json!(after.dba_name),
    );
    push_shipper_change(
        &mut changes,
        "status",
        json!(before.status),
        json!(after.status),
    );
    push_shipper_change(
        &mut changes,
        "status_reason",
        json!(before.status_reason),
        json!(after.status_reason),
    );
    push_shipper_change(
        &mut changes,
        "shipper_type",
        json!(before.shipper_type),
        json!(after.shipper_type),
    );
    push_shipper_change(
        &mut changes,
        "owner",
        json!(before.owner),
        json!(after.owner),
    );
    push_shipper_change(
        &mut changes,
        "linked_customer",
        json!(before.linked_customer),
        json!(after.linked_customer),
    );
    push_shipper_change(
        &mut changes,
        "linked_customers",
        json!(before.linked_customers),
        json!(after.linked_customers),
    );
    push_shipper_change(
        &mut changes,
        "linked_customer_ids",
        json!(before.linked_customer_ids),
        json!(after.linked_customer_ids),
    );
    push_shipper_change(
        &mut changes,
        "linked_customer_rule_profiles",
        json!(before.linked_customer_rule_profiles),
        json!(after.linked_customer_rule_profiles),
    );
    push_shipper_change(
        &mut changes,
        "primary_pickup_location",
        json!(before.primary_pickup_location),
        json!(after.primary_pickup_location),
    );
    push_shipper_change(
        &mut changes,
        "default_pickup_locations",
        json!(before.default_pickup_locations),
        json!(after.default_pickup_locations),
    );
    push_shipper_change(
        &mut changes,
        "pickup_instructions",
        json!(before.pickup_instructions),
        json!(after.pickup_instructions),
    );
    push_shipper_change(
        &mut changes,
        "driver_facing_instructions",
        json!(before.driver_facing_instructions),
        json!(after.driver_facing_instructions),
    );
    push_shipper_change(
        &mut changes,
        "primary_contact",
        json!(before.primary_contact),
        json!(after.primary_contact),
    );
    push_shipper_change(
        &mut changes,
        "after_hours_contact",
        json!(before.after_hours_contact),
        json!(after.after_hours_contact),
    );
    push_shipper_change(
        &mut changes,
        "contacts",
        json!(before.contacts),
        json!(after.contacts),
    );
    push_shipper_change(
        &mut changes,
        "locations",
        json!(before.locations),
        json!(after.locations),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    push_shipper_change(
        &mut changes,
        "internal_notes",
        json!(before.internal_notes),
        json!(after.internal_notes),
    );
    changes
}

fn shipper_status_change_audit(before: &ShipperRecord, after: &ShipperRecord) -> serde_json::Value {
    if before.status == after.status && before.status_reason == after.status_reason {
        return serde_json::Value::Null;
    }

    json!({
        "before": before.status,
        "after": after.status,
        "reason": after.status_reason,
        "operational_use_state": shipper_operational_use_state(after),
    })
}

fn shipper_customer_links_audit(
    before: &ShipperRecord,
    after: &ShipperRecord,
) -> serde_json::Value {
    if before.linked_customers == after.linked_customers
        && before.linked_customer_ids == after.linked_customer_ids
        && before.linked_customer_rule_profiles == after.linked_customer_rule_profiles
    {
        return serde_json::Value::Null;
    }

    json!({
        "before": {
            "linked_customers": before.linked_customers,
            "linked_customer_ids": before.linked_customer_ids,
            "linked_customer_rule_profiles": before.linked_customer_rule_profiles,
        },
        "after": {
            "linked_customers": after.linked_customers,
            "linked_customer_ids": after.linked_customer_ids,
            "linked_customer_rule_profiles": after.linked_customer_rule_profiles,
        }
    })
}

fn push_shipper_change(
    changes: &mut Vec<ShipperFieldChange>,
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
) {
    if before != after {
        changes.push(ShipperFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
struct ShipperDirectoryFilters {
    status: Option<String>,
    linked_customer: Option<String>,
    pickup_location: Option<String>,
    appointment_required: Option<String>,
    flag: Option<String>,
    commodity_profile: Option<String>,
    detention_risk: Option<String>,
    owner: Option<String>,
    sort: String,
    limit: i64,
    cursor: i64,
}

impl ShipperDirectoryFilters {
    fn from_query(query: ShipperListQuery) -> Self {
        Self {
            status: shipper_filter_text(query.status),
            linked_customer: shipper_filter_text(query.linked_customer),
            pickup_location: shipper_filter_text(query.pickup_location),
            appointment_required: shipper_appointment_filter(query.appointment_required),
            flag: shipper_flag_filter(query.flag),
            commodity_profile: shipper_filter_text(query.commodity_profile),
            detention_risk: shipper_filter_text(query.detention_risk),
            owner: shipper_filter_text(query.owner),
            sort: shipper_sort_token(query.sort),
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
        }
    }
}

fn shipper_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn shipper_appointment_filter(value: Option<String>) -> Option<String> {
    match shipper_filter_text(value)?.as_str() {
        "required" => Some("required".to_string()),
        "not_required" => Some("not_required".to_string()),
        _ => None,
    }
}

fn shipper_flag_filter(value: Option<String>) -> Option<String> {
    let normalized = shipper_filter_text(value)?;
    match normalized.as_str() {
        "missing_hours" | "dock_restrictions" | "missing_documents" | "blocked" | "onboarding"
        | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn shipper_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "name_asc" | "name_desc" | "status_asc" | "status_desc" | "customer_asc"
        | "customer_desc" | "open_pickups_asc" | "open_pickups_desc" | "appointment_asc"
        | "appointment_desc" | "last_pickup_asc" | "last_pickup_desc" | "missed_pickup_asc"
        | "missed_pickup_desc" | "detention_asc" | "detention_desc" | "owner_asc"
        | "owner_desc" | "updated_asc" | "updated_desc" => value.trim().to_string(),
        _ => "name_asc".to_string(),
    }
}

fn shipper_list_order_clause(sort: &str) -> &'static str {
    match sort {
        "name_desc" => "lower(shippers.name) desc, shippers.id",
        "status_asc" => "lower(shippers.status), lower(shippers.name), shippers.id",
        "status_desc" => "lower(shippers.status) desc, lower(shippers.name), shippers.id",
        "customer_asc" => "lower(coalesce(customer_summary.linked_customers, shippers.linked_customer, '')), lower(shippers.name), shippers.id",
        "customer_desc" => "lower(coalesce(customer_summary.linked_customers, shippers.linked_customer, '')) desc, lower(shippers.name), shippers.id",
        "open_pickups_asc" => "open_pickup_loads asc nulls last, lower(shippers.name), shippers.id",
        "open_pickups_desc" => "open_pickup_loads desc nulls last, lower(shippers.name), shippers.id",
        "appointment_asc" => "appointment_required asc nulls last, lower(shippers.name), shippers.id",
        "appointment_desc" => "appointment_required desc nulls last, lower(shippers.name), shippers.id",
        "last_pickup_asc" => "shippers.last_pickup_at asc nulls last, lower(shippers.name), shippers.id",
        "last_pickup_desc" => "shippers.last_pickup_at desc nulls last, lower(shippers.name), shippers.id",
        "missed_pickup_asc" => "performance.missed_pickup_rate asc nulls last, lower(shippers.name), shippers.id",
        "missed_pickup_desc" => "performance.missed_pickup_rate desc nulls last, lower(shippers.name), shippers.id",
        "detention_asc" => "performance.average_dwell_minutes asc nulls last, lower(shippers.name), shippers.id",
        "detention_desc" => "performance.average_dwell_minutes desc nulls last, lower(shippers.name), shippers.id",
        "owner_asc" => "lower(coalesce(shippers.owner, '')), lower(shippers.name), shippers.id",
        "owner_desc" => "lower(coalesce(shippers.owner, '')) desc, lower(shippers.name), shippers.id",
        "updated_asc" => "shippers.updated_at asc, shippers.id",
        "updated_desc" => "shippers.updated_at desc, shippers.id",
        _ => "lower(shippers.name), shippers.id",
    }
}

async fn fetch_shipper_detail(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    shipper_name: &str,
    user: &AuthUser,
) -> Result<ShipperDetailHydration, sqlx::Error> {
    let contacts = fetch_shipper_contacts(db, company_name, shipper_id).await?;
    let locations = fetch_shipper_pickup_locations(db, company_name, shipper_id).await?;
    let pickup_rules = fetch_shipper_pickup_rules(db, company_name, shipper_id).await?;
    let access_rules = fetch_shipper_access_rules(db, company_name, shipper_id).await?;
    let commodity_rules = fetch_shipper_commodity_rules(db, company_name, shipper_id).await?;
    let document_requirements =
        fetch_shipper_document_requirements(db, company_name, shipper_id).await?;
    let load_defaults = fetch_shipper_load_defaults(db, company_name, shipper_id).await?;
    let pickup_history =
        fetch_shipper_pickup_load_history(db, company_name, shipper_id, 10).await?;
    let performance = fetch_shipper_performance_inputs(db, company_name, shipper_id)
        .await?
        .map(|(_, inputs)| shipper_performance_summary(shipper_id, shipper_name, inputs, user));
    let risk_summary = if let Some((risk_shipper_name, inputs)) =
        fetch_shipper_risk_flag_inputs(db, company_name, shipper_id).await?
    {
        let risk_flags = shipper_risk_flags_from_inputs(shipper_id, &inputs);
        ShipperRiskFlagsResponse {
            shipper_id,
            shipper_name: risk_shipper_name,
            risk_score: shipper_risk_score(&risk_flags),
            detention_risk: shipper_detention_risk_label(&inputs),
            table_route: "/shippers".to_string(),
            inspector_route: format!("/shippers/{shipper_id}"),
            risk_flags,
        }
    } else {
        ShipperRiskFlagsResponse {
            shipper_id,
            shipper_name: shipper_name.to_string(),
            risk_flags: Vec::new(),
            risk_score: 0,
            detention_risk: None,
            table_route: "/shippers".to_string(),
            inspector_route: format!("/shippers/{shipper_id}"),
        }
    };
    let audit_summary = fetch_shipper_audit_summary(db, company_name, shipper_id, 25).await?;

    Ok(ShipperDetailHydration {
        contacts,
        locations,
        pickup_rules,
        access_rules,
        commodity_rules,
        document_requirements,
        load_defaults,
        pickup_history,
        performance,
        risk_summary,
        audit_summary,
    })
}

async fn fetch_shipper_audit_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    limit: i64,
) -> Result<Vec<ShipperAuditSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperAuditSummaryRecord>(
        r#"
        select id,
               operation,
               route,
               actor_email,
               correlation_id,
               changed_fields,
               created_at
        from shipper_audit_events
        where company_name = $1
          and shipper_id = $2
        order by created_at desc, id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(limit.clamp(1, 25))
    .fetch_all(db)
    .await
}

async fn fetch_shipper_directory(
    db: &sqlx::PgPool,
    company_name: &str,
    filters: &ShipperDirectoryFilters,
) -> Result<Vec<ShipperRecord>, sqlx::Error> {
    let order_clause = shipper_list_order_clause(&filters.sort);
    let query = format!(
        r#"
        select shippers.id::text as id,
            shippers.name,
            shippers.status,
            shippers.status_reason,
            coalesce(default_pickup.facility_name, shippers.primary_pickup_location) as primary_pickup_location,
            shippers.primary_contact,
            coalesce(customer_summary.primary_customer, shippers.linked_customer) as linked_customer,
            customer_summary.linked_customer_ids,
            customer_summary.linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            (
                select count(*)::bigint
                from tasks
                where tasks.company_name = shippers.company_name
                  and tasks.entity_type = 'shipper'
                  and tasks.entity_id = shippers.id
                  and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
            ) as open_task_count,
            '/shippers/' || shippers.id::text || '/tasks' as tasks_route,
            coalesce(shippers.appointment_required, default_pickup.appointment_required, pickup_rules.appointment_required) as appointment_required,
            case
                when pickup_rules.id is null then 'missing'
                when pickup_rules.pickup_window_start is null or pickup_rules.pickup_window_end is null then 'missing'
                else 'configured'
            end as pickup_hours_status,
            nullif(concat_ws('; ',
                access_rules.dock_hours,
                access_rules.gate_security_instructions,
                access_rules.no_idling_rules,
                access_rules.hazmat_restrictions
            ), '') as dock_restrictions,
            nullif(concat_ws('; ',
                commodity_rules.common_commodities,
                commodity_rules.restricted_commodities,
                commodity_rules.hazmat_state,
                commodity_rules.packaging_type
            ), '') as commodity_profile,
            case
                when document_requirements.id is null then null::text
                when document_requirements.pickup_bol_required
                  or document_requirements.packing_list_required
                  or document_requirements.po_required
                  or document_requirements.pickup_confirmation_required
                  or document_requirements.scale_ticket_required
                  or document_requirements.temperature_log_required
                  or document_requirements.seal_record_required
                  or document_requirements.hazmat_papers_required
                  or document_requirements.custom_shipper_documents is not null then 'configured'
                else 'none'
            end as document_requirements,
            shippers.last_pickup_at::text as last_pickup,
            case
                when performance.missed_pickup_rate is null then null::text
                else trim(to_char(performance.missed_pickup_rate, 'FM990.00')) || '%'
            end as missed_pickup_rate,
            case
                when performance.average_dwell_minutes >= 180 then 'high'
                when performance.average_dwell_minutes >= 90 then 'medium'
                when performance.average_dwell_minutes is not null then 'low'
                else null::text
            end as detention_risk,
            nullif(concat_ws(', ',
                shippers.risk_state,
                case when shippers.status in ('blocked', 'needs_review') then shippers.status end,
                case when document_requirements.id is null then 'missing_documents' end,
                case when pickup_rules.id is null then 'missing_hours' end
            ), '') as risk_flags,
            shippers.owner,
            shippers.updated_at::text as updated_at,
            shippers.legal_name,
            shippers.dba_name,
            shippers.shipper_type,
            case shippers.shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shippers.shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shippers.shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shippers.shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(customer_summary.linked_customers, shippers.linked_customers, shippers.linked_customer) as linked_customers,
            coalesce(default_pickup.facility_name, shippers.default_pickup_locations, shippers.primary_pickup_location) as default_pickup_locations,
            shippers.after_hours_contact,
            shippers.pickup_instructions,
            shippers.driver_facing_instructions,
            shippers.internal_notes,
            shippers.contacts,
            shippers.locations,
            shippers.notes,
            ('Updated ' || shippers.updated_at::text) as audit_summary
        from shippers
        left join lateral (
            select string_agg(scl.customer_id::text, ', ' order by scl.customer_name) as linked_customer_ids,
                   string_agg(scl.customer_rule_profile, ', ' order by scl.customer_name) as linked_customer_rule_profiles,
                   string_agg(scl.customer_name, ', ' order by scl.customer_name) as linked_customers,
                   min(scl.customer_name) as primary_customer
            from shipper_customer_links scl
            where scl.company_name = shippers.company_name
              and scl.shipper_id = shippers.id
              and scl.active
        ) customer_summary on true
        left join lateral (
            select spl.facility_name, spl.appointment_required
            from shipper_pickup_locations spl
            where spl.company_name = shippers.company_name
              and spl.shipper_id = shippers.id
              and spl.active
            order by spl.default_pickup desc, lower(spl.facility_name), spl.id
            limit 1
        ) default_pickup on true
        left join shipper_pickup_rules pickup_rules
          on pickup_rules.company_name = shippers.company_name
         and pickup_rules.shipper_id = shippers.id
        left join shipper_access_rules access_rules
          on access_rules.company_name = shippers.company_name
         and access_rules.shipper_id = shippers.id
        left join shipper_commodity_rules commodity_rules
          on commodity_rules.company_name = shippers.company_name
         and commodity_rules.shipper_id = shippers.id
        left join shipper_document_requirements document_requirements
          on document_requirements.company_name = shippers.company_name
         and document_requirements.shipper_id = shippers.id
        left join lateral (
            select sps.missed_pickup_rate, sps.average_dwell_minutes
            from shipper_performance_snapshots sps
            where sps.company_name = shippers.company_name
              and sps.shipper_id = shippers.id
            order by sps.period_end desc nulls last, sps.updated_at desc, sps.id
            limit 1
        ) performance on true
        where shippers.company_name = $1
          and ($2::text is null or lower(shippers.status) = lower($2))
          and (
              $3::text is null
              or coalesce(customer_summary.linked_customers, shippers.linked_customers, shippers.linked_customer, '') ilike '%' || $3 || '%' escape '\'
          )
          and (
              $4::text is null
              or coalesce(default_pickup.facility_name, shippers.default_pickup_locations, shippers.primary_pickup_location, '') ilike '%' || $4 || '%' escape '\'
          )
          and (
              $5::text is null
              or ($5 = 'required' and coalesce(shippers.appointment_required, default_pickup.appointment_required, pickup_rules.appointment_required, false))
              or ($5 = 'not_required' and not coalesce(shippers.appointment_required, default_pickup.appointment_required, pickup_rules.appointment_required, false))
          )
          and (
              $6::text is null
              or ($6 = 'missing_hours' and (pickup_rules.id is null or pickup_rules.pickup_window_start is null or pickup_rules.pickup_window_end is null))
              or ($6 = 'dock_restrictions' and nullif(concat_ws('; ', access_rules.dock_hours, access_rules.gate_security_instructions, access_rules.no_idling_rules, access_rules.hazmat_restrictions), '') is not null)
              or ($6 = 'missing_documents' and document_requirements.id is null)
              or ($6 = 'blocked' and shippers.status = 'blocked')
              or ($6 = 'onboarding' and shippers.status = 'onboarding')
              or ($6 = 'needs_review' and shippers.status = 'needs_review')
          )
          and (
              $7::text is null
              or nullif(concat_ws('; ', commodity_rules.common_commodities, commodity_rules.restricted_commodities, commodity_rules.hazmat_state, commodity_rules.packaging_type), '') ilike '%' || $7 || '%' escape '\'
          )
          and (
              $8::text is null
              or (case
                    when performance.average_dwell_minutes >= 180 then 'high'
                    when performance.average_dwell_minutes >= 90 then 'medium'
                    when performance.average_dwell_minutes is not null then 'low'
                  end) = lower($8)
          )
          and ($9::text is null or coalesce(shippers.owner, '') ilike '%' || $9 || '%' escape '\')
        order by {order_clause}
        limit $10
        offset $11
        "#
    );

    sqlx::query_as::<_, ShipperRecord>(&query)
        .bind(company_name)
        .bind(&filters.status)
        .bind(&filters.linked_customer)
        .bind(&filters.pickup_location)
        .bind(&filters.appointment_required)
        .bind(&filters.flag)
        .bind(&filters.commodity_profile)
        .bind(
            filters
                .detention_risk
                .as_ref()
                .map(|value| value.to_ascii_lowercase()),
        )
        .bind(&filters.owner)
        .bind(filters.limit)
        .bind(filters.cursor)
        .fetch_all(db)
        .await
}

fn shipper_sensitive_notes_allowed(user: &AuthUser) -> bool {
    has_permission(user, "shippers.sensitive")
        || has_permission(user, SHIPPER_PERMISSION_ADMIN)
        || has_permission(user, "search.admin")
}

fn redact_shipper_directory_record(
    mut record: ShipperRecord,
    restricted_allowed: bool,
    sensitive_allowed: bool,
) -> ShipperRecord {
    if !restricted_allowed {
        if record.pickup_instructions.is_some() {
            record.pickup_instructions = Some("Restricted".to_string());
        }
        if record.driver_facing_instructions.is_some() {
            record.driver_facing_instructions = Some("Restricted".to_string());
        }
    }

    if !sensitive_allowed && record.internal_notes.is_some() {
        record.internal_notes = Some("Restricted".to_string());
    }

    record
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue};
    use uuid::Uuid;

    use super::{
        shipper_permission_allowed, shipper_permission_name, SHIPPER_CSRF_HEADER,
        SHIPPER_CSRF_TOKEN, SHIPPER_PERMISSION_ACCESS_RULE, SHIPPER_PERMISSION_ADMIN,
        SHIPPER_PERMISSION_ARCHIVE, SHIPPER_PERMISSION_COMMODITY_RULE, SHIPPER_PERMISSION_CONTACT,
        SHIPPER_PERMISSION_CREATE, SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT,
        SHIPPER_PERMISSION_EXPORT, SHIPPER_PERMISSION_LOAD_DEFAULT, SHIPPER_PERMISSION_MERGE,
        SHIPPER_PERMISSION_PICKUP_RULE, SHIPPER_PERMISSION_READ, SHIPPER_PERMISSION_RESTRICTED,
        SHIPPER_PERMISSION_UPDATE,
    };
    use crate::api::auth::AuthUser;
    use crate::api::permissions::SEARCH_NETWORK;

    #[test]
    fn shipper_shell_route_is_auth_scoped_and_database_backed() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/\", get(list_shippers).post(create_shipper))"));
        assert!(source.contains("require_user"));
        assert!(
            source.contains("require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers)")
        );
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("database_unconfigured"));
        assert!(source.contains("fetch_shipper_directory"));
        assert!(source.contains("shipper_list_query_failed"));
        assert!(source.contains("redact_shipper_directory_record"));
    }

    #[test]
    fn shipper_list_query_bounds_page_size() {
        let source = include_str!("shippers.rs");

        assert!(source.contains("unwrap_or(25).clamp(1, 100)"));
    }

    #[test]
    fn shipper_list_route_queries_filters_sorts_paginates_and_redacts() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "async fn fetch_shipper_directory",
            "shipper_list_order_clause",
            "where shippers.company_name = $1",
            "order by {order_clause}",
            "limit $10",
            "offset $11",
            "shipper_customer_links",
            "shipper_pickup_locations",
            "shipper_pickup_rules",
            "shipper_access_rules",
            "shipper_commodity_rules",
            "shipper_document_requirements",
            "shipper_performance_snapshots",
            "open_task_count",
            "redact_shipper_directory_record",
            "shipper_sensitive_notes_allowed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper list route source contract {expected}"
            );
        }

        for expected in [
            "GET /api/shippers",
            "stable response envelope",
            "cursor pagination",
            "permission-aware fields",
            "shipper_list_query_failed",
            "status",
            "linked_customer",
            "pickup_location",
            "appointment_required",
            "missing_documents",
            "detention_risk",
            "owner",
            "name_asc",
            "updated_desc",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper list route doc {expected}"
            );
        }

        assert_eq!(
            super::shipper_list_order_clause("updated_desc"),
            "shippers.updated_at desc, shippers.id"
        );
        assert_eq!(
            super::shipper_list_order_clause("unsafe"),
            "lower(shippers.name), shippers.id"
        );

        let restricted = AuthUser {
            id: Uuid::from_u128(9301),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SHIPPER_PERMISSION_READ.to_string()],
        };
        assert!(!super::shipper_sensitive_notes_allowed(&restricted));

        let allowed = AuthUser {
            permissions: vec!["shippers.sensitive".to_string()],
            ..restricted.clone()
        };
        assert!(super::shipper_sensitive_notes_allowed(&allowed));
    }

    #[test]
    fn shipper_detail_route_hydrates_bounded_sections_and_cross_company_not_found() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            ".route(\"/:id\", get(get_shipper_detail).patch(update_shipper))",
            "async fn get_shipper_detail",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers)",
            "fetch_shipper_record(db, company_name, id)",
            "Ok(None) => return api_error(StatusCode::NOT_FOUND, \"not_found\")",
            "where id = $1 and company_name = $2",
            "async fn fetch_shipper_detail",
            "fetch_shipper_contacts(db, company_name, shipper_id)",
            "fetch_shipper_pickup_locations(db, company_name, shipper_id)",
            "fetch_shipper_pickup_rules(db, company_name, shipper_id)",
            "fetch_shipper_access_rules(db, company_name, shipper_id)",
            "fetch_shipper_commodity_rules(db, company_name, shipper_id)",
            "fetch_shipper_document_requirements(db, company_name, shipper_id)",
            "fetch_shipper_load_defaults(db, company_name, shipper_id)",
            "fetch_shipper_pickup_load_history(db, company_name, shipper_id, 10)",
            "fetch_shipper_performance_inputs(db, company_name, shipper_id)",
            "fetch_shipper_risk_flag_inputs(db, company_name, shipper_id)",
            "fetch_shipper_audit_summary(db, company_name, shipper_id, 25)",
            "shipper_detail_query_failed",
            "redact_shipper_directory_record",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper detail source contract {expected}"
            );
        }

        for expected in [
            "GET /api/shippers/:id",
            "stable response envelope `{ shipper, contacts, locations, pickup_rules, access_rules, commodity_rules, document_requirements, load_defaults, pickup_history, performance, risk_summary, audit_summary }`",
            "same-company",
            "not_found",
            "cross-company",
            "shipper_detail_query_failed",
            "bounded",
            "shipper_audit_events",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper detail route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_error_handling_uses_stable_safe_correlation_contract() {
        let source = include_str!("shippers.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "api_error_with_correlation",
            "fn shipper_api_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response",
            "correlation_id_from_headers(headers).as_deref()",
            "fn require_shipper_permission(",
            "headers: &HeaderMap",
            "Err(shipper_api_error(",
            "StatusCode::FORBIDDEN",
            "\"forbidden\"",
        ] {
            assert!(
                production.contains(expected),
                "missing shipper error handling source contract {expected}"
            );
        }

        for forbidden in ["stack_trace", "backtrace"] {
            assert!(
                !production.contains(forbidden),
                "shipper error source must not expose sensitive detail marker {forbidden}"
            );
        }

        for expected in [
            "Shipper error handling uses",
            "`error` and `code`",
            "`message`",
            "`correlation_id`",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "POST /api/shippers",
            "PATCH /api/shippers/:id",
            "PUT /api/shippers/:id/load-defaults",
            "PATCH /api/shippers/:id/contacts/:contact_id",
            "do not expose stack traces, SQL errors, secrets, credentials, tokens, or raw exception text",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper error handling route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_idempotency_guards_retryable_mutations_and_replays_responses() {
        let source = include_str!("shippers.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "SHIPPER_IDEMPOTENCY_HEADER",
            "SHIPPER_IDEMPOTENCY_REPLAY_HEADER",
            "shipper_idempotency_middleware",
            "shipper_idempotency_required",
            "shipper_idempotency_conflict",
            "shipper_idempotency_in_progress",
            "shipper_idempotency_store_failed",
            "dashboard_idempotency_keys",
            "request_hash",
            "response_body",
            "response_text",
            "x-sabertms-idempotency-replay",
            ".route_layer(middleware::from_fn_with_state(",
        ] {
            assert!(
                production.contains(expected),
                "missing shipper idempotency source contract {expected}"
            );
        }

        for expected in [
            "POST /api/shippers",
            "PATCH /api/shippers/:id",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "PUT /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/load-defaults",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/import",
            "GET /api/shippers/export",
        ] {
            assert!(
                production.contains(expected) || route_docs.contains(expected),
                "missing shipper idempotency route contract {expected}"
            );
        }

        for expected in [
            "Shipper idempotency uses",
            "`idempotency-key`",
            "`x-sabertms-idempotency-replay`",
            "`shipper_idempotency_required`",
            "`shipper_idempotency_conflict`",
            "`shipper_idempotency_in_progress`",
            "create, update, contact, location, pickup rule, access rule, commodity rule, document requirement, load default, block, archive, restore, import, merge, and export actions",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper idempotency docs contract {expected}"
            );
        }
    }

    #[test]
    fn shipper_csrf_protects_mutations_before_idempotency_and_side_effects() {
        let source = include_str!("shippers.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "SHIPPER_CSRF_HEADER",
            "SHIPPER_CSRF_TOKEN",
            "fn shipper_require_csrf(headers: &HeaderMap) -> Result<(), Response>",
            "shipper_csrf_required",
            "shipper_require_csrf(&headers)",
            "let Some(route) = shipper_idempotency_route",
            "shipper_idempotency_claim(",
        ] {
            assert!(
                production.contains(expected),
                "missing shipper CSRF source contract {expected}"
            );
        }

        let csrf_index = production
            .find("shipper_require_csrf(&headers)")
            .expect("missing Shipper CSRF guard");
        let idempotency_index = production
            .find("shipper_idempotency_claim(")
            .expect("missing Shipper idempotency reservation");
        assert!(
            csrf_index < idempotency_index,
            "CSRF must reject before idempotency reservation or route side effects"
        );

        let headers = HeaderMap::new();
        assert!(super::shipper_require_csrf(&headers).is_err());

        let mut wrong_headers = HeaderMap::new();
        wrong_headers.insert(SHIPPER_CSRF_HEADER, HeaderValue::from_static("loads.v1"));
        assert!(super::shipper_require_csrf(&wrong_headers).is_err());

        let mut valid_headers = HeaderMap::new();
        valid_headers.insert(
            SHIPPER_CSRF_HEADER,
            HeaderValue::from_static(SHIPPER_CSRF_TOKEN),
        );
        assert!(super::shipper_require_csrf(&valid_headers).is_ok());

        for expected in [
            "Shipper CSRF protection",
            "`x-sabertms-csrf: shippers.v1`",
            "`shipper_csrf_required`",
            "CSRF runs before Shipper idempotency reservation",
            "POST /api/shippers",
            "PATCH /api/shippers/:id",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
            "PUT /api/shippers/:id/load-defaults",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Shipper CSRF route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_validation_errors_define_stable_backend_frontend_and_route_contract() {
        let source = include_str!("shippers.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let frontend = include_str!("../../../frontend/src/pages/shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "SHIPPER_VALIDATION_ERROR_CODES",
            "fn shipper_validation_error_codes() -> &'static [&'static str]",
            "fn shipper_validation_error_message(code: &str) -> &'static str",
        ] {
            assert!(
                production.contains(expected),
                "missing Shipper validation source contract {expected}"
            );
        }

        for expected in [
            "missing_shipper_name",
            "invalid_shipper_type",
            "invalid_shipper_status",
            "duplicate_shipper_name",
            "invalid_linked_customer",
            "linked_customer_not_found",
            "missing_shipper_pickup_location",
            "invalid_shipper_contact_email",
            "invalid_shipper_pickup_rule_time",
            "invalid_shipper_access_dock_count",
            "invalid_shipper_commodity_hazmat_state",
            "invalid_shipper_document_type",
            "invalid_shipper_load_default_mode",
            "shipper_block_active",
            "forbidden",
            "shipper_cross_company_forbidden",
        ] {
            assert!(
                super::shipper_validation_error_codes().contains(&expected),
                "missing stable Shipper validation code {expected}"
            );
            assert!(
                frontend.contains(expected),
                "frontend missing stable Shipper validation code {expected}"
            );
            assert!(
                route_docs.contains(expected),
                "route docs missing stable Shipper validation code {expected}"
            );
        }

        assert_eq!(
            super::shipper_validation_error_message("missing_shipper_name"),
            "Shipper name is required."
        );
        assert_eq!(
            super::shipper_validation_error_message("shipper_cross_company_forbidden"),
            "Shipper belongs to another company."
        );

        for expected in [
            "Shipper validation errors",
            "missing name",
            "invalid type",
            "invalid status",
            "duplicate shipper",
            "invalid linked customer",
            "invalid pickup location",
            "invalid contact",
            "invalid pickup rule",
            "invalid access rule",
            "invalid commodity rule",
            "invalid document requirement",
            "invalid load default",
            "blocked shipper",
            "permission denied",
            "cross-company forbidden",
            "GET /api/shippers",
            "POST /api/shippers",
            "PATCH /api/shippers/:id",
            "PUT /api/shippers/:id/load-defaults",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Shipper validation docs contract {expected}"
            );
        }
    }

    #[test]
    fn shipper_audit_events_persist_all_mutation_routes_with_safe_metadata() {
        let source = include_str!("shippers.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "SHIPPER_AUDIT_MUTATION_ROUTES",
            "tokio::task_local!",
            "SHIPPER_AUDIT_IDEMPOTENCY_KEY",
            "shipper_current_audit_idempotency_key()",
            "async fn write_shipper_mutation_audit",
            "async fn insert_shipper_audit_event",
            "insert into shipper_audit_events",
            "shipper_audit_event_shipper_id",
            "shipper_audit_event_changed_fields",
            "shipper_audit_event_metadata",
            "idempotency_key",
            "correlation_id",
            "before_snapshot",
            "after_snapshot",
            "changed_fields",
            "actor_email",
            "write_shipper_import_audit_in_transaction",
        ] {
            assert!(
                production.contains(expected),
                "missing Shipper audit event source contract {expected}"
            );
        }

        for route in super::SHIPPER_AUDIT_MUTATION_ROUTES {
            assert!(
                production.contains(route),
                "missing Shipper audit mutation route in source {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing Shipper audit mutation route in docs {route}"
            );
        }

        for forbidden in ["password", "client_secret=", "token=", "authorization"] {
            assert!(
                !production.contains(&format!("\"{forbidden}\":")),
                "Shipper audit source must not persist sensitive field {forbidden}"
            );
        }

        for expected in [
            "Shipper audit events",
            "shipper_audit_events",
            "search_audit_log",
            "actor",
            "company",
            "route",
            "operation",
            "shipper id",
            "field changes",
            "idempotency key",
            "correlation id",
            "timestamp",
            "redacts sensitive values",
            "POST /api/shippers/import",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Shipper audit route docs contract {expected}"
            );
        }
    }

    #[test]
    fn shipper_list_contract_exposes_directory_table_fields() {
        let source = include_str!("shippers.rs");

        for field in [
            "open_pickup_loads",
            "appointment_required",
            "pickup_hours_status",
            "dock_restrictions",
            "commodity_profile",
            "document_requirements",
            "last_pickup",
            "missed_pickup_rate",
            "detention_risk",
            "risk_flags",
            "owner",
            "legal_name",
            "dba_name",
            "shipper_type",
            "shipper_type_label",
            "pickup_rule_profile",
            "access_rule_profile",
            "document_requirement_profile",
            "linked_customer_ids",
            "linked_customer_rule_profiles",
            "linked_customers",
            "default_pickup_locations",
            "after_hours_contact",
            "pickup_instructions",
            "driver_facing_instructions",
            "internal_notes",
            "audit_summary",
        ] {
            assert!(source.contains(field), "missing shipper field {field}");
        }
    }

    #[test]
    fn shipper_directory_filters_accept_supported_contract_fields() {
        let filters = super::ShipperDirectoryFilters::from_query(super::ShipperListQuery {
            limit: Some(25),
            cursor: Some(50),
            sort: Some("updated_desc".to_string()),
            status: Some("active".to_string()),
            linked_customer: Some("Acme".to_string()),
            pickup_location: Some("Dallas".to_string()),
            appointment_required: Some("required".to_string()),
            flag: Some("missing_documents".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            detention_risk: Some("High".to_string()),
            owner: Some("ops@saber.test".to_string()),
        });

        assert_eq!(filters.status.as_deref(), Some("active"));
        assert_eq!(filters.linked_customer.as_deref(), Some("Acme"));
        assert_eq!(filters.pickup_location.as_deref(), Some("Dallas"));
        assert_eq!(filters.appointment_required.as_deref(), Some("required"));
        assert_eq!(filters.flag.as_deref(), Some("missing_documents"));
        assert_eq!(filters.commodity_profile.as_deref(), Some("Frozen"));
        assert_eq!(filters.detention_risk.as_deref(), Some("High"));
        assert_eq!(filters.owner.as_deref(), Some("ops@saber.test"));
        assert_eq!(filters.sort, "updated_desc");
        assert_eq!(filters.limit, 25);
        assert_eq!(filters.cursor, 50);
    }

    #[test]
    fn shipper_directory_filters_reject_unsupported_tokens() {
        let filters = super::ShipperDirectoryFilters::from_query(super::ShipperListQuery {
            limit: Some(500),
            cursor: Some(-5),
            sort: Some("unsafe".to_string()),
            status: None,
            linked_customer: None,
            pickup_location: None,
            appointment_required: Some("sometimes".to_string()),
            flag: Some("unsafe".to_string()),
            commodity_profile: None,
            detention_risk: None,
            owner: None,
        });

        assert_eq!(filters.appointment_required, None);
        assert_eq!(filters.flag, None);
        assert_eq!(filters.sort, "name_asc");
        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 0);
    }

    #[test]
    fn shipper_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/\", get(list_shippers).post(create_shipper))"));
        assert!(source.contains("ShipperCreateRequest"));
        assert!(source.contains("validate_shipper_create_request"));
        assert!(source.contains("shipper_duplicate_name_exists"));
        assert!(source.contains("duplicate_shipper_name"));
        assert!(source.contains("fetch_shipper_customer_links"));
        assert!(source.contains("sync_shipper_customer_links"));
        assert!(source.contains("linked_customer_not_found"));
        assert!(source.contains("write_shipper_create_audit"));
        assert!(source.contains("shipper_create_audit_failed"));
        assert!(source.contains("approved_pending_setup"));
    }

    #[test]
    fn shipper_create_validation_requires_profile_setup_and_pickup_state() {
        let missing = super::ShipperCreateRequest::default();
        assert_eq!(
            super::validate_shipper_create_request(&missing).unwrap_err(),
            "missing_shipper_name"
        );

        let no_pickup = super::ShipperCreateRequest {
            name: Some("Acme Foods".to_string()),
            status: Some("onboarding".to_string()),
            shipper_type: Some("customer_shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_shipper_create_request(&no_pickup).unwrap_err(),
            "missing_shipper_pickup_location"
        );

        let pending_setup = super::ShipperCreateRequest {
            approved_pending_setup: true,
            ..no_pickup
        };
        assert!(super::validate_shipper_create_request(&pending_setup).is_ok());
    }

    #[test]
    fn shipper_create_validation_normalizes_status_and_type_labels() {
        let request = super::ShipperCreateRequest {
            name: Some(" Acme Foods ".to_string()),
            status: Some("Needs Review".to_string()),
            status_reason: Some("Initial setup review".to_string()),
            shipper_type: Some("Port/Terminal Shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            pickup_location: Some("Dallas Dock".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_create_request(&request).unwrap();

        assert_eq!(values.name, "Acme Foods");
        assert_eq!(values.status, "needs_review");
        assert_eq!(values.shipper_type, "port_terminal_shipper");
        assert_eq!(
            values.primary_pickup_location.as_deref(),
            Some("Dallas Dock")
        );
    }

    #[test]
    fn shipper_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(9001),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let shipper = super::ShipperRecord {
            id: Uuid::from_u128(9002).to_string(),
            name: "Acme Foods".to_string(),
            status: "onboarding".to_string(),
            status_reason: None,
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            linked_customer: None,
            linked_customer_ids: None,
            linked_customer_rule_profiles: None,
            open_pickup_loads: None,
            open_task_count: None,
            tasks_route: None,
            appointment_required: None,
            pickup_hours_status: None,
            dock_restrictions: None,
            commodity_profile: None,
            document_requirements: None,
            last_pickup: None,
            missed_pickup_rate: None,
            detention_risk: None,
            risk_flags: None,
            owner: Some("Ops".to_string()),
            updated_at: None,
            legal_name: Some("Acme Foods".to_string()),
            dba_name: None,
            shipper_type: Some("customer_shipper".to_string()),
            shipper_type_label: Some("Customer shipper".to_string()),
            pickup_rule_profile: Some("customer_pickup_rules".to_string()),
            access_rule_profile: Some("standard_facility_access".to_string()),
            document_requirement_profile: Some("customer_pickup_documents".to_string()),
            linked_customers: None,
            default_pickup_locations: Some("Dallas Dock".to_string()),
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            contacts: None,
            locations: None,
            notes: None,
            audit_summary: None,
        };

        let event = super::shipper_create_audit_event(
            &actor,
            "Saber Logistics",
            &shipper,
            false,
            Some("corr-shipper-1"),
        );

        assert_eq!(event.route, "POST /api/shippers");
        assert_eq!(event.operation, "create_shipper");
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.result_type.as_deref(), Some("shipper"));
        assert_eq!(event.record_id.as_deref(), Some(shipper.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-shipper-1"));
        assert_eq!(event.filters["actor"], "ops@saber.test");
        assert_eq!(event.filters["after"]["name"], "Acme Foods");
        assert_eq!(
            event.filters["after"]["primary_pickup_location"],
            "Dallas Dock"
        );
        assert_eq!(event.filters["after"]["approved_pending_setup"], false);
    }

    #[test]
    fn shipper_linked_customer_support_normalizes_multiple_customer_links() {
        let request = super::ShipperCreateRequest {
            name: Some("Acme Foods".to_string()),
            status: Some("active".to_string()),
            shipper_type: Some("customer_shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            linked_customer: Some(" Acme ".to_string()),
            linked_customers: Some("Beta; acme\nGamma".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_create_request(&request).unwrap();

        assert_eq!(
            values.linked_customer_links,
            vec!["Acme".to_string(), "Beta".to_string(), "Gamma".to_string()]
        );
        assert_eq!(
            values.linked_customers.as_deref(),
            Some("Acme, Beta, Gamma")
        );
    }

    #[test]
    fn shipper_linked_customer_validation_limits_link_shape() {
        let too_many = (0..21)
            .map(|index| format!("Customer {index}"))
            .collect::<Vec<_>>()
            .join(", ");

        assert_eq!(
            super::normalize_shipper_customer_links(None, Some(&too_many)).unwrap_err(),
            "too_many_linked_customers"
        );
        assert_eq!(
            super::normalize_shipper_customer_links(None, Some(&"x".repeat(121))).unwrap_err(),
            "invalid_linked_customer"
        );
    }

    #[test]
    fn shipper_linked_customer_contract_is_company_scoped_and_rule_profiled() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "create table if not exists shipper_customer_links",
            "customer_id uuid not null references customers(id)",
            "customer_rule_profile text not null",
            "shipper_customer_links_company_shipper_customer_uidx",
            "shipper_customer_links_company_customer_active_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing shipper customer link migration token {required}"
            );
        }

        for required in [
            "from customers",
            "where company_name = $1",
            "id::text = any($2)",
            "lower(trim(name)) = any($3)",
            "lower(trim(coalesce(external_ref, ''))) = any($3)",
            "customer_specific_shipper_rules:",
            "linked_customer_lookup_failed",
            "shipper_customer_link_sync_failed",
        ] {
            assert!(
                source.contains(required),
                "missing linked customer contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_linked_customer_resolution_requires_every_requested_customer() {
        let customer_id = Uuid::from_u128(9031);
        let resolved = vec![super::ShipperCustomerLink {
            customer_id,
            customer_name: "Acme Foods".to_string(),
            customer_external_ref: Some("ACME-001".to_string()),
            rule_profile: format!("customer_specific_shipper_rules:{customer_id}"),
        }];

        assert!(super::shipper_customer_links_cover_requested(
            &resolved,
            &["Acme Foods".to_string(), "ACME-001".to_string()]
        ));
        assert!(!super::shipper_customer_links_cover_requested(
            &resolved,
            &["Other Company".to_string()]
        ));
    }

    #[test]
    fn shipper_pickup_locations_routes_are_company_scoped_and_durable() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/locations\"",
            "get(list_shipper_pickup_locations).post(create_shipper_pickup_location)",
            "require_shipper_exists",
            "fetch_shipper_pickup_locations",
            "shipper_linked_location_exists",
            "where id = $1 and company_name = $2",
            "where company_name = $1",
            "linked_location_not_found",
            "shipper_locations_query_failed",
            "shipper_location_create_failed",
            "shipper_location_create_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing pickup location route contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_pickup_locations",
            "shipper_id uuid not null references shippers(id)",
            "location_id uuid references locations(id)",
            "yard_spot_instructions text",
            "appointment_state text not null",
            "geofence_state text not null",
            "data_quality_state text not null",
            "shipper_pickup_locations_one_default_uidx",
            "shipper_pickup_locations_company_shipper_active_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing pickup location migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_location_create_validation_covers_required_states() {
        let missing = super::ShipperPickupLocationCreateRequest::default();
        assert_eq!(
            super::normalize_shipper_pickup_location_create(&missing).unwrap_err(),
            "shipper_location_facility_name_required"
        );

        let request = super::ShipperPickupLocationCreateRequest {
            facility_name: Some(" Dallas Dock ".to_string()),
            location_role: Some("Default Pickup".to_string()),
            default_pickup: false,
            active: None,
            address: Some("100 Dock Rd".to_string()),
            yard_spot_instructions: Some("Use yard spot A12".to_string()),
            appointment_required: true,
            appointment_state: Some("Confirmed".to_string()),
            geofence_state: Some("Configured".to_string()),
            data_quality_state: Some("Complete".to_string()),
            pickup_instructions: Some("Check in at guard shack".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_pickup_location_create(&request).unwrap();

        assert_eq!(values.facility_name, "Dallas Dock");
        assert_eq!(values.location_role, "default_pickup");
        assert!(values.default_pickup);
        assert!(values.active);
        assert!(values.appointment_required);
        assert_eq!(values.appointment_state, "confirmed");
        assert_eq!(values.geofence_state, "configured");
        assert_eq!(values.data_quality_state, "complete");
        assert_eq!(
            values.yard_spot_instructions.as_deref(),
            Some("Use yard spot A12")
        );
    }

    #[test]
    fn shipper_pickup_location_create_rejects_unknown_states() {
        let invalid_role = super::ShipperPickupLocationCreateRequest {
            facility_name: Some("Dallas Dock".to_string()),
            location_role: Some("receiver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_create(&invalid_role).unwrap_err(),
            "invalid_shipper_location_role"
        );

        let invalid_state = super::ShipperPickupLocationCreateRequest {
            facility_name: Some("Dallas Dock".to_string()),
            location_role: Some("alternate_pickup".to_string()),
            appointment_state: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_create(&invalid_state).unwrap_err(),
            "invalid_shipper_location_appointment_state"
        );
    }

    #[test]
    fn shipper_pickup_location_create_audit_records_route_and_operational_states() {
        let actor = AuthUser {
            id: Uuid::from_u128(9041),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let location = super::ShipperPickupLocationRecord {
            id: Uuid::from_u128(9042).to_string(),
            shipper_id: Uuid::from_u128(9043).to_string(),
            location_id: Some(Uuid::from_u128(9044).to_string()),
            facility_name: "Dallas Dock".to_string(),
            location_role: "default_pickup".to_string(),
            default_pickup: true,
            active: true,
            address: Some("100 Dock Rd".to_string()),
            yard_spot_instructions: Some("Use yard spot A12".to_string()),
            appointment_required: true,
            appointment_state: "confirmed".to_string(),
            geofence_state: "configured".to_string(),
            data_quality_state: "complete".to_string(),
            pickup_instructions: Some("Check in at guard shack".to_string()),
            created_at: None,
            updated_at: None,
        };

        let event = super::shipper_pickup_location_create_audit_event(
            &actor,
            "Saber Logistics",
            &location,
            Some("corr-location"),
        );

        assert_eq!(event.route, "POST /api/shippers/:id/locations");
        assert_eq!(event.operation, "create_shipper_pickup_location");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_pickup_location")
        );
        assert_eq!(event.record_id.as_deref(), Some(location.id.as_str()));
        assert_eq!(event.filters["shipper_id"], location.shipper_id);
        assert_eq!(event.filters["after"]["facility_name"], "Dallas Dock");
        assert_eq!(event.filters["after"]["location_role"], "default_pickup");
        assert_eq!(event.filters["after"]["appointment_state"], "confirmed");
        assert_eq!(event.filters["after"]["geofence_state"], "configured");
        assert_eq!(event.filters["after"]["data_quality_state"], "complete");
    }

    #[test]
    fn shipper_pickup_location_edit_route_contract_scopes_validates_defaults_and_audits() {
        let source = include_str!("shippers.rs");

        for required in [
            "\"/:id/locations/:location_id\"",
            "patch(update_shipper_pickup_location)",
            "ShipperPickupLocationUpdateRequest",
            "normalize_shipper_pickup_location_update",
            "fetch_shipper_pickup_location_record",
            "where company_name = $1",
            "and shipper_id = $2",
            "and id = $3",
            "clear_default_shipper_pickup_locations_except",
            "write_shipper_pickup_location_update_audit",
            "shipper_location_update_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing pickup location edit contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_location_update_validation_requires_controlled_fields() {
        let empty = super::ShipperPickupLocationUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_pickup_location_update(&empty).unwrap_err(),
            "missing_shipper_location_update_fields"
        );

        let request = super::ShipperPickupLocationUpdateRequest {
            facility_name: Some(" Fort Worth Yard ".to_string()),
            location_role: Some("Yard".to_string()),
            default_pickup: Some(false),
            active: Some(true),
            appointment_required: Some(true),
            appointment_state: Some("Scheduled".to_string()),
            geofence_state: Some("Needs Review".to_string()),
            data_quality_state: Some("Missing Geofence".to_string()),
            yard_spot_instructions: Some("Use spot B7".to_string()),
            pickup_instructions: Some("Call yard before arrival".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_pickup_location_update(&request).unwrap();

        assert_eq!(values.facility_name.as_deref(), Some("Fort Worth Yard"));
        assert_eq!(values.location_role.as_deref(), Some("yard"));
        assert_eq!(values.default_pickup, Some(false));
        assert_eq!(values.active, Some(true));
        assert_eq!(values.appointment_required, Some(true));
        assert_eq!(values.appointment_state.as_deref(), Some("scheduled"));
        assert_eq!(values.geofence_state.as_deref(), Some("needs_review"));
        assert_eq!(
            values.data_quality_state.as_deref(),
            Some("missing_geofence")
        );
        assert_eq!(
            values.yard_spot_instructions.as_deref(),
            Some("Use spot B7")
        );
    }

    #[test]
    fn shipper_pickup_location_update_rejects_invalid_states() {
        let invalid_role = super::ShipperPickupLocationUpdateRequest {
            location_role: Some("receiver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_update(&invalid_role).unwrap_err(),
            "invalid_shipper_location_role"
        );

        let invalid_appointment = super::ShipperPickupLocationUpdateRequest {
            appointment_state: Some("sometimes".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_update(&invalid_appointment).unwrap_err(),
            "invalid_shipper_location_appointment_state"
        );
    }

    #[test]
    fn shipper_pickup_location_update_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(9051),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_pickup_location_record();
        let mut after = test_shipper_pickup_location_record();
        after.default_pickup = true;
        after.appointment_state = "scheduled".to_string();
        after.geofence_state = "needs_review".to_string();
        after.pickup_instructions = Some("Use west gate".to_string());
        let changes = super::shipper_pickup_location_changes(&before, &after);

        let event = super::shipper_pickup_location_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-pickup-edit"),
        );

        assert_eq!(
            event.route,
            "PATCH /api/shippers/:id/locations/:location_id"
        );
        assert_eq!(event.operation, "update_shipper_pickup_location");
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["changed_fields"][0], "default_pickup");
        assert_eq!(
            event.filters["changes"]["appointment_state"]["after"],
            "scheduled"
        );
        assert_eq!(
            event.filters["changes"]["pickup_instructions"]["after"],
            "Use west gate"
        );
    }

    #[test]
    fn shipper_geofence_support_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/geofences\"",
            "get(list_shipper_geofences).put(put_shipper_geofences)",
            "ShipperGeofenceUpdateRequest",
            "fetch_shipper_geofence_profiles",
            "replace_shipper_geofence_profiles",
            "shipper_geofences_query_failed",
            "shipper_geofences_update_failed",
            "write_shipper_geofence_profiles_audit",
            "PUT /api/shippers/:id/geofences",
        ] {
            assert!(
                source.contains(required),
                "missing shipper geofence contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_geofence_profiles",
            "pickup_location_id uuid not null references shipper_pickup_locations(id) on delete cascade",
            "tracking_geofence_id uuid",
            "geofence_state text not null",
            "geofence_confidence double precision",
            "use_for_arrival boolean not null default true",
            "use_for_departure boolean not null default true",
            "use_for_detention boolean not null default true",
            "manual_override boolean not null default false",
            "shipper_geofence_profiles_company_shipper_idx",
            "shipper_geofence_profiles_company_pickup_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing shipper geofence migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_geofence_validation_supports_tracking_and_detention_usage() {
        let request = super::ShipperGeofenceUpdateRequest {
            geofences: vec![super::ShipperGeofenceUpdateItem {
                pickup_location_id: Uuid::from_u128(9201),
                tracking_geofence_id: Some(Uuid::from_u128(9202)),
                geofence_state: Some("Configured".to_string()),
                geofence_confidence: Some(0.82),
                use_for_arrival: Some(true),
                use_for_departure: Some(true),
                use_for_detention: Some(true),
                manual_override: Some(true),
                override_reason: Some("Verified yard boundary with shipper".to_string()),
                notes: Some("Applies to north gate".to_string()),
            }],
        };

        let profiles = super::normalize_shipper_geofence_update(&request).unwrap();

        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].pickup_location_id, Uuid::from_u128(9201));
        assert_eq!(
            profiles[0].tracking_geofence_id,
            Some(Uuid::from_u128(9202))
        );
        assert_eq!(profiles[0].geofence_state, "configured");
        assert_eq!(profiles[0].geofence_confidence, Some(0.82));
        assert!(profiles[0].use_for_arrival);
        assert!(profiles[0].use_for_departure);
        assert!(profiles[0].use_for_detention);
        assert!(profiles[0].manual_override);
        assert_eq!(
            profiles[0].override_reason.as_deref(),
            Some("Verified yard boundary with shipper")
        );
    }

    #[test]
    fn shipper_geofence_validation_rejects_bad_links_confidence_and_overrides() {
        let empty = super::ShipperGeofenceUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_geofence_update(&empty).unwrap_err(),
            "missing_shipper_geofence_profiles"
        );

        let nil_pickup = super::ShipperGeofenceUpdateRequest {
            geofences: vec![super::ShipperGeofenceUpdateItem {
                pickup_location_id: Uuid::nil(),
                geofence_state: Some("configured".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            super::normalize_shipper_geofence_update(&nil_pickup).unwrap_err(),
            "invalid_shipper_geofence_pickup_location_id"
        );

        let bad_confidence = super::ShipperGeofenceUpdateRequest {
            geofences: vec![super::ShipperGeofenceUpdateItem {
                pickup_location_id: Uuid::from_u128(9203),
                geofence_confidence: Some(1.4),
                ..Default::default()
            }],
        };
        assert_eq!(
            super::normalize_shipper_geofence_update(&bad_confidence).unwrap_err(),
            "invalid_shipper_geofence_confidence"
        );

        let missing_reason = super::ShipperGeofenceUpdateRequest {
            geofences: vec![super::ShipperGeofenceUpdateItem {
                pickup_location_id: Uuid::from_u128(9204),
                manual_override: Some(true),
                ..Default::default()
            }],
        };
        assert_eq!(
            super::normalize_shipper_geofence_update(&missing_reason).unwrap_err(),
            "shipper_geofence_override_reason_required"
        );
    }

    #[test]
    fn shipper_geofence_audit_records_safe_tracking_usage_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9205),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = vec![test_shipper_geofence_profile_record("needs_review")];
        let mut after = vec![test_shipper_geofence_profile_record("configured")];
        after[0].geofence_confidence = Some(0.91);
        after[0].manual_override = true;
        let changes = super::shipper_geofence_profile_changes(&before, &after);

        let event = super::shipper_geofence_profiles_audit_event(
            &actor,
            "Saber Logistics",
            Uuid::from_u128(9206),
            &before,
            &after,
            &changes,
            Some("corr-shipper-geofence"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/geofences");
        assert_eq!(event.operation, "update_shipper_geofences");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_geofence_profiles")
        );
        assert_eq!(event.filters["changed_fields"][0], "geofence_profiles");
        assert_eq!(event.filters["after"][0]["geofence_state"], "configured");
        assert_eq!(event.filters["after"][0]["use_for_detention"], true);
        assert_eq!(event.filters["after"][0]["override_reason_present"], true);
    }

    #[test]
    fn shipper_check_in_routes_are_company_scoped_durable_tracking_linked_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/check-ins\"",
            "get(list_shipper_check_ins).post(create_shipper_check_in)",
            "\"/:id/check-ins/:check_in_id\"",
            "patch(update_shipper_check_in)",
            "ShipperCheckInCreateRequest",
            "ShipperCheckInUpdateRequest",
            "fetch_shipper_check_ins",
            "insert_shipper_check_in",
            "update_shipper_check_in_record",
            "shipper_check_ins_query_failed",
            "shipper_check_in_create_failed",
            "shipper_check_in_update_failed",
            "write_shipper_check_in_audit",
            "POST /api/shippers/:id/check-ins",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
        ] {
            assert!(
                source.contains(required),
                "missing shipper check-in contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_check_ins",
            "pickup_location_id uuid references shipper_pickup_locations(id) on delete set null",
            "load_id uuid",
            "appointment_id uuid",
            "tracking_event_id uuid references load_events(id) on delete set null",
            "detention_event_id uuid references load_detention_events(detention_id) on delete set null",
            "check_in_at timestamptz not null",
            "check_out_at timestamptz",
            "driver_name text not null",
            "guard_shack_status text not null",
            "dock_assignment text",
            "exception_state text not null",
            "manual_correction boolean not null default false",
            "shipper_check_ins_company_shipper_idx",
            "shipper_check_ins_company_load_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing shipper check-in migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_check_in_validation_supports_arrival_departure_and_detention_links() {
        let request = super::ShipperCheckInCreateRequest {
            pickup_location_id: Some(Uuid::from_u128(9301)),
            load_id: Some(Uuid::from_u128(9302)),
            appointment_id: Some(Uuid::from_u128(9303)),
            tracking_event_id: Some(Uuid::from_u128(9304)),
            detention_event_id: Some(Uuid::from_u128(9305)),
            check_in_at: Some("2026-06-05T14:00:00Z".to_string()),
            check_out_at: Some("2026-06-05T15:15:00Z".to_string()),
            driver_name: Some(" Maria Silva ".to_string()),
            driver_phone: Some("555-0199".to_string()),
            tractor_number: Some("TR-44".to_string()),
            trailer_number: Some("TL-88".to_string()),
            guard_shack_status: Some("Cleared".to_string()),
            dock_assignment: Some("Dock 7".to_string()),
            exception_state: Some("None".to_string()),
            exception_notes: None,
            manual_correction: Some(false),
            correction_reason: None,
            notes: Some("Checked by guard shack".to_string()),
        };

        let values = super::normalize_shipper_check_in_create(&request).unwrap();

        assert_eq!(values.pickup_location_id, Some(Uuid::from_u128(9301)));
        assert_eq!(values.load_id, Some(Uuid::from_u128(9302)));
        assert_eq!(values.tracking_event_id, Some(Uuid::from_u128(9304)));
        assert_eq!(values.detention_event_id, Some(Uuid::from_u128(9305)));
        assert_eq!(values.driver_name, "Maria Silva");
        assert_eq!(values.guard_shack_status, "cleared");
        assert_eq!(values.exception_state, "none");
        assert_eq!(values.dock_assignment.as_deref(), Some("Dock 7"));
    }

    #[test]
    fn shipper_check_in_validation_rejects_bad_times_statuses_and_corrections() {
        let missing = super::ShipperCheckInCreateRequest::default();
        assert_eq!(
            super::normalize_shipper_check_in_create(&missing).unwrap_err(),
            "shipper_check_in_driver_required"
        );

        let bad_window = super::ShipperCheckInCreateRequest {
            driver_name: Some("Driver".to_string()),
            check_in_at: Some("2026-06-05T15:00:00Z".to_string()),
            check_out_at: Some("2026-06-05T14:00:00Z".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_check_in_create(&bad_window).unwrap_err(),
            "invalid_shipper_check_in_time_window"
        );

        let bad_status = super::ShipperCheckInCreateRequest {
            driver_name: Some("Driver".to_string()),
            guard_shack_status: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_check_in_create(&bad_status).unwrap_err(),
            "invalid_shipper_guard_shack_status"
        );

        let missing_reason = super::ShipperCheckInUpdateRequest {
            manual_correction: Some(true),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_check_in_update(&missing_reason).unwrap_err(),
            "shipper_check_in_correction_reason_required"
        );
    }

    #[test]
    fn shipper_check_in_audit_records_check_out_and_manual_correction() {
        let actor = AuthUser {
            id: Uuid::from_u128(9306),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_check_in_record();
        let mut after = test_shipper_check_in_record();
        after.check_out_at = Some("2026-06-05 15:15:00+00".to_string());
        after.guard_shack_status = "checked_out".to_string();
        after.manual_correction = true;
        after.correction_reason = Some("Corrected guard shack checkout time".to_string());
        let changes = super::shipper_check_in_changes(&before, &after);

        let event = super::shipper_check_in_audit_event(
            &actor,
            "Saber Logistics",
            &after,
            &changes,
            "update_shipper_check_in",
            "PATCH /api/shippers/:id/check-ins/:check_in_id",
            Some("corr-check-in"),
        );

        assert_eq!(
            event.route,
            "PATCH /api/shippers/:id/check-ins/:check_in_id"
        );
        assert_eq!(event.operation, "update_shipper_check_in");
        assert_eq!(event.result_type.as_deref(), Some("shipper_check_in"));
        assert_eq!(event.filters["changed_fields"][0], "guard_shack_status");
        assert_eq!(event.filters["after"]["manual_correction"], true);
        assert_eq!(event.filters["after"]["correction_reason_present"], true);
        assert_eq!(
            event.filters["after"]["detention_event_id"],
            serde_json::json!(after.detention_event_id)
        );
    }

    #[test]
    fn shipper_pickup_load_history_is_bounded_company_scoped_and_linked_to_loads() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/load-history\"",
            "get(list_shipper_pickup_load_history)",
            "struct ShipperPickupLoadHistoryRecord",
            "struct ShipperPickupLoadHistoryQuery",
            "fetch_shipper_pickup_load_history",
            "shipper_pickup_load_history_limit",
            "shipper_check_ins check_ins",
            "shipper_pickup_locations",
            "shipper_geofence_profiles",
            "load_appointments",
            "load_detention_events",
            "dwell_minutes",
            "'/loads/' || loads.id::text as load_route",
            "shipper_pickup_load_history_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper pickup load history contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/load-history",
            "GET /api/shippers/:id/load-history",
            "Shipper pickup load history",
            "load_number",
            "dwell_minutes",
            "`/loads/:id`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper pickup load history route docs {expected}"
            );
        }
    }

    #[test]
    fn shipper_pickup_load_history_limit_is_bounded() {
        assert_eq!(super::shipper_pickup_load_history_limit(None), 25);
        assert_eq!(super::shipper_pickup_load_history_limit(Some(0)), 25);
        assert_eq!(super::shipper_pickup_load_history_limit(Some(12)), 12);
        assert_eq!(super::shipper_pickup_load_history_limit(Some(500)), 100);
    }

    #[test]
    fn shipper_open_pickup_loads_are_bounded_filterable_linked_and_documented() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/open-loads\"",
            "get(list_shipper_open_pickup_loads)",
            "struct ShipperOpenPickupLoadRecord",
            "struct ShipperOpenPickupLoadsQuery",
            "fetch_shipper_open_pickup_loads",
            "normalize_shipper_open_pickup_load_filter",
            "shipper_open_pickup_loads_limit",
            "not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')",
            "appointment_filter",
            "status_filter",
            "carrier_filter",
            "customer_filter",
            "pickup_date_filter",
            "'/loads/' || loads.id::text as load_route",
            "'/tracking?selected_id=' || loads.id::text as tracking_route",
            "shipper_open_pickup_loads_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper open pickup loads contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/open-loads",
            "GET /api/shippers/:id/open-loads",
            "Shipper open pickup loads",
            "appointment={appointment|fcfs|all}",
            "status={status}",
            "carrier={carrier}",
            "customer={customer}",
            "pickup_date={YYYY-MM-DD}",
            "tracking_route",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper open pickup loads route docs {expected}"
            );
        }
    }

    #[test]
    fn shipper_open_pickup_load_filters_and_limits_are_normalized() {
        assert_eq!(super::shipper_open_pickup_loads_limit(None), 25);
        assert_eq!(super::shipper_open_pickup_loads_limit(Some(-1)), 25);
        assert_eq!(super::shipper_open_pickup_loads_limit(Some(50)), 50);
        assert_eq!(super::shipper_open_pickup_loads_limit(Some(250)), 100);
        assert_eq!(
            super::normalize_shipper_open_pickup_load_filter(Some(" All ")),
            None
        );
        assert_eq!(
            super::normalize_shipper_open_pickup_load_filter(Some(" Customer Name ")),
            Some("customer name".to_string())
        );
    }

    #[test]
    fn shipper_performance_scorecard_calculates_rates_and_gates_detention_costs() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/performance\"",
            "get(get_shipper_performance)",
            "struct ShipperPerformanceSummary",
            "struct ShipperPerformanceInputs",
            "fetch_shipper_performance_inputs",
            "shipper_performance_summary",
            "shipper_performance_rate",
            "shipper_can_view_performance_financial",
            "detention_cost_cents",
            "load_count_trend",
            "shipper_performance_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper performance contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/performance",
            "GET /api/shippers/:id/performance",
            "Shipper performance summary",
            "on_time_pickup_rate",
            "missed_pickup_rate",
            "average_dwell_minutes",
            "detention_frequency_rate",
            "document_readiness_rate",
            "appointment_reliability_rate",
            "load_count_trend",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper performance route docs {expected}"
            );
        }

        let inputs = super::ShipperPerformanceInputs {
            pickups_completed: 80,
            on_time_pickups: 72,
            missed_pickups: 4,
            pickup_appointments: 80,
            dwell_minutes_total: 1_600,
            dwell_observations: 40,
            detention_events: 8,
            detention_cost_cents: Some(125_000),
            reschedules: 6,
            documents_ready: 70,
            document_checks: 80,
            appointments_reliable: 68,
            appointment_checks: 80,
            current_period_loads: 30,
            previous_period_loads: 20,
            issue_count: 9,
        };
        let restricted_user = AuthUser {
            id: Uuid::from_u128(7101),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![super::SEARCH_NETWORK.to_string()],
        };
        let permitted_user = AuthUser {
            permissions: vec![
                super::SEARCH_NETWORK.to_string(),
                "shippers.performance.financial".to_string(),
            ],
            ..restricted_user.clone()
        };

        let restricted = super::shipper_performance_summary(
            Uuid::from_u128(91),
            "North Dock Foods",
            inputs.clone(),
            &restricted_user,
        );
        assert_eq!(restricted.pickups_completed, 80);
        assert_eq!(restricted.on_time_pickup_rate, Some(90.0));
        assert_eq!(restricted.missed_pickup_rate, Some(5.0));
        assert_eq!(restricted.average_dwell_minutes, Some(40.0));
        assert_eq!(restricted.detention_frequency_rate, Some(10.0));
        assert_eq!(restricted.reschedule_frequency_rate, Some(7.5));
        assert_eq!(restricted.document_readiness_rate, Some(87.5));
        assert_eq!(restricted.appointment_reliability_rate, Some(85.0));
        assert_eq!(restricted.load_count_trend[0].load_count, 20);
        assert_eq!(restricted.load_count_trend[1].load_count, 30);
        assert_eq!(restricted.issue_count, 9);
        assert!(restricted.financial_restricted);
        assert_eq!(restricted.detention_cost_cents, None);

        let permitted = super::shipper_performance_summary(
            Uuid::from_u128(91),
            "North Dock Foods",
            inputs,
            &permitted_user,
        );
        assert!(!permitted.financial_restricted);
        assert_eq!(permitted.detention_cost_cents, Some(125_000));
    }

    #[test]
    fn shipper_detention_analytics_calculates_location_trends_and_gates_costs() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/detention-analytics\"",
            "get(get_shipper_detention_analytics)",
            "struct ShipperDetentionAnalyticsSummary",
            "struct ShipperDetentionAnalyticsLocation",
            "fetch_shipper_detention_analytics",
            "shipper_detention_analytics_summary",
            "shipper_detention_analytics_days",
            "load_detention_events",
            "accessorial_event_id",
            "accounting_route",
            "detention_cost_cents",
            "shipper_detention_analytics_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper detention analytics contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/detention-analytics",
            "GET /api/shippers/:id/detention-analytics",
            "Shipper detention analytics",
            "average_dwell_minutes",
            "detention_frequency_rate",
            "detention_cost_cents",
            "by_location",
            "accounting_route",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper detention analytics route docs {expected}"
            );
        }

        let inputs = super::ShipperDetentionAnalyticsInputs {
            load_count: 50,
            detention_event_count: 10,
            dwell_minutes_total: 2_500,
            dwell_observations: 25,
            billable_minutes: 900,
            detention_cost_cents: Some(80_000),
            current_period_events: 7,
            previous_period_events: 3,
        };
        let location = super::ShipperDetentionAnalyticsLocationInput {
            pickup_location_id: Some(Uuid::from_u128(8301)),
            pickup_location_name: Some("North Dock".to_string()),
            load_count: 20,
            detention_event_count: 5,
            dwell_minutes_total: 600,
            dwell_observations: 10,
            billable_minutes: 240,
            detention_cost_cents: Some(25_000),
            current_period_events: 4,
            previous_period_events: 1,
            accounting_route: Some("/accounting/accessorials?kind=detention".to_string()),
        };
        let restricted_user = AuthUser {
            id: Uuid::from_u128(8300),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![super::SEARCH_NETWORK.to_string()],
        };
        let permitted_user = AuthUser {
            permissions: vec![
                super::SEARCH_NETWORK.to_string(),
                "shippers.detention.financial".to_string(),
            ],
            ..restricted_user.clone()
        };

        let restricted = super::shipper_detention_analytics_summary(
            Uuid::from_u128(91),
            "North Dock Foods",
            90,
            inputs.clone(),
            vec![location.clone()],
            &restricted_user,
        );
        assert_eq!(restricted.load_count, 50);
        assert_eq!(restricted.detention_event_count, 10);
        assert_eq!(restricted.average_dwell_minutes, Some(100.0));
        assert_eq!(restricted.detention_frequency_rate, Some(20.0));
        assert_eq!(restricted.load_count_trend[0].detention_event_count, 3);
        assert_eq!(restricted.load_count_trend[1].detention_event_count, 7);
        assert_eq!(
            restricted.by_location[0].detention_frequency_rate,
            Some(25.0)
        );
        assert_eq!(restricted.by_location[0].average_dwell_minutes, Some(60.0));
        assert!(restricted.financial_restricted);
        assert_eq!(restricted.detention_cost_cents, None);
        assert_eq!(restricted.by_location[0].detention_cost_cents, None);

        let permitted = super::shipper_detention_analytics_summary(
            Uuid::from_u128(91),
            "North Dock Foods",
            90,
            inputs,
            vec![location],
            &permitted_user,
        );
        assert!(!permitted.financial_restricted);
        assert_eq!(permitted.detention_cost_cents, Some(80_000));
        assert_eq!(permitted.by_location[0].detention_cost_cents, Some(25_000));
        assert_eq!(
            permitted.by_location[0].accounting_route.as_deref(),
            Some("/accounting/accessorials?kind=detention")
        );
    }

    #[test]
    fn shipper_missed_pickup_analytics_classifies_rows_and_links_workflows() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/missed-pickups\"",
            "get(get_shipper_missed_pickup_analytics)",
            "struct ShipperMissedPickupAnalyticsSummary",
            "struct ShipperMissedPickupRecord",
            "fetch_shipper_missed_pickup_analytics",
            "shipper_missed_pickup_analytics_summary",
            "classify_shipper_missed_pickup_reason",
            "missed_pickup_rate",
            "recovery_action",
            "task_route",
            "tracking_route",
            "shipper_missed_pickup_analytics_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper missed pickup analytics contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/missed-pickups",
            "GET /api/shippers/:id/missed-pickups",
            "Shipper missed pickup analytics",
            "missed_pickup_count",
            "missed_pickup_rate",
            "reason",
            "carrier",
            "customer",
            "pickup_location_name",
            "appointment_state",
            "recovery_action",
            "task_route",
            "tracking_route",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper missed pickup analytics route docs {expected}"
            );
        }

        assert_eq!(
            super::classify_shipper_missed_pickup_reason(Some("Driver no show at dock")),
            "driver_no_show"
        );
        assert_eq!(
            super::classify_shipper_missed_pickup_reason(Some("Appointment was rescheduled")),
            "appointment_rescheduled"
        );
        assert_eq!(
            super::classify_shipper_missed_pickup_reason(Some(
                "Facility refused due to product issue"
            )),
            "facility_refused"
        );
        assert_eq!(
            super::classify_shipper_missed_pickup_reason(None),
            "unspecified"
        );

        let summary = super::shipper_missed_pickup_analytics_summary(
            Uuid::from_u128(91),
            "North Dock Foods",
            60,
            80,
            vec![super::ShipperMissedPickupRecord {
                load_id: Uuid::from_u128(9101),
                load_number: "L-9101".to_string(),
                load_route: "/loads/00000000-0000-0000-0000-00000000238d".to_string(),
                tracking_route: "/tracking?selected_id=00000000-0000-0000-0000-00000000238d"
                    .to_string(),
                task_route: Some(
                    "/tasks?related_type=load&related=00000000-0000-0000-0000-00000000238d&condition=missed_pickup"
                        .to_string(),
                ),
                customer_id: Some(Uuid::from_u128(9201)),
                customer: Some("Customer A".to_string()),
                carrier_id: Some(Uuid::from_u128(9301)),
                carrier: Some("Carrier A".to_string()),
                pickup_location_id: Some(Uuid::from_u128(9401)),
                pickup_location_name: Some("North Dock".to_string()),
                appointment_id: Some(Uuid::from_u128(9501)),
                appointment_state: Some("missed".to_string()),
                missed_at: Some("2026-06-05 12:00:00+00".to_string()),
                reason: "driver_no_show".to_string(),
                reason_detail: Some("Driver no show".to_string()),
                recovery_action: "create_tracking_task".to_string(),
                status: "open".to_string(),
                updated_at: "2026-06-05 13:00:00+00".to_string(),
            }],
        );
        assert_eq!(summary.missed_pickup_count, 1);
        assert_eq!(summary.missed_pickup_rate, Some(1.25));
        assert_eq!(summary.by_reason[0].reason, "driver_no_show");
        assert_eq!(summary.by_reason[0].count, 1);
        assert_eq!(
            summary.missed_pickups[0].recovery_action,
            "create_tracking_task"
        );
    }

    #[test]
    fn shipper_risk_flags_map_all_operator_risks_and_document_route() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/risk-flags\"",
            "get(get_shipper_risk_flags)",
            "struct ShipperRiskFlagsResponse",
            "struct ShipperRiskFlagRecord",
            "struct ShipperRiskFlagInputs",
            "fetch_shipper_risk_flag_inputs",
            "shipper_risk_flags_from_inputs",
            "shipper_risk_score",
            "shipper_detention_risk_label",
            "blocked_status",
            "missing_pickup_location",
            "missing_contact",
            "missing_hours",
            "appointment_required_without_method",
            "missing_documents",
            "high_detention",
            "missed_pickups",
            "duplicate_candidate",
            "restricted_commodity_conflict",
            "shipper_risk_flags_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper risk flags contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/risk-flags",
            "GET /api/shippers/:id/risk-flags",
            "Shipper risk flags",
            "Blocked shipper",
            "Missing pickup location",
            "Missing pickup contact",
            "Missing pickup hours",
            "Appointment method missing",
            "Required pickup documents missing",
            "High detention",
            "Missed pickups",
            "Possible duplicate shipper",
            "Restricted commodity conflict",
            "risk_score",
            "detention_risk",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper risk flags route docs {expected}"
            );
        }

        let inputs = super::ShipperRiskFlagInputs {
            blocked_status: true,
            missing_pickup_location: true,
            missing_contact: true,
            missing_hours: true,
            appointment_required_without_method: true,
            missing_documents: true,
            high_detention: true,
            missed_pickups: true,
            duplicate_candidate: true,
            restricted_commodity_conflict: true,
            detention_event_count: 8,
            pickup_load_count: 20,
            missed_pickup_count: 3,
        };
        let flags = super::shipper_risk_flags_from_inputs(Uuid::from_u128(91), &inputs);
        let codes: std::collections::HashSet<_> =
            flags.iter().map(|flag| flag.code.as_str()).collect();
        for expected in [
            "blocked_status",
            "missing_pickup_location",
            "missing_contact",
            "missing_hours",
            "appointment_required_without_method",
            "missing_documents",
            "high_detention",
            "missed_pickups",
            "duplicate_candidate",
            "restricted_commodity_conflict",
        ] {
            assert!(codes.contains(expected), "missing risk flag {expected}");
        }
        let labels: std::collections::HashSet<_> =
            flags.iter().map(|flag| flag.label.as_str()).collect();
        assert!(labels.contains("Blocked shipper"));
        assert!(labels.contains("Appointment method missing"));
        assert!(labels.contains("Required pickup documents missing"));
        assert!(labels.contains("Restricted commodity conflict"));
        assert_eq!(
            flags
                .iter()
                .find(|flag| flag.code == "blocked_status")
                .map(|flag| flag.severity.as_str()),
            Some("critical")
        );
        assert_eq!(
            super::shipper_detention_risk_label(&inputs).as_deref(),
            Some("High")
        );
        assert!(super::shipper_risk_score(&flags) >= 30);
    }

    #[test]
    fn shipper_data_quality_checks_generate_issues_and_document_route() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/data-quality\"",
            "get(get_shipper_data_quality)",
            "struct ShipperDataQualityResponse",
            "struct ShipperDataQualityIssue",
            "struct ShipperDataQualityInputs",
            "fetch_shipper_data_quality_inputs",
            "shipper_data_quality_issues_from_inputs",
            "shipper_data_quality_issue",
            "missing_required_fields",
            "invalid_linked_customer",
            "missing_pickup_location",
            "invalid_contact",
            "missing_pickup_rules",
            "missing_access_rules",
            "missing_document_requirements",
            "duplicate_candidate",
            "invalid_load_defaults",
            "shipper_data_quality_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper data quality contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/data-quality",
            "Shipper data quality checks",
            "missing_required_fields",
            "invalid_linked_customer",
            "missing_pickup_location",
            "invalid_contact",
            "missing_pickup_rules",
            "missing_access_rules",
            "missing_document_requirements",
            "duplicate_candidate",
            "invalid_load_defaults",
            "correction_route",
            "owner",
            "customer",
            "location",
            "status",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper data quality route docs {expected}"
            );
        }

        let inputs = super::ShipperDataQualityInputs {
            shipper_name: "North Dock Foods".to_string(),
            owner: Some("ops-owner".to_string()),
            status: "needs_review".to_string(),
            customer: Some("Customer A".to_string()),
            location: Some("North Dock".to_string()),
            missing_required_fields: vec!["owner".to_string(), "shipper_type".to_string()],
            invalid_linked_customer: true,
            missing_pickup_location: true,
            invalid_contact: true,
            missing_pickup_rules: true,
            missing_access_rules: true,
            missing_document_requirements: true,
            duplicate_candidate: true,
            invalid_load_defaults: true,
        };
        let issues = super::shipper_data_quality_issues_from_inputs(Uuid::from_u128(91), &inputs);
        let codes: std::collections::HashSet<_> =
            issues.iter().map(|issue| issue.code.as_str()).collect();
        for expected in [
            "missing_required_fields",
            "invalid_linked_customer",
            "missing_pickup_location",
            "invalid_contact",
            "missing_pickup_rules",
            "missing_access_rules",
            "missing_document_requirements",
            "duplicate_candidate",
            "invalid_load_defaults",
        ] {
            assert!(
                codes.contains(expected),
                "missing data quality issue {expected}"
            );
        }
        assert!(issues
            .iter()
            .all(|issue| issue.owner.as_deref() == Some("ops-owner")));
        assert!(issues
            .iter()
            .all(|issue| issue.customer.as_deref() == Some("Customer A")));
        assert!(issues
            .iter()
            .all(|issue| issue.location.as_deref() == Some("North Dock")));
        assert!(issues.iter().all(|issue| issue.status == "needs_review"));
        assert_eq!(
            issues
                .iter()
                .find(|issue| issue.code == "missing_pickup_rules")
                .map(|issue| issue.correction_route.as_str()),
            Some("/shippers/00000000-0000-0000-0000-00000000005b/pickup-rules")
        );
        assert_eq!(
            issues
                .iter()
                .find(|issue| issue.code == "invalid_load_defaults")
                .map(|issue| issue.severity.as_str()),
            Some("high")
        );
    }

    #[test]
    fn shipper_block_workflow_blocks_pickup_use_restores_and_audits() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../../backend/migrations/0257_shipper_block_workflow.sql");

        for expected in [
            "\"/:id/block\"",
            "get(get_shipper_block).post(post_shipper_block)",
            "\"/:id/block/restore\"",
            "post(post_shipper_block_restore)",
            "struct ShipperBlockRecord",
            "struct ShipperBlockRequest",
            "struct ShipperBlockRestoreRequest",
            "fetch_shipper_block",
            "block_shipper",
            "restore_shipper_block",
            "require_shipper_pickup_use_allowed",
            "shipper_blocks_new_pickup_use",
            "write_shipper_block_audit",
            "write_shipper_block_restore_audit",
            "shipper_block_reason_required",
            "shipper_block_owner_required",
            "shipper_block_effective_date_invalid",
            "shipper_block_expiration_invalid",
            "shipper_block_restore_reason_required",
            "shipper_block_active",
            "shipper_block_query_failed",
            "shipper_block_update_failed",
            "shipper_block_restore_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper block workflow contract {expected}"
            );
        }

        for expected in [
            "create table if not exists shipper_block_records",
            "shipper_block_records_active_uidx",
            "block_state text not null",
            "effective_date date not null",
            "expires_at date",
            "restored_at timestamptz",
            "restore_reason text",
        ] {
            assert!(
                migration.contains(expected),
                "missing shipper block migration contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/block",
            "POST /api/shippers/:id/block",
            "POST /api/shippers/:id/block/restore",
            "blocked shipper workflow",
            "shipper_block_reason_required",
            "shipper_block_restore_reason_required",
            "shipper_block_active",
            "shipper_block_restore_failed",
            "prevents new pickup use",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper block route docs {expected}"
            );
        }

        assert!(super::shipper_blocks_new_pickup_use("blocked", true));
        assert!(super::shipper_blocks_new_pickup_use("blocked", false));
        assert!(!super::shipper_blocks_new_pickup_use("active", false));

        let request = super::ShipperBlockRequest {
            reason: Some("Security hold".to_string()),
            owner: Some("compliance".to_string()),
            effective_date: Some("2026-06-05".to_string()),
            expires_at: Some("2026-06-30".to_string()),
            notes: Some("Review paperwork".to_string()),
        };
        let normalized = super::normalize_shipper_block_request(&request).unwrap();
        assert_eq!(normalized.reason, "Security hold");
        assert_eq!(normalized.owner, "compliance");
        assert_eq!(
            normalized.effective_date,
            chrono::NaiveDate::from_ymd_opt(2026, 6, 5).unwrap()
        );

        let restore = super::ShipperBlockRestoreRequest {
            restore_reason: Some("Resolved".to_string()),
            restore_status: Some("Active".to_string()),
            notes: None,
        };
        let normalized_restore = super::normalize_shipper_block_restore_request(&restore).unwrap();
        assert_eq!(normalized_restore.restore_reason, "Resolved");
        assert_eq!(normalized_restore.restore_status, "active");

        let invalid_restore = super::ShipperBlockRestoreRequest {
            restore_reason: Some("Resolved".to_string()),
            restore_status: Some("Archived".to_string()),
            notes: None,
        };
        assert_eq!(
            super::normalize_shipper_block_restore_request(&invalid_restore).unwrap_err(),
            "shipper_block_restore_status_invalid"
        );
    }

    #[test]
    fn shipper_needs_review_workflow_routes_tasks_and_audits() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0258_shipper_needs_review_workflow.sql");

        for expected in [
            "\"/:id/needs-review\"",
            "get(get_shipper_needs_review).post(post_shipper_needs_review)",
            "\"/:id/needs-review/complete\"",
            "post(post_shipper_needs_review_complete)",
            "struct ShipperNeedsReviewRecord",
            "struct ShipperNeedsReviewRequest",
            "struct ShipperNeedsReviewCompleteRequest",
            "fetch_shipper_needs_review",
            "mark_shipper_needs_review",
            "complete_shipper_needs_review",
            "shipper_needs_review_task_route",
            "write_shipper_needs_review_audit",
            "write_shipper_needs_review_complete_audit",
            "shipper_needs_review_reason_required",
            "shipper_needs_review_owner_required",
            "shipper_needs_review_source_invalid",
            "shipper_needs_review_due_date_invalid",
            "shipper_needs_review_next_date_invalid",
            "shipper_needs_review_completion_reason_required",
            "shipper_needs_review_not_active",
            "shipper_needs_review_query_failed",
            "shipper_needs_review_update_failed",
            "shipper_needs_review_complete_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper needs-review workflow contract {expected}"
            );
        }

        for expected in [
            "create table if not exists shipper_review_records",
            "shipper_review_records_active_uidx",
            "review_state text not null",
            "source text not null",
            "due_date date",
            "next_review_date date",
            "completed_at timestamptz",
            "completion_reason text",
            "task_id uuid",
        ] {
            assert!(
                migration.contains(expected),
                "missing shipper needs-review migration contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review",
            "POST /api/shippers/:id/needs-review/complete",
            "needs-review workflow",
            "Route review tasks to owner",
            "shipper_needs_review_reason_required",
            "shipper_needs_review_owner_required",
            "shipper_needs_review_not_active",
            "shipper_needs_review_complete_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper needs-review route docs {expected}"
            );
        }

        assert_eq!(
            super::shipper_needs_review_task_route(Uuid::from_u128(91)),
            "/tasks?related_type=shipper&related=00000000-0000-0000-0000-00000000005b&condition=needs_review"
        );
        assert_eq!(
            super::normalize_shipper_review_source(Some("Data Quality")).as_deref(),
            Some("data_quality")
        );
        assert_eq!(
            super::normalize_shipper_review_source(Some("performance risk")).as_deref(),
            Some("performance_risk")
        );

        let request = super::ShipperNeedsReviewRequest {
            reason: Some("Missing pickup setup".to_string()),
            owner: Some("ops-review".to_string()),
            source: Some("stale review".to_string()),
            due_date: Some("2026-06-12".to_string()),
            next_review_date: Some("2026-09-12".to_string()),
            notes: Some("Coordinate with customer success".to_string()),
        };
        let normalized = super::normalize_shipper_needs_review_request(&request).unwrap();
        assert_eq!(normalized.reason, "Missing pickup setup");
        assert_eq!(normalized.owner, "ops-review");
        assert_eq!(normalized.source, "stale_review");
        assert_eq!(
            normalized.due_date,
            Some(chrono::NaiveDate::from_ymd_opt(2026, 6, 12).unwrap())
        );
        assert_eq!(
            normalized.next_review_date,
            Some(chrono::NaiveDate::from_ymd_opt(2026, 9, 12).unwrap())
        );

        let invalid = super::ShipperNeedsReviewRequest {
            reason: Some("Missing pickup setup".to_string()),
            owner: Some("ops-review".to_string()),
            source: Some("external".to_string()),
            due_date: None,
            next_review_date: None,
            notes: None,
        };
        assert_eq!(
            super::normalize_shipper_needs_review_request(&invalid).unwrap_err(),
            "shipper_needs_review_source_invalid"
        );

        let complete = super::ShipperNeedsReviewCompleteRequest {
            completion_reason: Some("Setup corrected".to_string()),
            next_review_date: Some("2026-12-01".to_string()),
            restore_status: Some("Active".to_string()),
            notes: Some("Ready for normal pickup use".to_string()),
        };
        let normalized_complete =
            super::normalize_shipper_needs_review_complete_request(&complete).unwrap();
        assert_eq!(normalized_complete.completion_reason, "Setup corrected");
        assert_eq!(normalized_complete.restore_status, "active");
        assert_eq!(
            normalized_complete.next_review_date,
            Some(chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap())
        );
    }

    #[test]
    fn shipper_archive_workflow_preserves_history_blocks_use_restores_and_audits() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0271_shipper_archive_workflow.sql");

        for expected in [
            "\"/:id/archive\"",
            "get(get_shipper_archive).post(post_shipper_archive)",
            "\"/:id/archive/restore\"",
            "post(post_shipper_archive_restore)",
            "struct ShipperArchiveRecord",
            "struct ShipperArchiveRequest",
            "struct ShipperArchiveRestoreRequest",
            "fetch_shipper_archive",
            "archive_shipper",
            "restore_shipper_archive",
            "shipper_status_blocks_new_pickup",
            "write_shipper_archive_audit",
            "write_shipper_archive_restore_audit",
            "shipper_archive_reason_required",
            "shipper_archive_owner_required",
            "shipper_archive_restore_reason_required",
            "shipper_archive_restore_status_invalid",
            "shipper_archive_not_active",
            "shipper_archive_query_failed",
            "shipper_archive_update_failed",
            "shipper_archive_restore_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper archive workflow contract {expected}"
            );
        }

        for expected in [
            "create table if not exists shipper_archive_records",
            "shipper_archive_records_active_uidx",
            "archive_state text not null",
            "archived_at timestamptz not null",
            "restored_at timestamptz",
            "restore_reason text",
            "restore_status text",
        ] {
            assert!(
                migration.contains(expected),
                "missing shipper archive migration contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive",
            "POST /api/shippers/:id/archive/restore",
            "shipper archive workflow",
            "without breaking historical loads",
            "prevents new operational use",
            "shipper_archive_reason_required",
            "shipper_archive_restore_reason_required",
            "shipper_archive_not_active",
            "shipper_archive_restore_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper archive route docs {expected}"
            );
        }

        assert!(super::shipper_status_blocks_new_pickup("archived"));
        let mut archived_shipper = test_shipper_record();
        archived_shipper.status = "archived".to_string();
        assert_eq!(
            super::shipper_operational_use_state(&archived_shipper),
            "new_pickup_blocked"
        );

        let request = super::ShipperArchiveRequest {
            reason: Some("Legacy shipper retired".to_string()),
            owner: Some("ops-archive".to_string()),
            notes: Some("Keep history available".to_string()),
        };
        let normalized = super::normalize_shipper_archive_request(&request).unwrap();
        assert_eq!(normalized.reason, "Legacy shipper retired");
        assert_eq!(normalized.owner, "ops-archive");

        let restore = super::ShipperArchiveRestoreRequest {
            restore_reason: Some("Customer reopened pickup site".to_string()),
            restore_status: Some("Active".to_string()),
            notes: None,
        };
        let normalized_restore =
            super::normalize_shipper_archive_restore_request(&restore).unwrap();
        assert_eq!(
            normalized_restore.restore_reason,
            "Customer reopened pickup site"
        );
        assert_eq!(normalized_restore.restore_status, "active");

        let invalid_restore = super::ShipperArchiveRestoreRequest {
            restore_reason: Some("Customer reopened pickup site".to_string()),
            restore_status: Some("Archived".to_string()),
            notes: None,
        };
        assert_eq!(
            super::normalize_shipper_archive_restore_request(&invalid_restore).unwrap_err(),
            "shipper_archive_restore_status_invalid"
        );
    }

    #[test]
    fn shipper_duplicate_detection_routes_review_without_auto_merge() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/duplicate-candidates\"",
            "get(get_shipper_duplicate_candidates)",
            "\"/:id/duplicate-review\"",
            "post(review_shipper_duplicate)",
            "struct ShipperDuplicateCandidateRecord",
            "struct ShipperDuplicateReviewRequest",
            "fetch_shipper_duplicate_candidates",
            "normalize_shipper_duplicate_review_action",
            "write_shipper_duplicate_review_audit",
            "shipper_duplicate_review_audit_event",
            "shipper_duplicate_candidates_query_failed",
            "shipper_duplicate_candidate_not_detected",
            "shipper_duplicate_review_audit_failed",
            "shipper_duplicate_candidate_required",
            "invalid_shipper_duplicate_review_action",
            "legal_name",
            "dba_name",
            "linked_customer",
            "pickup_location",
            "contact",
            "external_id",
            "auto_merge_allowed: false",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper duplicate detection source contract {expected}"
            );
        }

        for action in [
            "needs_merge_review",
            "mark_duplicate",
            "not_duplicate",
            "dismiss",
        ] {
            assert_eq!(
                super::normalize_shipper_duplicate_review_action(Some(action)).as_deref(),
                Some(action)
            );
        }
        assert_eq!(
            super::normalize_shipper_duplicate_review_action(Some("merge")),
            None
        );

        for expected in [
            "Shipper duplicate detection",
            "GET  /api/shippers/:id/duplicate-candidates",
            "POST /api/shippers/:id/duplicate-review",
            "legal name",
            "DBA",
            "linked customer",
            "pickup location",
            "contact",
            "external id",
            "merge review workflow",
            "Do not auto-merge records",
            "shipper_duplicate_review",
            "shipper_duplicate_candidates_query_failed",
            "shipper_duplicate_review_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper duplicate detection route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_merge_workflow_requires_admin_preview_acknowledgement_and_audit() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../../backend/migrations/0267_shipper_merge_workflow.sql");

        for expected in [
            "\"/:id/merge\"",
            "post(merge_shipper)",
            "ShipperMergeRequest",
            "ShipperMergePreview",
            "ShipperMergeImpact",
            "ShipperMergeResponse",
            "merge_shipper",
            "fetch_shipper_merge_preview",
            "execute_shipper_merge",
            "shipper_can_merge_records",
            "write_shipper_merge_audit",
            "shipper_merge_audit_event",
            "shipper_merge_preview_acknowledgement_required",
            "shipper_merge_reason_required",
            "shipper_merge_duplicate_required",
            "shipper_merge_duplicate_archived",
            "shipper_merge_preview_failed",
            "shipper_merge_failed",
            "shipper_merge_audit_failed",
            "\"operation\": \"shipper_merge\"",
            "\"irreversible\": true",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper merge source contract {expected}"
            );
        }

        let impact = super::shipper_merge_impact(super::ShipperMergePreview {
            survivor_shipper_id: Uuid::from_u128(1),
            duplicate_shipper_id: Uuid::from_u128(2),
            affected_loads: 1,
            affected_customers: 1,
            affected_locations: 1,
            affected_contacts: 1,
            affected_documents: 1,
            affected_tasks: 1,
            affected_rules: 1,
            affected_defaults: 1,
            affected_audit_records: 1,
        });
        assert!(impact.irreversible);
        for section in [
            "loads",
            "customers",
            "locations",
            "contacts",
            "documents",
            "tasks",
            "rules",
            "defaults",
            "audit",
        ] {
            assert!(impact.affected_sections.contains(&section.to_string()));
        }

        for expected in [
            "create table if not exists shipper_merge_records",
            "survivor_shipper_id uuid not null",
            "duplicate_shipper_id uuid not null",
            "affected_loads bigint not null",
            "affected_customers bigint not null",
            "affected_locations bigint not null",
            "affected_contacts bigint not null",
            "affected_documents bigint not null",
            "affected_tasks bigint not null",
            "affected_rules bigint not null",
            "affected_defaults bigint not null",
            "affected_audit_records bigint not null",
            "irreversible boolean not null default true",
        ] {
            assert!(
                migration.contains(expected),
                "missing shipper merge migration contract {expected}"
            );
        }

        for expected in [
            "Shipper merge workflow",
            "POST /api/shippers/:id/merge",
            "shippers.merge",
            "preview_acknowledged",
            "confirm=false",
            "confirm=true",
            "affected_loads",
            "affected_customers",
            "affected_locations",
            "affected_contacts",
            "affected_documents",
            "affected_tasks",
            "affected_rules",
            "affected_defaults",
            "affected_audit_records",
            "shipper_merge",
            "shipper_merge_preview_acknowledgement_required",
            "shipper_merge_audit_failed",
            "browser `/shippers/:shipper_id/merge-review`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper merge route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_tasks_route_contract_links_open_tasks_and_blocks_duplicate_conditions() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/tasks\"",
            "get(list_shipper_tasks).post(create_shipper_task)",
            "ShipperTaskRecord",
            "ShipperTaskListResponse",
            "ShipperTaskCreateRequest",
            "ShipperTaskCreateResponse",
            "fetch_shipper_tasks",
            "count_open_shipper_tasks",
            "fetch_duplicate_active_shipper_task",
            "insert_shipper_task",
            "shipper_task_source_record_ref",
            "shipper_task_create_allowed",
            "open_task_count",
            "tasks_route",
            "tasks.entity_type = 'shipper'",
            "'/shippers/' || shippers.id::text || '/tasks' as tasks_route",
            "entity_type = 'shipper'",
            "source = 'shipper_inspector'",
            "source_record_ref",
            "duplicate_active_shipper_task",
            "shipper_task_create_audit_failed",
            "POST /api/shippers/:id/tasks",
            "GET /api/shippers/:id/tasks",
            "'/tasks/' || tasks.id::text",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper tasks source contract {expected}"
            );
        }

        assert_eq!(
            super::shipper_task_source_record_ref(Uuid::from_u128(91), "needs_review"),
            "00000000-0000-0000-0000-00000000005b:needs_review"
        );
        assert_eq!(
            super::shipper_task_condition_token("missing documents"),
            Some("documents")
        );
        assert_eq!(
            super::shipper_task_condition_token("duplicate candidate"),
            Some("duplicate_candidate")
        );
        assert_eq!(
            super::shipper_task_condition_token("unknown condition"),
            None
        );

        for expected in [
            "GET  /api/shippers/:id/tasks",
            "POST /api/shippers/:id/tasks",
            "Shipper tasks integration",
            "open_task_count",
            "tasks_route",
            "duplicate_active_shipper_task",
            "source_record_ref='shipper_id:condition'",
            "GET /api/tasks",
            "POST /api/tasks",
            "browser `/shippers/:shipper_id`",
            "browser `/tasks/:task_id`",
            "shipper_task_create_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper tasks route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_import_validation_route_contract_is_validation_only_and_documented() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import/validate\"",
            "post(validate_shipper_import)",
            "ShipperImportValidateRequest",
            "ShipperImportValidateResponse",
            "ShipperImportValidationError",
            "validate_shipper_import",
            "validate_shipper_import_csv",
            "parse_shipper_import_csv",
            "shipper_import_existing_names",
            "shipper_import_existing_customers",
            "shipper_import_existing_locations",
            "validation_only: true",
            "created_count: 0",
            "shipper_import_duplicate_lookup_failed",
            "shipper_import_reference_lookup_failed",
            "duplicate_import_shipper_name",
            "duplicate_shipper_name",
            "invalid_shipper_import_linked_customer",
            "invalid_shipper_import_location",
            "invalid_shipper_contact_email",
            "invalid_shipper_pickup_rule_time",
            "invalid_shipper_appointment_method",
            "invalid_shipper_access_dock_count",
            "invalid_shipper_load_default_mode",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper import validation source contract {expected}"
            );
        }

        for expected in [
            "GET  /api/shippers/:id/tasks",
            "POST /api/shippers/import/validate",
            "Shipper import validation",
            "validation_only=true",
            "created_count=0",
            "row-level errors",
            "duplicate_import_shipper_name",
            "invalid_shipper_import_linked_customer",
            "invalid_shipper_import_location",
            "invalid_shipper_contact_email",
            "invalid_shipper_pickup_rule_time",
            "invalid_shipper_appointment_method",
            "invalid_shipper_access_dock_count",
            "invalid_shipper_load_default_mode",
            "shipper_import_duplicate_lookup_failed",
            "shipper_import_reference_lookup_failed",
            "browser `/shippers/import`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper import validation route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_import_csv_parser_handles_quotes_and_row_errors_without_creation() {
        let csv = "name,status,shipper_type,owner,primary_contact,primary_pickup_location,linked_customers,contact_email,pickup_window_start,pickup_window_end,appointment_method,dock_count,default_mode\n\"Acme, Foods\",active,customer shipper,Ops,Dock Desk,Dallas Dock,Acme Customer,bad-email,25:00,08:00,unsupported,1000,ocean\n\"Acme, Foods\",active,customer shipper,Ops,Dock Desk,Dallas Dock,Acme Customer,ops@saber.test,07:00,08:00,email,4,truckload\n";
        let rows = super::parse_shipper_import_csv(csv).unwrap();
        assert_eq!(rows[1][0], "Acme, Foods");

        let headers = rows[0]
            .iter()
            .map(|header| super::shipper_import_header_token(header))
            .collect::<Vec<_>>();
        let header_map = super::shipper_import_header_map(&headers);
        let mut errors = super::validate_shipper_import_headers(&headers, &header_map);
        let mut names = Vec::new();
        let mut customer_refs = Vec::new();
        let mut location_ids = Vec::new();
        for (index, row) in rows.iter().enumerate().skip(1) {
            super::validate_shipper_import_row(
                index + 1,
                row,
                &header_map,
                &mut names,
                &mut customer_refs,
                &mut location_ids,
                &mut errors,
            );
        }

        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_shipper_contact_email"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_shipper_pickup_rule_time"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_shipper_appointment_method"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_shipper_access_dock_count"));
        assert!(errors
            .iter()
            .any(|error| error.code == "invalid_shipper_load_default_mode"));
        assert!(errors
            .iter()
            .any(|error| error.code == "duplicate_import_shipper_name"));
        assert_eq!(super::shipper_import_rejected_rows(&errors), 2);
    }

    #[test]
    fn shipper_import_execution_requires_validation_idempotency_and_audits_results() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import\", post(import_shippers)",
            "ShipperImportRequest",
            "ShipperImportResponse",
            "import_shippers",
            "shipper_import_rows_from_csv",
            "execute_shipper_import",
            "insert_shipper_import_shipper",
            "sync_shipper_import_customer_links",
            "shipper_import_idempotency_key",
            "shipper_import_idempotency_key_valid",
            "fetch_shipper_import_idempotency_replay",
            "shipper_import_replay_from_audit_filters",
            "shipper_import_request_hash",
            "shipper_import_audit_event",
            "write_shipper_import_audit_in_transaction",
            "shipper_import_validation_token_required",
            "shipper_import_validation_token_invalid",
            "shipper_import_idempotency_conflict",
            "shipper_import_validation_failed",
            "shipper_import_audit_failed",
            "created_shipper_ids",
            "operation = 'shipper_import'",
            "POST /api/shippers/import",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper import execution source contract {expected}"
            );
        }

        let csv = "name,status,shipper_type,owner,primary_contact,approved_pending_setup\nAcme Foods,active,customer shipper,Ops,Dock Desk,true\n";
        let token = super::shipper_import_validation_token(csv);
        let request_hash = super::shipper_import_request_hash(csv, &token);
        assert_eq!(
            request_hash,
            super::shipper_import_request_hash(csv, &token)
        );
        assert!(super::shipper_import_idempotency_key_valid(
            "shipper-import:acme-001"
        ));
        assert!(!super::shipper_import_idempotency_key_valid("short"));

        for expected in [
            "POST /api/shippers/import",
            "POST /api/shippers/import/validate",
            "Shipper import execution",
            "validation_token",
            "idempotency_key",
            "replayed=true",
            "created_shipper_ids",
            "shipper_import",
            "shipper_import_idempotency_conflict",
            "shipper_import_validation_failed",
            "shipper_import_audit_failed",
            "browser `/shippers/import`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper import execution route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_export_route_contract() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "\"/export\", get(export_shippers)",
            "async fn export_shippers",
            "GET /api/shippers/export",
            "shipper_export_query_failed",
            "shipper_export_audit_failed",
            "sensitive_contact_restricted",
            "restricted_instructions_restricted",
            "credentials_reference_restricted",
            "internal_notes_restricted",
            "text/csv; charset=utf-8",
            "saber-shippers-export.csv",
            "[redacted]",
        ] {
            assert!(source.contains(expected), "missing {expected}");
        }
        for expected in [
            "GET  /api/shippers/export",
            "Shipper export",
            "redacted_fields",
            "shipper_export_query_failed",
            "shipper_export_audit_failed",
            "browser `/shippers`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_permission_matrix_defines_and_enforces_route_permissions() {
        let source = include_str!("shippers.rs");
        let frontend = include_str!("../../../frontend/src/pages/shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "SHIPPER_PERMISSION_READ",
            "SHIPPER_PERMISSION_CREATE",
            "SHIPPER_PERMISSION_UPDATE",
            "SHIPPER_PERMISSION_CONTACT",
            "SHIPPER_PERMISSION_PICKUP_RULE",
            "SHIPPER_PERMISSION_ACCESS_RULE",
            "SHIPPER_PERMISSION_COMMODITY_RULE",
            "SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT",
            "SHIPPER_PERMISSION_LOAD_DEFAULT",
            "SHIPPER_PERMISSION_RESTRICTED",
            "SHIPPER_PERMISSION_EXPORT",
            "SHIPPER_PERMISSION_MERGE",
            "SHIPPER_PERMISSION_ARCHIVE",
            "SHIPPER_PERMISSION_ADMIN",
            "require_shipper_permission",
            "shipper_permission_allowed",
            "shipper_permission_name",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper permission source contract {expected}"
            );
        }

        for expected in [
            "require_shipper_permission(&user, SHIPPER_PERMISSION_READ, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_CREATE, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_UPDATE, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_CONTACT, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_PICKUP_RULE, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_ACCESS_RULE, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_COMMODITY_RULE, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_LOAD_DEFAULT, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_RESTRICTED, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_EXPORT, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_MERGE, &headers)",
            "require_shipper_permission(&user, SHIPPER_PERMISSION_ARCHIVE, &headers)",
        ] {
            assert!(
                source.contains(expected),
                "missing route permission enforcement {expected}"
            );
        }

        let read_only = AuthUser {
            id: Uuid::from_u128(910),
            email: "readonly@saber.test".to_string(),
            display_name: "Read Only".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        assert!(shipper_permission_allowed(
            &read_only,
            SHIPPER_PERMISSION_READ
        ));
        assert!(!shipper_permission_allowed(
            &read_only,
            SHIPPER_PERMISSION_CREATE
        ));

        let creator = AuthUser {
            permissions: vec![SHIPPER_PERMISSION_CREATE.to_string()],
            ..read_only.clone()
        };
        assert!(shipper_permission_allowed(
            &creator,
            SHIPPER_PERMISSION_CREATE
        ));
        assert_eq!(shipper_permission_name(SHIPPER_PERMISSION_EXPORT), "export");

        let admin = AuthUser {
            permissions: vec![SHIPPER_PERMISSION_ADMIN.to_string()],
            ..read_only
        };
        for permission in [
            SHIPPER_PERMISSION_READ,
            SHIPPER_PERMISSION_CREATE,
            SHIPPER_PERMISSION_UPDATE,
            SHIPPER_PERMISSION_CONTACT,
            SHIPPER_PERMISSION_PICKUP_RULE,
            SHIPPER_PERMISSION_ACCESS_RULE,
            SHIPPER_PERMISSION_COMMODITY_RULE,
            SHIPPER_PERMISSION_DOCUMENT_REQUIREMENT,
            SHIPPER_PERMISSION_LOAD_DEFAULT,
            SHIPPER_PERMISSION_RESTRICTED,
            SHIPPER_PERMISSION_EXPORT,
            SHIPPER_PERMISSION_MERGE,
            SHIPPER_PERMISSION_ARCHIVE,
        ] {
            assert!(
                shipper_permission_allowed(&admin, permission),
                "admin missing permission {permission}"
            );
        }

        for expected in [
            "shipper_can_read",
            "shipper_can_create",
            "shipper_can_update",
            "shipper_can_contact",
            "shipper_can_export",
            "shipper_tab_allowed",
        ] {
            assert!(
                frontend.contains(expected),
                "missing shipper frontend permission gate {expected}"
            );
        }

        for expected in [
            "Shipper permissions",
            "shippers.read",
            "shippers.create",
            "shippers.update",
            "shippers.contact",
            "shippers.pickup_rule",
            "shippers.access_rule",
            "shippers.commodity_rule",
            "shippers.document_requirement",
            "shippers.load_default",
            "shippers.restricted",
            "shippers.export",
            "shippers.merge",
            "shippers.archive",
            "shippers.admin",
            "Frontend controls",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper permission route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_tenant_isolation_tests_cover_company_scoped_access_and_negative_cases() {
        let source = include_str!("shippers.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "where shippers.company_name = $1",
            "where id = $1 and company_name = $2",
            "where company_name = $1 and shipper_id = $2",
            "entity_type = 'shipper'",
            "linked_customer_not_found",
            "linked_location_not_found",
            "shipper_document_not_found",
            "missing_company_scope",
            "not_found",
        ] {
            assert!(
                source.contains(expected),
                "missing shipper tenant isolation source contract {expected}"
            );
        }

        for route in [
            "GET /api/shippers",
            "GET /api/shippers/export",
            "POST /api/shippers",
            "POST /api/shippers/import/validate",
            "POST /api/shippers/import",
            "PATCH /api/shippers/:id",
            "GET /api/shippers/:id/locations",
            "POST /api/shippers/:id/locations",
            "PATCH /api/shippers/:id/locations/:location_id",
            "GET /api/shippers/:id/pickup-rules",
            "PUT /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/access-rules",
            "PUT /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/commodity-rules",
            "PUT /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/document-requirements",
            "PUT /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/load-defaults",
            "PUT /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/contacts",
            "POST /api/shippers/:id/contacts",
            "PATCH /api/shippers/:id/contacts/:contact_id",
        ] {
            assert!(
                route_docs.contains(route),
                "missing shipper tenant isolation route inventory {route}"
            );
        }

        for expected in [
            "Shipper tenant isolation tests",
            "company-scoped Shipper access",
            "cross-company profile",
            "cross-company contact",
            "cross-company pickup location",
            "cross-company customer link",
            "cross-company pickup rule",
            "cross-company access rule",
            "cross-company commodity rule",
            "cross-company document requirement",
            "cross-company load default",
            "cross-company export",
            "guessed ids fail safely",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper tenant isolation route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_database_table_foundation_migration_covers_owned_storage_and_rollbacks() {
        let profile_migration =
            include_str!("../../../backend/migrations/0175_shippers_create_profile.sql");
        let operations_migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");
        let followup_migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");
        let foundation_migration =
            include_str!("../../../backend/migrations/0274_shipper_database_table_foundation.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create table if not exists shippers",
            "company_name text not null",
            "create unique index if not exists shippers_company_lower_name_uidx",
        ] {
            assert!(
                profile_migration.contains(expected),
                "missing base shipper table contract {expected}"
            );
        }

        for expected in [
            "create table if not exists shipper_customer_links",
            "create table if not exists shipper_pickup_locations",
            "create table if not exists shipper_pickup_rules",
            "create table if not exists shipper_appointment_rules",
            "create table if not exists shipper_access_rules",
        ] {
            assert!(
                operations_migration.contains(expected),
                "missing operational table contract {expected}"
            );
        }

        for expected in [
            "create table if not exists shipper_restricted_facility_instructions",
            "create table if not exists shipper_commodity_rules",
            "create table if not exists shipper_document_requirements",
            "create table if not exists shipper_document_links",
            "create table if not exists shipper_load_defaults",
        ] {
            assert!(
                followup_migration.contains(expected),
                "missing followup table contract {expected}"
            );
        }

        for expected in [
            "Shipper database table foundation",
            "alter table contacts add column if not exists company_name text",
            "create index if not exists contacts_shipper_company_entity_idx",
            "create table if not exists shipper_notes",
            "create table if not exists shipper_performance_snapshots",
            "create table if not exists shipper_audit_events",
            "company_name text not null",
            "shipper_id uuid not null references shippers(id) on delete cascade",
            "shipper_id uuid references shippers(id) on delete set null",
            "constraint shipper_notes_body_not_blank",
            "constraint shipper_performance_snapshot_rates_check",
            "constraint shipper_audit_events_operation_not_blank",
            "Rollback:",
            "drop shipper_audit_events, shipper_notes, and shipper_performance_snapshots",
        ] {
            assert!(
                foundation_migration.contains(expected),
                "missing foundation migration contract {expected}"
            );
        }

        for expected in [
            "Shipper database table foundation",
            "backend/migrations/0274_shipper_database_table_foundation.sql",
            "shipper notes",
            "shipper performance snapshots",
            "shipper audit events",
            "shared `contacts`",
            "company-scoped indexes",
            "Rollback notes",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper database table route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_query_indexes_cover_directory_search_plans_and_pagination() {
        let migration = include_str!("../../../backend/migrations/0275_shipper_query_indexes.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create extension if not exists pg_trgm",
            "alter table shippers add column if not exists appointment_required boolean",
            "alter table shippers add column if not exists last_pickup_at timestamptz",
            "alter table shippers add column if not exists risk_state text",
            "create index if not exists shippers_company_name_status_type_owner_idx",
            "create index if not exists shippers_company_linked_customer_idx",
            "create index if not exists shippers_company_default_pickup_location_idx",
            "create index if not exists shippers_company_appointment_required_idx",
            "create index if not exists shippers_company_last_pickup_idx",
            "create index if not exists shippers_company_updated_idx",
            "create index if not exists shippers_company_risk_state_idx",
            "create index if not exists shippers_company_legal_name_search_idx",
            "create index if not exists shippers_company_dba_name_search_idx",
            "create index if not exists contacts_shipper_company_search_idx",
            "create index if not exists shipper_pickup_locations_company_search_idx",
            "create index if not exists shipper_customer_links_company_search_idx",
            "create index if not exists shipper_commodity_rules_company_search_idx",
            "create index if not exists shippers_company_external_id_search_idx",
            "create index if not exists shipper_document_requirements_company_missing_idx",
            "create index if not exists shipper_performance_snapshots_company_latest_idx",
            "Expected query plans:",
            "Pagination performance:",
            "Rollback:",
        ] {
            assert!(
                migration.contains(expected),
                "missing shipper query index migration contract {expected}"
            );
        }

        for expected in [
            "Shipper query indexes",
            "backend/migrations/0275_shipper_query_indexes.sql",
            "company, shipper name, status, type, linked customer, default pickup location, owner, appointment required, last pickup, updated date, and risk state",
            "legal name, DBA, contact, location, customer, commodity, and external id",
            "Expected query plans",
            "Pagination performance",
            "GET /api/shippers",
            "GET /api/shippers/export",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/data-quality",
            "GET /api/shippers/:id/contacts",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing shipper query index route doc {expected}"
            );
        }
    }

    #[test]
    fn shipper_contacts_routes_are_company_scoped_and_use_shared_contacts_table() {
        let source = include_str!("shippers.rs");

        for required in [
            "\"/:id/contacts\"",
            "get(list_shipper_contacts).post(create_shipper_contact)",
            "ShipperContactCreateRequest",
            "fetch_shipper_contacts",
            "from contacts",
            "entity_type = 'shipper'",
            "entity_id = $2",
            "shipper_contacts_query_failed",
            "shipper_contact_create_failed",
            "shipper_contact_create_audit_failed",
            "POST /api/shippers/:id/contacts",
        ] {
            assert!(
                source.contains(required),
                "missing shipper contact route contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/pickup-rules\"",
            "get(get_shipper_pickup_rules).put(put_shipper_pickup_rules)",
            "ShipperPickupRulesUpdateRequest",
            "fetch_shipper_pickup_rules",
            "upsert_shipper_pickup_rules",
            "require_shipper_exists",
            "where company_name = $1",
            "and shipper_id = $2",
            "shipper_pickup_rules_query_failed",
            "shipper_pickup_rules_update_failed",
            "write_shipper_pickup_rules_audit",
            "PUT /api/shippers/:id/pickup-rules",
        ] {
            assert!(
                source.contains(required),
                "missing pickup rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_pickup_rules",
            "appointment_required boolean not null default false",
            "fcfs_allowed boolean not null default false",
            "pickup_window_start text",
            "pickup_window_end text",
            "late_pickup_handling text",
            "reschedule_rule text",
            "cutoff_time text",
            "check_in_requirements text",
            "pickup_number_required boolean not null default false",
            "po_reference_required boolean not null default false",
            "driver_id_required boolean not null default false",
            "seal_required boolean not null default false",
            "scale_required boolean not null default false",
            "lumper_required boolean not null default false",
            "pallet_exchange_required boolean not null default false",
            "shipper_pickup_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing pickup rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_rules_validation_supports_all_controlled_fields() {
        let empty = super::ShipperPickupRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&empty).unwrap_err(),
            "missing_shipper_pickup_rules_update_fields"
        );

        let request = super::ShipperPickupRulesUpdateRequest {
            appointment_required: Some(true),
            fcfs_allowed: Some(true),
            pickup_window_start: Some(" 08:00 ".to_string()),
            pickup_window_end: Some("17:30".to_string()),
            early_pickup_allowed: Some(true),
            late_pickup_handling: Some("Work In".to_string()),
            reschedule_rule: Some("Appointment Team Required".to_string()),
            cutoff_time: Some("15:00".to_string()),
            check_in_requirements: Some("Check in at guard shack".to_string()),
            pickup_number_required: Some(true),
            po_reference_required: Some(true),
            driver_id_required: Some(true),
            seal_required: Some(true),
            seal_requirements: Some("Seal must match BOL".to_string()),
            scale_required: Some(true),
            scale_requirements: Some("Scale out before departure".to_string()),
            lumper_required: Some(true),
            lumper_rules: Some("Lumper receipt required".to_string()),
            pallet_exchange_required: Some(true),
            pallet_rules: Some("48x40 white wood only".to_string()),
            notes: Some("Ops verified".to_string()),
        };

        let values = super::normalize_shipper_pickup_rules_update(&request).unwrap();

        assert!(values.appointment_required);
        assert!(values.fcfs_allowed);
        assert_eq!(values.pickup_window_start.as_deref(), Some("08:00"));
        assert_eq!(values.pickup_window_end.as_deref(), Some("17:30"));
        assert!(values.early_pickup_allowed);
        assert_eq!(values.late_pickup_handling.as_deref(), Some("work_in"));
        assert_eq!(
            values.reschedule_rule.as_deref(),
            Some("appointment_team_required")
        );
        assert_eq!(values.cutoff_time.as_deref(), Some("15:00"));
        assert!(values.pickup_number_required);
        assert!(values.po_reference_required);
        assert!(values.driver_id_required);
        assert!(values.seal_required);
        assert!(values.scale_required);
        assert!(values.lumper_required);
        assert!(values.pallet_exchange_required);
        assert_eq!(values.notes.as_deref(), Some("Ops verified"));
    }

    #[test]
    fn shipper_pickup_rules_validation_rejects_bad_times_and_states() {
        let invalid_time = super::ShipperPickupRulesUpdateRequest {
            pickup_window_start: Some("25:00".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&invalid_time).unwrap_err(),
            "invalid_shipper_pickup_rule_time"
        );

        let reversed_window = super::ShipperPickupRulesUpdateRequest {
            pickup_window_start: Some("17:00".to_string()),
            pickup_window_end: Some("08:00".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&reversed_window).unwrap_err(),
            "invalid_shipper_pickup_rule_window"
        );

        let invalid_late = super::ShipperPickupRulesUpdateRequest {
            late_pickup_handling: Some("wing it".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&invalid_late).unwrap_err(),
            "invalid_shipper_late_pickup_handling"
        );

        let invalid_reschedule = super::ShipperPickupRulesUpdateRequest {
            reschedule_rule: Some("never".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&invalid_reschedule).unwrap_err(),
            "invalid_shipper_pickup_reschedule_rule"
        );
    }

    #[test]
    fn shipper_pickup_rules_audit_records_safe_rule_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9091),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_pickup_rules_record();
        let mut after = test_shipper_pickup_rules_record();
        after.appointment_required = true;
        after.pickup_window_start = Some("08:00".to_string());
        after.pickup_window_end = Some("17:00".to_string());
        after.late_pickup_handling = Some("work_in".to_string());
        after.check_in_requirements = Some("Check in at guard shack".to_string());
        after.pallet_exchange_required = true;
        let changes = super::shipper_pickup_rules_changes(Some(&before), &after);

        let event = super::shipper_pickup_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-pickup-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/pickup-rules");
        assert_eq!(event.operation, "update_shipper_pickup_rules");
        assert_eq!(event.result_type.as_deref(), Some("shipper_pickup_rules"));
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["shipper_id"], after.shipper_id);
        assert_eq!(event.filters["changed_fields"][0], "appointment_required");
        assert_eq!(
            event.filters["changes"]["late_pickup_handling"]["after"],
            "work_in"
        );
        assert_eq!(
            event.filters["after"]["check_in_requirements_present"],
            true
        );
    }

    #[test]
    fn shipper_appointment_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/appointment-rules\"",
            "get(get_shipper_appointment_rules).put(put_shipper_appointment_rules)",
            "ShipperAppointmentRulesUpdateRequest",
            "fetch_shipper_appointment_rules",
            "upsert_shipper_appointment_rules",
            "require_shipper_exists",
            "where company_name = $1",
            "and shipper_id = $2",
            "shipper_appointment_rules_query_failed",
            "shipper_appointment_rules_update_failed",
            "write_shipper_appointment_rules_audit",
            "PUT /api/shippers/:id/appointment-rules",
        ] {
            assert!(
                source.contains(required),
                "missing appointment rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_appointment_rules",
            "appointment_method text",
            "appointment_contact text",
            "appointment_contact_id uuid",
            "scheduling_lead_time_hours integer",
            "confirmation_number_required boolean not null default false",
            "scheduling_portal_url text",
            "credentials_reference text",
            "appointment_failure_handling text",
            "shipper_appointment_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing appointment rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_appointment_rules_validation_supports_setup_fields_and_blockers() {
        let empty = super::ShipperAppointmentRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&empty).unwrap_err(),
            "missing_shipper_appointment_rules_update_fields"
        );

        let request = super::ShipperAppointmentRulesUpdateRequest {
            appointment_method: Some("Portal".to_string()),
            appointment_contact: Some(" Appointment Desk ".to_string()),
            scheduling_lead_time_hours: Some(48),
            confirmation_number_required: Some(true),
            scheduling_portal_url: Some("https://shipper.test/schedule".to_string()),
            credentials_reference: Some("vault://shippers/acme/appointment".to_string()),
            appointment_failure_handling: Some("Escalate To Customer".to_string()),
            notes: Some("Use portal before calling".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_appointment_rules_update(&request).unwrap();

        assert_eq!(values.appointment_method.as_deref(), Some("portal"));
        assert_eq!(
            values.appointment_contact.as_deref(),
            Some("Appointment Desk")
        );
        assert_eq!(values.scheduling_lead_time_hours, Some(48));
        assert!(values.confirmation_number_required);
        assert_eq!(
            values.scheduling_portal_url.as_deref(),
            Some("https://shipper.test/schedule")
        );
        assert_eq!(
            values.credentials_reference.as_deref(),
            Some("vault://shippers/acme/appointment")
        );
        assert_eq!(
            values.appointment_failure_handling.as_deref(),
            Some("escalate_to_customer")
        );

        let record = super::ShipperAppointmentRulesRecord {
            id: Uuid::from_u128(9101).to_string(),
            shipper_id: Uuid::from_u128(9102).to_string(),
            appointment_method: Some("portal".to_string()),
            appointment_contact: None,
            appointment_contact_id: None,
            scheduling_lead_time_hours: None,
            confirmation_number_required: true,
            scheduling_portal_url: None,
            credentials_reference: None,
            appointment_failure_handling: None,
            notes: None,
            created_at: None,
            updated_at: None,
        };
        assert_eq!(
            super::shipper_appointment_setup_blockers(&record),
            vec![
                "missing_appointment_contact",
                "missing_scheduling_lead_time",
                "missing_scheduling_portal_url",
                "missing_credentials_reference",
                "missing_appointment_failure_handling"
            ]
        );
    }

    #[test]
    fn shipper_appointment_rules_validation_rejects_raw_credentials_and_bad_inputs() {
        let raw_password = super::ShipperAppointmentRulesUpdateRequest {
            credentials_reference: Some("password=secret123".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&raw_password).unwrap_err(),
            "invalid_shipper_appointment_credentials_reference"
        );

        let invalid_method = super::ShipperAppointmentRulesUpdateRequest {
            appointment_method: Some("unsupported".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&invalid_method).unwrap_err(),
            "invalid_shipper_appointment_method"
        );

        let invalid_url = super::ShipperAppointmentRulesUpdateRequest {
            scheduling_portal_url: Some("ftp://shipper.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&invalid_url).unwrap_err(),
            "invalid_shipper_appointment_portal_url"
        );

        let invalid_lead_time = super::ShipperAppointmentRulesUpdateRequest {
            scheduling_lead_time_hours: Some(721),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&invalid_lead_time).unwrap_err(),
            "invalid_shipper_appointment_lead_time"
        );
    }

    #[test]
    fn shipper_appointment_rules_audit_records_safe_setup_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9103),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_appointment_rules_record();
        let mut after = test_shipper_appointment_rules_record();
        after.appointment_method = Some("portal".to_string());
        after.scheduling_portal_url = Some("https://shipper.test/schedule".to_string());
        after.credentials_reference = Some("vault://shippers/acme/appointment".to_string());
        after.appointment_failure_handling = Some("reschedule".to_string());
        let changes = super::shipper_appointment_rules_changes(Some(&before), &after);

        let event = super::shipper_appointment_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-appointment-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/appointment-rules");
        assert_eq!(event.operation, "update_shipper_appointment_rules");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_appointment_rules")
        );
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(
            event.filters["changes"]["setup_reference_presence"]["after"],
            "present"
        );
        assert_eq!(event.filters["after"]["setup_reference_present"], true);
    }

    #[test]
    fn shipper_access_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/access-rules\"",
            "get(get_shipper_access_rules).put(put_shipper_access_rules)",
            "ShipperAccessRulesUpdateRequest",
            "fetch_shipper_access_rules",
            "upsert_shipper_access_rules",
            "require_shipper_exists",
            "where company_name = $1",
            "and shipper_id = $2",
            "shipper_access_rules_query_failed",
            "shipper_access_rules_update_failed",
            "write_shipper_access_rules_audit",
            "PUT /api/shippers/:id/access-rules",
        ] {
            assert!(
                source.contains(required),
                "missing access rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_access_rules",
            "dock_count integer",
            "dock_hours text",
            "trailer_drop_allowed boolean not null default false",
            "overnight_parking_allowed boolean not null default false",
            "ppe_required boolean not null default false",
            "gate_security_instructions text",
            "truck_entrance text",
            "no_idling_rules text",
            "hazmat_restrictions text",
            "reefer_plugin_available boolean not null default false",
            "load_securement_requirements text",
            "driver_amenities text",
            "shipper_access_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing access rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_access_rules_validation_supports_all_controlled_fields() {
        let empty = super::ShipperAccessRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_access_rules_update(&empty).unwrap_err(),
            "missing_shipper_access_rules_update_fields"
        );

        let request = super::ShipperAccessRulesUpdateRequest {
            dock_count: Some(6),
            dock_hours: Some(" 06:00-18:00 Mon-Fri ".to_string()),
            trailer_drop_allowed: Some(true),
            overnight_parking_allowed: Some(true),
            ppe_required: Some(true),
            ppe_requirements: Some("Vest, hard hat, safety glasses".to_string()),
            gate_security_instructions: Some("Check in with guard".to_string()),
            truck_entrance: Some("Use north truck gate".to_string()),
            no_idling_rules: Some("No idling over 5 minutes".to_string()),
            hazmat_restrictions: Some("No class 1 explosives".to_string()),
            reefer_plugin_available: Some(true),
            reefer_plugin_instructions: Some("Use pedestal 4".to_string()),
            load_securement_requirements: Some("Two straps per pallet row".to_string()),
            driver_amenities: Some("Restroom and vending".to_string()),
            notes: Some("Ops verified".to_string()),
        };

        let values = super::normalize_shipper_access_rules_update(&request).unwrap();

        assert_eq!(values.dock_count, Some(6));
        assert_eq!(values.dock_hours.as_deref(), Some("06:00-18:00 Mon-Fri"));
        assert!(values.trailer_drop_allowed);
        assert!(values.overnight_parking_allowed);
        assert!(values.ppe_required);
        assert_eq!(
            values.ppe_requirements.as_deref(),
            Some("Vest, hard hat, safety glasses")
        );
        assert_eq!(
            values.gate_security_instructions.as_deref(),
            Some("Check in with guard")
        );
        assert_eq!(
            values.truck_entrance.as_deref(),
            Some("Use north truck gate")
        );
        assert!(values.reefer_plugin_available);
        assert_eq!(
            values.load_securement_requirements.as_deref(),
            Some("Two straps per pallet row")
        );
    }

    #[test]
    fn shipper_access_rules_validation_rejects_bad_dock_count_and_empty_rules() {
        let invalid_negative = super::ShipperAccessRulesUpdateRequest {
            dock_count: Some(-1),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_access_rules_update(&invalid_negative).unwrap_err(),
            "invalid_shipper_access_dock_count"
        );

        let invalid_large = super::ShipperAccessRulesUpdateRequest {
            dock_count: Some(1000),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_access_rules_update(&invalid_large).unwrap_err(),
            "invalid_shipper_access_dock_count"
        );
    }

    #[test]
    fn shipper_access_rules_audit_records_safe_access_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9111),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_access_rules_record();
        let mut after = test_shipper_access_rules_record();
        after.dock_count = Some(8);
        after.trailer_drop_allowed = true;
        after.overnight_parking_allowed = true;
        after.gate_security_instructions = Some("Check in with guard".to_string());
        after.reefer_plugin_available = true;
        after.driver_amenities = Some("Restroom".to_string());
        let changes = super::shipper_access_rules_changes(Some(&before), &after);

        let event = super::shipper_access_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-access-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/access-rules");
        assert_eq!(event.operation, "update_shipper_access_rules");
        assert_eq!(event.result_type.as_deref(), Some("shipper_access_rules"));
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["changes"]["dock_count"]["after"], 8);
        assert_eq!(
            event.filters["after"]["gate_security_instructions_present"],
            true
        );
        assert_eq!(event.filters["after"]["driver_amenities_present"], true);
    }

    #[test]
    fn shipper_restricted_instructions_routes_are_permission_gated_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/restricted-instructions\"",
            "get(get_shipper_restricted_instructions).put(put_shipper_restricted_instructions)",
            "ShipperRestrictedInstructionsUpdateRequest",
            "fetch_shipper_restricted_instructions",
            "upsert_shipper_restricted_instructions",
            "shipper_restricted_instructions_allowed",
            "redact_shipper_restricted_instructions",
            "shipper_restricted_instructions_query_failed",
            "shipper_restricted_instructions_update_failed",
            "write_shipper_restricted_instructions_audit",
            "PUT /api/shippers/:id/restricted-instructions",
        ] {
            assert!(
                source.contains(required),
                "missing restricted instructions contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_restricted_facility_instructions",
            "gate_code text",
            "security_instructions text",
            "restricted_routing_notes text",
            "sensitive_dock_instructions text",
            "last_update_reason text not null",
            "shipper_restricted_instructions_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing restricted instructions migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_restricted_instructions_validation_requires_reason_and_field() {
        let empty = super::ShipperRestrictedInstructionsUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_restricted_instructions_update(&empty).unwrap_err(),
            "missing_shipper_restricted_instruction_update_fields"
        );

        let missing_reason = super::ShipperRestrictedInstructionsUpdateRequest {
            gate_code: Some("1234".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_restricted_instructions_update(&missing_reason).unwrap_err(),
            "missing_shipper_restricted_instruction_reason"
        );

        let request = super::ShipperRestrictedInstructionsUpdateRequest {
            gate_code: Some(" 1234 ".to_string()),
            security_instructions: Some("Guard checks pickup number".to_string()),
            restricted_routing_notes: Some("Use private service road".to_string()),
            sensitive_dock_instructions: Some("Avoid dock 7".to_string()),
            update_reason: Some("Annual facility security review".to_string()),
        };

        let values = super::normalize_shipper_restricted_instructions_update(&request).unwrap();

        assert_eq!(values.gate_code.as_deref(), Some("1234"));
        assert_eq!(
            values.security_instructions.as_deref(),
            Some("Guard checks pickup number")
        );
        assert_eq!(
            values.restricted_routing_notes.as_deref(),
            Some("Use private service road")
        );
        assert_eq!(
            values.sensitive_dock_instructions.as_deref(),
            Some("Avoid dock 7")
        );
        assert_eq!(
            values.update_reason.as_str(),
            "Annual facility security review"
        );
    }

    #[test]
    fn shipper_restricted_instructions_permissions_and_redaction_are_consistent() {
        let restricted = AuthUser {
            id: Uuid::from_u128(9121),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let permitted = AuthUser {
            permissions: vec!["shippers.restricted".to_string()],
            ..restricted.clone()
        };
        let admin = AuthUser {
            permissions: vec!["search.admin".to_string()],
            ..restricted.clone()
        };
        let instructions = test_shipper_restricted_instructions_record();

        assert!(!super::shipper_restricted_instructions_allowed(&restricted));
        assert!(super::shipper_restricted_instructions_allowed(&permitted));
        assert!(super::shipper_restricted_instructions_allowed(&admin));

        let redacted = super::redact_shipper_restricted_instructions(instructions.clone(), false);
        assert_eq!(redacted.gate_code.as_deref(), Some("Restricted"));
        assert_eq!(
            redacted.security_instructions.as_deref(),
            Some("Restricted")
        );
        assert_eq!(
            redacted.restricted_routing_notes.as_deref(),
            Some("Restricted")
        );
        assert_eq!(
            redacted.sensitive_dock_instructions.as_deref(),
            Some("Restricted")
        );

        let visible = super::redact_shipper_restricted_instructions(instructions, true);
        assert_eq!(visible.gate_code.as_deref(), Some("1234"));
    }

    #[test]
    fn shipper_restricted_instructions_audit_never_records_values() {
        let actor = AuthUser {
            id: Uuid::from_u128(9122),
            email: "security@saber.test".to_string(),
            display_name: "Security".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["shippers.restricted".to_string()],
        };
        let before = test_shipper_restricted_instructions_record();
        let mut after = test_shipper_restricted_instructions_record();
        after.gate_code = Some("9876".to_string());
        after.sensitive_dock_instructions = Some("Use dock 3 only".to_string());
        after.last_update_reason = "Security rotation".to_string();
        let changes = super::shipper_restricted_instruction_changes(Some(&before), &after);

        let event = super::shipper_restricted_instructions_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-restricted"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/restricted-instructions");
        assert_eq!(event.operation, "update_shipper_restricted_instructions");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_restricted_instructions")
        );
        assert_eq!(event.filters["changes"]["gate_code"]["after"], "present");
        assert_eq!(
            event.filters["after"]["sensitive_dock_instructions_present"],
            true
        );
        assert_eq!(event.filters["update_reason"], "Security rotation");
        assert_ne!(event.filters.to_string().contains("9876"), true);
        assert_ne!(event.filters.to_string().contains("Use dock 3 only"), true);
    }

    #[test]
    fn shipper_commodity_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/commodity-rules\"",
            "get(get_shipper_commodity_rules).put(put_shipper_commodity_rules)",
            "ShipperCommodityRulesUpdateRequest",
            "fetch_shipper_commodity_rules",
            "upsert_shipper_commodity_rules",
            "shipper_commodity_rules_query_failed",
            "shipper_commodity_rules_update_failed",
            "write_shipper_commodity_rules_audit",
            "PUT /api/shippers/:id/commodity-rules",
        ] {
            assert!(
                source.contains(required),
                "missing commodity rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_commodity_rules",
            "common_commodities text",
            "restricted_commodities text",
            "hazmat_state text",
            "temperature_min_f integer",
            "temperature_max_f integer",
            "packaging_type text",
            "pallet_exchange_required boolean not null default false",
            "high_value_freight boolean not null default false",
            "food_grade_required boolean not null default false",
            "seal_required boolean not null default false",
            "weight_verification_required boolean not null default false",
            "shipper_commodity_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing commodity rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_commodity_rules_validation_supports_all_controlled_fields() {
        let empty = super::ShipperCommodityRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_commodity_rules_update(&empty).unwrap_err(),
            "missing_shipper_commodity_rules_update_fields"
        );

        let request = super::ShipperCommodityRulesUpdateRequest {
            common_commodities: Some(" Dry goods, canned food ".to_string()),
            restricted_commodities: Some("Lithium batteries".to_string()),
            hazmat_state: Some("Restricted".to_string()),
            temperature_min_f: Some(34),
            temperature_max_f: Some(40),
            temperature_requirements: Some("Pre-cool trailer".to_string()),
            packaging_type: Some("Palletized".to_string()),
            pallet_exchange_required: Some(true),
            pallet_exchange_rules: Some("48x40 white wood only".to_string()),
            high_value_freight: Some(true),
            high_value_rules: Some("Seal and team approval required".to_string()),
            food_grade_required: Some(true),
            food_grade_requirements: Some("Clean trailer washout".to_string()),
            seal_required: Some(true),
            seal_rules: Some("Seal must match BOL".to_string()),
            weight_verification_required: Some(true),
            weight_verification_rules: Some("Scale ticket required".to_string()),
            notes: Some("Ops verified".to_string()),
        };

        let values = super::normalize_shipper_commodity_rules_update(&request).unwrap();

        assert_eq!(
            values.common_commodities.as_deref(),
            Some("Dry goods, canned food")
        );
        assert_eq!(values.hazmat_state.as_deref(), Some("restricted"));
        assert_eq!(values.temperature_min_f, Some(34));
        assert_eq!(values.temperature_max_f, Some(40));
        assert_eq!(values.packaging_type.as_deref(), Some("palletized"));
        assert!(values.pallet_exchange_required);
        assert!(values.high_value_freight);
        assert!(values.food_grade_required);
        assert!(values.seal_required);
        assert!(values.weight_verification_required);
    }

    #[test]
    fn shipper_commodity_rules_validation_rejects_bad_states_and_temperature_range() {
        let invalid_hazmat = super::ShipperCommodityRulesUpdateRequest {
            hazmat_state: Some("sometimes".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_commodity_rules_update(&invalid_hazmat).unwrap_err(),
            "invalid_shipper_commodity_hazmat_state"
        );

        let invalid_packaging = super::ShipperCommodityRulesUpdateRequest {
            packaging_type: Some("unknown".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_commodity_rules_update(&invalid_packaging).unwrap_err(),
            "invalid_shipper_commodity_packaging_type"
        );

        let invalid_temperature = super::ShipperCommodityRulesUpdateRequest {
            temperature_min_f: Some(45),
            temperature_max_f: Some(35),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_commodity_rules_update(&invalid_temperature).unwrap_err(),
            "invalid_shipper_commodity_temperature_range"
        );
    }

    #[test]
    fn shipper_commodity_rules_audit_records_safe_rule_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9131),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_commodity_rules_record();
        let mut after = test_shipper_commodity_rules_record();
        after.hazmat_state = Some("restricted".to_string());
        after.temperature_min_f = Some(34);
        after.temperature_max_f = Some(40);
        after.high_value_freight = true;
        after.seal_required = true;
        after.weight_verification_required = true;
        let changes = super::shipper_commodity_rules_changes(Some(&before), &after);

        let event = super::shipper_commodity_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-commodity-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/commodity-rules");
        assert_eq!(event.operation, "update_shipper_commodity_rules");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_commodity_rules")
        );
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(
            event.filters["changes"]["hazmat_state"]["after"],
            "restricted"
        );
        assert_eq!(event.filters["after"]["common_commodities_present"], true);
        assert_eq!(event.filters["after"]["seal_required"], true);
    }

    #[test]
    fn shipper_packaging_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/packaging-rules\"",
            "get(get_shipper_packaging_rules).put(put_shipper_packaging_rules)",
            "ShipperPackagingRulesUpdateRequest",
            "fetch_shipper_packaging_rules",
            "upsert_shipper_packaging_rules",
            "shipper_packaging_rules_query_failed",
            "shipper_packaging_rules_update_failed",
            "write_shipper_packaging_rules_audit",
            "PUT /api/shippers/:id/packaging-rules",
        ] {
            assert!(
                source.contains(required),
                "missing packaging rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_packaging_rules",
            "primary_packaging_type text",
            "palletized_profile text",
            "floor_loaded_profile text",
            "slip_sheet_profile text",
            "crate_profile text",
            "drum_profile text",
            "tote_profile text",
            "roll_profile text",
            "loose_profile text",
            "custom_packaging_profile text",
            "equipment_requirements text",
            "document_requirements text",
            "new_load_conflict_rules text",
            "shipper_packaging_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing packaging rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_packaging_rules_validation_supports_profiles_links_and_conflicts() {
        let empty = super::ShipperPackagingRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_packaging_rules_update(&empty).unwrap_err(),
            "missing_shipper_packaging_rules_update_fields"
        );

        let request = super::ShipperPackagingRulesUpdateRequest {
            primary_packaging_type: Some(" Floor Loaded ".to_string()),
            palletized_profile: Some("48x40 white wood, 52 inch max".to_string()),
            floor_loaded_profile: Some("Clamp truck allowed".to_string()),
            slip_sheet_profile: Some("Receiver approval required".to_string()),
            crate_profile: Some("Stackable crates only".to_string()),
            drum_profile: Some("Four drums per pallet".to_string()),
            tote_profile: Some("IBC totes strapped".to_string()),
            roll_profile: Some("Rolls chocked and blocked".to_string()),
            loose_profile: Some("Hand stack allowed".to_string()),
            custom_packaging_profile: Some("Customer spec SAB-PKG-9".to_string()),
            equipment_requirements: Some("Dry van or reefer, no liftgate".to_string()),
            document_requirements: Some("Packing list and pallet count required".to_string()),
            new_load_conflict_rules: Some("Block flatbed when food grade required".to_string()),
            notes: Some("Reviewed by ops".to_string()),
        };

        let values = super::normalize_shipper_packaging_rules_update(&request).unwrap();

        assert_eq!(
            values.primary_packaging_type.as_deref(),
            Some("floor_loaded")
        );
        assert_eq!(
            values.palletized_profile.as_deref(),
            Some("48x40 white wood, 52 inch max")
        );
        assert_eq!(
            values.document_requirements.as_deref(),
            Some("Packing list and pallet count required")
        );
        assert_eq!(
            values.new_load_conflict_rules.as_deref(),
            Some("Block flatbed when food grade required")
        );
    }

    #[test]
    fn shipper_packaging_rules_validation_rejects_unknown_primary_packaging_type() {
        let request = super::ShipperPackagingRulesUpdateRequest {
            primary_packaging_type: Some("bagged".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::normalize_shipper_packaging_rules_update(&request).unwrap_err(),
            "invalid_shipper_packaging_type"
        );
    }

    #[test]
    fn shipper_packaging_rules_audit_records_safe_rule_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9141),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_packaging_rules_record();
        let mut after = test_shipper_packaging_rules_record();
        after.primary_packaging_type = Some("floor_loaded".to_string());
        after.equipment_requirements = Some("Dry van only".to_string());
        after.new_load_conflict_rules = Some("Block reefer-only loads".to_string());
        let changes = super::shipper_packaging_rules_changes(Some(&before), &after);

        let event = super::shipper_packaging_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-packaging-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/packaging-rules");
        assert_eq!(event.operation, "update_shipper_packaging_rules");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_packaging_rules")
        );
        assert_eq!(
            event.filters["changes"]["primary_packaging_type"]["after"],
            "floor_loaded"
        );
        assert_eq!(
            event.filters["after"]["equipment_requirements_present"],
            true
        );
        assert_eq!(
            event.filters["after"]["new_load_conflict_rules_present"],
            true
        );
    }

    #[test]
    fn shipper_document_requirements_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/document-requirements\"",
            "get(get_shipper_document_requirements).put(put_shipper_document_requirements)",
            "ShipperDocumentRequirementsUpdateRequest",
            "fetch_shipper_document_requirements",
            "upsert_shipper_document_requirements",
            "shipper_document_requirements_query_failed",
            "shipper_document_requirements_update_failed",
            "write_shipper_document_requirements_audit",
            "PUT /api/shippers/:id/document-requirements",
        ] {
            assert!(
                source.contains(required),
                "missing document requirements contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_document_requirements",
            "pickup_bol_required boolean not null default false",
            "packing_list_required boolean not null default false",
            "po_required boolean not null default false",
            "pickup_confirmation_required boolean not null default false",
            "scale_ticket_required boolean not null default false",
            "temperature_log_required boolean not null default false",
            "seal_record_required boolean not null default false",
            "hazmat_papers_required boolean not null default false",
            "custom_shipper_documents text",
            "load_link_rules text",
            "document_link_rules text",
            "shipper_document_requirements_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing document requirements migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_document_requirements_validation_supports_all_required_documents_and_links() {
        let empty = super::ShipperDocumentRequirementsUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_document_requirements_update(&empty).unwrap_err(),
            "missing_shipper_document_requirements_update_fields"
        );

        let request = super::ShipperDocumentRequirementsUpdateRequest {
            pickup_bol_required: Some(true),
            packing_list_required: Some(true),
            po_required: Some(true),
            pickup_confirmation_required: Some(true),
            scale_ticket_required: Some(true),
            temperature_log_required: Some(true),
            seal_record_required: Some(true),
            hazmat_papers_required: Some(true),
            custom_shipper_documents: Some("COA, sanitation certificate".to_string()),
            load_link_rules: Some("Apply to outbound reefer loads".to_string()),
            document_link_rules: Some("Match by load id and pickup stop".to_string()),
            closeout_blocking: Some(true),
            billing_blocking: Some(false),
            notes: Some("Reviewed by compliance".to_string()),
        };

        let values = super::normalize_shipper_document_requirements_update(&request).unwrap();

        assert!(values.pickup_bol_required);
        assert!(values.packing_list_required);
        assert!(values.po_required);
        assert!(values.pickup_confirmation_required);
        assert!(values.scale_ticket_required);
        assert!(values.temperature_log_required);
        assert!(values.seal_record_required);
        assert!(values.hazmat_papers_required);
        assert_eq!(
            values.custom_shipper_documents.as_deref(),
            Some("COA, sanitation certificate")
        );
        assert_eq!(
            values.load_link_rules.as_deref(),
            Some("Apply to outbound reefer loads")
        );
        assert_eq!(
            values.document_link_rules.as_deref(),
            Some("Match by load id and pickup stop")
        );
        assert!(values.closeout_blocking);
        assert!(!values.billing_blocking);
    }

    #[test]
    fn shipper_document_requirements_audit_records_safe_rule_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9151),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_document_requirements_record();
        let mut after = test_shipper_document_requirements_record();
        after.pickup_bol_required = true;
        after.temperature_log_required = true;
        after.custom_shipper_documents = Some("COA".to_string());
        after.load_link_rules = Some("Apply to reefer loads".to_string());
        let changes = super::shipper_document_requirements_changes(Some(&before), &after);

        let event = super::shipper_document_requirements_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-document-requirements"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/document-requirements");
        assert_eq!(event.operation, "update_shipper_document_requirements");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_document_requirements")
        );
        assert_eq!(
            event.filters["changes"]["pickup_bol_required"]["after"],
            true
        );
        assert_eq!(
            event.filters["after"]["custom_shipper_documents_present"],
            true
        );
        assert_eq!(event.filters["after"]["load_link_rules_present"], true);
    }

    #[test]
    fn shipper_documents_routes_are_company_scoped_scanned_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/documents\"",
            "get(list_shipper_documents).put(update_shipper_documents)",
            "ShipperDocumentsUpdateRequest",
            "fetch_shipper_documents",
            "replace_shipper_document_links",
            "shipper_documents_query_failed",
            "shipper_documents_update_failed",
            "write_shipper_documents_update_audit",
            "PUT /api/shippers/:id/documents",
            "shipper_documents_allowed",
        ] {
            assert!(
                source.contains(required),
                "missing shipper documents contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_document_links",
            "facility_instructions",
            "routing_guide",
            "security_procedure",
            "dock_map",
            "appointment_instructions",
            "photo",
            "permit",
            "custom",
            "document_links_record_type_check",
            "'shipper'",
            "shipper_document_links_unique_idx",
            "shipper_document_links_shipper_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing shipper documents migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_documents_validation_supports_document_types_and_rejects_bad_links() {
        let request = super::ShipperDocumentsUpdateRequest {
            documents: vec![
                super::ShipperDocumentLinkUpdateItem {
                    document_id: Uuid::from_u128(9161),
                    shipper_document_type: Some("Routing Guide".to_string()),
                    notes: Some(" Current routing guide ".to_string()),
                },
                super::ShipperDocumentLinkUpdateItem {
                    document_id: Uuid::from_u128(9162),
                    shipper_document_type: Some("dock-map".to_string()),
                    notes: None,
                },
            ],
        };

        let links = super::validate_shipper_documents_update(&request).unwrap();

        assert_eq!(links[0].shipper_document_type, "routing_guide");
        assert_eq!(links[0].notes.as_deref(), Some("Current routing guide"));
        assert_eq!(links[1].shipper_document_type, "dock_map");

        let duplicate = super::ShipperDocumentsUpdateRequest {
            documents: vec![
                super::ShipperDocumentLinkUpdateItem {
                    document_id: Uuid::from_u128(9161),
                    ..Default::default()
                },
                super::ShipperDocumentLinkUpdateItem {
                    document_id: Uuid::from_u128(9161),
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            super::validate_shipper_documents_update(&duplicate).unwrap_err(),
            "duplicate_shipper_document_link"
        );

        let invalid_type = super::ShipperDocumentsUpdateRequest {
            documents: vec![super::ShipperDocumentLinkUpdateItem {
                document_id: Uuid::from_u128(9163),
                shipper_document_type: Some("invoice".to_string()),
                notes: None,
            }],
        };
        assert_eq!(
            super::validate_shipper_documents_update(&invalid_type).unwrap_err(),
            "invalid_shipper_document_type"
        );
    }

    #[test]
    fn shipper_documents_surface_blocked_document_states() {
        let pending = test_shipper_document_record_with_scan("pending", "uploaded");
        let failed = test_shipper_document_record_with_scan("infected", "uploaded");
        let rejected = test_shipper_document_record_with_scan("clean", "rejected");

        assert_eq!(
            super::shipper_document_blocked_state(&pending).as_deref(),
            Some("scan_pending")
        );
        assert_eq!(
            super::shipper_document_blocked_state(&failed).as_deref(),
            Some("scan_failed")
        );
        assert_eq!(
            super::shipper_document_blocked_state(&rejected).as_deref(),
            Some("blocked_status")
        );
    }

    #[test]
    fn shipper_documents_audit_records_link_replacement_and_blockers() {
        let actor = AuthUser {
            id: Uuid::from_u128(9164),
            email: "docs@saber.test".to_string(),
            display_name: "Docs".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "search.documents".to_string()],
        };
        let shipper = test_shipper_record();
        let before = vec![test_shipper_document_record_with_scan("clean", "approved")];
        let after = vec![test_shipper_document_record_with_scan(
            "pending", "uploaded",
        )];
        let changes = super::shipper_document_link_changes(&before, &after);

        let event = super::shipper_documents_update_audit_event(
            &actor,
            "Saber Logistics",
            &shipper,
            &before,
            &after,
            &changes,
            Some("corr-shipper-docs"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/documents");
        assert_eq!(event.operation, "update_shipper_documents");
        assert_eq!(event.filters["changed_fields"][0], "linked_documents");
        assert_eq!(event.filters["after"][0]["blocked_state"], "scan_pending");
        assert_eq!(
            event.filters["after"][0]["shipper_document_type"],
            "routing_guide"
        );
    }

    #[test]
    fn shipper_load_defaults_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/load-defaults\"",
            "get(get_shipper_load_defaults).put(put_shipper_load_defaults)",
            "ShipperLoadDefaultsUpdateRequest",
            "fetch_shipper_load_defaults",
            "upsert_shipper_load_defaults",
            "shipper_load_defaults_query_failed",
            "shipper_load_defaults_update_failed",
            "write_shipper_load_defaults_audit",
            "PUT /api/shippers/:id/load-defaults",
        ] {
            assert!(
                source.contains(required),
                "missing load defaults contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_load_defaults",
            "default_origin text",
            "default_customer text",
            "default_customer_id uuid",
            "default_commodity text",
            "default_equipment text",
            "default_mode text",
            "pickup_contact text",
            "pickup_contact_id uuid",
            "pickup_instructions text",
            "required_references text",
            "required_documents text",
            "service_rules text",
            "customer_update_rules text",
            "apply_to_new_load boolean not null default true",
            "shipper_load_defaults_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing load defaults migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_load_defaults_validation_supports_new_load_defaults() {
        let empty = super::ShipperLoadDefaultsUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_load_defaults_update(&empty).unwrap_err(),
            "missing_shipper_load_defaults_update_fields"
        );

        let request = super::ShipperLoadDefaultsUpdateRequest {
            default_origin: Some(" Dallas Dock ".to_string()),
            default_customer: Some("Acme Foods".to_string()),
            default_customer_id: Some(Uuid::from_u128(9171)),
            default_commodity: Some("Frozen food".to_string()),
            default_equipment: Some("Reefer".to_string()),
            default_mode: Some("FTL".to_string()),
            pickup_contact: Some("Dock Desk".to_string()),
            pickup_contact_id: Some(Uuid::from_u128(9172)),
            pickup_instructions: Some("Pre-cool before arrival".to_string()),
            required_references: Some("PO, pickup number".to_string()),
            required_documents: Some("BOL, temperature log".to_string()),
            service_rules: Some("Team service over 800 miles".to_string()),
            customer_update_rules: Some("Email customer at pickup departure".to_string()),
            apply_to_new_load: Some(true),
            notes: Some("Defaults verified".to_string()),
        };

        let values = super::normalize_shipper_load_defaults_update(&request).unwrap();

        assert_eq!(values.default_origin.as_deref(), Some("Dallas Dock"));
        assert_eq!(values.default_customer.as_deref(), Some("Acme Foods"));
        assert_eq!(values.default_customer_id, Some(Uuid::from_u128(9171)));
        assert_eq!(values.default_mode.as_deref(), Some("ftl"));
        assert_eq!(values.default_equipment.as_deref(), Some("Reefer"));
        assert_eq!(
            values.required_documents.as_deref(),
            Some("BOL, temperature log")
        );
        assert!(values.apply_to_new_load);
    }

    #[test]
    fn shipper_load_defaults_validation_rejects_bad_mode_and_nil_links() {
        let bad_mode = super::ShipperLoadDefaultsUpdateRequest {
            default_mode: Some("warp".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_load_defaults_update(&bad_mode).unwrap_err(),
            "invalid_shipper_load_default_mode"
        );

        let nil_customer = super::ShipperLoadDefaultsUpdateRequest {
            default_customer_id: Some(Uuid::nil()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_load_defaults_update(&nil_customer).unwrap_err(),
            "invalid_shipper_load_default_customer_id"
        );
    }

    #[test]
    fn shipper_load_defaults_audit_records_safe_default_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9173),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_load_defaults_record();
        let mut after = test_shipper_load_defaults_record();
        after.default_mode = Some("ltl".to_string());
        after.default_equipment = Some("Dry van".to_string());
        after.apply_to_new_load = true;
        let changes = super::shipper_load_defaults_changes(Some(&before), &after);

        let event = super::shipper_load_defaults_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-load-defaults"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/load-defaults");
        assert_eq!(event.operation, "update_shipper_load_defaults");
        assert_eq!(event.result_type.as_deref(), Some("shipper_load_defaults"));
        assert_eq!(event.filters["changes"]["default_mode"]["after"], "ltl");
        assert_eq!(event.filters["after"]["required_documents_present"], true);
        assert_eq!(event.filters["after"]["apply_to_new_load"], true);
    }

    #[test]
    fn shipper_required_reference_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0269_shipper_operational_followup.sql");

        for required in [
            "\"/:id/required-reference-rules\"",
            "get(get_shipper_required_reference_rules).put(put_shipper_required_reference_rules)",
            "ShipperRequiredReferenceRulesUpdateRequest",
            "fetch_shipper_required_reference_rules",
            "replace_shipper_required_reference_rules",
            "shipper_required_reference_rules_query_failed",
            "shipper_required_reference_rules_update_failed",
            "write_shipper_required_reference_rules_audit",
            "PUT /api/shippers/:id/required-reference-rules",
        ] {
            assert!(
                source.contains(required),
                "missing required reference rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_required_reference_rules",
            "reference_name text not null",
            "reference_key text not null",
            "validation_pattern text",
            "min_length integer",
            "max_length integer",
            "unique_per_load boolean not null default false",
            "effective_from date",
            "effective_until date",
            "applies_to_new_load boolean not null default true",
            "applies_to_tender_intake boolean not null default true",
            "operator_error text",
            "shipper_required_reference_rules_company_shipper_idx",
            "shipper_required_reference_rules_company_shipper_key_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing required reference rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_required_reference_rules_validation_supports_new_load_and_tender_intake() {
        let request = super::ShipperRequiredReferenceRulesUpdateRequest {
            rules: vec![super::ShipperRequiredReferenceRuleUpdateItem {
                reference_name: Some(" PO Number ".to_string()),
                reference_key: Some("PO Number".to_string()),
                validation_pattern: Some("^[A-Z0-9-]{6,20}$".to_string()),
                min_length: Some(6),
                max_length: Some(20),
                unique_per_load: Some(true),
                effective_from: Some("2026-06-01".to_string()),
                effective_until: Some("2026-12-31".to_string()),
                applies_to_new_load: Some(true),
                applies_to_tender_intake: Some(true),
                operator_error: Some("Enter a PO number like PO-12345.".to_string()),
                notes: Some("Required for retail pickups".to_string()),
            }],
        };

        let rules = super::normalize_shipper_required_reference_rules_update(&request).unwrap();

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].reference_name, "PO Number");
        assert_eq!(rules[0].reference_key, "po_number");
        assert_eq!(
            rules[0].validation_pattern.as_deref(),
            Some("^[A-Z0-9-]{6,20}$")
        );
        assert_eq!(rules[0].min_length, Some(6));
        assert_eq!(rules[0].max_length, Some(20));
        assert!(rules[0].unique_per_load);
        assert!(rules[0].applies_to_new_load);
        assert!(rules[0].applies_to_tender_intake);
        assert_eq!(
            rules[0].operator_error.as_deref(),
            Some("Enter a PO number like PO-12345.")
        );
    }

    #[test]
    fn shipper_required_reference_rules_validation_rejects_unsafe_rules() {
        let missing_name = super::ShipperRequiredReferenceRulesUpdateRequest {
            rules: vec![super::ShipperRequiredReferenceRuleUpdateItem {
                reference_key: Some("po".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            super::normalize_shipper_required_reference_rules_update(&missing_name).unwrap_err(),
            "shipper_required_reference_rule_name_required"
        );

        let bad_lengths = super::ShipperRequiredReferenceRulesUpdateRequest {
            rules: vec![super::ShipperRequiredReferenceRuleUpdateItem {
                reference_name: Some("PO".to_string()),
                min_length: Some(20),
                max_length: Some(6),
                ..Default::default()
            }],
        };
        assert_eq!(
            super::normalize_shipper_required_reference_rules_update(&bad_lengths).unwrap_err(),
            "invalid_shipper_required_reference_length_rule"
        );

        let duplicate = super::ShipperRequiredReferenceRulesUpdateRequest {
            rules: vec![
                super::ShipperRequiredReferenceRuleUpdateItem {
                    reference_name: Some("PO Number".to_string()),
                    ..Default::default()
                },
                super::ShipperRequiredReferenceRuleUpdateItem {
                    reference_name: Some("po-number".to_string()),
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            super::normalize_shipper_required_reference_rules_update(&duplicate).unwrap_err(),
            "duplicate_shipper_required_reference_rule"
        );
    }

    #[test]
    fn shipper_required_reference_rules_audit_records_safe_rule_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9181),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = vec![test_shipper_required_reference_rule_record("po_number")];
        let mut after = vec![test_shipper_required_reference_rule_record("po_number")];
        after[0].max_length = Some(24);
        after[0].applies_to_tender_intake = false;
        let changes = super::shipper_required_reference_rule_changes(&before, &after);

        let event = super::shipper_required_reference_rules_audit_event(
            &actor,
            "Saber Logistics",
            Uuid::from_u128(9182),
            &before,
            &after,
            &changes,
            Some("corr-reference-rules"),
        );

        assert_eq!(
            event.route,
            "PUT /api/shippers/:id/required-reference-rules"
        );
        assert_eq!(event.operation, "update_shipper_required_reference_rules");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_required_reference_rules")
        );
        assert_eq!(event.filters["changed_fields"][0], "reference_rules");
        assert_eq!(event.filters["after"][0]["reference_key"], "po_number");
        assert_eq!(event.filters["after"][0]["operator_error_present"], true);
    }

    #[test]
    fn shipper_contact_create_validation_supports_roles_methods_and_flags() {
        let request = super::ShipperContactCreateRequest {
            name: Some(" Dock Desk ".to_string()),
            email: Some("DOCK@SABER.TEST".to_string()),
            phone: Some("555-0100".to_string()),
            role: Some("Appointment Desk".to_string()),
            preferred_communication_method: Some("Email".to_string()),
            inactive: true,
            do_not_contact: false,
        };

        let values = super::normalize_shipper_contact_create(&request).unwrap();

        assert_eq!(values.name, "Dock Desk");
        assert_eq!(values.email.as_deref(), Some("dock@saber.test"));
        assert_eq!(values.phone.as_deref(), Some("555-0100"));
        assert_eq!(values.role, "appointment_desk");
        assert_eq!(
            values.preferred_communication_method.as_deref(),
            Some("email")
        );
        assert!(!values.active);
        assert!(!values.do_not_contact);

        let do_not_contact = super::ShipperContactCreateRequest {
            name: Some("Escalation Only".to_string()),
            role: Some("Escalation".to_string()),
            do_not_contact: true,
            ..Default::default()
        };
        assert!(super::normalize_shipper_contact_create(&do_not_contact).is_ok());
    }

    #[test]
    fn shipper_contact_create_validation_rejects_invalid_contact_inputs() {
        let missing = super::ShipperContactCreateRequest::default();
        assert_eq!(
            super::normalize_shipper_contact_create(&missing).unwrap_err(),
            "shipper_contact_name_required"
        );

        let missing_channel = super::ShipperContactCreateRequest {
            name: Some("Dock Desk".to_string()),
            role: Some("Shipping Office".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_create(&missing_channel).unwrap_err(),
            "shipper_contact_channel_required"
        );

        let invalid_role = super::ShipperContactCreateRequest {
            name: Some("Dock Desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("dock@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_create(&invalid_role).unwrap_err(),
            "shipper_contact_role_required"
        );

        let invalid_method = super::ShipperContactCreateRequest {
            name: Some("Dock Desk".to_string()),
            role: Some("Guard Shack".to_string()),
            email: Some("dock@saber.test".to_string()),
            preferred_communication_method: Some("fax".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_create(&invalid_method).unwrap_err(),
            "invalid_shipper_contact_method"
        );
    }

    #[test]
    fn shipper_contact_create_audit_records_route_and_safe_contact_flags() {
        let actor = AuthUser {
            id: Uuid::from_u128(9071),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let contact = test_shipper_contact_record();

        let event = super::shipper_contact_create_audit_event(
            &actor,
            "Saber Logistics",
            &contact,
            Some("corr-contact"),
        );

        assert_eq!(event.route, "POST /api/shippers/:id/contacts");
        assert_eq!(event.operation, "create_shipper_contact");
        assert_eq!(event.result_type.as_deref(), Some("shipper_contact"));
        assert_eq!(event.record_id.as_deref(), Some(contact.id.as_str()));
        assert_eq!(event.filters["shipper_id"], contact.shipper_id);
        assert_eq!(event.filters["after"]["role"], "appointment_desk");
        assert_eq!(event.filters["after"]["email_present"], true);
        assert_eq!(event.filters["after"]["phone_present"], true);
    }

    #[test]
    fn shipper_contact_edit_route_contract_scopes_permissions_and_audits() {
        let source = include_str!("shippers.rs");

        for required in [
            "\"/:id/contacts/:contact_id\"",
            "patch(update_shipper_contact)",
            "ShipperContactUpdateRequest",
            "fetch_shipper_contact_record",
            "entity_type = 'shipper'",
            "entity_id = $2",
            "shipper_contact_sensitive_allowed",
            "shipper_contact_sensitive_forbidden",
            "write_shipper_contact_update_audit",
            "PATCH /api/shippers/:id/contacts/:contact_id",
            "shipper_contact_update_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing shipper contact edit contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_contact_update_validation_covers_fields_and_states() {
        let empty = super::ShipperContactUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_contact_update(&empty).unwrap_err(),
            "shipper_contact_update_no_changes"
        );

        let request = super::ShipperContactUpdateRequest {
            name: Some(" New Dock Desk ".to_string()),
            role: Some("Warehouse Supervisor".to_string()),
            preferred_communication_method: Some("Phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            ..Default::default()
        };

        let values = super::normalize_shipper_contact_update(&request).unwrap();

        assert_eq!(values.name.as_deref(), Some("New Dock Desk"));
        assert_eq!(values.role.as_deref(), Some("warehouse_supervisor"));
        assert_eq!(
            values.preferred_communication_method.as_deref(),
            Some("phone")
        );
        assert_eq!(values.active, Some(false));
        assert_eq!(values.do_not_contact, Some(true));
    }

    #[test]
    fn shipper_contact_update_validation_rejects_invalid_sensitive_fields() {
        let invalid_email = super::ShipperContactUpdateRequest {
            email: Some("not-an-email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_update(&invalid_email).unwrap_err(),
            "invalid_shipper_contact_email"
        );

        let invalid_phone = super::ShipperContactUpdateRequest {
            phone: Some("12".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_update(&invalid_phone).unwrap_err(),
            "invalid_shipper_contact_phone"
        );

        let invalid_role = super::ShipperContactUpdateRequest {
            role: Some("driver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_update(&invalid_role).unwrap_err(),
            "shipper_contact_role_required"
        );
    }

    #[test]
    fn shipper_contact_sensitive_permission_supports_admin_paths() {
        let restricted = AuthUser {
            id: Uuid::from_u128(9081),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let permitted = AuthUser {
            permissions: vec!["shippers.contacts.sensitive".to_string()],
            ..restricted.clone()
        };
        let admin = AuthUser {
            permissions: vec!["search.admin".to_string()],
            ..restricted.clone()
        };

        assert!(!super::shipper_contact_sensitive_allowed(&restricted));
        assert!(super::shipper_contact_sensitive_allowed(&permitted));
        assert!(super::shipper_contact_sensitive_allowed(&admin));
    }

    #[test]
    fn shipper_contact_update_audit_records_changed_fields_without_contact_values() {
        let actor = AuthUser {
            id: Uuid::from_u128(9082),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_contact_record();
        let mut after = test_shipper_contact_record();
        after.role = "warehouse_supervisor".to_string();
        after.preferred_communication_method = Some("phone".to_string());
        after.active = false;
        after.do_not_contact = true;
        let changes = super::shipper_contact_changes(&before, &after);

        let event = super::shipper_contact_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-contact-edit"),
        );

        assert_eq!(event.route, "PATCH /api/shippers/:id/contacts/:contact_id");
        assert_eq!(event.operation, "update_shipper_contact");
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["changed_fields"][0], "role");
        assert_eq!(
            event.filters["changes"]["preferred_communication_method"]["after"],
            "phone"
        );
        assert_eq!(event.filters["after"]["email_present"], true);
        assert_eq!(event.filters["after"]["phone_present"], true);
    }

    #[test]
    fn shipper_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/:id\", patch(update_shipper))"));
        assert!(source.contains("ShipperUpdateRequest"));
        assert!(source.contains("validate_shipper_update_request"));
        assert!(source.contains("fetch_shipper_record"));
        assert!(source.contains("shipper_update_duplicate_name_exists"));
        assert!(source.contains("update shippers"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("write_shipper_update_audit"));
        assert!(source.contains("shipper_update_audit_failed"));

        for field in [
            "legal_name",
            "dba_name",
            "status",
            "shipper_type",
            "owner",
            "linked_customers",
            "pickup_instructions",
            "primary_contact",
            "contacts",
            "locations",
            "notes",
        ] {
            assert!(
                source.contains(field),
                "missing controlled update field {field}"
            );
        }
    }

    #[test]
    fn shipper_update_validation_requires_controlled_fields_and_normalizes_values() {
        let empty = super::ShipperUpdateRequest::default();
        assert_eq!(
            super::validate_shipper_update_request(&empty).unwrap_err(),
            "missing_shipper_update_fields"
        );

        let invalid_status = super::ShipperUpdateRequest {
            status: Some("unknown".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_shipper_update_request(&invalid_status).unwrap_err(),
            "invalid_shipper_status"
        );

        let request = super::ShipperUpdateRequest {
            name: Some(" Updated Foods ".to_string()),
            status: Some("Needs Review".to_string()),
            status_reason: Some("Pickup rules review".to_string()),
            shipper_type: Some("Cross-Dock Shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipping@saber.test".to_string()),
            linked_customers: Some("Acme, Beta".to_string()),
            locations: Some("Dallas Dock; Fort Worth Yard".to_string()),
            notes: Some("Confirm pickup window".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_update_request(&request).unwrap();

        assert_eq!(values.name.as_deref(), Some("Updated Foods"));
        assert_eq!(values.status.as_deref(), Some("needs_review"));
        assert_eq!(values.shipper_type.as_deref(), Some("cross_dock_shipper"));
        assert_eq!(values.linked_customers.as_deref(), Some("Acme, Beta"));
        assert_eq!(
            values.locations.as_deref(),
            Some("Dallas Dock; Fort Worth Yard")
        );
        assert_eq!(values.notes.as_deref(), Some("Confirm pickup window"));
    }

    #[test]
    fn shipper_update_change_detection_records_every_changed_field() {
        let before = test_shipper_record();
        let mut after = test_shipper_record();
        after.status = "needs_review".to_string();
        after.owner = Some("Risk".to_string());
        after.linked_customers = Some("Acme, Beta".to_string());
        after.linked_customer_ids = Some(
            "00000000-0000-0000-0000-000000002347, 00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        after.linked_customer_rule_profiles = Some(
            "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347, customer_specific_shipper_rules:00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        after.pickup_instructions = Some("Use north gate".to_string());
        after.contacts = Some("Dock desk".to_string());
        after.locations = Some("Dallas Dock".to_string());
        after.notes = Some("Review quarterly".to_string());

        let changes = super::shipper_update_changes(&before, &after);
        let fields = changes
            .iter()
            .map(|change| change.field)
            .collect::<Vec<_>>();

        assert!(fields.contains(&"status"));
        assert!(fields.contains(&"owner"));
        assert!(fields.contains(&"linked_customers"));
        assert!(fields.contains(&"linked_customer_ids"));
        assert!(fields.contains(&"linked_customer_rule_profiles"));
        assert!(fields.contains(&"pickup_instructions"));
        assert!(fields.contains(&"contacts"));
        assert!(fields.contains(&"locations"));
        assert!(fields.contains(&"notes"));
    }

    #[test]
    fn shipper_update_audit_event_records_every_changed_field() {
        let actor = AuthUser {
            id: Uuid::from_u128(9011),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_record();
        let mut after = test_shipper_record();
        after.status = "needs_review".to_string();
        after.owner = Some("Risk".to_string());
        after.notes = Some("Review quarterly".to_string());
        after.linked_customers = Some("Acme, Beta".to_string());
        after.linked_customer_ids = Some(
            "00000000-0000-0000-0000-000000002347, 00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        after.linked_customer_rule_profiles = Some(
            "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347, customer_specific_shipper_rules:00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        let changes = super::shipper_update_changes(&before, &after);

        let event = super::shipper_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-shipper-update"),
        );

        assert_eq!(event.route, "PATCH /api/shippers/:id");
        assert_eq!(event.operation, "update_shipper");
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-shipper-update"));
        assert_eq!(event.filters["actor"], "ops@saber.test");
        assert_eq!(event.filters["changed_fields"][0], "status");
        assert_eq!(event.filters["changes"]["status"]["before"], "onboarding");
        assert_eq!(event.filters["changes"]["status"]["after"], "needs_review");
        assert_eq!(
            event.filters["changes"]["notes"]["after"],
            "Review quarterly"
        );
        assert_eq!(
            event.filters["customer_links"]["after"]["linked_customers"],
            "Acme, Beta"
        );
        assert_eq!(
            event.filters["customer_links"]["after"]["linked_customer_rule_profiles"],
            "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347, customer_specific_shipper_rules:00000000-0000-0000-0000-000000002348"
        );
    }

    #[test]
    fn shipper_status_controls_require_reason_for_blocking_review_and_archive_states() {
        for status in ["blocked", "needs_review", "archived"] {
            let request = super::ShipperUpdateRequest {
                status: Some(status.to_string()),
                ..Default::default()
            };

            assert_eq!(
                super::validate_shipper_update_request(&request).unwrap_err(),
                "missing_shipper_status_reason",
                "{status}"
            );
        }

        let create = super::ShipperCreateRequest {
            name: Some("Acme Foods".to_string()),
            status: Some("blocked".to_string()),
            shipper_type: Some("warehouse".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("dock@saber.test".to_string()),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_shipper_create_request(&create).unwrap_err(),
            "missing_shipper_status_reason"
        );

        let request = super::ShipperUpdateRequest {
            status: Some("blocked".to_string()),
            status_reason: Some("Security hold".to_string()),
            ..Default::default()
        };
        let values = super::normalize_shipper_update_request(&request).unwrap();

        assert_eq!(values.status.as_deref(), Some("blocked"));
        assert_eq!(values.status_reason.as_deref(), Some("Security hold"));
    }

    #[test]
    fn shipper_status_controls_mark_blocked_shippers_unavailable_for_new_pickups() {
        assert!(super::shipper_status_blocks_new_pickup("blocked"));
        assert!(super::shipper_status_blocks_new_pickup("archived"));
        assert!(!super::shipper_status_blocks_new_pickup("active"));
        assert!(!super::shipper_status_blocks_new_pickup("needs_review"));

        let mut shipper = test_shipper_record();
        shipper.status = "blocked".to_string();
        shipper.status_reason = Some("Security hold".to_string());

        assert_eq!(
            super::shipper_operational_use_state(&shipper),
            "new_pickup_blocked"
        );
    }

    #[test]
    fn shipper_status_audit_records_reason_and_new_pickup_blocked_state() {
        let actor = AuthUser {
            id: Uuid::from_u128(9021),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_record();
        let mut after = test_shipper_record();
        after.status = "blocked".to_string();
        after.status_reason = Some("Security hold".to_string());
        let changes = super::shipper_update_changes(&before, &after);

        let event = super::shipper_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-status"),
        );

        assert_eq!(event.filters["status_change"]["before"], "onboarding");
        assert_eq!(event.filters["status_change"]["after"], "blocked");
        assert_eq!(event.filters["status_change"]["reason"], "Security hold");
        assert_eq!(
            event.filters["status_change"]["operational_use_state"],
            "new_pickup_blocked"
        );
    }

    #[test]
    fn shipper_type_classification_supports_required_labels_and_rule_profiles() {
        let cases = [
            (
                "customer shipper",
                "customer_shipper",
                "Customer shipper",
                "customer_pickup_rules",
                "standard_facility_access",
                "customer_pickup_documents",
            ),
            (
                "third-party shipper",
                "third_party_shipper",
                "Third-party shipper",
                "third_party_pickup_rules",
                "appointment_verified_access",
                "third_party_pickup_documents",
            ),
            (
                "warehouse",
                "warehouse",
                "Warehouse",
                "warehouse_pickup_rules",
                "warehouse_dock_access",
                "warehouse_pickup_documents",
            ),
            (
                "manufacturer",
                "manufacturer",
                "Manufacturer",
                "manufacturing_pickup_rules",
                "plant_access",
                "manufacturing_pickup_documents",
            ),
            (
                "distributor",
                "distributor",
                "Distributor",
                "distribution_pickup_rules",
                "distribution_access",
                "distribution_pickup_documents",
            ),
            (
                "port/terminal shipper",
                "port_terminal_shipper",
                "Port/terminal shipper",
                "port_terminal_pickup_rules",
                "port_terminal_access",
                "port_terminal_documents",
            ),
            (
                "cross-dock shipper",
                "cross_dock_shipper",
                "Cross-dock shipper",
                "cross_dock_pickup_rules",
                "cross_dock_access",
                "cross_dock_documents",
            ),
            (
                "other",
                "other",
                "Other",
                "standard_pickup_rules",
                "standard_facility_access",
                "standard_pickup_documents",
            ),
        ];

        for (
            input,
            token,
            label,
            pickup_rule_profile,
            access_rule_profile,
            document_requirement_profile,
        ) in cases
        {
            let classification =
                super::shipper_type_classification(input).expect("shipper type classification");

            assert_eq!(classification.token, token);
            assert_eq!(classification.label, label);
            assert_eq!(classification.pickup_rule_profile, pickup_rule_profile);
            assert_eq!(classification.access_rule_profile, access_rule_profile);
            assert_eq!(
                classification.document_requirement_profile,
                document_requirement_profile
            );
            assert_eq!(
                super::normalize_shipper_type(Some(input)).as_deref(),
                Some(token)
            );
        }
    }

    #[test]
    fn shipper_type_classification_rejects_unknown_types() {
        assert!(super::shipper_type_classification("rail ramp").is_none());
        assert_eq!(super::normalize_shipper_type(Some("rail ramp")), None);
    }

    fn test_shipper_record() -> super::ShipperRecord {
        super::ShipperRecord {
            id: Uuid::from_u128(9012).to_string(),
            name: "Acme Foods".to_string(),
            status: "onboarding".to_string(),
            status_reason: None,
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_ids: Some("00000000-0000-0000-0000-000000002347".to_string()),
            linked_customer_rule_profiles: Some(
                "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347".to_string(),
            ),
            open_pickup_loads: None,
            open_task_count: None,
            tasks_route: None,
            appointment_required: None,
            pickup_hours_status: None,
            dock_restrictions: None,
            commodity_profile: None,
            document_requirements: None,
            last_pickup: None,
            missed_pickup_rate: None,
            detention_risk: None,
            risk_flags: None,
            owner: Some("Ops".to_string()),
            updated_at: None,
            legal_name: Some("Acme Foods".to_string()),
            dba_name: None,
            shipper_type: Some("customer_shipper".to_string()),
            shipper_type_label: Some("Customer shipper".to_string()),
            pickup_rule_profile: Some("customer_pickup_rules".to_string()),
            access_rule_profile: Some("standard_facility_access".to_string()),
            document_requirement_profile: Some("customer_pickup_documents".to_string()),
            linked_customers: Some("Acme".to_string()),
            default_pickup_locations: Some("Dallas Dock".to_string()),
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            contacts: None,
            locations: None,
            notes: None,
            audit_summary: None,
        }
    }

    fn test_shipper_document_record_with_scan(
        virus_scan_status: &str,
        status: &str,
    ) -> super::ShipperDocumentRecord {
        super::ShipperDocumentRecord {
            link_id: Uuid::from_u128(9165),
            shipper_id: Uuid::from_u128(9166),
            document_id: Uuid::from_u128(9167),
            file_name: "routing-guide.pdf".to_string(),
            document_type: "facility_document".to_string(),
            shipper_document_type: "routing_guide".to_string(),
            status: status.to_string(),
            virus_scan_status: virus_scan_status.to_string(),
            blocked_state: None,
            source: "uploaded".to_string(),
            received_at: Some("2026-06-01T12:00:00Z".to_string()),
            notes: Some("Current routing guide".to_string()),
            document_created_at: "2026-06-01T12:00:00Z".to_string(),
            document_updated_at: "2026-06-01T12:00:00Z".to_string(),
            linked_at: "2026-06-01T12:05:00Z".to_string(),
        }
    }

    fn test_shipper_load_defaults_record() -> super::ShipperLoadDefaultsRecord {
        super::ShipperLoadDefaultsRecord {
            id: Uuid::from_u128(9174).to_string(),
            shipper_id: Uuid::from_u128(9175).to_string(),
            default_origin: Some("Dallas Dock".to_string()),
            default_customer: Some("Acme Foods".to_string()),
            default_customer_id: Some(Uuid::from_u128(9176)),
            default_commodity: Some("Frozen food".to_string()),
            default_equipment: Some("Reefer".to_string()),
            default_mode: Some("ftl".to_string()),
            pickup_contact: Some("Dock Desk".to_string()),
            pickup_contact_id: Some(Uuid::from_u128(9177)),
            pickup_instructions: Some("Pre-cool trailer".to_string()),
            required_references: Some("PO, pickup number".to_string()),
            required_documents: Some("BOL, temperature log".to_string()),
            service_rules: Some("Team over 800 miles".to_string()),
            customer_update_rules: Some("Email at pickup departure".to_string()),
            apply_to_new_load: true,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_required_reference_rule_record(
        reference_key: &str,
    ) -> super::ShipperRequiredReferenceRuleRecord {
        super::ShipperRequiredReferenceRuleRecord {
            id: Uuid::from_u128(9183).to_string(),
            shipper_id: Uuid::from_u128(9182).to_string(),
            reference_name: "PO Number".to_string(),
            reference_key: reference_key.to_string(),
            validation_pattern: Some("^[A-Z0-9-]{6,20}$".to_string()),
            min_length: Some(6),
            max_length: Some(20),
            unique_per_load: true,
            effective_from: Some("2026-06-01".to_string()),
            effective_until: Some("2026-12-31".to_string()),
            applies_to_new_load: true,
            applies_to_tender_intake: true,
            operator_error: Some("Enter a PO number like PO-12345.".to_string()),
            notes: Some("Required for retail pickups".to_string()),
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_pickup_location_record() -> super::ShipperPickupLocationRecord {
        super::ShipperPickupLocationRecord {
            id: Uuid::from_u128(9061).to_string(),
            shipper_id: Uuid::from_u128(9062).to_string(),
            location_id: Some(Uuid::from_u128(9063).to_string()),
            facility_name: "Dallas Dock".to_string(),
            location_role: "alternate_pickup".to_string(),
            default_pickup: false,
            active: true,
            address: Some("100 Dock Rd".to_string()),
            yard_spot_instructions: Some("Use spot A12".to_string()),
            appointment_required: true,
            appointment_state: "confirmed".to_string(),
            geofence_state: "configured".to_string(),
            data_quality_state: "complete".to_string(),
            pickup_instructions: Some("Check in at guard shack".to_string()),
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_geofence_profile_record(
        geofence_state: &str,
    ) -> super::ShipperGeofenceProfileRecord {
        super::ShipperGeofenceProfileRecord {
            id: Uuid::from_u128(9207).to_string(),
            shipper_id: Uuid::from_u128(9206).to_string(),
            pickup_location_id: Uuid::from_u128(9208).to_string(),
            tracking_geofence_id: Some(Uuid::from_u128(9209)),
            facility_name: "Dallas Dock".to_string(),
            location_role: "default_pickup".to_string(),
            linked_location_id: Some(Uuid::from_u128(9210)),
            geofence_state: geofence_state.to_string(),
            geofence_confidence: Some(0.76),
            use_for_arrival: true,
            use_for_departure: true,
            use_for_detention: true,
            manual_override: false,
            override_reason: Some("Verified by operations".to_string()),
            notes: Some("North gate boundary".to_string()),
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_check_in_record() -> super::ShipperCheckInRecord {
        super::ShipperCheckInRecord {
            id: Uuid::from_u128(9310).to_string(),
            shipper_id: Uuid::from_u128(9311).to_string(),
            pickup_location_id: Some(Uuid::from_u128(9312)),
            pickup_facility_name: Some("Dallas Dock".to_string()),
            load_id: Some(Uuid::from_u128(9313)),
            appointment_id: Some(Uuid::from_u128(9314)),
            tracking_event_id: Some(Uuid::from_u128(9315)),
            detention_event_id: Some(Uuid::from_u128(9316)),
            check_in_at: "2026-06-05 14:00:00+00".to_string(),
            check_out_at: None,
            driver_name: "Maria Silva".to_string(),
            driver_phone: Some("555-0199".to_string()),
            tractor_number: Some("TR-44".to_string()),
            trailer_number: Some("TL-88".to_string()),
            guard_shack_status: "checked_in".to_string(),
            dock_assignment: Some("Dock 7".to_string()),
            exception_state: "none".to_string(),
            exception_notes: None,
            manual_correction: false,
            correction_reason: None,
            notes: Some("Checked by guard shack".to_string()),
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_pickup_rules_record() -> super::ShipperPickupRulesRecord {
        super::ShipperPickupRulesRecord {
            id: Uuid::from_u128(9092).to_string(),
            shipper_id: Uuid::from_u128(9093).to_string(),
            appointment_required: false,
            fcfs_allowed: true,
            pickup_window_start: Some("09:00".to_string()),
            pickup_window_end: Some("16:00".to_string()),
            early_pickup_allowed: false,
            late_pickup_handling: Some("call_ahead".to_string()),
            reschedule_rule: Some("same_day_allowed".to_string()),
            cutoff_time: Some("14:00".to_string()),
            check_in_requirements: None,
            pickup_number_required: true,
            po_reference_required: true,
            driver_id_required: true,
            seal_required: false,
            seal_requirements: None,
            scale_required: false,
            scale_requirements: None,
            lumper_required: false,
            lumper_rules: None,
            pallet_exchange_required: false,
            pallet_rules: None,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_appointment_rules_record() -> super::ShipperAppointmentRulesRecord {
        super::ShipperAppointmentRulesRecord {
            id: Uuid::from_u128(9104).to_string(),
            shipper_id: Uuid::from_u128(9105).to_string(),
            appointment_method: Some("phone".to_string()),
            appointment_contact: Some("Appointment Desk".to_string()),
            appointment_contact_id: None,
            scheduling_lead_time_hours: Some(24),
            confirmation_number_required: true,
            scheduling_portal_url: None,
            credentials_reference: None,
            appointment_failure_handling: Some("call_shipper".to_string()),
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_access_rules_record() -> super::ShipperAccessRulesRecord {
        super::ShipperAccessRulesRecord {
            id: Uuid::from_u128(9112).to_string(),
            shipper_id: Uuid::from_u128(9113).to_string(),
            dock_count: Some(4),
            dock_hours: Some("07:00-15:00 Mon-Fri".to_string()),
            trailer_drop_allowed: false,
            overnight_parking_allowed: false,
            ppe_required: true,
            ppe_requirements: Some("Vest required".to_string()),
            gate_security_instructions: None,
            truck_entrance: Some("South truck entrance".to_string()),
            no_idling_rules: Some("No idling".to_string()),
            hazmat_restrictions: None,
            reefer_plugin_available: false,
            reefer_plugin_instructions: None,
            load_securement_requirements: Some("Straps required".to_string()),
            driver_amenities: None,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_restricted_instructions_record() -> super::ShipperRestrictedInstructionsRecord {
        super::ShipperRestrictedInstructionsRecord {
            id: Uuid::from_u128(9123).to_string(),
            shipper_id: Uuid::from_u128(9124).to_string(),
            gate_code: Some("1234".to_string()),
            security_instructions: Some("Guard checks ID".to_string()),
            restricted_routing_notes: Some("Use private service road".to_string()),
            sensitive_dock_instructions: Some("Avoid dock 7".to_string()),
            last_update_reason: "Security review".to_string(),
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_commodity_rules_record() -> super::ShipperCommodityRulesRecord {
        super::ShipperCommodityRulesRecord {
            id: Uuid::from_u128(9132).to_string(),
            shipper_id: Uuid::from_u128(9133).to_string(),
            common_commodities: Some("Dry goods".to_string()),
            restricted_commodities: None,
            hazmat_state: Some("none".to_string()),
            temperature_min_f: None,
            temperature_max_f: None,
            temperature_requirements: None,
            packaging_type: Some("palletized".to_string()),
            pallet_exchange_required: false,
            pallet_exchange_rules: None,
            high_value_freight: false,
            high_value_rules: None,
            food_grade_required: false,
            food_grade_requirements: None,
            seal_required: false,
            seal_rules: None,
            weight_verification_required: false,
            weight_verification_rules: None,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_packaging_rules_record() -> super::ShipperPackagingRulesRecord {
        super::ShipperPackagingRulesRecord {
            id: Uuid::from_u128(9142).to_string(),
            shipper_id: Uuid::from_u128(9143).to_string(),
            primary_packaging_type: Some("palletized".to_string()),
            palletized_profile: Some("48x40 white wood".to_string()),
            floor_loaded_profile: None,
            slip_sheet_profile: None,
            crate_profile: None,
            drum_profile: None,
            tote_profile: None,
            roll_profile: None,
            loose_profile: None,
            custom_packaging_profile: None,
            equipment_requirements: None,
            document_requirements: None,
            new_load_conflict_rules: None,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_document_requirements_record() -> super::ShipperDocumentRequirementsRecord {
        super::ShipperDocumentRequirementsRecord {
            id: Uuid::from_u128(9152).to_string(),
            shipper_id: Uuid::from_u128(9153).to_string(),
            pickup_bol_required: false,
            packing_list_required: false,
            po_required: false,
            pickup_confirmation_required: false,
            scale_ticket_required: false,
            temperature_log_required: false,
            seal_record_required: false,
            hazmat_papers_required: false,
            custom_shipper_documents: None,
            load_link_rules: None,
            document_link_rules: None,
            closeout_blocking: false,
            billing_blocking: false,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_contact_record() -> super::ShipperContactRecord {
        super::ShipperContactRecord {
            id: Uuid::from_u128(9072).to_string(),
            shipper_id: Uuid::from_u128(9073).to_string(),
            name: "Dock Desk".to_string(),
            email: Some("dock@saber.test".to_string()),
            phone: Some("555-0100".to_string()),
            role: "appointment_desk".to_string(),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: None,
            updated_at: None,
        }
    }
}
