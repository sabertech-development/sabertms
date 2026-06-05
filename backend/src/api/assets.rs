use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post, put},
    Json, Router,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, require_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_NETWORK,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn asset_routes() -> Router<AppState> {
    // Route contract: .route("/:id/assignments", get(list_asset_assignments).post(create_asset_assignment))
    Router::new()
        .route("/", get(list_assets).post(create_asset))
        .route(
            "/compliance/alerts/sync",
            post(sync_asset_compliance_expiration_alerts),
        )
        .route("/:id", patch(update_asset))
        .route(
            "/:id/maintenance",
            get(get_asset_maintenance_summary).post(create_asset_maintenance_issue),
        )
        .route(
            "/:id/maintenance/:maintenance_id",
            patch(update_asset_maintenance_issue),
        )
        .route(
            "/:id/maintenance-schedule",
            put(update_asset_preventive_maintenance_schedule),
        )
        .route(
            "/:id/maintenance-documents",
            get(list_asset_maintenance_documents).put(update_asset_maintenance_documents),
        )
        .route("/:id/documents", get(list_asset_documents))
        .route(
            "/:id/compliance",
            get(get_asset_compliance_summary).put(update_asset_compliance_summary),
        )
        .route(
            "/:id/assignments",
            get(list_asset_assignments).post(create_asset_assignment),
        )
        .route(
            "/:id/assignments/:assignment_id",
            patch(unassign_asset_assignment),
        )
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub equipment_type: Option<String>,
    pub terminal: Option<String>,
    pub operating_region: Option<String>,
    pub ownership_type: Option<String>,
    pub assigned_state: Option<String>,
    pub maintenance_due: Option<String>,
    pub expired_compliance: Option<bool>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub out_of_service: Option<bool>,
    pub retired: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetRecord {
    pub id: String,
    pub unit_number: String,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub last_known_location: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub compliance_flags: Option<String>,
    pub maintenance_due: Option<String>,
    pub last_inspection: Option<String>,
    pub last_movement: Option<String>,
    pub owner: Option<String>,
    pub risk_flags: Option<String>,
    pub updated_at: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub capabilities: Option<String>,
    pub operational_capabilities: Option<String>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
    pub ownership_type: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub lessor: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
    pub dispatch_blocked: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetListResponse {
    pub assets: Vec<AssetRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetCreateRequest {
    pub unit_number: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub ownership_type: Option<String>,
    pub lessor: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
    pub equipment_class: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_location: Option<String>,
    pub last_known_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub owner: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetCreateResponse {
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetUpdateRequest {
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub last_known_location: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub capabilities: Option<String>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
    pub ownership_type: Option<String>,
    pub owner: Option<String>,
    pub lessor: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetUpdateResponse {
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetAssignmentRecord {
    pub id: String,
    pub asset_id: String,
    pub assignment_type: String,
    pub load_id: Option<String>,
    pub driver: Option<String>,
    pub carrier: Option<String>,
    pub terminal: Option<String>,
    pub yard: Option<String>,
    pub status: Option<String>,
    pub reason: Option<String>,
    pub assigned_at: Option<String>,
    pub ended_at: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub load_href: Option<String>,
    pub tracking_href: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetAssignmentListResponse {
    pub assignments: Vec<AssetAssignmentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetAssignmentCreateRequest {
    pub assignment_type: Option<String>,
    pub load_id: Option<String>,
    pub driver: Option<String>,
    pub carrier: Option<String>,
    pub terminal: Option<String>,
    pub yard: Option<String>,
    pub reason: Option<String>,
    pub reefer_required: Option<bool>,
    pub hazmat_required: Option<bool>,
    pub liftgate_required: Option<bool>,
    pub pallet_jack_required: Option<bool>,
    pub straps_required: Option<bool>,
    pub e_track_required: Option<bool>,
    pub team_required: Option<bool>,
    pub temperature_controlled_required: Option<bool>,
    pub high_value_required: Option<bool>,
    pub oversized_required: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetAssignmentCreateResponse {
    pub assignment: AssetAssignmentRecord,
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetUnassignmentRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetUnassignmentResponse {
    pub assignment: AssetAssignmentRecord,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetMaintenanceSummaryRecord {
    pub asset_id: String,
    pub unit_number: String,
    pub maintenance_status: Option<String>,
    pub pm_schedule: Option<String>,
    pub next_service_due: Option<String>,
    pub last_service_date: Option<String>,
    pub mileage: Option<i32>,
    pub engine_hours: Option<i32>,
    pub open_issues: Option<i32>,
    pub repair_orders: Option<String>,
    pub shop_vendor: Option<String>,
    pub estimated_return_to_service: Option<String>,
    pub notes: Option<String>,
    pub documents: Option<String>,
    pub maintenance_due: Option<bool>,
    pub maintenance_overdue: Option<bool>,
    pub availability_status: Option<String>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub current_load: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceSummaryResponse {
    pub maintenance: AssetMaintenanceSummaryRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetMaintenanceIssueRecord {
    pub id: String,
    pub asset_id: String,
    pub issue_type: String,
    pub severity: String,
    pub status: Option<String>,
    pub reported_by: Option<String>,
    pub reported_at: Option<String>,
    pub description: String,
    pub vendor: Option<String>,
    pub estimated_return: Option<String>,
    pub hold: Option<bool>,
    pub notes: Option<String>,
    pub closed_at: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceIssueCreateRequest {
    pub issue_type: Option<String>,
    pub severity: Option<String>,
    pub reported_by: Option<String>,
    pub reported_at: Option<String>,
    pub description: Option<String>,
    pub vendor: Option<String>,
    pub estimated_return: Option<String>,
    pub hold: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceIssueCreateResponse {
    pub issue: AssetMaintenanceIssueRecord,
    pub maintenance: AssetMaintenanceSummaryRecord,
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceIssueUpdateRequest {
    pub status: Option<String>,
    pub vendor: Option<String>,
    pub estimated_return: Option<String>,
    pub notes: Option<String>,
    pub hold: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceIssueUpdateResponse {
    pub issue: AssetMaintenanceIssueRecord,
    pub maintenance: AssetMaintenanceSummaryRecord,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetPreventiveMaintenanceScheduleRecord {
    pub id: String,
    pub asset_id: String,
    pub schedule_name: String,
    pub interval_days: Option<i32>,
    pub interval_miles: Option<i32>,
    pub interval_engine_hours: Option<i32>,
    pub interval_reefer_hours: Option<i32>,
    pub last_service_date: Option<String>,
    pub last_service_mileage: Option<i32>,
    pub last_service_engine_hours: Option<i32>,
    pub last_service_reefer_hours: Option<i32>,
    pub current_mileage: Option<i32>,
    pub current_engine_hours: Option<i32>,
    pub current_reefer_hours: Option<i32>,
    pub next_service_due: Option<String>,
    pub next_service_mileage: Option<i32>,
    pub next_service_engine_hours: Option<i32>,
    pub next_service_reefer_hours: Option<i32>,
    pub reminder_lead_days: Option<i32>,
    pub reminder_lead_miles: Option<i32>,
    pub reminder_lead_engine_hours: Option<i32>,
    pub reminder_lead_reefer_hours: Option<i32>,
    pub due_state: String,
    pub task_title: Option<String>,
    pub task_queue: Option<String>,
    pub task_route: Option<String>,
    pub notes: Option<String>,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetPreventiveMaintenanceScheduleUpdateRequest {
    pub schedule_name: Option<String>,
    pub interval_days: Option<i32>,
    pub interval_miles: Option<i32>,
    pub interval_engine_hours: Option<i32>,
    pub interval_reefer_hours: Option<i32>,
    pub last_service_date: Option<String>,
    pub last_service_mileage: Option<i32>,
    pub last_service_engine_hours: Option<i32>,
    pub last_service_reefer_hours: Option<i32>,
    pub current_mileage: Option<i32>,
    pub current_engine_hours: Option<i32>,
    pub current_reefer_hours: Option<i32>,
    pub reminder_lead_days: Option<i32>,
    pub reminder_lead_miles: Option<i32>,
    pub reminder_lead_engine_hours: Option<i32>,
    pub reminder_lead_reefer_hours: Option<i32>,
    pub task_queue: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssetPreventiveMaintenanceReminder {
    pub trigger: String,
    pub state: String,
    pub due_at: Option<String>,
    pub route: String,
}

#[derive(Debug, Serialize)]
pub struct AssetPreventiveMaintenanceScheduleUpdateResponse {
    pub schedule: AssetPreventiveMaintenanceScheduleRecord,
    pub reminders: Vec<AssetPreventiveMaintenanceReminder>,
    pub maintenance: AssetMaintenanceSummaryRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetMaintenanceDocumentRecord {
    pub id: String,
    pub asset_id: String,
    pub document_id: String,
    pub document_type: String,
    pub file_name: Option<String>,
    pub document_status: Option<String>,
    pub virus_scan_status: Option<String>,
    pub blocked_state: Option<String>,
    pub repair_order_number: Option<String>,
    pub invoice_number: Option<String>,
    pub vendor: Option<String>,
    pub notes: Option<String>,
    pub linked_by: Option<String>,
    pub linked_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceDocumentsResponse {
    pub documents: Vec<AssetMaintenanceDocumentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceDocumentLinkRequest {
    pub document_id: Option<String>,
    pub document_type: Option<String>,
    pub repair_order_number: Option<String>,
    pub invoice_number: Option<String>,
    pub vendor: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceDocumentsUpdateRequest {
    pub documents: Vec<AssetMaintenanceDocumentLinkRequest>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceDocumentsUpdateResponse {
    pub documents: Vec<AssetMaintenanceDocumentRecord>,
    pub maintenance: AssetMaintenanceSummaryRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AssetDocumentRecord {
    pub id: Option<Uuid>,
    pub asset_id: Uuid,
    pub file_name: Option<String>,
    pub document_type: String,
    pub document_label: String,
    pub status: String,
    pub virus_scan_status: String,
    pub uploaded_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub document_url: Option<String>,
    pub link_source: String,
    pub sensitive: bool,
    pub restricted: bool,
}

#[derive(Debug, Serialize)]
pub struct AssetDocumentsResponse {
    pub asset_id: Uuid,
    pub documents: Vec<AssetDocumentRecord>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
struct AssetDocumentRow {
    id: Uuid,
    asset_id: Uuid,
    file_name: String,
    document_type: String,
    status: String,
    virus_scan_status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    link_source: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct AssetDocumentClassification {
    document_type: &'static str,
    label: &'static str,
    sensitive: bool,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetComplianceSummaryRecord {
    pub asset_id: String,
    pub unit_number: String,
    pub compliance_status: Option<String>,
    pub registration_status: Option<String>,
    pub registration_expires_at: Option<String>,
    pub registration_document_id: Option<String>,
    pub annual_inspection_status: Option<String>,
    pub annual_inspection_expires_at: Option<String>,
    pub annual_inspection_document_id: Option<String>,
    pub insurance_status: Option<String>,
    pub insurance_expires_at: Option<String>,
    pub insurance_document_id: Option<String>,
    pub lease_agreement_status: Option<String>,
    pub lease_agreement_expires_at: Option<String>,
    pub lease_agreement_document_id: Option<String>,
    pub ifta_status: Option<String>,
    pub ifta_expires_at: Option<String>,
    pub ifta_document_id: Option<String>,
    pub permits_status: Option<String>,
    pub permits_expires_at: Option<String>,
    pub permits_document_id: Option<String>,
    pub hazmat_cert_status: Option<String>,
    pub hazmat_cert_expires_at: Option<String>,
    pub hazmat_cert_document_id: Option<String>,
    pub reefer_calibration_status: Option<String>,
    pub reefer_calibration_expires_at: Option<String>,
    pub reefer_calibration_document_id: Option<String>,
    pub temperature_validation_status: Option<String>,
    pub temperature_validation_expires_at: Option<String>,
    pub temperature_validation_document_id: Option<String>,
    pub tire_brake_inspection_status: Option<String>,
    pub tire_brake_inspection_expires_at: Option<String>,
    pub tire_brake_inspection_document_id: Option<String>,
    pub dot_inspection_history: Option<String>,
    pub compliance_hold_reason: Option<String>,
    pub expired_items: Option<i32>,
    pub expiring_items: Option<i32>,
    pub compliance_due: Option<bool>,
    pub compliance_expired: Option<bool>,
    pub availability_status: Option<String>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub current_load: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceSummaryResponse {
    pub compliance: AssetComplianceSummaryRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetComplianceSummaryUpdateRequest {
    pub compliance_status: Option<String>,
    pub registration_status: Option<String>,
    pub registration_expires_at: Option<String>,
    pub registration_document_id: Option<String>,
    pub annual_inspection_status: Option<String>,
    pub annual_inspection_expires_at: Option<String>,
    pub annual_inspection_document_id: Option<String>,
    pub insurance_status: Option<String>,
    pub insurance_expires_at: Option<String>,
    pub insurance_document_id: Option<String>,
    pub lease_agreement_status: Option<String>,
    pub lease_agreement_expires_at: Option<String>,
    pub lease_agreement_document_id: Option<String>,
    pub ifta_status: Option<String>,
    pub ifta_expires_at: Option<String>,
    pub ifta_document_id: Option<String>,
    pub permits_status: Option<String>,
    pub permits_expires_at: Option<String>,
    pub permits_document_id: Option<String>,
    pub hazmat_cert_status: Option<String>,
    pub hazmat_cert_expires_at: Option<String>,
    pub hazmat_cert_document_id: Option<String>,
    pub reefer_calibration_status: Option<String>,
    pub reefer_calibration_expires_at: Option<String>,
    pub reefer_calibration_document_id: Option<String>,
    pub temperature_validation_status: Option<String>,
    pub temperature_validation_expires_at: Option<String>,
    pub temperature_validation_document_id: Option<String>,
    pub tire_brake_inspection_status: Option<String>,
    pub tire_brake_inspection_expires_at: Option<String>,
    pub tire_brake_inspection_document_id: Option<String>,
    pub dot_inspection_history: Option<String>,
    pub compliance_hold: Option<bool>,
    pub compliance_hold_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceSummaryUpdateResponse {
    pub compliance: AssetComplianceSummaryRecord,
    pub asset: AssetRecord,
    pub changed_fields: Vec<String>,
    pub alerts: Vec<AssetComplianceExpirationAlert>,
    pub duplicate_alerts_suppressed: i32,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetComplianceExpirationAlertSyncRequest {
    pub alert_days_before: Option<i64>,
    pub queue: Option<String>,
    pub owner_email: Option<String>,
    pub dry_run: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssetComplianceExpirationAlert {
    pub asset_id: String,
    pub unit_number: String,
    pub item: String,
    pub state: String,
    pub expires_at: String,
    pub days_until_expiration: i64,
    pub title: String,
    pub priority: String,
    pub queue: String,
    pub source_record_ref: String,
    pub due_at: Option<String>,
    pub task_id: Option<String>,
    pub duplicate_suppressed: bool,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceExpirationAlertSyncResponse {
    pub alert_days_before: i64,
    pub dry_run: bool,
    pub alerts: Vec<AssetComplianceExpirationAlert>,
    pub created_count: i32,
    pub duplicate_suppressed_count: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetComplianceComputation {
    status: String,
    expired_items: i32,
    expiring_items: i32,
    compliance_due: bool,
    compliance_expired: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, sqlx::FromRow)]
struct AssetMaintenanceDocumentCandidate {
    id: String,
    document_type: String,
    file_name: Option<String>,
    status: Option<String>,
    virus_scan_status: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetPreventiveMaintenanceComputation {
    due_state: String,
    next_service_due: Option<String>,
    next_service_mileage: Option<i32>,
    next_service_engine_hours: Option<i32>,
    next_service_reefer_hours: Option<i32>,
    reminders: Vec<AssetPreventiveMaintenanceReminder>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetEquipmentClassification {
    token: &'static str,
    label: &'static str,
    asset_type: &'static str,
    equipment_type: &'static str,
    new_load_equipment: &'static str,
    load_assignment_role: &'static str,
    operational_capabilities: &'static [&'static str],
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetCapabilityFlags {
    reefer: bool,
    hazmat: bool,
    liftgate: bool,
    pallet_jack: bool,
    straps: bool,
    e_track: bool,
    team_capable: bool,
    temperature_controlled: bool,
    high_value_capable: bool,
    oversized_capable: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetAssignmentCapabilityRequirements {
    reefer_required: bool,
    hazmat_required: bool,
    liftgate_required: bool,
    pallet_jack_required: bool,
    straps_required: bool,
    e_track_required: bool,
    team_required: bool,
    temperature_controlled_required: bool,
    high_value_required: bool,
    oversized_required: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetDimensionProfile {
    length_inches: Option<i32>,
    width_inches: Option<i32>,
    height_inches: Option<i32>,
    door_width_inches: Option<i32>,
    door_height_inches: Option<i32>,
    weight_capacity_lbs: Option<i32>,
    pallet_capacity: Option<i32>,
    volume_capacity_cuft: Option<i32>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetLoadCompatibilityRequirements {
    length_inches: Option<i32>,
    width_inches: Option<i32>,
    height_inches: Option<i32>,
    door_width_inches: Option<i32>,
    door_height_inches: Option<i32>,
    weight_lbs: Option<i32>,
    pallet_count: Option<i32>,
    volume_cuft: Option<i32>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
}

async fn list_assets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AssetListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(_company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let _filters = AssetDirectoryFilters::from_query(query);

    Json(AssetListResponse { assets: Vec::new() }).into_response()
}

async fn create_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let unit_number = normalize_asset_text(request.unit_number.as_deref()).unwrap_or_default();
    let classification = asset_equipment_classification(
        normalize_asset_text(request.equipment_class.as_deref())
            .unwrap_or_default()
            .as_str(),
    );
    let asset_type = classification
        .as_ref()
        .map(|classification| classification.asset_type.to_string())
        .or_else(|| normalize_asset_text(request.asset_type.as_deref()));
    let status = normalize_asset_status(request.status.as_deref());
    let status_reason = normalize_asset_text(request.status_reason.as_deref());
    let dispatch_blocked = status.as_deref().is_some_and(asset_status_blocks_dispatch);
    let ownership_type = normalize_asset_ownership_type(request.ownership_type.as_deref());
    let lessor = normalize_asset_text(request.lessor.as_deref());
    let lease_start = normalize_asset_date_text(request.lease_start.as_deref());
    let lease_end = normalize_asset_date_text(request.lease_end.as_deref());
    let ownership_notes = normalize_asset_text(request.ownership_notes.as_deref());
    let ownership_cost = normalize_asset_text(request.ownership_cost.as_deref());
    let equipment_class = classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let equipment_type = classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string());
    let operational_capabilities = classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let home_base = normalize_asset_text(request.home_base.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let operating_region = normalize_asset_text(request.operating_region.as_deref());
    let current_location = normalize_asset_text(request.current_location.as_deref());
    let last_known_location = normalize_asset_text(request.last_known_location.as_deref())
        .or_else(|| current_location.clone());
    let assigned_driver = normalize_asset_text(request.assigned_driver.as_deref());
    let assigned_carrier = normalize_asset_text(request.assigned_carrier.as_deref());
    let current_load = normalize_asset_text(request.current_load.as_deref());
    let next_planned_load = normalize_asset_text(request.next_planned_load.as_deref());
    let available_after = normalize_asset_timestamp_text(request.available_after.as_deref());
    let out_of_service_reason = normalize_asset_text(request.out_of_service_reason.as_deref())
        .or_else(|| status_reason.clone());
    let maintenance_hold = request.maintenance_hold.unwrap_or(false);
    let compliance_hold = request.compliance_hold.unwrap_or(false);
    let dispatch_hold = request.dispatch_hold.unwrap_or(dispatch_blocked);
    let available_now = request.available_now.unwrap_or_else(|| {
        current_load.is_none()
            && !dispatch_blocked
            && !maintenance_hold
            && !compliance_hold
            && !dispatch_hold
    });
    let location_confidence =
        normalize_asset_location_confidence(request.location_confidence.as_deref());
    let owner = normalize_asset_text(request.owner.as_deref());
    let dimension_profile = AssetDimensionProfile::from_create_request(&request);
    let dimension_summary = asset_dimension_summary(&dimension_profile);
    let dimensions = (!dimension_summary.is_empty()).then_some(dimension_summary);
    let weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));
    let capability_flags = AssetCapabilityFlags::from_create_request(&request);
    let capabilities = asset_capability_badges(&capability_flags);
    let capabilities = (!capabilities.is_empty()).then_some(capabilities);

    match asset_duplicate_unit_exists(db, company_name, &unit_number).await {
        Ok(true) => return api_error(StatusCode::CONFLICT, "asset_unit_number_duplicate"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_duplicate_check_failed",
            )
        }
    }

    let inserted = sqlx::query_as::<_, AssetRecord>(
        r#"
        insert into assets (
            id, company_name, unit_number, asset_type, status, status_reason,
            ownership_type, owner, lessor, lease_start, lease_end, ownership_notes, ownership_cost,
            equipment_class, equipment_type, capabilities, operational_capabilities,
            terminal, home_base, yard, operating_region, current_location, last_known_location,
            assigned_driver, assigned_carrier, current_load, next_planned_load, available_now,
            available_after, out_of_service_reason, maintenance_hold, compliance_hold, dispatch_hold,
            location_confidence, dispatch_blocked, dimensions, weight_capacity, length_inches,
            width_inches, height_inches, door_width_inches, door_height_inches, weight_capacity_lbs,
            pallet_capacity, volume_capacity_cuft, temperature_min_f, temperature_max_f,
            reefer_capable, hazmat_capable, liftgate,
            pallet_jack, straps, e_track, team_capable, temperature_controlled,
            high_value_capable, oversized_capable
        )
        values (
            $1, $2, $3, $4, $5, $10, $6, $9, $37, $38::date, $39::date, $40, $41,
            $7, $12, $14, $13, $8, $42, $43, $44, $45, $46, $47, $48, $49, $50, $51, $52,
            $53::timestamptz, $54, $55, $56, $57, $58, $11, $15, $16, $17, $18, $19, $20, $21,
            $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36
        )
        returning id::text as id, unit_number, asset_type, status, status_reason,
            current_location,
            assigned_driver,
            assigned_carrier,
            terminal,
            home_base,
            yard,
            operating_region,
            current_load,
            next_planned_load,
            available_now,
            available_after::text as available_after,
            out_of_service_reason,
            maintenance_hold,
            compliance_hold,
            dispatch_hold,
            location_confidence,
            last_known_location,
            equipment_type,
            null::text as vin_or_serial,
            null::text as plate,
            null::text as compliance_flags,
            null::text as maintenance_due,
            null::text as last_inspection,
            null::text as last_movement,
            owner,
            null::text as risk_flags,
            updated_at::text as updated_at,
            null::text as plate_state,
            null::text as make,
            null::text as model,
            null::text as year,
            equipment_class,
            dimensions,
            weight_capacity,
            length_inches,
            width_inches,
            height_inches,
            door_width_inches,
            door_height_inches,
            weight_capacity_lbs,
            pallet_capacity,
            volume_capacity_cuft,
            temperature_min_f,
            temperature_max_f,
            capabilities,
            operational_capabilities,
            reefer_capable,
            hazmat_capable,
            liftgate,
            pallet_jack,
            straps,
            e_track,
            team_capable,
            temperature_controlled,
            high_value_capable,
            oversized_capable,
            ownership_type,
            lease_start::text as lease_start,
            lease_end::text as lease_end,
            lessor,
            ownership_notes,
            ownership_cost,
            dispatch_blocked
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(&unit_number)
    .bind(&asset_type)
    .bind(&status)
    .bind(&ownership_type)
    .bind(&equipment_class)
    .bind(&terminal)
    .bind(&owner)
    .bind(&status_reason)
    .bind(dispatch_blocked)
    .bind(&equipment_type)
    .bind(&operational_capabilities)
    .bind(&capabilities)
    .bind(&dimensions)
    .bind(&weight_capacity)
    .bind(dimension_profile.length_inches)
    .bind(dimension_profile.width_inches)
    .bind(dimension_profile.height_inches)
    .bind(dimension_profile.door_width_inches)
    .bind(dimension_profile.door_height_inches)
    .bind(dimension_profile.weight_capacity_lbs)
    .bind(dimension_profile.pallet_capacity)
    .bind(dimension_profile.volume_capacity_cuft)
    .bind(dimension_profile.temperature_min_f)
    .bind(dimension_profile.temperature_max_f)
    .bind(capability_flags.reefer)
    .bind(capability_flags.hazmat)
    .bind(capability_flags.liftgate)
    .bind(capability_flags.pallet_jack)
    .bind(capability_flags.straps)
    .bind(capability_flags.e_track)
    .bind(capability_flags.team_capable)
    .bind(capability_flags.temperature_controlled)
    .bind(capability_flags.high_value_capable)
    .bind(capability_flags.oversized_capable)
    .bind(&lessor)
    .bind(&lease_start)
    .bind(&lease_end)
    .bind(&ownership_notes)
    .bind(&ownership_cost)
    .bind(&home_base)
    .bind(&yard)
    .bind(&operating_region)
    .bind(&current_location)
    .bind(&last_known_location)
    .bind(&assigned_driver)
    .bind(&assigned_carrier)
    .bind(&current_load)
    .bind(&next_planned_load)
    .bind(available_now)
    .bind(&available_after)
    .bind(&out_of_service_reason)
    .bind(maintenance_hold)
    .bind(compliance_hold)
    .bind(dispatch_hold)
    .bind(&location_confidence)
    .fetch_one(db)
    .await;

    let mut asset = match inserted {
        Ok(asset) => asset,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_create_failed"),
    };

    if write_asset_create_audit(
        db,
        &user,
        company_name,
        &asset,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_create_audit_failed",
        );
    }

    redact_asset_ownership_financials(&mut asset, &user);

    (StatusCode::CREATED, Json(AssetCreateResponse { asset })).into_response()
}

async fn update_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    if let Err(error) = validate_asset_assignment_status(&before, &request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let next_status = normalize_asset_status(request.status.as_deref());
    let next_dispatch_blocked = next_status
        .as_deref()
        .map(asset_status_blocks_dispatch)
        .or(before.dispatch_blocked);
    let next_maintenance_hold = request
        .maintenance_hold
        .or(before.maintenance_hold)
        .unwrap_or(false);
    let next_compliance_hold = request
        .compliance_hold
        .or(before.compliance_hold)
        .unwrap_or(false);
    let next_dispatch_hold = request
        .dispatch_hold
        .or(before.dispatch_hold)
        .unwrap_or(false);
    let next_current_load = normalize_asset_text(request.current_load.as_deref())
        .or_else(|| before.current_load.clone());
    let next_available_now = request.available_now.or_else(|| {
        asset_update_has_availability_fields(&request).then(|| {
            next_current_load.is_none()
                && !next_dispatch_blocked.unwrap_or(false)
                && !next_maintenance_hold
                && !next_compliance_hold
                && !next_dispatch_hold
        })
    });
    let next_classification = request
        .equipment_class
        .as_deref()
        .and_then(asset_equipment_classification);
    let next_equipment_class = next_classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let next_equipment_type = next_classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string())
        .or_else(|| normalize_asset_text(request.equipment_type.as_deref()));
    let next_operational_capabilities = next_classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let update_capability_flags = AssetCapabilityFlags::from_update_request(&request);
    let next_capabilities = asset_update_has_capability_flags(&request).then(|| {
        let badges = asset_capability_badges(&update_capability_flags);
        if badges.is_empty() {
            "None".to_string()
        } else {
            badges
        }
    });
    let update_dimension_profile = AssetDimensionProfile::from_update_request(&request);
    let next_dimension_summary = asset_update_has_dimension_fields(&request).then(|| {
        let summary = asset_dimension_summary(&update_dimension_profile);
        if summary.is_empty() {
            "None".to_string()
        } else {
            summary
        }
    });
    let next_weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));

    let updated = sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set asset_type = coalesce($3, asset_type),
            status = coalesce($4, status),
            status_reason = coalesce($5, status_reason),
            current_location = coalesce($6, current_location),
            assigned_driver = coalesce($7, assigned_driver),
            assigned_carrier = coalesce($8, assigned_carrier),
            terminal = coalesce($9, terminal),
            home_base = coalesce($10, home_base),
            yard = coalesce($11, yard),
            operating_region = coalesce($12, operating_region),
            current_load = coalesce($13, current_load),
            equipment_type = coalesce($14, equipment_type),
            vin_or_serial = coalesce($15, vin_or_serial),
            plate = coalesce($16, plate),
            plate_state = coalesce($17, plate_state),
            make = coalesce($18, make),
            model = coalesce($19, model),
            year = coalesce($20, year),
            equipment_class = coalesce($21, equipment_class),
            dimensions = coalesce($22, dimensions),
            weight_capacity = coalesce($23, weight_capacity),
            length_inches = coalesce($24, length_inches),
            width_inches = coalesce($25, width_inches),
            height_inches = coalesce($26, height_inches),
            door_width_inches = coalesce($27, door_width_inches),
            door_height_inches = coalesce($28, door_height_inches),
            weight_capacity_lbs = coalesce($29, weight_capacity_lbs),
            pallet_capacity = coalesce($30, pallet_capacity),
            volume_capacity_cuft = coalesce($31, volume_capacity_cuft),
            temperature_min_f = coalesce($32, temperature_min_f),
            temperature_max_f = coalesce($33, temperature_max_f),
            capabilities = coalesce($34, capabilities),
            operational_capabilities = coalesce($35, operational_capabilities),
            reefer_capable = coalesce($36, reefer_capable),
            hazmat_capable = coalesce($37, hazmat_capable),
            liftgate = coalesce($38, liftgate),
            pallet_jack = coalesce($39, pallet_jack),
            straps = coalesce($40, straps),
            e_track = coalesce($41, e_track),
            team_capable = coalesce($42, team_capable),
            temperature_controlled = coalesce($43, temperature_controlled),
            high_value_capable = coalesce($44, high_value_capable),
            oversized_capable = coalesce($45, oversized_capable),
            ownership_type = coalesce($46, ownership_type),
            owner = coalesce($47, owner),
            lessor = coalesce($48, lessor),
            lease_start = coalesce($49::date, lease_start),
            lease_end = coalesce($50::date, lease_end),
            ownership_notes = coalesce($51, ownership_notes),
            ownership_cost = coalesce($52, ownership_cost),
            dispatch_blocked = coalesce($53, dispatch_blocked),
            next_planned_load = coalesce($54, next_planned_load),
            available_now = coalesce($55, available_now),
            available_after = coalesce($56::timestamptz, available_after),
            out_of_service_reason = coalesce($57, out_of_service_reason),
            maintenance_hold = coalesce($58, maintenance_hold),
            compliance_hold = coalesce($59, compliance_hold),
            dispatch_hold = coalesce($60, dispatch_hold),
            location_confidence = coalesce($61, location_confidence),
            last_known_location = coalesce($62, last_known_location),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(normalize_asset_text(request.asset_type.as_deref()))
    .bind(next_status)
    .bind(normalize_asset_text(request.status_reason.as_deref()))
    .bind(normalize_asset_text(request.current_location.as_deref()))
    .bind(normalize_asset_text(request.assigned_driver.as_deref()))
    .bind(normalize_asset_text(request.assigned_carrier.as_deref()))
    .bind(normalize_asset_text(request.terminal.as_deref()))
    .bind(normalize_asset_text(request.home_base.as_deref()))
    .bind(normalize_asset_text(request.yard.as_deref()))
    .bind(normalize_asset_text(request.operating_region.as_deref()))
    .bind(normalize_asset_text(request.current_load.as_deref()))
    .bind(next_equipment_type)
    .bind(normalize_asset_text(request.vin_or_serial.as_deref()))
    .bind(normalize_asset_text(request.plate.as_deref()))
    .bind(normalize_asset_text(request.plate_state.as_deref()))
    .bind(normalize_asset_text(request.make.as_deref()))
    .bind(normalize_asset_text(request.model.as_deref()))
    .bind(normalize_asset_text(request.year.as_deref()))
    .bind(next_equipment_class)
    .bind(
        normalize_asset_text(request.dimensions.as_deref())
            .or_else(|| next_dimension_summary.clone()),
    )
    .bind(normalize_asset_text(request.weight_capacity.as_deref()).or(next_weight_capacity))
    .bind(request.length_inches)
    .bind(request.width_inches)
    .bind(request.height_inches)
    .bind(request.door_width_inches)
    .bind(request.door_height_inches)
    .bind(request.weight_capacity_lbs)
    .bind(request.pallet_capacity)
    .bind(request.volume_capacity_cuft)
    .bind(request.temperature_min_f)
    .bind(request.temperature_max_f)
    .bind(
        normalize_asset_text(request.capabilities.as_deref()).or_else(|| next_capabilities.clone()),
    )
    .bind(next_operational_capabilities)
    .bind(request.reefer_capable)
    .bind(request.hazmat_capable)
    .bind(request.liftgate)
    .bind(request.pallet_jack)
    .bind(request.straps)
    .bind(request.e_track)
    .bind(request.team_capable)
    .bind(request.temperature_controlled)
    .bind(request.high_value_capable)
    .bind(request.oversized_capable)
    .bind(normalize_asset_ownership_type(
        request.ownership_type.as_deref(),
    ))
    .bind(normalize_asset_text(request.owner.as_deref()))
    .bind(normalize_asset_text(request.lessor.as_deref()))
    .bind(normalize_asset_date_text(request.lease_start.as_deref()))
    .bind(normalize_asset_date_text(request.lease_end.as_deref()))
    .bind(normalize_asset_text(request.ownership_notes.as_deref()))
    .bind(normalize_asset_text(request.ownership_cost.as_deref()))
    .bind(next_dispatch_blocked)
    .bind(normalize_asset_text(request.next_planned_load.as_deref()))
    .bind(next_available_now)
    .bind(normalize_asset_timestamp_text(request.available_after.as_deref()))
    .bind(normalize_asset_text(request.out_of_service_reason.as_deref()))
    .bind(request.maintenance_hold)
    .bind(request.compliance_hold)
    .bind(request.dispatch_hold)
    .bind(normalize_asset_location_confidence(
        request.location_confidence.as_deref(),
    ))
    .bind(normalize_asset_text(request.last_known_location.as_deref()))
    .fetch_optional(db)
    .await;

    let Some(mut asset) = (match updated {
        Ok(asset) => asset,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_update_failed"),
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = asset_update_changes(&before, &asset);
    if write_asset_update_audit(
        db,
        &user,
        company_name,
        &before,
        &asset,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_update_audit_failed",
        );
    }

    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetUpdateResponse { asset }).into_response()
}

async fn list_asset_assignments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    }

    let assignments = match fetch_asset_assignments(db, company_name, id).await {
        Ok(assignments) => assignments,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignments_lookup_failed",
            )
        }
    };

    Json(AssetAssignmentListResponse { assignments }).into_response()
}

async fn create_asset_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetAssignmentCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_assignment_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    if let Err(error) = validate_asset_assignment_workflow_allowed(&before, &request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let assignment_type = normalize_asset_assignment_type(request.assignment_type.as_deref())
        .unwrap_or_else(|| "load".to_string());
    let load_id = normalize_asset_text(request.load_id.as_deref());
    let driver = normalize_asset_text(request.driver.as_deref());
    let carrier = normalize_asset_text(request.carrier.as_deref());
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let reason = normalize_asset_text(request.reason.as_deref());

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_create_failed",
            )
        }
    };

    let assignment = match sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        insert into asset_assignments (
            id, company_name, asset_id, assignment_type, load_id, driver, carrier,
            terminal, yard, status, reason, created_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'active', $10, $11)
        returning id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(&assignment_type)
    .bind(&load_id)
    .bind(&driver)
    .bind(&carrier)
    .bind(&terminal)
    .bind(&yard)
    .bind(&reason)
    .bind(user.email.as_str())
    .fetch_one(tx.as_mut())
    .await
    {
        Ok(assignment) => assignment,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_create_failed",
            )
        }
    };

    let updated = match apply_asset_assignment(
        &mut tx,
        company_name,
        id,
        &assignment_type,
        &load_id,
        &driver,
        &carrier,
        &terminal,
        &yard,
    )
    .await
    {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_apply_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_assignment_create_failed",
        );
    }

    if write_asset_assignment_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &assignment,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_assignment_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    (
        StatusCode::CREATED,
        Json(AssetAssignmentCreateResponse { assignment, asset }),
    )
        .into_response()
}

async fn unassign_asset_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, assignment_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssetUnassignmentRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    let reason = normalize_asset_text(request.reason.as_deref());

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    let existing = match fetch_asset_assignment(db, company_name, id, assignment_id).await {
        Ok(Some(assignment)) => assignment,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_lookup_failed",
            )
        }
    };

    if existing.status.as_deref() == Some("active") && reason.is_none() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_unassignment_reason_required",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_unassignment_failed",
            )
        }
    };

    let assignment =
        match end_asset_assignment(&mut tx, company_name, id, assignment_id, &reason).await {
            Ok(Some(assignment)) => assignment,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_unassignment_failed",
                )
            }
        };

    let updated = match clear_asset_assignment(&mut tx, company_name, id, &existing).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_unassignment_apply_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_unassignment_failed",
        );
    }

    if write_asset_unassignment_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &assignment,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_unassignment_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetUnassignmentResponse { assignment, asset }).into_response()
}

async fn get_asset_maintenance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    Json(AssetMaintenanceSummaryResponse { maintenance }).into_response()
}

async fn create_asset_maintenance_issue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetMaintenanceIssueCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_maintenance_issue_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_issue_create_failed",
            )
        }
    };

    let issue =
        match insert_asset_maintenance_issue(&mut tx, company_name, id, &request, &user).await {
            Ok(issue) => issue,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_issue_create_failed",
                )
            }
        };

    if upsert_asset_maintenance_summary_for_issue(&mut tx, company_name, id, &issue)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    let updated =
        match apply_asset_maintenance_hold(&mut tx, company_name, id, issue.hold == Some(true))
            .await
        {
            Ok(Some(asset)) => asset,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_hold_update_failed",
                )
            }
        };

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_create_failed",
        );
    }

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    if write_asset_maintenance_issue_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &issue,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    (
        StatusCode::CREATED,
        Json(AssetMaintenanceIssueCreateResponse {
            issue,
            maintenance,
            asset,
        }),
    )
        .into_response()
}

async fn update_asset_maintenance_issue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, maintenance_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssetMaintenanceIssueUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_maintenance_issue_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    let before_issue =
        match fetch_asset_maintenance_issue(db, company_name, id, maintenance_id).await {
            Ok(Some(issue)) => issue,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_issue_lookup_failed",
                )
            }
        };

    if asset_maintenance_issue_update_requires_reason(&before_issue, &request)
        && normalize_asset_text(request.reason.as_deref()).is_none()
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_maintenance_issue_reason_required",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_issue_update_failed",
            )
        }
    };

    let issue = match update_asset_maintenance_issue_row(
        &mut tx,
        company_name,
        id,
        maintenance_id,
        &request,
        &user,
    )
    .await
    {
        Ok(Some(issue)) => issue,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_issue_update_failed",
            )
        }
    };

    if refresh_asset_maintenance_summary_from_issues(&mut tx, company_name, id, &issue)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    let updated_asset = match apply_asset_maintenance_hold_update(&mut tx, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_hold_update_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_update_failed",
        );
    }

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    let audit_reason = normalize_asset_text(request.reason.as_deref());
    if write_asset_maintenance_issue_update_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &updated_asset,
        &before_issue,
        &issue,
        audit_reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_update_audit_failed",
        );
    }

    let mut asset = updated_asset;
    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetMaintenanceIssueUpdateResponse {
        issue,
        maintenance,
        asset,
    })
    .into_response()
}

async fn update_asset_preventive_maintenance_schedule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetPreventiveMaintenanceScheduleUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_preventive_maintenance_schedule_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    let computation = compute_asset_preventive_maintenance_schedule(&request);
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_pm_schedule_update_failed",
            )
        }
    };

    let schedule = match upsert_asset_preventive_maintenance_schedule(
        &mut tx,
        company_name,
        id,
        &request,
        &computation,
        &user,
    )
    .await
    {
        Ok(schedule) => schedule,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_pm_schedule_update_failed",
            )
        }
    };

    if update_asset_maintenance_summary_for_schedule(
        &mut tx,
        company_name,
        id,
        &request,
        &computation,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    if create_asset_preventive_maintenance_reminder_tasks(
        &mut tx,
        company_name,
        id,
        &before.unit_number,
        &schedule,
        &computation.reminders,
        &user,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_pm_reminder_task_create_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_pm_schedule_update_failed",
        );
    }

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    if write_asset_preventive_maintenance_schedule_audit(
        db,
        &user,
        company_name,
        &before,
        &schedule,
        &computation.reminders,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_pm_schedule_audit_failed",
        );
    }

    Json(AssetPreventiveMaintenanceScheduleUpdateResponse {
        schedule,
        reminders: computation.reminders,
        maintenance,
    })
    .into_response()
}

async fn list_asset_maintenance_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !asset_document_permission_allowed(&user, false) {
        return api_error(
            StatusCode::FORBIDDEN,
            "asset_maintenance_document_permission_required",
        );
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

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    }

    match fetch_asset_maintenance_documents(db, company_name, id, &user).await {
        Ok(documents) => Json(AssetMaintenanceDocumentsResponse { documents }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_lookup_failed",
        ),
    }
}

async fn list_asset_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/documents
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !asset_document_permission_allowed(&user, false) {
        return api_error(StatusCode::FORBIDDEN, "asset_document_permission_required");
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

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    }

    let rows = match fetch_asset_documents(db, company_name, id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_documents_query_failed",
            )
        }
    };
    let documents = rows
        .into_iter()
        .filter_map(|row| asset_document_record_from_row(row, &user).ok())
        .collect::<Vec<_>>();

    Json(AssetDocumentsResponse {
        asset_id: id,
        documents,
    })
    .into_response()
}

async fn update_asset_maintenance_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetMaintenanceDocumentsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !asset_document_permission_allowed(&user, true) {
        return api_error(
            StatusCode::FORBIDDEN,
            "asset_maintenance_document_permission_required",
        );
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

    if let Err(error) = validate_asset_maintenance_documents_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    let document_ids = asset_maintenance_document_request_ids(&request);
    let candidates =
        match fetch_asset_maintenance_document_candidates(db, company_name, &document_ids).await {
            Ok(candidates) => candidates,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_document_lookup_failed",
                )
            }
        };
    if candidates.len() != document_ids.len() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_maintenance_document_not_found",
        );
    }
    if candidates
        .iter()
        .any(|candidate| asset_maintenance_document_blocked_state(candidate).is_some())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_maintenance_document_scan_blocked",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_documents_update_failed",
            )
        }
    };

    if replace_asset_maintenance_document_links(&mut tx, company_name, id, &request, &user)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_update_failed",
        );
    }
    if update_asset_maintenance_summary_documents(&mut tx, company_name, id, &request)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_update_failed",
        );
    }

    let documents = match fetch_asset_maintenance_documents(db, company_name, id, &user).await {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_documents_lookup_failed",
            )
        }
    };
    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    let audit_reason = normalize_asset_text(request.reason.as_deref());
    if write_asset_maintenance_documents_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &documents,
        audit_reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_audit_failed",
        );
    }

    Json(AssetMaintenanceDocumentsUpdateResponse {
        documents,
        maintenance,
    })
    .into_response()
}

async fn get_asset_compliance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(Some(compliance)) => Json(AssetComplianceSummaryResponse { compliance }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_summary_lookup_failed",
        ),
    }
}

async fn update_asset_compliance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetComplianceSummaryUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_asset_compliance_summary_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if asset_compliance_update_requires_hold_reason(&request)
        && normalize_asset_text(request.compliance_hold_reason.as_deref()).is_none()
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_compliance_hold_reason_required",
        );
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };
    let before_compliance = match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(compliance) => compliance,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_summary_lookup_failed",
            )
        }
    };

    let document_ids = asset_compliance_document_ids(&request);
    let candidates =
        match fetch_asset_maintenance_document_candidates(db, company_name, &document_ids).await {
            Ok(candidates) => candidates,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_compliance_document_lookup_failed",
                )
            }
        };
    if candidates.len() != document_ids.len() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_compliance_document_link_invalid",
        );
    }
    if candidates
        .iter()
        .any(|candidate| asset_maintenance_document_blocked_state(candidate).is_some())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "asset_compliance_document_link_invalid",
        );
    }

    let computation = compute_asset_compliance_summary(&request, before_compliance.as_ref());
    let changed_fields = asset_compliance_changed_fields(&request);
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_update_failed",
            )
        }
    };

    if upsert_asset_compliance_summary(
        &mut tx,
        company_name,
        id,
        &request,
        before_compliance.as_ref(),
        &computation,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_update_failed",
        );
    }

    let hold_reason = normalize_asset_text(request.compliance_hold_reason.as_deref());
    let updated_asset = match apply_asset_compliance_hold_update(
        &mut tx,
        company_name,
        id,
        asset_compliance_hold_update(&request),
        hold_reason.as_deref(),
    )
    .await
    {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_hold_update_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_update_failed",
        );
    }

    let compliance = match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(Some(compliance)) => compliance,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_summary_lookup_failed",
            )
        }
    };
    let (alerts, duplicate_alerts_suppressed) =
        match create_asset_compliance_expiration_alert_tasks(
            db,
            company_name,
            &[compliance.clone()],
            &AssetComplianceExpirationAlertSyncRequest::default(),
            &user,
            Utc::now().date_naive(),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_compliance_alert_task_failed",
                )
            }
        };

    if write_asset_compliance_update_audit(
        db,
        &user,
        company_name,
        before_compliance.as_ref(),
        &compliance,
        &before_asset,
        &updated_asset,
        &changed_fields,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_update_audit_failed",
        );
    }

    let mut asset = updated_asset;
    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetComplianceSummaryUpdateResponse {
        compliance,
        asset,
        changed_fields,
        alerts,
        duplicate_alerts_suppressed,
    })
    .into_response()
}

async fn sync_asset_compliance_expiration_alerts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetComplianceExpirationAlertSyncRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    let alert_days_before = asset_compliance_alert_days_before(&request);
    let summaries = match fetch_asset_compliance_alert_summaries(db, company_name).await {
        Ok(summaries) => summaries,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_alert_lookup_failed",
            )
        }
    };

    let (alerts, duplicate_suppressed_count) = match create_asset_compliance_expiration_alert_tasks(
        db,
        company_name,
        &summaries,
        &request,
        &user,
        Utc::now().date_naive(),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_alert_task_failed",
            )
        }
    };

    if write_asset_compliance_alert_sync_audit(
        db,
        &user,
        company_name,
        alert_days_before,
        request.dry_run.unwrap_or(false),
        alerts.len(),
        duplicate_suppressed_count,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_alert_audit_failed",
        );
    }

    let created_count = alerts
        .iter()
        .filter(|alert| alert.task_id.is_some() && !alert.duplicate_suppressed)
        .count() as i32;

    Json(AssetComplianceExpirationAlertSyncResponse {
        alert_days_before,
        dry_run: request.dry_run.unwrap_or(false),
        alerts,
        created_count,
        duplicate_suppressed_count,
    })
    .into_response()
}

fn validate_asset_create_request(request: &AssetCreateRequest) -> Result<(), &'static str> {
    if normalize_asset_text(request.unit_number.as_deref()).is_none() {
        return Err("asset_unit_number_required");
    }

    if normalize_asset_text(request.asset_type.as_deref()).is_none() {
        return Err("asset_type_required");
    }

    let Some(status) = normalize_asset_status(request.status.as_deref()) else {
        return Err("asset_status_required");
    };

    if asset_status_requires_reason(&status)
        && normalize_asset_text(request.status_reason.as_deref()).is_none()
    {
        return Err("asset_status_reason_required");
    }

    if asset_status_blocks_dispatch(&status) && asset_create_assigns_dispatch(request) {
        return Err("asset_assignment_status_blocked");
    }

    if (request.maintenance_hold.unwrap_or(false)
        || request.compliance_hold.unwrap_or(false)
        || request.dispatch_hold.unwrap_or(false))
        && asset_create_assigns_dispatch(request)
    {
        return Err("asset_assignment_availability_blocked");
    }

    if request.available_after.is_some()
        && normalize_asset_timestamp_text(request.available_after.as_deref()).is_none()
    {
        return Err("asset_available_after_invalid");
    }

    if request.location_confidence.is_some()
        && normalize_asset_location_confidence(request.location_confidence.as_deref()).is_none()
    {
        return Err("invalid_asset_location_confidence");
    }

    if normalize_asset_text(request.ownership_type.as_deref()).is_none() {
        return Err("asset_ownership_type_required");
    }

    if normalize_asset_ownership_type(request.ownership_type.as_deref()).is_none() {
        return Err("invalid_asset_ownership_type");
    }

    validate_asset_ownership_dates(request.lease_start.as_deref(), request.lease_end.as_deref())?;

    if normalize_asset_text(request.equipment_class.as_deref()).is_none() {
        return Err("asset_equipment_class_required");
    }

    if normalize_asset_text(request.equipment_class.as_deref())
        .as_deref()
        .and_then(asset_equipment_classification)
        .is_none()
    {
        return Err("invalid_asset_equipment_class");
    }

    if normalize_asset_text(request.terminal.as_deref()).is_none()
        && normalize_asset_text(request.owner.as_deref()).is_none()
    {
        return Err("asset_terminal_or_owner_required");
    }

    validate_asset_dimensions(&AssetDimensionProfile::from_create_request(request))?;

    Ok(())
}

fn validate_asset_update_request(request: &AssetUpdateRequest) -> Result<(), &'static str> {
    if [
        request.asset_type.as_deref(),
        request.status.as_deref(),
        request.status_reason.as_deref(),
        request.current_location.as_deref(),
        request.assigned_driver.as_deref(),
        request.assigned_carrier.as_deref(),
        request.terminal.as_deref(),
        request.home_base.as_deref(),
        request.yard.as_deref(),
        request.operating_region.as_deref(),
        request.current_load.as_deref(),
        request.next_planned_load.as_deref(),
        request.available_after.as_deref(),
        request.out_of_service_reason.as_deref(),
        request.location_confidence.as_deref(),
        request.last_known_location.as_deref(),
        request.equipment_type.as_deref(),
        request.vin_or_serial.as_deref(),
        request.plate.as_deref(),
        request.plate_state.as_deref(),
        request.make.as_deref(),
        request.model.as_deref(),
        request.year.as_deref(),
        request.equipment_class.as_deref(),
        request.dimensions.as_deref(),
        request.weight_capacity.as_deref(),
        request.length_inches.map(|_| "number"),
        request.width_inches.map(|_| "number"),
        request.height_inches.map(|_| "number"),
        request.door_width_inches.map(|_| "number"),
        request.door_height_inches.map(|_| "number"),
        request.weight_capacity_lbs.map(|_| "number"),
        request.pallet_capacity.map(|_| "number"),
        request.volume_capacity_cuft.map(|_| "number"),
        request.temperature_min_f.map(|_| "number"),
        request.temperature_max_f.map(|_| "number"),
        request.capabilities.as_deref(),
        request.reefer_capable.map(|_| "flag"),
        request.hazmat_capable.map(|_| "flag"),
        request.liftgate.map(|_| "flag"),
        request.pallet_jack.map(|_| "flag"),
        request.straps.map(|_| "flag"),
        request.e_track.map(|_| "flag"),
        request.team_capable.map(|_| "flag"),
        request.temperature_controlled.map(|_| "flag"),
        request.high_value_capable.map(|_| "flag"),
        request.oversized_capable.map(|_| "flag"),
        request.ownership_type.as_deref(),
        request.owner.as_deref(),
        request.lessor.as_deref(),
        request.lease_start.as_deref(),
        request.lease_end.as_deref(),
        request.ownership_notes.as_deref(),
        request.ownership_cost.as_deref(),
        request.available_now.map(|_| "flag"),
        request.maintenance_hold.map(|_| "flag"),
        request.compliance_hold.map(|_| "flag"),
        request.dispatch_hold.map(|_| "flag"),
    ]
    .into_iter()
    .all(|value| normalize_asset_text(value).is_none())
    {
        return Err("asset_update_required");
    }

    if request.available_after.is_some()
        && normalize_asset_timestamp_text(request.available_after.as_deref()).is_none()
    {
        return Err("asset_available_after_invalid");
    }

    if request.location_confidence.is_some()
        && normalize_asset_location_confidence(request.location_confidence.as_deref()).is_none()
    {
        return Err("invalid_asset_location_confidence");
    }

    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_asset_status(Some(status)) else {
            return Err("invalid_asset_status");
        };

        if asset_status_requires_reason(&status)
            && normalize_asset_text(request.status_reason.as_deref()).is_none()
        {
            return Err("asset_status_reason_required");
        }

        if asset_status_blocks_dispatch(&status) && asset_update_assigns_dispatch(request) {
            return Err("asset_assignment_status_blocked");
        }
    }

    if let Some(equipment_class) = normalize_asset_text(request.equipment_class.as_deref()) {
        if asset_equipment_classification(&equipment_class).is_none() {
            return Err("invalid_asset_equipment_class");
        }
    }

    if request.ownership_type.is_some()
        && normalize_asset_ownership_type(request.ownership_type.as_deref()).is_none()
    {
        return Err("invalid_asset_ownership_type");
    }

    validate_asset_ownership_dates(request.lease_start.as_deref(), request.lease_end.as_deref())?;

    validate_asset_dimensions(&AssetDimensionProfile::from_update_request(request))?;

    Ok(())
}

fn validate_asset_maintenance_issue_create_request(
    request: &AssetMaintenanceIssueCreateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_maintenance_issue_type(request.issue_type.as_deref()).is_none() {
        return Err("asset_maintenance_issue_type_required");
    }
    if normalize_asset_maintenance_severity(request.severity.as_deref()).is_none() {
        return Err("asset_maintenance_severity_required");
    }
    if normalize_asset_text(request.description.as_deref()).is_none() {
        return Err("asset_maintenance_description_required");
    }
    if request.reported_at.is_some()
        && normalize_asset_timestamp_text(request.reported_at.as_deref()).is_none()
    {
        return Err("asset_maintenance_reported_at_invalid");
    }
    if request.estimated_return.is_some()
        && normalize_asset_timestamp_text(request.estimated_return.as_deref()).is_none()
    {
        return Err("asset_maintenance_estimated_return_invalid");
    }

    Ok(())
}

fn validate_asset_maintenance_issue_update_request(
    request: &AssetMaintenanceIssueUpdateRequest,
) -> Result<(), &'static str> {
    let has_update = request.status.is_some()
        || request.vendor.is_some()
        || request.estimated_return.is_some()
        || request.notes.is_some()
        || request.hold.is_some();
    if !has_update {
        return Err("asset_maintenance_issue_update_required");
    }

    if request.status.is_some()
        && normalize_asset_maintenance_issue_status(request.status.as_deref()).is_none()
    {
        return Err("asset_maintenance_status_invalid");
    }
    if request.estimated_return.is_some()
        && normalize_asset_timestamp_text(request.estimated_return.as_deref()).is_none()
    {
        return Err("asset_maintenance_estimated_return_invalid");
    }

    Ok(())
}

fn validate_asset_preventive_maintenance_schedule_request(
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_text(request.schedule_name.as_deref()).is_none() {
        return Err("asset_pm_schedule_name_required");
    }
    if request.interval_days.is_none()
        && request.interval_miles.is_none()
        && request.interval_engine_hours.is_none()
        && request.interval_reefer_hours.is_none()
    {
        return Err("asset_pm_schedule_interval_required");
    }
    for value in [
        request.interval_days,
        request.interval_miles,
        request.interval_engine_hours,
        request.interval_reefer_hours,
        request.last_service_mileage,
        request.last_service_engine_hours,
        request.last_service_reefer_hours,
        request.current_mileage,
        request.current_engine_hours,
        request.current_reefer_hours,
        request.reminder_lead_days,
        request.reminder_lead_miles,
        request.reminder_lead_engine_hours,
        request.reminder_lead_reefer_hours,
    ]
    .into_iter()
    .flatten()
    {
        if value < 0 {
            return Err("asset_pm_schedule_meter_invalid");
        }
    }
    for value in [
        request.interval_days,
        request.interval_miles,
        request.interval_engine_hours,
        request.interval_reefer_hours,
    ]
    .into_iter()
    .flatten()
    {
        if value == 0 {
            return Err("asset_pm_schedule_interval_invalid");
        }
    }
    if request.last_service_date.is_some()
        && normalize_asset_date_text(request.last_service_date.as_deref()).is_none()
    {
        return Err("asset_pm_schedule_last_service_date_invalid");
    }

    Ok(())
}

fn validate_asset_maintenance_documents_request(
    request: &AssetMaintenanceDocumentsUpdateRequest,
) -> Result<(), &'static str> {
    if request.documents.is_empty() {
        return Err("asset_maintenance_documents_required");
    }
    if request.documents.len() > 50 {
        return Err("asset_maintenance_documents_too_many");
    }

    let mut seen = std::collections::HashSet::new();
    for document in &request.documents {
        let Some(document_id) = document
            .document_id
            .as_deref()
            .and_then(|value| Uuid::parse_str(value.trim()).ok())
        else {
            return Err("asset_maintenance_document_id_required");
        };
        if !seen.insert(document_id) {
            return Err("asset_maintenance_document_duplicate");
        }
        if normalize_asset_maintenance_document_type(document.document_type.as_deref()).is_none() {
            return Err("asset_maintenance_document_type_invalid");
        }
    }

    Ok(())
}

fn validate_asset_compliance_summary_update_request(
    request: &AssetComplianceSummaryUpdateRequest,
) -> Result<(), &'static str> {
    if !asset_compliance_update_has_fields(request) {
        return Err("asset_compliance_update_required");
    }
    if request.compliance_status.is_some()
        && normalize_asset_compliance_status(request.compliance_status.as_deref()).is_none()
    {
        return Err("asset_compliance_status_invalid");
    }

    for status in [
        request.registration_status.as_deref(),
        request.annual_inspection_status.as_deref(),
        request.insurance_status.as_deref(),
        request.lease_agreement_status.as_deref(),
        request.ifta_status.as_deref(),
        request.permits_status.as_deref(),
        request.hazmat_cert_status.as_deref(),
        request.reefer_calibration_status.as_deref(),
        request.temperature_validation_status.as_deref(),
        request.tire_brake_inspection_status.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if normalize_asset_compliance_item_status(Some(status)).is_none() {
            return Err("asset_compliance_item_status_invalid");
        }
    }

    for date in [
        request.registration_expires_at.as_deref(),
        request.annual_inspection_expires_at.as_deref(),
        request.insurance_expires_at.as_deref(),
        request.lease_agreement_expires_at.as_deref(),
        request.ifta_expires_at.as_deref(),
        request.permits_expires_at.as_deref(),
        request.hazmat_cert_expires_at.as_deref(),
        request.reefer_calibration_expires_at.as_deref(),
        request.temperature_validation_expires_at.as_deref(),
        request.tire_brake_inspection_expires_at.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if normalize_asset_date_text(Some(date)).is_none() {
            return Err("asset_compliance_date_invalid");
        }
    }

    for document_id in asset_compliance_document_id_strings(request) {
        if Uuid::parse_str(document_id.trim()).is_err() {
            return Err("asset_compliance_document_link_invalid");
        }
    }

    Ok(())
}

fn validate_asset_assignment_create_request(
    request: &AssetAssignmentCreateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_text(request.assignment_type.as_deref()).is_none() {
        return Err("asset_assignment_type_required");
    };
    let Some(assignment_type) = normalize_asset_assignment_type(request.assignment_type.as_deref())
    else {
        return Err("invalid_asset_assignment_type");
    };

    match assignment_type.as_str() {
        "load" => {
            if normalize_asset_text(request.load_id.as_deref()).is_none() {
                return Err("asset_assignment_load_required");
            }
        }
        "driver" => {
            if normalize_asset_text(request.driver.as_deref()).is_none() {
                return Err("asset_assignment_driver_required");
            }
        }
        "carrier" => {
            if normalize_asset_text(request.carrier.as_deref()).is_none() {
                return Err("asset_assignment_carrier_required");
            }
        }
        "terminal" => {
            if normalize_asset_text(request.terminal.as_deref()).is_none() {
                return Err("asset_assignment_terminal_required");
            }
        }
        "yard" => {
            if normalize_asset_text(request.yard.as_deref()).is_none() {
                return Err("asset_assignment_yard_required");
            }
        }
        _ => return Err("invalid_asset_assignment_type"),
    }

    Ok(())
}

fn validate_asset_assignment_workflow_allowed(
    asset: &AssetRecord,
    request: &AssetAssignmentCreateRequest,
) -> Result<(), &'static str> {
    if asset
        .status
        .as_deref()
        .is_some_and(asset_status_blocks_dispatch)
        || asset.dispatch_blocked == Some(true)
    {
        return Err("asset_assignment_status_blocked");
    }

    if asset.maintenance_hold == Some(true)
        || asset.compliance_hold == Some(true)
        || asset.dispatch_hold == Some(true)
    {
        return Err("asset_assignment_availability_blocked");
    }

    validate_asset_assignment_capabilities(
        asset,
        &AssetAssignmentCapabilityRequirements::from_assignment_request(request),
    )
}

fn validate_asset_assignment_status(
    before: &AssetRecord,
    request: &AssetUpdateRequest,
) -> Result<(), &'static str> {
    let status = request
        .status
        .as_deref()
        .and_then(|value| normalize_asset_status(Some(value)))
        .or_else(|| before.status.clone());

    if status.as_deref().is_some_and(asset_status_blocks_dispatch)
        && asset_update_assigns_dispatch(request)
    {
        return Err("asset_assignment_status_blocked");
    }

    let maintenance_hold = request
        .maintenance_hold
        .or(before.maintenance_hold)
        .unwrap_or(false);
    let compliance_hold = request
        .compliance_hold
        .or(before.compliance_hold)
        .unwrap_or(false);
    let dispatch_hold = request
        .dispatch_hold
        .or(before.dispatch_hold)
        .unwrap_or(false);
    if (maintenance_hold || compliance_hold || dispatch_hold)
        && asset_update_assigns_dispatch(request)
    {
        return Err("asset_assignment_availability_blocked");
    }

    Ok(())
}

fn asset_update_assigns_dispatch(request: &AssetUpdateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
}

fn asset_create_assigns_dispatch(request: &AssetCreateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
}

fn normalize_asset_assignment_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "load" | "driver" | "carrier" | "terminal" | "yard" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_issue_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "preventive" | "mechanical" | "tire" | "brake" | "reefer" | "body" | "inspection"
        | "damage" | "electrical" | "other" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_severity(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "low" | "medium" | "high" | "critical" | "out_of_service" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_issue_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "open" | "in_progress" | "waiting_parts" | "closed" | "cancelled" => Some(token),
        _ => None,
    }
}

fn asset_maintenance_issue_update_requires_reason(
    issue: &AssetMaintenanceIssueRecord,
    request: &AssetMaintenanceIssueUpdateRequest,
) -> bool {
    let closes_issue = request
        .status
        .as_deref()
        .and_then(|value| normalize_asset_maintenance_issue_status(Some(value)))
        .is_some_and(|status| matches!(status.as_str(), "closed" | "cancelled"));
    let clears_hold = issue.hold == Some(true) && request.hold == Some(false);

    closes_issue || clears_hold
}

fn compute_asset_preventive_maintenance_schedule(
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
) -> AssetPreventiveMaintenanceComputation {
    let today = Utc::now().date_naive();
    compute_asset_preventive_maintenance_schedule_on(request, today)
}

fn compute_asset_preventive_maintenance_schedule_on(
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
    today: NaiveDate,
) -> AssetPreventiveMaintenanceComputation {
    let mut state_rank = 0;
    let mut reminders = Vec::new();
    let mut next_service_due = None;
    let mut next_service_mileage = None;
    let mut next_service_engine_hours = None;
    let mut next_service_reefer_hours = None;
    let route = "/tasks?source=asset_pm_schedule".to_string();

    if let (Some(last), Some(interval)) = (
        request
            .last_service_date
            .as_deref()
            .and_then(|value| normalize_asset_date_text(Some(value)))
            .and_then(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok()),
        request.interval_days,
    ) {
        let due = last + chrono::Duration::days(interval as i64);
        let lead_days = request.reminder_lead_days.unwrap_or(14);
        next_service_due = Some(due.to_string());
        let rank = if today > due {
            2
        } else if today + chrono::Duration::days(lead_days as i64) >= due {
            1
        } else {
            0
        };
        push_asset_pm_reminder(&mut reminders, "date", rank, Some(due.to_string()), &route);
        state_rank = state_rank.max(rank);
    }

    state_rank = state_rank.max(compute_asset_pm_meter_due_state(
        "mileage",
        request.last_service_mileage,
        request.current_mileage,
        request.interval_miles,
        request.reminder_lead_miles.unwrap_or(1_000),
        &mut next_service_mileage,
        &mut reminders,
        &route,
    ));
    state_rank = state_rank.max(compute_asset_pm_meter_due_state(
        "engine_hours",
        request.last_service_engine_hours,
        request.current_engine_hours,
        request.interval_engine_hours,
        request.reminder_lead_engine_hours.unwrap_or(50),
        &mut next_service_engine_hours,
        &mut reminders,
        &route,
    ));
    state_rank = state_rank.max(compute_asset_pm_meter_due_state(
        "reefer_hours",
        request.last_service_reefer_hours,
        request.current_reefer_hours,
        request.interval_reefer_hours,
        request.reminder_lead_reefer_hours.unwrap_or(50),
        &mut next_service_reefer_hours,
        &mut reminders,
        &route,
    ));

    AssetPreventiveMaintenanceComputation {
        due_state: match state_rank {
            2 => "overdue",
            1 => "due_soon",
            _ => "clear",
        }
        .to_string(),
        next_service_due,
        next_service_mileage,
        next_service_engine_hours,
        next_service_reefer_hours,
        reminders,
    }
}

fn compute_asset_pm_meter_due_state(
    trigger: &str,
    last_value: Option<i32>,
    current_value: Option<i32>,
    interval: Option<i32>,
    lead: i32,
    next_value: &mut Option<i32>,
    reminders: &mut Vec<AssetPreventiveMaintenanceReminder>,
    route: &str,
) -> i32 {
    let Some(interval) = interval else {
        return 0;
    };
    let Some(last_value) = last_value else {
        return 0;
    };
    let due_value = last_value + interval;
    *next_value = Some(due_value);
    let rank = match current_value {
        Some(current) if current >= due_value => 2,
        Some(current) if current + lead >= due_value => 1,
        _ => 0,
    };
    push_asset_pm_reminder(reminders, trigger, rank, None, route);
    rank
}

fn push_asset_pm_reminder(
    reminders: &mut Vec<AssetPreventiveMaintenanceReminder>,
    trigger: &str,
    rank: i32,
    due_at: Option<String>,
    route: &str,
) {
    if rank == 0 {
        return;
    }
    reminders.push(AssetPreventiveMaintenanceReminder {
        trigger: trigger.to_string(),
        state: if rank == 2 { "overdue" } else { "due_soon" }.to_string(),
        due_at,
        route: route.to_string(),
    });
}

fn normalize_asset_maintenance_document_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "repair_order" | "repair_orders" | "ro" => Some("repair_order".to_string()),
        "maintenance_invoice" | "invoice" | "invoices" => Some("maintenance_invoice".to_string()),
        "photo" | "photos" | "repair_photo" => Some("photo".to_string()),
        "inspection_form" | "inspection" | "inspection_forms" => {
            Some("inspection_form".to_string())
        }
        "vendor_document" | "vendor" | "vendor_docs" => Some("vendor_document".to_string()),
        _ => None,
    }
}

fn asset_document_permission_allowed(user: &AuthUser, write: bool) -> bool {
    has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "search.admin")
        || has_permission(user, "documents.admin")
        || has_permission(
            user,
            if write {
                "documents.link"
            } else {
                "documents.view"
            },
        )
}

fn asset_maintenance_document_request_ids(
    request: &AssetMaintenanceDocumentsUpdateRequest,
) -> Vec<Uuid> {
    request
        .documents
        .iter()
        .filter_map(|document| {
            document
                .document_id
                .as_deref()
                .and_then(|value| Uuid::parse_str(value.trim()).ok())
        })
        .collect()
}

fn asset_maintenance_document_blocked_state(
    document: &AssetMaintenanceDocumentCandidate,
) -> Option<String> {
    let scan = document
        .virus_scan_status
        .as_deref()
        .unwrap_or("pending")
        .trim()
        .to_ascii_lowercase();
    if matches!(scan.as_str(), "failed" | "infected") {
        return Some("scan_failed".to_string());
    }
    if scan != "clean" {
        return Some("scan_pending".to_string());
    }

    let status = document
        .status
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match status.as_str() {
        "rejected" | "void" | "voided" | "deleted" | "purged" => {
            Some("document_unusable".to_string())
        }
        "legal_hold" | "legalhold" | "hold" => Some("legal_hold".to_string()),
        "expired" | "retention_expired" | "retention_blocked" => Some("expired".to_string()),
        _ => None,
    }
}

fn asset_maintenance_document_visible_to_user(document_type: &str, user: &AuthUser) -> bool {
    document_type != "maintenance_invoice"
        || has_permission(user, SEARCH_ACCOUNTING)
        || has_permission(user, "search.admin")
        || has_permission(user, "documents.admin")
}

fn asset_compliance_update_has_fields(request: &AssetComplianceSummaryUpdateRequest) -> bool {
    request.compliance_status.is_some()
        || request.registration_status.is_some()
        || request.registration_expires_at.is_some()
        || request.registration_document_id.is_some()
        || request.annual_inspection_status.is_some()
        || request.annual_inspection_expires_at.is_some()
        || request.annual_inspection_document_id.is_some()
        || request.insurance_status.is_some()
        || request.insurance_expires_at.is_some()
        || request.insurance_document_id.is_some()
        || request.lease_agreement_status.is_some()
        || request.lease_agreement_expires_at.is_some()
        || request.lease_agreement_document_id.is_some()
        || request.ifta_status.is_some()
        || request.ifta_expires_at.is_some()
        || request.ifta_document_id.is_some()
        || request.permits_status.is_some()
        || request.permits_expires_at.is_some()
        || request.permits_document_id.is_some()
        || request.hazmat_cert_status.is_some()
        || request.hazmat_cert_expires_at.is_some()
        || request.hazmat_cert_document_id.is_some()
        || request.reefer_calibration_status.is_some()
        || request.reefer_calibration_expires_at.is_some()
        || request.reefer_calibration_document_id.is_some()
        || request.temperature_validation_status.is_some()
        || request.temperature_validation_expires_at.is_some()
        || request.temperature_validation_document_id.is_some()
        || request.tire_brake_inspection_status.is_some()
        || request.tire_brake_inspection_expires_at.is_some()
        || request.tire_brake_inspection_document_id.is_some()
        || request.dot_inspection_history.is_some()
        || request.compliance_hold.is_some()
        || request.compliance_hold_reason.is_some()
}

fn normalize_asset_compliance_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "clear" | "expiring" | "expired" | "hold" | "blocked" | "missing" => Some(token),
        _ => None,
    }
}

fn normalize_asset_compliance_item_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "active" | "clear" | "valid" => Some("active".to_string()),
        "expiring" | "due_soon" => Some("expiring".to_string()),
        "expired" => Some("expired".to_string()),
        "missing" => Some("missing".to_string()),
        "pending" | "pending_review" => Some("pending".to_string()),
        "waived" | "not_required" => Some("waived".to_string()),
        _ => None,
    }
}

fn asset_compliance_update_requires_hold_reason(
    request: &AssetComplianceSummaryUpdateRequest,
) -> bool {
    request.compliance_hold == Some(true)
        || request
            .compliance_status
            .as_deref()
            .and_then(|value| normalize_asset_compliance_status(Some(value)))
            .as_deref()
            == Some("hold")
}

fn asset_compliance_document_id_strings(
    request: &AssetComplianceSummaryUpdateRequest,
) -> Vec<&str> {
    [
        request.registration_document_id.as_deref(),
        request.annual_inspection_document_id.as_deref(),
        request.insurance_document_id.as_deref(),
        request.lease_agreement_document_id.as_deref(),
        request.ifta_document_id.as_deref(),
        request.permits_document_id.as_deref(),
        request.hazmat_cert_document_id.as_deref(),
        request.reefer_calibration_document_id.as_deref(),
        request.temperature_validation_document_id.as_deref(),
        request.tire_brake_inspection_document_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn asset_compliance_document_ids(request: &AssetComplianceSummaryUpdateRequest) -> Vec<Uuid> {
    asset_compliance_document_id_strings(request)
        .into_iter()
        .filter_map(|value| Uuid::parse_str(value.trim()).ok())
        .collect()
}

fn parse_optional_uuid(value: Option<&str>) -> Option<Uuid> {
    value.and_then(|value| Uuid::parse_str(value.trim()).ok())
}

fn merge_asset_text(update: Option<&str>, existing: Option<&String>) -> Option<String> {
    update
        .and_then(|value| normalize_asset_text(Some(value)))
        .or_else(|| existing.cloned())
}

fn merge_asset_date_text(update: Option<&str>, existing: Option<&String>) -> Option<String> {
    update
        .and_then(|value| normalize_asset_date_text(Some(value)))
        .or_else(|| existing.cloned())
}

fn merge_asset_uuid_text(update: Option<&str>, existing: Option<&String>) -> Option<Uuid> {
    update
        .and_then(|value| parse_optional_uuid(Some(value)))
        .or_else(|| {
            existing
                .as_deref()
                .and_then(|value| parse_optional_uuid(Some(value)))
        })
}

fn merge_asset_compliance_item_status(
    update: Option<&str>,
    existing: Option<&String>,
) -> Option<String> {
    update
        .and_then(|value| normalize_asset_compliance_item_status(Some(value)))
        .or_else(|| existing.cloned())
}

fn compute_asset_compliance_summary(
    request: &AssetComplianceSummaryUpdateRequest,
    before: Option<&AssetComplianceSummaryRecord>,
) -> AssetComplianceComputation {
    let statuses = asset_compliance_item_statuses(request, before);
    let expired_items = statuses
        .iter()
        .filter(|status| status.as_deref() == Some("expired"))
        .count() as i32;
    let expiring_items = statuses
        .iter()
        .filter(|status| status.as_deref() == Some("expiring"))
        .count() as i32;
    let requested_status = request
        .compliance_status
        .as_deref()
        .and_then(|value| normalize_asset_compliance_status(Some(value)));
    let status = requested_status.unwrap_or_else(|| {
        if request.compliance_hold == Some(true) {
            "hold".to_string()
        } else if request.compliance_hold.is_none()
            && !asset_compliance_update_has_item_status_fields(request)
        {
            before
                .and_then(|summary| summary.compliance_status.clone())
                .unwrap_or_else(|| {
                    asset_compliance_status_from_item_counts(expired_items, expiring_items)
                })
        } else if expired_items > 0 {
            "expired".to_string()
        } else if expiring_items > 0 {
            "expiring".to_string()
        } else {
            "clear".to_string()
        }
    });

    AssetComplianceComputation {
        compliance_due: expiring_items > 0
            || expired_items > 0
            || matches!(
                status.as_str(),
                "expiring" | "expired" | "hold" | "blocked" | "missing"
            ),
        compliance_expired: expired_items > 0 || status == "expired",
        status,
        expired_items,
        expiring_items,
    }
}

fn asset_compliance_item_statuses(
    request: &AssetComplianceSummaryUpdateRequest,
    before: Option<&AssetComplianceSummaryRecord>,
) -> Vec<Option<String>> {
    vec![
        merge_asset_compliance_item_status(
            request.registration_status.as_deref(),
            before.and_then(|summary| summary.registration_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.annual_inspection_status.as_deref(),
            before.and_then(|summary| summary.annual_inspection_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.insurance_status.as_deref(),
            before.and_then(|summary| summary.insurance_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.lease_agreement_status.as_deref(),
            before.and_then(|summary| summary.lease_agreement_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.ifta_status.as_deref(),
            before.and_then(|summary| summary.ifta_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.permits_status.as_deref(),
            before.and_then(|summary| summary.permits_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.hazmat_cert_status.as_deref(),
            before.and_then(|summary| summary.hazmat_cert_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.reefer_calibration_status.as_deref(),
            before.and_then(|summary| summary.reefer_calibration_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.temperature_validation_status.as_deref(),
            before.and_then(|summary| summary.temperature_validation_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.tire_brake_inspection_status.as_deref(),
            before.and_then(|summary| summary.tire_brake_inspection_status.as_ref()),
        ),
    ]
}

fn asset_compliance_status_from_item_counts(expired_items: i32, expiring_items: i32) -> String {
    if expired_items > 0 {
        "expired".to_string()
    } else if expiring_items > 0 {
        "expiring".to_string()
    } else {
        "clear".to_string()
    }
}

fn asset_compliance_update_has_item_status_fields(
    request: &AssetComplianceSummaryUpdateRequest,
) -> bool {
    request.registration_status.is_some()
        || request.annual_inspection_status.is_some()
        || request.insurance_status.is_some()
        || request.lease_agreement_status.is_some()
        || request.ifta_status.is_some()
        || request.permits_status.is_some()
        || request.hazmat_cert_status.is_some()
        || request.reefer_calibration_status.is_some()
        || request.temperature_validation_status.is_some()
        || request.tire_brake_inspection_status.is_some()
}

fn asset_compliance_hold_update(request: &AssetComplianceSummaryUpdateRequest) -> Option<bool> {
    if let Some(hold) = request.compliance_hold {
        return Some(hold);
    }

    request
        .compliance_status
        .as_deref()
        .and_then(|value| normalize_asset_compliance_status(Some(value)))
        .map(|status| status == "hold")
}

fn asset_compliance_alert_days_before(request: &AssetComplianceExpirationAlertSyncRequest) -> i64 {
    request.alert_days_before.unwrap_or(30).clamp(0, 365)
}

fn asset_compliance_expiration_alerts_for_summary(
    summary: &AssetComplianceSummaryRecord,
    today: NaiveDate,
    alert_days_before: i64,
) -> Vec<AssetComplianceExpirationAlert> {
    let mut alerts = asset_compliance_expiration_items(summary)
        .into_iter()
        .filter_map(|item| {
            asset_compliance_expiration_alert(summary, item, today, alert_days_before)
        })
        .collect::<Vec<_>>();
    alerts.sort_by(|left, right| {
        left.expires_at
            .cmp(&right.expires_at)
            .then_with(|| left.item.cmp(&right.item))
    });
    alerts
}

fn asset_compliance_expiration_items<'a>(
    summary: &'a AssetComplianceSummaryRecord,
) -> Vec<(
    &'static str,
    &'static str,
    Option<&'a String>,
    Option<&'a String>,
)> {
    vec![
        (
            "registration",
            "Registration",
            summary.registration_status.as_ref(),
            summary.registration_expires_at.as_ref(),
        ),
        (
            "annual_inspection",
            "Annual inspection",
            summary.annual_inspection_status.as_ref(),
            summary.annual_inspection_expires_at.as_ref(),
        ),
        (
            "insurance",
            "Insurance",
            summary.insurance_status.as_ref(),
            summary.insurance_expires_at.as_ref(),
        ),
        (
            "lease_agreement",
            "Lease agreement",
            summary.lease_agreement_status.as_ref(),
            summary.lease_agreement_expires_at.as_ref(),
        ),
        (
            "ifta",
            "IFTA",
            summary.ifta_status.as_ref(),
            summary.ifta_expires_at.as_ref(),
        ),
        (
            "permits",
            "Permits",
            summary.permits_status.as_ref(),
            summary.permits_expires_at.as_ref(),
        ),
        (
            "hazmat_cert",
            "Hazmat certification",
            summary.hazmat_cert_status.as_ref(),
            summary.hazmat_cert_expires_at.as_ref(),
        ),
        (
            "reefer_calibration",
            "Reefer calibration",
            summary.reefer_calibration_status.as_ref(),
            summary.reefer_calibration_expires_at.as_ref(),
        ),
        (
            "temperature_validation",
            "Temperature validation",
            summary.temperature_validation_status.as_ref(),
            summary.temperature_validation_expires_at.as_ref(),
        ),
        (
            "tire_brake_inspection",
            "Tire/brake inspection",
            summary.tire_brake_inspection_status.as_ref(),
            summary.tire_brake_inspection_expires_at.as_ref(),
        ),
    ]
}

fn asset_compliance_expiration_alert(
    summary: &AssetComplianceSummaryRecord,
    item: (&'static str, &'static str, Option<&String>, Option<&String>),
    today: NaiveDate,
    alert_days_before: i64,
) -> Option<AssetComplianceExpirationAlert> {
    let (key, label, status, expires_at) = item;
    let expires_at = expires_at?;
    let expiration_date = NaiveDate::parse_from_str(expires_at, "%Y-%m-%d").ok()?;
    let days_until_expiration = expiration_date.signed_duration_since(today).num_days();
    let normalized_status = status
        .and_then(|value| normalize_asset_compliance_item_status(Some(value)))
        .unwrap_or_else(|| {
            if days_until_expiration < 0 {
                "expired".to_string()
            } else if days_until_expiration <= alert_days_before {
                "expiring".to_string()
            } else {
                "active".to_string()
            }
        });
    let state = if normalized_status == "expired" || days_until_expiration < 0 {
        "expired"
    } else if matches!(normalized_status.as_str(), "missing" | "pending")
        || days_until_expiration <= alert_days_before
    {
        "expiring"
    } else {
        return None;
    };
    let priority = if state == "expired" { "high" } else { "normal" };
    let due_at = asset_compliance_alert_due_at(expiration_date, state);
    let source_record_ref = format!("asset_compliance:{}:{key}", summary.unit_number);
    let title = format!(
        "{} compliance {} {} on {}",
        summary.unit_number,
        label,
        if state == "expired" {
            "expired"
        } else {
            "expires"
        },
        expiration_date
    )
    .chars()
    .take(200)
    .collect::<String>();

    Some(AssetComplianceExpirationAlert {
        asset_id: summary.asset_id.clone(),
        unit_number: summary.unit_number.clone(),
        item: key.to_string(),
        state: state.to_string(),
        expires_at: expiration_date.to_string(),
        days_until_expiration,
        title,
        priority: priority.to_string(),
        queue: "compliance".to_string(),
        source_record_ref,
        due_at: Some(due_at.to_rfc3339()),
        task_id: None,
        duplicate_suppressed: false,
    })
}

fn asset_compliance_alert_due_at(expiration_date: NaiveDate, state: &str) -> DateTime<Utc> {
    let due_date = if state == "expired" {
        Utc::now().date_naive()
    } else {
        expiration_date
            .checked_sub_signed(Duration::days(7))
            .unwrap_or(expiration_date)
    };
    DateTime::from_naive_utc_and_offset(due_date.and_hms_opt(14, 0, 0).unwrap(), Utc)
}

fn asset_document_record_from_row(
    row: AssetDocumentRow,
    user: &AuthUser,
) -> Result<AssetDocumentRecord, &'static str> {
    let classification = asset_document_classification(&row.document_type)?;
    let restricted = classification.sensitive && !asset_can_view_sensitive_documents(user);
    let id = (!restricted).then_some(row.id);
    let file_name = (!restricted).then_some(row.file_name);
    let document_url = id.map(|id| format!("/documents/{id}"));

    Ok(AssetDocumentRecord {
        id,
        asset_id: row.asset_id,
        file_name,
        document_type: classification.document_type.to_string(),
        document_label: classification.label.to_string(),
        status: row.status,
        virus_scan_status: row.virus_scan_status,
        uploaded_at: row.created_at,
        updated_at: row.updated_at,
        document_url,
        link_source: row.link_source,
        sensitive: classification.sensitive,
        restricted,
    })
}

fn asset_can_view_sensitive_documents(user: &AuthUser) -> bool {
    has_permission(user, "assets.documents.sensitive")
        || has_permission(user, "assets.sensitive")
        || has_permission(user, "assets.admin")
        || has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "search.admin")
}

fn asset_document_classification(value: &str) -> Result<AssetDocumentClassification, &'static str> {
    let token = value.trim().replace([' ', '-'], "_").to_ascii_lowercase();
    match token.as_str() {
        "registration" | "asset_registration" => Ok(AssetDocumentClassification {
            document_type: "registration",
            label: "Registration",
            sensitive: false,
        }),
        "insurance" | "insurance_certificate" | "certificate_of_insurance" => {
            Ok(AssetDocumentClassification {
                document_type: "insurance",
                label: "Insurance",
                sensitive: true,
            })
        }
        "inspection" | "annual_inspection" | "inspection_form" => Ok(AssetDocumentClassification {
            document_type: "inspection",
            label: "Inspection",
            sensitive: false,
        }),
        "lease" | "lease_agreement" => Ok(AssetDocumentClassification {
            document_type: "lease",
            label: "Lease",
            sensitive: true,
        }),
        "maintenance_invoice" | "invoice" => Ok(AssetDocumentClassification {
            document_type: "maintenance_invoice",
            label: "Maintenance invoice",
            sensitive: true,
        }),
        "repair_order" | "work_order" => Ok(AssetDocumentClassification {
            document_type: "repair_order",
            label: "Repair order",
            sensitive: false,
        }),
        "photo" | "photos" | "image" => Ok(AssetDocumentClassification {
            document_type: "photo",
            label: "Photo",
            sensitive: false,
        }),
        "reefer_cert" | "reefer_certificate" | "reefer_calibration" => {
            Ok(AssetDocumentClassification {
                document_type: "reefer_cert",
                label: "Reefer cert",
                sensitive: false,
            })
        }
        "permit" | "permits" => Ok(AssetDocumentClassification {
            document_type: "permit",
            label: "Permit",
            sensitive: false,
        }),
        "accident_document" | "accident" | "incident_document" => Ok(AssetDocumentClassification {
            document_type: "accident_document",
            label: "Accident document",
            sensitive: true,
        }),
        "claim_document" | "claim" => Ok(AssetDocumentClassification {
            document_type: "claim_document",
            label: "Claim document",
            sensitive: true,
        }),
        _ => Err("unsupported_asset_document_type"),
    }
}

fn asset_compliance_changed_fields(request: &AssetComplianceSummaryUpdateRequest) -> Vec<String> {
    let mut fields = Vec::new();
    macro_rules! push_field {
        ($field:ident) => {
            if request.$field.is_some() {
                fields.push(stringify!($field).to_string());
            }
        };
    }
    push_field!(compliance_status);
    push_field!(registration_status);
    push_field!(registration_expires_at);
    push_field!(registration_document_id);
    push_field!(annual_inspection_status);
    push_field!(annual_inspection_expires_at);
    push_field!(annual_inspection_document_id);
    push_field!(insurance_status);
    push_field!(insurance_expires_at);
    push_field!(insurance_document_id);
    push_field!(lease_agreement_status);
    push_field!(lease_agreement_expires_at);
    push_field!(lease_agreement_document_id);
    push_field!(ifta_status);
    push_field!(ifta_expires_at);
    push_field!(ifta_document_id);
    push_field!(permits_status);
    push_field!(permits_expires_at);
    push_field!(permits_document_id);
    push_field!(hazmat_cert_status);
    push_field!(hazmat_cert_expires_at);
    push_field!(hazmat_cert_document_id);
    push_field!(reefer_calibration_status);
    push_field!(reefer_calibration_expires_at);
    push_field!(reefer_calibration_document_id);
    push_field!(temperature_validation_status);
    push_field!(temperature_validation_expires_at);
    push_field!(temperature_validation_document_id);
    push_field!(tire_brake_inspection_status);
    push_field!(tire_brake_inspection_expires_at);
    push_field!(tire_brake_inspection_document_id);
    push_field!(dot_inspection_history);
    push_field!(compliance_hold);
    push_field!(compliance_hold_reason);
    fields
}

fn asset_update_has_availability_fields(request: &AssetUpdateRequest) -> bool {
    request.available_now.is_some()
        || request.available_after.is_some()
        || request.next_planned_load.is_some()
        || request.out_of_service_reason.is_some()
        || request.maintenance_hold.is_some()
        || request.compliance_hold.is_some()
        || request.dispatch_hold.is_some()
        || request.location_confidence.is_some()
        || request.last_known_location.is_some()
}

fn normalize_asset_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(160).collect())
}

fn normalize_asset_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "available" | "assigned" | "in_service" | "out_of_service" | "maintenance" | "retired"
        | "compliance_hold" => Some(token),
        _ => None,
    }
}

fn normalize_asset_ownership_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "owned" | "company_owned" => Some("owned".to_string()),
        "leased" => Some("leased".to_string()),
        "carrier_owned" | "owner_operator" => Some("carrier_owned".to_string()),
        "customer_owned" => Some("customer_owned".to_string()),
        "rented" | "rental" => Some("rented".to_string()),
        "unknown" | "third_party" => Some("unknown".to_string()),
        _ => None,
    }
}

fn normalize_asset_date_text(value: Option<&str>) -> Option<String> {
    let value = normalize_asset_text(value)?;
    is_valid_asset_date(&value).then_some(value)
}

fn normalize_asset_timestamp_text(value: Option<&str>) -> Option<String> {
    let value = normalize_asset_text(value)?;
    (is_valid_asset_date(&value) || is_valid_asset_timestamp(&value)).then_some(value)
}

fn is_valid_asset_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn is_valid_asset_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 16
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .take(10)
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        && matches!(bytes[10], b'T' | b' ')
        && bytes[11].is_ascii_digit()
        && bytes[12].is_ascii_digit()
        && bytes[13] == b':'
        && bytes[14].is_ascii_digit()
        && bytes[15].is_ascii_digit()
}

fn normalize_asset_location_confidence(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "gps" | "telematics" | "eld" | "manual" | "estimated" | "unknown" => Some(token),
        _ => None,
    }
}

fn validate_asset_ownership_dates(
    lease_start: Option<&str>,
    lease_end: Option<&str>,
) -> Result<(), &'static str> {
    let lease_start = normalize_asset_text(lease_start);
    let lease_end = normalize_asset_text(lease_end);

    for value in [&lease_start, &lease_end].into_iter().flatten() {
        if !is_valid_asset_date(value) {
            return Err("asset_lease_date_invalid");
        }
    }

    if let (Some(start), Some(end)) = (&lease_start, &lease_end) {
        if start > end {
            return Err("asset_lease_end_before_start");
        }
    }

    Ok(())
}

fn can_view_asset_ownership_financials(user: &AuthUser) -> bool {
    user.permissions.iter().any(|permission| {
        matches!(
            permission.trim().to_ascii_lowercase().as_str(),
            "assets.cost" | "assets.sensitive" | "assets.admin" | "search.admin"
        )
    })
}

fn redact_asset_ownership_financials(asset: &mut AssetRecord, user: &AuthUser) {
    if !can_view_asset_ownership_financials(user) {
        asset.ownership_cost = None;
    }
}

fn asset_status_requires_reason(status: &str) -> bool {
    matches!(
        status,
        "out_of_service" | "maintenance" | "compliance_hold" | "retired"
    )
}

fn asset_status_blocks_dispatch(status: &str) -> bool {
    asset_status_requires_reason(status)
}

fn asset_equipment_classification(value: &str) -> Option<AssetEquipmentClassification> {
    let token = value.trim().replace([' ', '-'], "_").to_ascii_lowercase();

    match token.as_str() {
        "tractor" => Some(AssetEquipmentClassification {
            token: "tractor",
            label: "Tractor",
            asset_type: "tractor",
            equipment_type: "tractor",
            new_load_equipment: "power_unit",
            load_assignment_role: "tractor",
            operational_capabilities: &["power_unit", "road_tractor"],
        }),
        "trailer" => Some(AssetEquipmentClassification {
            token: "trailer",
            label: "Trailer",
            asset_type: "trailer",
            equipment_type: "dry_van",
            new_load_equipment: "dry_van",
            load_assignment_role: "trailer",
            operational_capabilities: &["trailer", "dry_freight"],
        }),
        "box_truck" => Some(AssetEquipmentClassification {
            token: "box_truck",
            label: "Box truck",
            asset_type: "truck",
            equipment_type: "box_truck",
            new_load_equipment: "box_truck",
            load_assignment_role: "truck",
            operational_capabilities: &["power_unit", "cargo_box"],
        }),
        "reefer" => Some(AssetEquipmentClassification {
            token: "reefer",
            label: "Reefer",
            asset_type: "trailer",
            equipment_type: "reefer",
            new_load_equipment: "reefer",
            load_assignment_role: "trailer",
            operational_capabilities: &["trailer", "temperature_controlled"],
        }),
        "chassis" => Some(AssetEquipmentClassification {
            token: "chassis",
            label: "Chassis",
            asset_type: "trailer",
            equipment_type: "chassis",
            new_load_equipment: "chassis",
            load_assignment_role: "trailer",
            operational_capabilities: &["intermodal", "container_mount"],
        }),
        "container" => Some(AssetEquipmentClassification {
            token: "container",
            label: "Container",
            asset_type: "container",
            equipment_type: "container",
            new_load_equipment: "container",
            load_assignment_role: "container",
            operational_capabilities: &["intermodal", "cargo_container"],
        }),
        "dolly" => Some(AssetEquipmentClassification {
            token: "dolly",
            label: "Dolly",
            asset_type: "trailer",
            equipment_type: "dolly",
            new_load_equipment: "dolly",
            load_assignment_role: "converter_dolly",
            operational_capabilities: &["trailer_converter"],
        }),
        "straight_truck" => Some(AssetEquipmentClassification {
            token: "straight_truck",
            label: "Straight truck",
            asset_type: "truck",
            equipment_type: "straight_truck",
            new_load_equipment: "straight_truck",
            load_assignment_role: "truck",
            operational_capabilities: &["power_unit", "cargo_box"],
        }),
        "sprinter" => Some(AssetEquipmentClassification {
            token: "sprinter",
            label: "Sprinter",
            asset_type: "van",
            equipment_type: "sprinter",
            new_load_equipment: "sprinter",
            load_assignment_role: "van",
            operational_capabilities: &["expedite", "small_parcel"],
        }),
        "flatbed" => Some(AssetEquipmentClassification {
            token: "flatbed",
            label: "Flatbed",
            asset_type: "trailer",
            equipment_type: "flatbed",
            new_load_equipment: "flatbed",
            load_assignment_role: "trailer",
            operational_capabilities: &["open_deck", "oversized_ready"],
        }),
        "tanker" => Some(AssetEquipmentClassification {
            token: "tanker",
            label: "Tanker",
            asset_type: "trailer",
            equipment_type: "tanker",
            new_load_equipment: "tanker",
            load_assignment_role: "trailer",
            operational_capabilities: &["bulk_liquid", "sealed_tank"],
        }),
        "other" => Some(AssetEquipmentClassification {
            token: "other",
            label: "Other",
            asset_type: "other",
            equipment_type: "other",
            new_load_equipment: "other",
            load_assignment_role: "asset",
            operational_capabilities: &["manual_review"],
        }),
        _ => None,
    }
}

fn asset_operational_capabilities_text(classification: &AssetEquipmentClassification) -> String {
    classification.operational_capabilities.join(" ")
}

impl AssetCapabilityFlags {
    fn from_create_request(request: &AssetCreateRequest) -> Self {
        Self {
            reefer: request.reefer_capable.unwrap_or(false),
            hazmat: request.hazmat_capable.unwrap_or(false),
            liftgate: request.liftgate.unwrap_or(false),
            pallet_jack: request.pallet_jack.unwrap_or(false),
            straps: request.straps.unwrap_or(false),
            e_track: request.e_track.unwrap_or(false),
            team_capable: request.team_capable.unwrap_or(false),
            temperature_controlled: request.temperature_controlled.unwrap_or(false),
            high_value_capable: request.high_value_capable.unwrap_or(false),
            oversized_capable: request.oversized_capable.unwrap_or(false),
        }
    }

    fn from_update_request(request: &AssetUpdateRequest) -> Self {
        Self {
            reefer: request.reefer_capable.unwrap_or(false),
            hazmat: request.hazmat_capable.unwrap_or(false),
            liftgate: request.liftgate.unwrap_or(false),
            pallet_jack: request.pallet_jack.unwrap_or(false),
            straps: request.straps.unwrap_or(false),
            e_track: request.e_track.unwrap_or(false),
            team_capable: request.team_capable.unwrap_or(false),
            temperature_controlled: request.temperature_controlled.unwrap_or(false),
            high_value_capable: request.high_value_capable.unwrap_or(false),
            oversized_capable: request.oversized_capable.unwrap_or(false),
        }
    }
}

impl AssetAssignmentCapabilityRequirements {
    fn from_assignment_request(request: &AssetAssignmentCreateRequest) -> Self {
        Self {
            reefer_required: request.reefer_required.unwrap_or(false),
            hazmat_required: request.hazmat_required.unwrap_or(false),
            liftgate_required: request.liftgate_required.unwrap_or(false),
            pallet_jack_required: request.pallet_jack_required.unwrap_or(false),
            straps_required: request.straps_required.unwrap_or(false),
            e_track_required: request.e_track_required.unwrap_or(false),
            team_required: request.team_required.unwrap_or(false),
            temperature_controlled_required: request
                .temperature_controlled_required
                .unwrap_or(false),
            high_value_required: request.high_value_required.unwrap_or(false),
            oversized_required: request.oversized_required.unwrap_or(false),
        }
    }
}

fn asset_capability_badges(flags: &AssetCapabilityFlags) -> String {
    let mut labels = Vec::new();
    if flags.reefer {
        labels.push("Reefer");
    }
    if flags.hazmat {
        labels.push("Hazmat");
    }
    if flags.liftgate {
        labels.push("Liftgate");
    }
    if flags.pallet_jack {
        labels.push("Pallet jack");
    }
    if flags.straps {
        labels.push("Straps");
    }
    if flags.e_track {
        labels.push("E-track");
    }
    if flags.team_capable {
        labels.push("Team");
    }
    if flags.temperature_controlled {
        labels.push("Temp controlled");
    }
    if flags.high_value_capable {
        labels.push("High value");
    }
    if flags.oversized_capable {
        labels.push("Oversized");
    }
    labels.join(", ")
}

fn asset_update_has_capability_flags(request: &AssetUpdateRequest) -> bool {
    request.reefer_capable.is_some()
        || request.hazmat_capable.is_some()
        || request.liftgate.is_some()
        || request.pallet_jack.is_some()
        || request.straps.is_some()
        || request.e_track.is_some()
        || request.team_capable.is_some()
        || request.temperature_controlled.is_some()
        || request.high_value_capable.is_some()
        || request.oversized_capable.is_some()
}

fn validate_asset_assignment_capabilities(
    asset: &AssetRecord,
    requirements: &AssetAssignmentCapabilityRequirements,
) -> Result<(), &'static str> {
    if requirements.reefer_required && asset.reefer_capable != Some(true) {
        return Err("asset_missing_reefer_capability");
    }
    if requirements.hazmat_required && asset.hazmat_capable != Some(true) {
        return Err("asset_missing_hazmat_capability");
    }
    if requirements.liftgate_required && asset.liftgate != Some(true) {
        return Err("asset_missing_liftgate_capability");
    }
    if requirements.pallet_jack_required && asset.pallet_jack != Some(true) {
        return Err("asset_missing_pallet_jack_capability");
    }
    if requirements.straps_required && asset.straps != Some(true) {
        return Err("asset_missing_straps_capability");
    }
    if requirements.e_track_required && asset.e_track != Some(true) {
        return Err("asset_missing_e_track_capability");
    }
    if requirements.team_required && asset.team_capable != Some(true) {
        return Err("asset_missing_team_capability");
    }
    if requirements.temperature_controlled_required && asset.temperature_controlled != Some(true) {
        return Err("asset_missing_temperature_controlled_capability");
    }
    if requirements.high_value_required && asset.high_value_capable != Some(true) {
        return Err("asset_missing_high_value_capability");
    }
    if requirements.oversized_required && asset.oversized_capable != Some(true) {
        return Err("asset_missing_oversized_capability");
    }
    Ok(())
}

impl AssetDimensionProfile {
    fn from_create_request(request: &AssetCreateRequest) -> Self {
        Self {
            length_inches: request.length_inches,
            width_inches: request.width_inches,
            height_inches: request.height_inches,
            door_width_inches: request.door_width_inches,
            door_height_inches: request.door_height_inches,
            weight_capacity_lbs: request.weight_capacity_lbs,
            pallet_capacity: request.pallet_capacity,
            volume_capacity_cuft: request.volume_capacity_cuft,
            temperature_min_f: request.temperature_min_f,
            temperature_max_f: request.temperature_max_f,
        }
    }

    fn from_update_request(request: &AssetUpdateRequest) -> Self {
        Self {
            length_inches: request.length_inches,
            width_inches: request.width_inches,
            height_inches: request.height_inches,
            door_width_inches: request.door_width_inches,
            door_height_inches: request.door_height_inches,
            weight_capacity_lbs: request.weight_capacity_lbs,
            pallet_capacity: request.pallet_capacity,
            volume_capacity_cuft: request.volume_capacity_cuft,
            temperature_min_f: request.temperature_min_f,
            temperature_max_f: request.temperature_max_f,
        }
    }
}

fn asset_update_has_dimension_fields(request: &AssetUpdateRequest) -> bool {
    request.length_inches.is_some()
        || request.width_inches.is_some()
        || request.height_inches.is_some()
        || request.door_width_inches.is_some()
        || request.door_height_inches.is_some()
        || request.weight_capacity_lbs.is_some()
        || request.pallet_capacity.is_some()
        || request.volume_capacity_cuft.is_some()
        || request.temperature_min_f.is_some()
        || request.temperature_max_f.is_some()
}

fn validate_asset_dimensions(profile: &AssetDimensionProfile) -> Result<(), &'static str> {
    for value in [
        profile.length_inches,
        profile.width_inches,
        profile.height_inches,
        profile.door_width_inches,
        profile.door_height_inches,
        profile.weight_capacity_lbs,
        profile.pallet_capacity,
        profile.volume_capacity_cuft,
    ]
    .into_iter()
    .flatten()
    {
        if value <= 0 {
            return Err("asset_dimension_value_invalid");
        }
    }

    if profile.length_inches.is_some_and(|value| value > 1_200)
        || profile.width_inches.is_some_and(|value| value > 144)
        || profile.height_inches.is_some_and(|value| value > 240)
        || profile
            .weight_capacity_lbs
            .is_some_and(|value| value > 200_000)
        || profile.pallet_capacity.is_some_and(|value| value > 100)
        || profile
            .volume_capacity_cuft
            .is_some_and(|value| value > 20_000)
    {
        return Err("asset_dimension_value_invalid");
    }

    if let (Some(door_width), Some(width)) = (profile.door_width_inches, profile.width_inches) {
        if door_width > width {
            return Err("asset_door_width_exceeds_width");
        }
    }

    if let (Some(door_height), Some(height)) = (profile.door_height_inches, profile.height_inches) {
        if door_height > height {
            return Err("asset_door_height_exceeds_height");
        }
    }

    if let (Some(min), Some(max)) = (profile.temperature_min_f, profile.temperature_max_f) {
        if min > max {
            return Err("asset_temperature_range_invalid");
        }
    }

    Ok(())
}

fn asset_dimension_summary(profile: &AssetDimensionProfile) -> String {
    let mut parts = Vec::new();

    if profile.length_inches.is_some()
        || profile.width_inches.is_some()
        || profile.height_inches.is_some()
    {
        let mut dimension_parts = Vec::new();
        if let Some(length) = profile.length_inches {
            if length % 12 == 0 {
                dimension_parts.push(format!("{} ft", length / 12));
            } else {
                dimension_parts.push(format!("{length} in"));
            }
        }
        if let Some(width) = profile.width_inches {
            dimension_parts.push(format!("{width} in"));
        }
        if let Some(height) = profile.height_inches {
            dimension_parts.push(format!("{height} in"));
        }
        parts.push(dimension_parts.join(" x "));
    }

    if profile.door_width_inches.is_some() || profile.door_height_inches.is_some() {
        let mut door_parts = Vec::new();
        if let Some(width) = profile.door_width_inches {
            door_parts.push(format!("{width} in"));
        }
        if let Some(height) = profile.door_height_inches {
            door_parts.push(format!("{height} in"));
        }
        parts.push(format!("door {}", door_parts.join(" x ")));
    }

    if let Some(weight) = profile.weight_capacity_lbs {
        parts.push(format!("{weight} lb"));
    }
    if let Some(pallets) = profile.pallet_capacity {
        parts.push(format!("{pallets} pallets"));
    }
    if let Some(volume) = profile.volume_capacity_cuft {
        parts.push(format!("{volume} cu ft"));
    }
    if profile.temperature_min_f.is_some() || profile.temperature_max_f.is_some() {
        parts.push(format!(
            "{} to {} F",
            profile
                .temperature_min_f
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
            profile
                .temperature_max_f
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string())
        ));
    }

    parts.join("; ")
}

fn validate_asset_load_compatibility(
    asset: &AssetRecord,
    requirements: &AssetLoadCompatibilityRequirements,
) -> Result<(), &'static str> {
    if exceeds_capacity(requirements.length_inches, asset.length_inches) {
        return Err("asset_length_insufficient");
    }
    if exceeds_capacity(requirements.width_inches, asset.width_inches) {
        return Err("asset_width_insufficient");
    }
    if exceeds_capacity(requirements.height_inches, asset.height_inches) {
        return Err("asset_height_insufficient");
    }
    if exceeds_capacity(requirements.door_width_inches, asset.door_width_inches) {
        return Err("asset_door_width_insufficient");
    }
    if exceeds_capacity(requirements.door_height_inches, asset.door_height_inches) {
        return Err("asset_door_height_insufficient");
    }
    if exceeds_capacity(requirements.weight_lbs, asset.weight_capacity_lbs) {
        return Err("asset_weight_capacity_exceeded");
    }
    if exceeds_capacity(requirements.pallet_count, asset.pallet_capacity) {
        return Err("asset_pallet_capacity_exceeded");
    }
    if exceeds_capacity(requirements.volume_cuft, asset.volume_capacity_cuft) {
        return Err("asset_volume_capacity_exceeded");
    }
    if let (Some(required_min), Some(asset_min)) =
        (requirements.temperature_min_f, asset.temperature_min_f)
    {
        if required_min < asset_min {
            return Err("asset_temperature_range_insufficient");
        }
    }
    if let (Some(required_max), Some(asset_max)) =
        (requirements.temperature_max_f, asset.temperature_max_f)
    {
        if required_max > asset_max {
            return Err("asset_temperature_range_insufficient");
        }
    }

    Ok(())
}

fn exceeds_capacity(required: Option<i32>, available: Option<i32>) -> bool {
    matches!((required, available), (Some(required), Some(available)) if required > available)
}

const ASSET_DUPLICATE_UNIT_SQL: &str = r#"
select exists (
    select 1
    from assets
    where company_name = $1
      and lower(trim(unit_number)) = lower(trim($2))
)
"#;

async fn asset_duplicate_unit_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    unit_number: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(ASSET_DUPLICATE_UNIT_SQL)
        .bind(company_name)
        .bind(unit_number)
        .fetch_one(db)
        .await
}

async fn fetch_asset_record(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        select id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        from assets
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_maintenance_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetMaintenanceSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceSummaryRecord>(
        r#"
        select a.id::text as asset_id,
            a.unit_number,
            coalesce(
                ms.maintenance_status,
                case
                    when coalesce(a.maintenance_hold, false) then 'hold'
                    when a.status = 'maintenance' then 'maintenance'
                    when a.maintenance_due = 'overdue' then 'overdue'
                    when a.maintenance_due = 'due' then 'due'
                    else 'clear'
                end
            ) as maintenance_status,
            ms.pm_schedule,
            ms.next_service_due::text as next_service_due,
            ms.last_service_date::text as last_service_date,
            ms.mileage,
            ms.engine_hours,
            coalesce(ms.open_issues, 0) as open_issues,
            ms.repair_orders,
            ms.shop_vendor,
            ms.estimated_return_to_service::text as estimated_return_to_service,
            ms.notes,
            ms.documents,
            coalesce(ms.maintenance_due, a.maintenance_due in ('due', 'overdue'), false) as maintenance_due,
            coalesce(ms.maintenance_overdue, a.maintenance_due = 'overdue', false) as maintenance_overdue,
            case
                when coalesce(a.maintenance_hold, false) then 'maintenance_hold'
                when coalesce(a.available_now, false) then 'available'
                when a.current_load is not null then 'assigned'
                when coalesce(a.dispatch_hold, false) then 'dispatch_hold'
                when coalesce(a.compliance_hold, false) then 'compliance_hold'
                else 'unavailable'
            end as availability_status,
            a.available_now,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.current_load,
            coalesce(ms.updated_at, a.updated_at)::text as updated_at
        from assets a
        left join asset_maintenance_summaries ms
            on ms.company_name = a.company_name and ms.asset_id = a.id
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_compliance_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetComplianceSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetComplianceSummaryRecord>(
        r#"
        select a.id::text as asset_id,
            a.unit_number,
            coalesce(
                cs.compliance_status,
                case
                    when coalesce(a.compliance_hold, false) then 'hold'
                    when a.compliance_flags ilike '%expired%' then 'expired'
                    when a.compliance_flags ilike '%due%' then 'expiring'
                    else 'clear'
                end
            ) as compliance_status,
            cs.registration_status,
            cs.registration_expires_at::text as registration_expires_at,
            cs.registration_document_id::text as registration_document_id,
            cs.annual_inspection_status,
            cs.annual_inspection_expires_at::text as annual_inspection_expires_at,
            cs.annual_inspection_document_id::text as annual_inspection_document_id,
            cs.insurance_status,
            cs.insurance_expires_at::text as insurance_expires_at,
            cs.insurance_document_id::text as insurance_document_id,
            cs.lease_agreement_status,
            cs.lease_agreement_expires_at::text as lease_agreement_expires_at,
            cs.lease_agreement_document_id::text as lease_agreement_document_id,
            cs.ifta_status,
            cs.ifta_expires_at::text as ifta_expires_at,
            cs.ifta_document_id::text as ifta_document_id,
            cs.permits_status,
            cs.permits_expires_at::text as permits_expires_at,
            cs.permits_document_id::text as permits_document_id,
            cs.hazmat_cert_status,
            cs.hazmat_cert_expires_at::text as hazmat_cert_expires_at,
            cs.hazmat_cert_document_id::text as hazmat_cert_document_id,
            cs.reefer_calibration_status,
            cs.reefer_calibration_expires_at::text as reefer_calibration_expires_at,
            cs.reefer_calibration_document_id::text as reefer_calibration_document_id,
            cs.temperature_validation_status,
            cs.temperature_validation_expires_at::text as temperature_validation_expires_at,
            cs.temperature_validation_document_id::text as temperature_validation_document_id,
            cs.tire_brake_inspection_status,
            cs.tire_brake_inspection_expires_at::text as tire_brake_inspection_expires_at,
            cs.tire_brake_inspection_document_id::text as tire_brake_inspection_document_id,
            coalesce(cs.dot_inspection_history, a.last_inspection) as dot_inspection_history,
            coalesce(cs.compliance_hold_reason, a.status_reason) as compliance_hold_reason,
            coalesce(cs.expired_items, 0) as expired_items,
            coalesce(cs.expiring_items, 0) as expiring_items,
            coalesce(cs.compliance_due, a.compliance_flags ilike '%due%', false) as compliance_due,
            coalesce(cs.compliance_expired, a.compliance_flags ilike '%expired%', false) as compliance_expired,
            case
                when coalesce(a.compliance_hold, false) then 'compliance_hold'
                when coalesce(a.maintenance_hold, false) then 'maintenance_hold'
                when coalesce(a.available_now, false) then 'available'
                when a.current_load is not null then 'assigned'
                when coalesce(a.dispatch_hold, false) then 'dispatch_hold'
                else 'unavailable'
            end as availability_status,
            a.available_now,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.current_load,
            coalesce(cs.updated_at, a.updated_at)::text as updated_at
        from assets a
        left join asset_compliance_summaries cs
            on cs.company_name = a.company_name and cs.asset_id = a.id
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_compliance_alert_summaries(
    db: &sqlx::PgPool,
    company_name: &str,
) -> Result<Vec<AssetComplianceSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetComplianceSummaryRecord>(
        r#"
        select a.id::text as asset_id,
            a.unit_number,
            coalesce(
                cs.compliance_status,
                case
                    when coalesce(a.compliance_hold, false) then 'hold'
                    when a.compliance_flags ilike '%expired%' then 'expired'
                    when a.compliance_flags ilike '%due%' then 'expiring'
                    else 'clear'
                end
            ) as compliance_status,
            cs.registration_status,
            cs.registration_expires_at::text as registration_expires_at,
            cs.registration_document_id::text as registration_document_id,
            cs.annual_inspection_status,
            cs.annual_inspection_expires_at::text as annual_inspection_expires_at,
            cs.annual_inspection_document_id::text as annual_inspection_document_id,
            cs.insurance_status,
            cs.insurance_expires_at::text as insurance_expires_at,
            cs.insurance_document_id::text as insurance_document_id,
            cs.lease_agreement_status,
            cs.lease_agreement_expires_at::text as lease_agreement_expires_at,
            cs.lease_agreement_document_id::text as lease_agreement_document_id,
            cs.ifta_status,
            cs.ifta_expires_at::text as ifta_expires_at,
            cs.ifta_document_id::text as ifta_document_id,
            cs.permits_status,
            cs.permits_expires_at::text as permits_expires_at,
            cs.permits_document_id::text as permits_document_id,
            cs.hazmat_cert_status,
            cs.hazmat_cert_expires_at::text as hazmat_cert_expires_at,
            cs.hazmat_cert_document_id::text as hazmat_cert_document_id,
            cs.reefer_calibration_status,
            cs.reefer_calibration_expires_at::text as reefer_calibration_expires_at,
            cs.reefer_calibration_document_id::text as reefer_calibration_document_id,
            cs.temperature_validation_status,
            cs.temperature_validation_expires_at::text as temperature_validation_expires_at,
            cs.temperature_validation_document_id::text as temperature_validation_document_id,
            cs.tire_brake_inspection_status,
            cs.tire_brake_inspection_expires_at::text as tire_brake_inspection_expires_at,
            cs.tire_brake_inspection_document_id::text as tire_brake_inspection_document_id,
            coalesce(cs.dot_inspection_history, a.last_inspection) as dot_inspection_history,
            coalesce(cs.compliance_hold_reason, a.status_reason) as compliance_hold_reason,
            coalesce(cs.expired_items, 0) as expired_items,
            coalesce(cs.expiring_items, 0) as expiring_items,
            coalesce(cs.compliance_due, a.compliance_flags ilike '%due%', false) as compliance_due,
            coalesce(cs.compliance_expired, a.compliance_flags ilike '%expired%', false) as compliance_expired,
            case
                when coalesce(a.compliance_hold, false) then 'compliance_hold'
                when coalesce(a.maintenance_hold, false) then 'maintenance_hold'
                when coalesce(a.available_now, false) then 'available'
                when a.current_load is not null then 'assigned'
                when coalesce(a.dispatch_hold, false) then 'dispatch_hold'
                else 'unavailable'
            end as availability_status,
            a.available_now,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.current_load,
            coalesce(cs.updated_at, a.updated_at)::text as updated_at
        from assets a
        left join asset_compliance_summaries cs
            on cs.company_name = a.company_name and cs.asset_id = a.id
        where a.company_name = $1
          and (
            coalesce(cs.compliance_due, false)
            or coalesce(cs.compliance_expired, false)
            or cs.registration_expires_at is not null
            or cs.annual_inspection_expires_at is not null
            or cs.insurance_expires_at is not null
            or cs.lease_agreement_expires_at is not null
            or cs.ifta_expires_at is not null
            or cs.permits_expires_at is not null
            or cs.hazmat_cert_expires_at is not null
            or cs.reefer_calibration_expires_at is not null
            or cs.temperature_validation_expires_at is not null
            or cs.tire_brake_inspection_expires_at is not null
          )
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn upsert_asset_compliance_summary(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetComplianceSummaryUpdateRequest,
    before: Option<&AssetComplianceSummaryRecord>,
    computation: &AssetComplianceComputation,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_compliance_summaries (
            id, company_name, asset_id, compliance_status,
            registration_status, registration_expires_at, registration_document_id,
            annual_inspection_status, annual_inspection_expires_at, annual_inspection_document_id,
            insurance_status, insurance_expires_at, insurance_document_id,
            lease_agreement_status, lease_agreement_expires_at, lease_agreement_document_id,
            ifta_status, ifta_expires_at, ifta_document_id,
            permits_status, permits_expires_at, permits_document_id,
            hazmat_cert_status, hazmat_cert_expires_at, hazmat_cert_document_id,
            reefer_calibration_status, reefer_calibration_expires_at, reefer_calibration_document_id,
            temperature_validation_status, temperature_validation_expires_at, temperature_validation_document_id,
            tire_brake_inspection_status, tire_brake_inspection_expires_at, tire_brake_inspection_document_id,
            dot_inspection_history, compliance_hold_reason, expired_items, expiring_items,
            compliance_due, compliance_expired
        )
        values (
            $1, $2, $3, $4,
            $5, $6::date, $7,
            $8, $9::date, $10,
            $11, $12::date, $13,
            $14, $15::date, $16,
            $17, $18::date, $19,
            $20, $21::date, $22,
            $23, $24::date, $25,
            $26, $27::date, $28,
            $29, $30::date, $31,
            $32, $33::date, $34,
            $35, $36, $37, $38, $39, $40
        )
        on conflict (company_name, asset_id) do update
        set compliance_status = excluded.compliance_status,
            registration_status = excluded.registration_status,
            registration_expires_at = excluded.registration_expires_at,
            registration_document_id = excluded.registration_document_id,
            annual_inspection_status = excluded.annual_inspection_status,
            annual_inspection_expires_at = excluded.annual_inspection_expires_at,
            annual_inspection_document_id = excluded.annual_inspection_document_id,
            insurance_status = excluded.insurance_status,
            insurance_expires_at = excluded.insurance_expires_at,
            insurance_document_id = excluded.insurance_document_id,
            lease_agreement_status = excluded.lease_agreement_status,
            lease_agreement_expires_at = excluded.lease_agreement_expires_at,
            lease_agreement_document_id = excluded.lease_agreement_document_id,
            ifta_status = excluded.ifta_status,
            ifta_expires_at = excluded.ifta_expires_at,
            ifta_document_id = excluded.ifta_document_id,
            permits_status = excluded.permits_status,
            permits_expires_at = excluded.permits_expires_at,
            permits_document_id = excluded.permits_document_id,
            hazmat_cert_status = excluded.hazmat_cert_status,
            hazmat_cert_expires_at = excluded.hazmat_cert_expires_at,
            hazmat_cert_document_id = excluded.hazmat_cert_document_id,
            reefer_calibration_status = excluded.reefer_calibration_status,
            reefer_calibration_expires_at = excluded.reefer_calibration_expires_at,
            reefer_calibration_document_id = excluded.reefer_calibration_document_id,
            temperature_validation_status = excluded.temperature_validation_status,
            temperature_validation_expires_at = excluded.temperature_validation_expires_at,
            temperature_validation_document_id = excluded.temperature_validation_document_id,
            tire_brake_inspection_status = excluded.tire_brake_inspection_status,
            tire_brake_inspection_expires_at = excluded.tire_brake_inspection_expires_at,
            tire_brake_inspection_document_id = excluded.tire_brake_inspection_document_id,
            dot_inspection_history = excluded.dot_inspection_history,
            compliance_hold_reason = excluded.compliance_hold_reason,
            expired_items = excluded.expired_items,
            expiring_items = excluded.expiring_items,
            compliance_due = excluded.compliance_due,
            compliance_expired = excluded.compliance_expired,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(&computation.status)
    .bind(merge_asset_compliance_item_status(
        request.registration_status.as_deref(),
        before.and_then(|summary| summary.registration_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.registration_expires_at.as_deref(),
        before.and_then(|summary| summary.registration_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.registration_document_id.as_deref(),
        before.and_then(|summary| summary.registration_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.annual_inspection_status.as_deref(),
        before.and_then(|summary| summary.annual_inspection_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.annual_inspection_expires_at.as_deref(),
        before.and_then(|summary| summary.annual_inspection_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.annual_inspection_document_id.as_deref(),
        before.and_then(|summary| summary.annual_inspection_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.insurance_status.as_deref(),
        before.and_then(|summary| summary.insurance_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.insurance_expires_at.as_deref(),
        before.and_then(|summary| summary.insurance_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.insurance_document_id.as_deref(),
        before.and_then(|summary| summary.insurance_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.lease_agreement_status.as_deref(),
        before.and_then(|summary| summary.lease_agreement_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.lease_agreement_expires_at.as_deref(),
        before.and_then(|summary| summary.lease_agreement_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.lease_agreement_document_id.as_deref(),
        before.and_then(|summary| summary.lease_agreement_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.ifta_status.as_deref(),
        before.and_then(|summary| summary.ifta_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.ifta_expires_at.as_deref(),
        before.and_then(|summary| summary.ifta_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.ifta_document_id.as_deref(),
        before.and_then(|summary| summary.ifta_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.permits_status.as_deref(),
        before.and_then(|summary| summary.permits_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.permits_expires_at.as_deref(),
        before.and_then(|summary| summary.permits_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.permits_document_id.as_deref(),
        before.and_then(|summary| summary.permits_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.hazmat_cert_status.as_deref(),
        before.and_then(|summary| summary.hazmat_cert_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.hazmat_cert_expires_at.as_deref(),
        before.and_then(|summary| summary.hazmat_cert_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.hazmat_cert_document_id.as_deref(),
        before.and_then(|summary| summary.hazmat_cert_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.reefer_calibration_status.as_deref(),
        before.and_then(|summary| summary.reefer_calibration_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.reefer_calibration_expires_at.as_deref(),
        before.and_then(|summary| summary.reefer_calibration_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.reefer_calibration_document_id.as_deref(),
        before.and_then(|summary| summary.reefer_calibration_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.temperature_validation_status.as_deref(),
        before.and_then(|summary| summary.temperature_validation_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.temperature_validation_expires_at.as_deref(),
        before.and_then(|summary| summary.temperature_validation_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.temperature_validation_document_id.as_deref(),
        before.and_then(|summary| summary.temperature_validation_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.tire_brake_inspection_status.as_deref(),
        before.and_then(|summary| summary.tire_brake_inspection_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.tire_brake_inspection_expires_at.as_deref(),
        before.and_then(|summary| summary.tire_brake_inspection_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.tire_brake_inspection_document_id.as_deref(),
        before.and_then(|summary| summary.tire_brake_inspection_document_id.as_ref()),
    ))
    .bind(merge_asset_text(
        request.dot_inspection_history.as_deref(),
        before.and_then(|summary| summary.dot_inspection_history.as_ref()),
    ))
    .bind(merge_asset_text(
        request.compliance_hold_reason.as_deref(),
        before.and_then(|summary| summary.compliance_hold_reason.as_ref()),
    ))
    .bind(computation.expired_items)
    .bind(computation.expiring_items)
    .bind(computation.compliance_due)
    .bind(computation.compliance_expired)
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn insert_asset_maintenance_issue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetMaintenanceIssueCreateRequest,
    user: &AuthUser,
) -> Result<AssetMaintenanceIssueRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceIssueRecord>(
        r#"
        insert into asset_maintenance_issues (
            id, company_name, asset_id, issue_type, severity, status, reported_by,
            reported_at, description, vendor, estimated_return, hold, created_by
        )
        values (
            $1, $2, $3, $4, $5, 'open', $6, coalesce($7::timestamptz, now()),
            $8, $9, $10::timestamptz, $11, $12
        )
        returning id::text as id, asset_id::text as asset_id, issue_type, severity, status,
            reported_by, reported_at::text as reported_at, description, vendor,
            estimated_return::text as estimated_return, hold, created_by,
            null::text as notes, null::text as closed_at, created_at::text as created_at,
            null::text as updated_by, updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(normalize_asset_maintenance_issue_type(
        request.issue_type.as_deref(),
    ))
    .bind(normalize_asset_maintenance_severity(
        request.severity.as_deref(),
    ))
    .bind(normalize_asset_text(request.reported_by.as_deref()).or_else(|| Some(user.email.clone())))
    .bind(normalize_asset_timestamp_text(
        request.reported_at.as_deref(),
    ))
    .bind(normalize_asset_text(request.description.as_deref()).unwrap_or_default())
    .bind(normalize_asset_text(request.vendor.as_deref()))
    .bind(normalize_asset_timestamp_text(
        request.estimated_return.as_deref(),
    ))
    .bind(request.hold.unwrap_or(false))
    .bind(user.email.as_str())
    .fetch_one(tx.as_mut())
    .await
}

async fn fetch_asset_maintenance_issue(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    maintenance_id: Uuid,
) -> Result<Option<AssetMaintenanceIssueRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceIssueRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, issue_type, severity, status,
            reported_by, reported_at::text as reported_at, description, vendor,
            estimated_return::text as estimated_return, hold, notes,
            closed_at::text as closed_at, created_by, created_at::text as created_at,
            updated_by, updated_at::text as updated_at
        from asset_maintenance_issues
        where company_name = $1 and asset_id = $2 and id = $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(maintenance_id)
    .fetch_optional(db)
    .await
}

async fn upsert_asset_preventive_maintenance_schedule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
    computation: &AssetPreventiveMaintenanceComputation,
    user: &AuthUser,
) -> Result<AssetPreventiveMaintenanceScheduleRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetPreventiveMaintenanceScheduleRecord>(
        r#"
        insert into asset_preventive_maintenance_schedules (
            id, company_name, asset_id, schedule_name, interval_days,
            interval_miles, interval_engine_hours, interval_reefer_hours,
            last_service_date, last_service_mileage, last_service_engine_hours,
            last_service_reefer_hours, current_mileage, current_engine_hours,
            current_reefer_hours, next_service_due, next_service_mileage,
            next_service_engine_hours, next_service_reefer_hours, reminder_lead_days,
            reminder_lead_miles, reminder_lead_engine_hours, reminder_lead_reefer_hours,
            due_state, task_title, task_queue, task_route, notes, updated_by
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10, $11, $12, $13, $14,
            $15, $16::date, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26,
            $27, $28, $29
        )
        on conflict (company_name, asset_id) do update
        set schedule_name = excluded.schedule_name,
            interval_days = excluded.interval_days,
            interval_miles = excluded.interval_miles,
            interval_engine_hours = excluded.interval_engine_hours,
            interval_reefer_hours = excluded.interval_reefer_hours,
            last_service_date = excluded.last_service_date,
            last_service_mileage = excluded.last_service_mileage,
            last_service_engine_hours = excluded.last_service_engine_hours,
            last_service_reefer_hours = excluded.last_service_reefer_hours,
            current_mileage = excluded.current_mileage,
            current_engine_hours = excluded.current_engine_hours,
            current_reefer_hours = excluded.current_reefer_hours,
            next_service_due = excluded.next_service_due,
            next_service_mileage = excluded.next_service_mileage,
            next_service_engine_hours = excluded.next_service_engine_hours,
            next_service_reefer_hours = excluded.next_service_reefer_hours,
            reminder_lead_days = excluded.reminder_lead_days,
            reminder_lead_miles = excluded.reminder_lead_miles,
            reminder_lead_engine_hours = excluded.reminder_lead_engine_hours,
            reminder_lead_reefer_hours = excluded.reminder_lead_reefer_hours,
            due_state = excluded.due_state,
            task_title = excluded.task_title,
            task_queue = excluded.task_queue,
            task_route = excluded.task_route,
            notes = excluded.notes,
            updated_by = excluded.updated_by,
            updated_at = now()
        returning id::text as id, asset_id::text as asset_id, schedule_name,
            interval_days, interval_miles, interval_engine_hours, interval_reefer_hours,
            last_service_date::text as last_service_date, last_service_mileage,
            last_service_engine_hours, last_service_reefer_hours, current_mileage,
            current_engine_hours, current_reefer_hours, next_service_due::text as next_service_due,
            next_service_mileage, next_service_engine_hours, next_service_reefer_hours,
            reminder_lead_days, reminder_lead_miles, reminder_lead_engine_hours,
            reminder_lead_reefer_hours, due_state, task_title, task_queue, task_route,
            notes, updated_by, updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(normalize_asset_text(request.schedule_name.as_deref()).unwrap_or_default())
    .bind(request.interval_days)
    .bind(request.interval_miles)
    .bind(request.interval_engine_hours)
    .bind(request.interval_reefer_hours)
    .bind(normalize_asset_date_text(
        request.last_service_date.as_deref(),
    ))
    .bind(request.last_service_mileage)
    .bind(request.last_service_engine_hours)
    .bind(request.last_service_reefer_hours)
    .bind(request.current_mileage)
    .bind(request.current_engine_hours)
    .bind(request.current_reefer_hours)
    .bind(&computation.next_service_due)
    .bind(computation.next_service_mileage)
    .bind(computation.next_service_engine_hours)
    .bind(computation.next_service_reefer_hours)
    .bind(request.reminder_lead_days)
    .bind(request.reminder_lead_miles)
    .bind(request.reminder_lead_engine_hours)
    .bind(request.reminder_lead_reefer_hours)
    .bind(&computation.due_state)
    .bind(Some(format!(
        "Preventive maintenance: {}",
        normalize_asset_text(request.schedule_name.as_deref()).unwrap_or_default()
    )))
    .bind(
        normalize_asset_text(request.task_queue.as_deref())
            .or_else(|| Some("maintenance".to_string())),
    )
    .bind(Some(format!(
        "/tasks?source=asset_pm_schedule&related={asset_id}"
    )))
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(user.email.as_str())
    .fetch_one(tx.as_mut())
    .await
}

async fn update_asset_maintenance_issue_row(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    maintenance_id: Uuid,
    request: &AssetMaintenanceIssueUpdateRequest,
    user: &AuthUser,
) -> Result<Option<AssetMaintenanceIssueRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceIssueRecord>(
        r#"
        update asset_maintenance_issues
        set status = coalesce($4, status),
            vendor = coalesce($5, vendor),
            estimated_return = coalesce($6::timestamptz, estimated_return),
            notes = coalesce($7, notes),
            hold = coalesce($8, hold),
            closed_at = case
                when coalesce($4, status) in ('closed', 'cancelled') then coalesce(closed_at, now())
                else closed_at
            end,
            updated_by = $9,
            updated_at = now()
        where company_name = $1 and asset_id = $2 and id = $3
        returning id::text as id, asset_id::text as asset_id, issue_type, severity, status,
            reported_by, reported_at::text as reported_at, description, vendor,
            estimated_return::text as estimated_return, hold, notes,
            closed_at::text as closed_at, created_by, created_at::text as created_at,
            updated_by, updated_at::text as updated_at
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(maintenance_id)
    .bind(normalize_asset_maintenance_issue_status(
        request.status.as_deref(),
    ))
    .bind(normalize_asset_text(request.vendor.as_deref()))
    .bind(normalize_asset_timestamp_text(
        request.estimated_return.as_deref(),
    ))
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(request.hold)
    .bind(user.email.as_str())
    .fetch_optional(tx.as_mut())
    .await
}

async fn update_asset_maintenance_summary_for_schedule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
    computation: &AssetPreventiveMaintenanceComputation,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, pm_schedule,
            next_service_due, last_service_date, mileage, engine_hours,
            notes, maintenance_due, maintenance_overdue
        )
        values (
            $1, $2, $3, $4, $5, $6::date, $7::date, $8, $9, $10, $11, $12
        )
        on conflict (company_name, asset_id) do update
        set maintenance_status = case
                when asset_maintenance_summaries.maintenance_status = 'hold' then 'hold'
                when asset_maintenance_summaries.maintenance_status = 'maintenance' then 'maintenance'
                else excluded.maintenance_status
            end,
            pm_schedule = excluded.pm_schedule,
            next_service_due = excluded.next_service_due,
            last_service_date = excluded.last_service_date,
            mileage = excluded.mileage,
            engine_hours = excluded.engine_hours,
            notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
            maintenance_due = excluded.maintenance_due
                or coalesce(asset_maintenance_summaries.open_issues, 0) > 0,
            maintenance_overdue = excluded.maintenance_overdue,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(match computation.due_state.as_str() {
        "overdue" => "overdue",
        "due_soon" => "due",
        _ => "clear",
    })
    .bind(normalize_asset_text(request.schedule_name.as_deref()))
    .bind(&computation.next_service_due)
    .bind(normalize_asset_date_text(request.last_service_date.as_deref()))
    .bind(request.current_mileage)
    .bind(request.current_engine_hours)
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(computation.due_state != "clear")
    .bind(computation.due_state == "overdue")
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn create_asset_preventive_maintenance_reminder_tasks(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    unit_number: &str,
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
    reminders: &[AssetPreventiveMaintenanceReminder],
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    for reminder in reminders {
        let title = format!(
            "{} preventive maintenance {} by {}",
            unit_number, reminder.state, reminder.trigger
        );
        let exists: Option<(Uuid,)> = sqlx::query_as(
            r#"
            select id
            from tasks
            where company_name = $1
                and entity_type = 'asset'
                and entity_id = $2
                and source = 'asset_pm_schedule'
                and source_record_ref = $3
                and title = $4
                and status not in ('completed', 'cancelled', 'closed', 'done')
            limit 1
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&schedule.id)
        .bind(&title)
        .fetch_optional(tx.as_mut())
        .await?;

        if exists.is_some() {
            continue;
        }

        sqlx::query(
            r#"
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status,
                priority, queue, source, source_record_ref, created_by_user_id, due_at
            )
            values (
                $1, $2, 'asset', $3, $4, 'open', $5, $6, 'asset_pm_schedule',
                $7, $8, $9::timestamptz
            )
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(asset_id)
        .bind(title)
        .bind(if reminder.state == "overdue" {
            "high"
        } else {
            "normal"
        })
        .bind(schedule.task_queue.as_deref().or(Some("maintenance")))
        .bind(&schedule.id)
        .bind(user.id)
        .bind(reminder.due_at.as_deref())
        .execute(tx.as_mut())
        .await?;
    }

    Ok(())
}

async fn create_asset_compliance_expiration_alert_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    summaries: &[AssetComplianceSummaryRecord],
    request: &AssetComplianceExpirationAlertSyncRequest,
    user: &AuthUser,
    today: NaiveDate,
) -> Result<(Vec<AssetComplianceExpirationAlert>, i32), sqlx::Error> {
    let alert_days_before = asset_compliance_alert_days_before(request);
    let mut alerts = summaries
        .iter()
        .flat_map(|summary| {
            asset_compliance_expiration_alerts_for_summary(summary, today, alert_days_before)
        })
        .collect::<Vec<_>>();
    let queue =
        normalize_asset_text(request.queue.as_deref()).unwrap_or_else(|| "compliance".to_string());
    let owner_id = match normalize_asset_text(request.owner_email.as_deref()) {
        Some(owner_email) => {
            fetch_asset_compliance_alert_owner_id(db, company_name, &owner_email).await?
        }
        None => None,
    };
    let dry_run = request.dry_run.unwrap_or(false);
    let mut duplicate_suppressed = 0;

    for alert in &mut alerts {
        alert.queue = queue.clone();
        if dry_run {
            continue;
        }

        let Some(asset_id) = parse_optional_uuid(Some(&alert.asset_id)) else {
            continue;
        };

        let existing: Option<(Uuid,)> = sqlx::query_as(
            r#"
            select id
            from tasks
            where company_name = $1
                and entity_type = 'asset'
                and entity_id = $2
                and source = 'asset_compliance_alert'
                and source_record_ref = $3
                and status not in ('completed', 'cancelled', 'closed', 'done')
            limit 1
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&alert.source_record_ref)
        .fetch_optional(db)
        .await?;

        if existing.is_some() {
            alert.duplicate_suppressed = true;
            duplicate_suppressed += 1;
            continue;
        }

        let task_id = Uuid::new_v4();
        sqlx::query(
            r#"
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status,
                assigned_user_id, due_at, priority, queue, source, source_record_ref,
                task_type, created_by_user_id
            )
            values (
                $1, $2, 'asset', $3, $4, 'open',
                $5, $6::timestamptz, $7, $8, 'asset_compliance_alert', $9,
                'document_request', $10
            )
            "#,
        )
        .bind(task_id)
        .bind(company_name)
        .bind(asset_id)
        .bind(&alert.title)
        .bind(owner_id)
        .bind(alert.due_at.as_deref())
        .bind(&alert.priority)
        .bind(&alert.queue)
        .bind(&alert.source_record_ref)
        .bind(user.id)
        .execute(db)
        .await?;
        alert.task_id = Some(task_id.to_string());
    }

    if !dry_run {
        update_asset_compliance_alert_sync_metadata(
            db,
            company_name,
            summaries,
            alert_days_before,
            user.email.as_str(),
        )
        .await?;
    }

    Ok((alerts, duplicate_suppressed))
}

async fn update_asset_compliance_alert_sync_metadata(
    db: &sqlx::PgPool,
    company_name: &str,
    summaries: &[AssetComplianceSummaryRecord],
    alert_days_before: i64,
    user_email: &str,
) -> Result<(), sqlx::Error> {
    let asset_ids = summaries
        .iter()
        .filter_map(|summary| parse_optional_uuid(Some(&summary.asset_id)))
        .collect::<Vec<_>>();
    if asset_ids.is_empty() {
        return Ok(());
    }

    sqlx::query(
        r#"
        update asset_compliance_summaries
        set asset_compliance_alert_days_before = $3,
            asset_compliance_alerts_last_synced_at = now(),
            asset_compliance_alerts_synced_by = $4,
            updated_at = now()
        where company_name = $1
          and asset_id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(asset_ids)
    .bind(alert_days_before as i32)
    .bind(user_email)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_asset_compliance_alert_owner_id(
    db: &sqlx::PgPool,
    company_name: &str,
    owner_email: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from users
        where lower(email) = lower($1)
          and coalesce(company_name, '') = $2
        limit 1
        "#,
    )
    .bind(owner_email)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_maintenance_document_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    document_ids: &[Uuid],
) -> Result<Vec<AssetMaintenanceDocumentCandidate>, sqlx::Error> {
    if document_ids.is_empty() {
        return Ok(Vec::new());
    }

    sqlx::query_as::<_, AssetMaintenanceDocumentCandidate>(
        r#"
        select id::text as id, document_type, file_name, status,
            coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status
        from documents
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(document_ids)
    .fetch_all(db)
    .await
}

async fn fetch_asset_maintenance_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    user: &AuthUser,
) -> Result<Vec<AssetMaintenanceDocumentRecord>, sqlx::Error> {
    let mut documents = sqlx::query_as::<_, AssetMaintenanceDocumentRecord>(
        r#"
        select amd.id::text as id,
            amd.asset_id::text as asset_id,
            amd.document_id::text as document_id,
            amd.document_type,
            d.file_name,
            d.status as document_status,
            coalesce(nullif(d.virus_scan_status, ''), 'pending') as virus_scan_status,
            case
                when lower(coalesce(nullif(d.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                when lower(coalesce(nullif(d.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                when lower(coalesce(d.status, '')) in ('rejected', 'void', 'voided', 'deleted', 'purged') then 'document_unusable'
                when lower(coalesce(d.status, '')) in ('legal_hold', 'legalhold', 'hold') then 'legal_hold'
                when lower(coalesce(d.status, '')) in ('expired', 'retention_expired', 'retention_blocked') then 'expired'
                else null
            end as blocked_state,
            amd.repair_order_number,
            amd.invoice_number,
            amd.vendor,
            amd.notes,
            amd.linked_by,
            amd.linked_at::text as linked_at
        from asset_maintenance_documents amd
        join documents d on d.company_name = amd.company_name and d.id = amd.document_id
        where amd.company_name = $1 and amd.asset_id = $2
        order by amd.linked_at desc, amd.id asc
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await?;

    for document in &mut documents {
        if !asset_maintenance_document_visible_to_user(&document.document_type, user) {
            document.file_name = Some("Restricted".to_string());
            document.invoice_number = None;
            document.vendor = None;
            document.notes = None;
        }
    }

    Ok(documents)
}

async fn fetch_asset_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, AssetDocumentRow>(
        r#"
        with asset_document_rows as (
            select distinct on (documents.id)
                   documents.id,
                   $2::uuid as asset_id,
                   documents.file_name,
                   documents.document_type,
                   documents.status,
                   coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
                   documents.created_at,
                   documents.updated_at,
                   case
                       when documents.entity_type = 'asset' and documents.entity_id = $2 then 'direct'
                       else 'document_link'
                   end as link_source
            from documents
            left join document_links
              on document_links.company_name = documents.company_name
             and document_links.document_id = documents.id
             and document_links.linked_record_type = 'asset'
             and document_links.linked_record_id = $2
             and document_links.removed_at is null
            where documents.company_name = $1
              and (
                  (documents.entity_type = 'asset' and documents.entity_id = $2)
                  or document_links.id is not null
              )
            order by documents.id, documents.updated_at desc
        )
        select id, asset_id, file_name, document_type, status, virus_scan_status,
               created_at, updated_at, link_source
        from asset_document_rows
        order by updated_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn replace_asset_maintenance_document_links(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetMaintenanceDocumentsUpdateRequest,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        delete from asset_maintenance_documents
        where company_name = $1 and asset_id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .execute(tx.as_mut())
    .await?;

    for document in &request.documents {
        let Some(document_id) = document
            .document_id
            .as_deref()
            .and_then(|value| Uuid::parse_str(value.trim()).ok())
        else {
            continue;
        };

        sqlx::query(
            r#"
            insert into asset_maintenance_documents (
                id, company_name, asset_id, document_id, document_type,
                repair_order_number, invoice_number, vendor, notes, linked_by_user_id, linked_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(asset_id)
        .bind(document_id)
        .bind(normalize_asset_maintenance_document_type(
            document.document_type.as_deref(),
        ))
        .bind(normalize_asset_text(
            document.repair_order_number.as_deref(),
        ))
        .bind(normalize_asset_text(document.invoice_number.as_deref()))
        .bind(normalize_asset_text(document.vendor.as_deref()))
        .bind(normalize_asset_text(document.notes.as_deref()))
        .bind(user.id)
        .bind(user.email.as_str())
        .execute(tx.as_mut())
        .await?;
    }

    Ok(())
}

async fn update_asset_maintenance_summary_documents(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetMaintenanceDocumentsUpdateRequest,
) -> Result<(), sqlx::Error> {
    let repair_orders = request
        .documents
        .iter()
        .filter_map(|document| normalize_asset_text(document.repair_order_number.as_deref()))
        .collect::<Vec<_>>()
        .join(", ");
    let document_summary = request
        .documents
        .iter()
        .filter_map(|document| {
            normalize_asset_maintenance_document_type(document.document_type.as_deref())
        })
        .collect::<Vec<_>>()
        .join(", ");

    sqlx::query(
        r#"
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, repair_orders, documents
        )
        values ($1, $2, $3, 'clear', $4, $5)
        on conflict (company_name, asset_id) do update
        set repair_orders = excluded.repair_orders,
            documents = excluded.documents,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind((!repair_orders.is_empty()).then_some(repair_orders))
    .bind((!document_summary.is_empty()).then_some(document_summary))
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn upsert_asset_maintenance_summary_for_issue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    issue: &AssetMaintenanceIssueRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, open_issues,
            shop_vendor, estimated_return_to_service, notes, maintenance_due,
            maintenance_overdue
        )
        values (
            $1, $2, $3, $4, 1, $5, $6::timestamptz, $7, true, $8
        )
        on conflict (company_name, asset_id) do update
        set maintenance_status = excluded.maintenance_status,
            open_issues = asset_maintenance_summaries.open_issues + 1,
            shop_vendor = coalesce(excluded.shop_vendor, asset_maintenance_summaries.shop_vendor),
            estimated_return_to_service = coalesce(
                excluded.estimated_return_to_service,
                asset_maintenance_summaries.estimated_return_to_service
            ),
            notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
            maintenance_due = true,
            maintenance_overdue = asset_maintenance_summaries.maintenance_overdue or excluded.maintenance_overdue,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(asset_maintenance_status_for_issue(issue))
    .bind(&issue.vendor)
    .bind(&issue.estimated_return)
    .bind(Some(issue.description.clone()))
    .bind(issue.severity == "critical" || issue.severity == "out_of_service")
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn refresh_asset_maintenance_summary_from_issues(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    issue: &AssetMaintenanceIssueRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        with issue_rollup as (
            select
                count(*) filter (where status not in ('closed', 'cancelled'))::int as open_count,
                count(*) filter (
                    where status not in ('closed', 'cancelled') and hold is true
                )::int as hold_count,
                count(*) filter (
                    where status not in ('closed', 'cancelled')
                        and severity in ('critical', 'out_of_service')
                )::int as critical_count
            from asset_maintenance_issues
            where company_name = $2 and asset_id = $3
        )
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, open_issues,
            shop_vendor, estimated_return_to_service, notes, maintenance_due,
            maintenance_overdue
        )
        select
            $1, $2, $3,
            case
                when issue_rollup.hold_count > 0 then 'hold'
                when issue_rollup.critical_count > 0 then 'overdue'
                when issue_rollup.open_count > 0 then 'due'
                else 'clear'
            end,
            issue_rollup.open_count,
            $4,
            $5::timestamptz,
            $6,
            issue_rollup.open_count > 0,
            issue_rollup.critical_count > 0
        from issue_rollup
        on conflict (company_name, asset_id) do update
        set maintenance_status = excluded.maintenance_status,
            open_issues = excluded.open_issues,
            shop_vendor = coalesce(excluded.shop_vendor, asset_maintenance_summaries.shop_vendor),
            estimated_return_to_service = coalesce(
                excluded.estimated_return_to_service,
                asset_maintenance_summaries.estimated_return_to_service
            ),
            notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
            maintenance_due = excluded.maintenance_due,
            maintenance_overdue = excluded.maintenance_overdue,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(&issue.vendor)
    .bind(&issue.estimated_return)
    .bind(&issue.notes)
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn apply_asset_maintenance_hold(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    hold: bool,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set maintenance_hold = case when $3 then true else maintenance_hold end,
            available_now = case when $3 then false else available_now end,
            out_of_service_reason = case
                when $3 then coalesce(out_of_service_reason, 'Maintenance hold')
                else out_of_service_reason
            end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(hold)
    .fetch_optional(tx.as_mut())
    .await
}

async fn apply_asset_maintenance_hold_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        with active_hold as (
            select exists (
                select 1
                from asset_maintenance_issues
                where company_name = $2
                    and asset_id = $1
                    and status not in ('closed', 'cancelled')
                    and hold is true
            ) as has_hold
        )
        update assets
        set maintenance_hold = active_hold.has_hold,
            available_now = case
                when active_hold.has_hold then false
                when not active_hold.has_hold
                    and coalesce(maintenance_hold, false)
                    and current_load is null
                    and not coalesce(dispatch_blocked, false)
                    and not coalesce(compliance_hold, false)
                    and not coalesce(dispatch_hold, false)
                    then true
                else available_now
            end,
            out_of_service_reason = case
                when active_hold.has_hold then coalesce(out_of_service_reason, 'Maintenance hold')
                when not active_hold.has_hold and out_of_service_reason = 'Maintenance hold' then null
                else out_of_service_reason
            end,
            updated_at = now()
        from active_hold
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .fetch_optional(tx.as_mut())
    .await
}

async fn apply_asset_compliance_hold_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    hold: Option<bool>,
    hold_reason: Option<&str>,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set compliance_hold = coalesce($3, compliance_hold),
            available_now = case
                when $3 is true then false
                when $3 is false
                    and current_load is null
                    and not coalesce(dispatch_blocked, false)
                    and not coalesce(maintenance_hold, false)
                    and not coalesce(dispatch_hold, false)
                    then true
                else available_now
            end,
            status_reason = case
                when $3 is true then coalesce($4, status_reason)
                else status_reason
            end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(hold)
    .bind(hold_reason)
    .fetch_optional(tx.as_mut())
    .await
}

fn asset_maintenance_status_for_issue(issue: &AssetMaintenanceIssueRecord) -> String {
    if issue.hold == Some(true) {
        "hold".to_string()
    } else if matches!(issue.severity.as_str(), "critical" | "out_of_service") {
        "overdue".to_string()
    } else {
        "due".to_string()
    }
}

async fn fetch_asset_assignments(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        from asset_assignments
        where company_name = $1 and asset_id = $2
        order by assigned_at desc, created_at desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn fetch_asset_assignment(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    assignment_id: Uuid,
) -> Result<Option<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        from asset_assignments
        where company_name = $1 and asset_id = $2 and id = $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(assignment_id)
    .fetch_optional(db)
    .await
}

async fn end_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment_id: Uuid,
    reason: &Option<String>,
) -> Result<Option<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        update asset_assignments
        set status = 'ended',
            ended_at = coalesce(ended_at, now()),
            reason = coalesce($4, reason)
        where company_name = $1 and asset_id = $2 and id = $3
        returning id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(assignment_id)
    .bind(reason)
    .fetch_optional(tx.as_mut())
    .await
}

async fn apply_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment_type: &str,
    load_id: &Option<String>,
    driver: &Option<String>,
    carrier: &Option<String>,
    terminal: &Option<String>,
    yard: &Option<String>,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set current_load = case when $3 = 'load' then $4 else current_load end,
            assigned_driver = case when $3 = 'driver' then $5 else assigned_driver end,
            assigned_carrier = case when $3 = 'carrier' then $6 else assigned_carrier end,
            terminal = case when $3 = 'terminal' then $7 else terminal end,
            yard = case when $3 = 'yard' then $8 else yard end,
            available_now = case when $3 = 'load' then false else available_now end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(assignment_type)
    .bind(load_id)
    .bind(driver)
    .bind(carrier)
    .bind(terminal)
    .bind(yard)
    .fetch_optional(tx.as_mut())
    .await
}

async fn clear_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment: &AssetAssignmentRecord,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set current_load = case
                when $3 = 'load' and current_load is not distinct from $4 then null
                else current_load
            end,
            assigned_driver = case
                when $3 = 'driver' and assigned_driver is not distinct from $5 then null
                else assigned_driver
            end,
            assigned_carrier = case
                when $3 = 'carrier' and assigned_carrier is not distinct from $6 then null
                else assigned_carrier
            end,
            terminal = case
                when $3 = 'terminal' and terminal is not distinct from $7 then null
                else terminal
            end,
            yard = case
                when $3 = 'yard' and yard is not distinct from $8 then null
                else yard
            end,
            available_now = case
                when $3 = 'load' and current_load is not distinct from $4
                    then not coalesce(dispatch_blocked, false)
                        and not coalesce(maintenance_hold, false)
                        and not coalesce(compliance_hold, false)
                        and not coalesce(dispatch_hold, false)
                else available_now
            end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(&assignment.assignment_type)
    .bind(&assignment.load_id)
    .bind(&assignment.driver)
    .bind(&assignment.carrier)
    .bind(&assignment.terminal)
    .bind(&assignment.yard)
    .fetch_optional(tx.as_mut())
    .await
}

async fn write_asset_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_create_audit_event(actor, company_name, asset, correlation_id),
    )
    .await
}

async fn write_asset_assignment_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_assignment_audit_event(
            actor,
            company_name,
            before,
            after,
            assignment,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_unassignment_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_unassignment_audit_event(
            actor,
            company_name,
            before,
            after,
            assignment,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_issue_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    issue: &AssetMaintenanceIssueRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_maintenance_issue_audit_event(
            actor,
            company_name,
            before,
            after,
            issue,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_issue_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    before_issue: &AssetMaintenanceIssueRecord,
    after_issue: &AssetMaintenanceIssueRecord,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_maintenance_issue_update_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            before_issue,
            after_issue,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_preventive_maintenance_schedule_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
    reminders: &[AssetPreventiveMaintenanceReminder],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_preventive_maintenance_schedule_audit_event(
            actor,
            company_name,
            asset,
            schedule,
            reminders,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_documents_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    documents: &[AssetMaintenanceDocumentRecord],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_maintenance_documents_audit_event(
            actor,
            company_name,
            asset,
            documents,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_compliance_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetComplianceSummaryRecord>,
    after: &AssetComplianceSummaryRecord,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_compliance_update_audit_event(
            actor,
            company_name,
            before,
            after,
            before_asset,
            after_asset,
            changed_fields,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_compliance_alert_sync_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    alert_days_before: i64,
    dry_run: bool,
    alert_count: usize,
    duplicate_suppressed_count: i32,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_compliance_alert_sync_audit_event(
            actor,
            company_name,
            alert_days_before,
            dry_run,
            alert_count,
            duplicate_suppressed_count,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    changes: &[AssetFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

fn asset_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    changes: &[AssetFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id")
    .with_operation("asset_updated")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_assignment_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "assignment": asset_assignment_audit_snapshot(assignment),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/assignments")
    .with_operation("asset_assigned")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_unassignment_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "assignment": asset_assignment_audit_snapshot(assignment),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id/assignments/:assignment_id")
    .with_operation("asset_unassigned")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_issue_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    issue: &AssetMaintenanceIssueRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "issue": asset_maintenance_issue_audit_snapshot(issue),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/maintenance")
    .with_operation("asset_maintenance_issue_created")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_issue_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    before_issue: &AssetMaintenanceIssueRecord,
    after_issue: &AssetMaintenanceIssueRecord,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "reason": reason,
            "issue_before": asset_maintenance_issue_audit_snapshot(before_issue),
            "issue_after": asset_maintenance_issue_audit_snapshot(after_issue),
            "before": asset_update_audit_snapshot(before_asset),
            "after": asset_update_audit_snapshot(after_asset),
            "changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id/maintenance/:maintenance_id")
    .with_operation("asset_maintenance_issue_updated")
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_preventive_maintenance_schedule_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
    reminders: &[AssetPreventiveMaintenanceReminder],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "asset": asset_update_audit_snapshot(asset),
            "schedule": asset_preventive_maintenance_schedule_audit_snapshot(schedule),
            "reminders": reminders,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/maintenance-schedule")
    .with_operation("asset_pm_schedule_updated")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_preventive_maintenance_schedule_audit_snapshot(
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": schedule.id,
        "asset_id": schedule.asset_id,
        "schedule_name": schedule.schedule_name,
        "interval_days": schedule.interval_days,
        "interval_miles": schedule.interval_miles,
        "interval_engine_hours": schedule.interval_engine_hours,
        "interval_reefer_hours": schedule.interval_reefer_hours,
        "last_service_date": schedule.last_service_date,
        "last_service_mileage": schedule.last_service_mileage,
        "last_service_engine_hours": schedule.last_service_engine_hours,
        "last_service_reefer_hours": schedule.last_service_reefer_hours,
        "current_mileage": schedule.current_mileage,
        "current_engine_hours": schedule.current_engine_hours,
        "current_reefer_hours": schedule.current_reefer_hours,
        "next_service_due": schedule.next_service_due,
        "next_service_mileage": schedule.next_service_mileage,
        "next_service_engine_hours": schedule.next_service_engine_hours,
        "next_service_reefer_hours": schedule.next_service_reefer_hours,
        "due_state": schedule.due_state,
        "task_title": schedule.task_title,
        "task_queue": schedule.task_queue,
        "task_route": schedule.task_route,
        "notes": schedule.notes,
        "updated_by": schedule.updated_by,
        "updated_at": schedule.updated_at,
    })
}

fn asset_maintenance_documents_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    documents: &[AssetMaintenanceDocumentRecord],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "asset": asset_update_audit_snapshot(asset),
            "reason": reason,
            "documents": documents.iter().map(asset_maintenance_document_audit_snapshot).collect::<Vec<_>>(),
            "document_count": documents.len(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/maintenance-documents")
    .with_operation("asset_maintenance_documents_updated")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_document_audit_snapshot(
    document: &AssetMaintenanceDocumentRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": document.id,
        "asset_id": document.asset_id,
        "document_id": document.document_id,
        "document_type": document.document_type,
        "document_status": document.document_status,
        "virus_scan_status": document.virus_scan_status,
        "blocked_state": document.blocked_state,
        "repair_order_number": document.repair_order_number,
        "invoice_number_present": document.invoice_number.is_some(),
        "vendor": document.vendor,
        "linked_by": document.linked_by,
        "linked_at": document.linked_at,
    })
}

fn asset_compliance_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetComplianceSummaryRecord>,
    after: &AssetComplianceSummaryRecord,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": before.map(asset_compliance_audit_snapshot),
            "after": asset_compliance_audit_snapshot(after),
            "asset_before": asset_update_audit_snapshot(before_asset),
            "asset_after": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "changed_fields": changed_fields,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/compliance")
    .with_operation("asset_compliance_updated")
    .with_record(Some("asset"), Some(after.asset_id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_compliance_alert_sync_audit_event(
    actor: &AuthUser,
    company_name: &str,
    alert_days_before: i64,
    dry_run: bool,
    alert_count: usize,
    duplicate_suppressed_count: i32,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "alert_days_before": alert_days_before,
            "dry_run": dry_run,
            "alert_count": alert_count,
            "duplicate_suppressed_count": duplicate_suppressed_count,
            "duplicate_marker": "asset_compliance_alert_duplicate_suppressed",
            "source": "asset_compliance_alert",
        }),
        alert_count,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/compliance/alerts/sync")
    .with_operation("asset_compliance_alerts_synced")
    .with_correlation_id(correlation_id)
}

fn asset_compliance_audit_snapshot(summary: &AssetComplianceSummaryRecord) -> serde_json::Value {
    serde_json::json!({
        "asset_id": summary.asset_id,
        "unit_number": summary.unit_number,
        "compliance_status": summary.compliance_status,
        "registration_status": summary.registration_status,
        "registration_expires_at": summary.registration_expires_at,
        "annual_inspection_status": summary.annual_inspection_status,
        "annual_inspection_expires_at": summary.annual_inspection_expires_at,
        "insurance_status": summary.insurance_status,
        "insurance_expires_at": summary.insurance_expires_at,
        "lease_agreement_status": summary.lease_agreement_status,
        "lease_agreement_expires_at": summary.lease_agreement_expires_at,
        "ifta_status": summary.ifta_status,
        "ifta_expires_at": summary.ifta_expires_at,
        "permits_status": summary.permits_status,
        "permits_expires_at": summary.permits_expires_at,
        "hazmat_cert_status": summary.hazmat_cert_status,
        "hazmat_cert_expires_at": summary.hazmat_cert_expires_at,
        "reefer_calibration_status": summary.reefer_calibration_status,
        "reefer_calibration_expires_at": summary.reefer_calibration_expires_at,
        "temperature_validation_status": summary.temperature_validation_status,
        "temperature_validation_expires_at": summary.temperature_validation_expires_at,
        "tire_brake_inspection_status": summary.tire_brake_inspection_status,
        "tire_brake_inspection_expires_at": summary.tire_brake_inspection_expires_at,
        "dot_inspection_history": summary.dot_inspection_history,
        "compliance_hold_reason": summary.compliance_hold_reason,
        "expired_items": summary.expired_items,
        "expiring_items": summary.expiring_items,
        "compliance_due": summary.compliance_due,
        "compliance_expired": summary.compliance_expired,
        "availability_status": summary.availability_status,
        "compliance_hold": summary.compliance_hold,
        "updated_at": summary.updated_at,
    })
}

fn asset_maintenance_issue_audit_snapshot(
    issue: &AssetMaintenanceIssueRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": issue.id,
        "asset_id": issue.asset_id,
        "issue_type": issue.issue_type,
        "severity": issue.severity,
        "status": issue.status,
        "reported_by": issue.reported_by,
        "reported_at": issue.reported_at,
        "description": issue.description,
        "vendor": issue.vendor,
        "estimated_return": issue.estimated_return,
        "hold": issue.hold,
        "notes": issue.notes,
        "closed_at": issue.closed_at,
        "created_by": issue.created_by,
        "created_at": issue.created_at,
        "updated_by": issue.updated_by,
        "updated_at": issue.updated_at,
    })
}

fn asset_assignment_audit_snapshot(assignment: &AssetAssignmentRecord) -> serde_json::Value {
    serde_json::json!({
        "id": assignment.id,
        "asset_id": assignment.asset_id,
        "assignment_type": assignment.assignment_type,
        "load_id": assignment.load_id,
        "driver": assignment.driver,
        "carrier": assignment.carrier,
        "terminal": assignment.terminal,
        "yard": assignment.yard,
        "status": assignment.status,
        "reason": assignment.reason,
        "assigned_at": assignment.assigned_at,
        "ended_at": assignment.ended_at,
        "created_by": assignment.created_by,
        "created_at": assignment.created_at,
        "load_href": assignment.load_href,
        "tracking_href": assignment.tracking_href,
    })
}

fn asset_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "after": asset_create_audit_snapshot(asset),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets")
    .with_operation("asset_created")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_update_changes(before: &AssetRecord, after: &AssetRecord) -> Vec<AssetFieldChange> {
    let mut changes = Vec::new();
    push_asset_change(
        &mut changes,
        "asset_type",
        &before.asset_type,
        &after.asset_type,
    );
    push_asset_change(&mut changes, "status", &before.status, &after.status);
    push_asset_change(
        &mut changes,
        "status_reason",
        &before.status_reason,
        &after.status_reason,
    );
    push_asset_change(
        &mut changes,
        "current_location",
        &before.current_location,
        &after.current_location,
    );
    push_asset_change(
        &mut changes,
        "assigned_driver",
        &before.assigned_driver,
        &after.assigned_driver,
    );
    push_asset_change(
        &mut changes,
        "assigned_carrier",
        &before.assigned_carrier,
        &after.assigned_carrier,
    );
    push_asset_change(&mut changes, "terminal", &before.terminal, &after.terminal);
    push_asset_change(
        &mut changes,
        "home_base",
        &before.home_base,
        &after.home_base,
    );
    push_asset_change(&mut changes, "yard", &before.yard, &after.yard);
    push_asset_change(
        &mut changes,
        "operating_region",
        &before.operating_region,
        &after.operating_region,
    );
    push_asset_change(
        &mut changes,
        "current_load",
        &before.current_load,
        &after.current_load,
    );
    push_asset_change(
        &mut changes,
        "next_planned_load",
        &before.next_planned_load,
        &after.next_planned_load,
    );
    push_asset_bool_change(
        &mut changes,
        "available_now",
        before.available_now,
        after.available_now,
    );
    push_asset_change(
        &mut changes,
        "available_after",
        &before.available_after,
        &after.available_after,
    );
    push_asset_change(
        &mut changes,
        "out_of_service_reason",
        &before.out_of_service_reason,
        &after.out_of_service_reason,
    );
    push_asset_bool_change(
        &mut changes,
        "maintenance_hold",
        before.maintenance_hold,
        after.maintenance_hold,
    );
    push_asset_bool_change(
        &mut changes,
        "compliance_hold",
        before.compliance_hold,
        after.compliance_hold,
    );
    push_asset_bool_change(
        &mut changes,
        "dispatch_hold",
        before.dispatch_hold,
        after.dispatch_hold,
    );
    push_asset_change(
        &mut changes,
        "location_confidence",
        &before.location_confidence,
        &after.location_confidence,
    );
    push_asset_change(
        &mut changes,
        "last_known_location",
        &before.last_known_location,
        &after.last_known_location,
    );
    push_asset_change(
        &mut changes,
        "equipment_type",
        &before.equipment_type,
        &after.equipment_type,
    );
    push_asset_change(
        &mut changes,
        "vin_or_serial",
        &before.vin_or_serial,
        &after.vin_or_serial,
    );
    push_asset_change(&mut changes, "plate", &before.plate, &after.plate);
    push_asset_change(
        &mut changes,
        "plate_state",
        &before.plate_state,
        &after.plate_state,
    );
    push_asset_change(&mut changes, "make", &before.make, &after.make);
    push_asset_change(&mut changes, "model", &before.model, &after.model);
    push_asset_change(&mut changes, "year", &before.year, &after.year);
    push_asset_change(
        &mut changes,
        "equipment_class",
        &before.equipment_class,
        &after.equipment_class,
    );
    push_asset_change(
        &mut changes,
        "dimensions",
        &before.dimensions,
        &after.dimensions,
    );
    push_asset_change(
        &mut changes,
        "weight_capacity",
        &before.weight_capacity,
        &after.weight_capacity,
    );
    push_asset_i32_change(
        &mut changes,
        "length_inches",
        before.length_inches,
        after.length_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "width_inches",
        before.width_inches,
        after.width_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "height_inches",
        before.height_inches,
        after.height_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "door_width_inches",
        before.door_width_inches,
        after.door_width_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "door_height_inches",
        before.door_height_inches,
        after.door_height_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "weight_capacity_lbs",
        before.weight_capacity_lbs,
        after.weight_capacity_lbs,
    );
    push_asset_i32_change(
        &mut changes,
        "pallet_capacity",
        before.pallet_capacity,
        after.pallet_capacity,
    );
    push_asset_i32_change(
        &mut changes,
        "volume_capacity_cuft",
        before.volume_capacity_cuft,
        after.volume_capacity_cuft,
    );
    push_asset_i32_change(
        &mut changes,
        "temperature_min_f",
        before.temperature_min_f,
        after.temperature_min_f,
    );
    push_asset_i32_change(
        &mut changes,
        "temperature_max_f",
        before.temperature_max_f,
        after.temperature_max_f,
    );
    push_asset_change(
        &mut changes,
        "capabilities",
        &before.capabilities,
        &after.capabilities,
    );
    push_asset_change(
        &mut changes,
        "operational_capabilities",
        &before.operational_capabilities,
        &after.operational_capabilities,
    );
    push_asset_bool_change(
        &mut changes,
        "reefer_capable",
        before.reefer_capable,
        after.reefer_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "hazmat_capable",
        before.hazmat_capable,
        after.hazmat_capable,
    );
    push_asset_bool_change(&mut changes, "liftgate", before.liftgate, after.liftgate);
    push_asset_bool_change(
        &mut changes,
        "pallet_jack",
        before.pallet_jack,
        after.pallet_jack,
    );
    push_asset_bool_change(&mut changes, "straps", before.straps, after.straps);
    push_asset_bool_change(&mut changes, "e_track", before.e_track, after.e_track);
    push_asset_bool_change(
        &mut changes,
        "team_capable",
        before.team_capable,
        after.team_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "temperature_controlled",
        before.temperature_controlled,
        after.temperature_controlled,
    );
    push_asset_bool_change(
        &mut changes,
        "high_value_capable",
        before.high_value_capable,
        after.high_value_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "oversized_capable",
        before.oversized_capable,
        after.oversized_capable,
    );
    push_asset_change(
        &mut changes,
        "ownership_type",
        &before.ownership_type,
        &after.ownership_type,
    );
    push_asset_change(&mut changes, "owner", &before.owner, &after.owner);
    push_asset_change(&mut changes, "lessor", &before.lessor, &after.lessor);
    push_asset_change(
        &mut changes,
        "lease_start",
        &before.lease_start,
        &after.lease_start,
    );
    push_asset_change(
        &mut changes,
        "lease_end",
        &before.lease_end,
        &after.lease_end,
    );
    push_asset_change(
        &mut changes,
        "ownership_notes",
        &before.ownership_notes,
        &after.ownership_notes,
    );
    push_asset_change(
        &mut changes,
        "ownership_cost",
        &before.ownership_cost,
        &after.ownership_cost,
    );
    if before.dispatch_blocked != after.dispatch_blocked {
        changes.push(AssetFieldChange {
            field: "dispatch_blocked",
            before: before.dispatch_blocked.map(|value| value.to_string()),
            after: after.dispatch_blocked.map(|value| value.to_string()),
        });
    }
    changes
}

fn push_asset_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: &Option<String>,
    after: &Option<String>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.clone(),
            after: after.clone(),
        });
    }
}

fn push_asset_bool_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: Option<bool>,
    after: Option<bool>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.map(|value| value.to_string()),
            after: after.map(|value| value.to_string()),
        });
    }
}

fn push_asset_i32_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: Option<i32>,
    after: Option<i32>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.map(|value| value.to_string()),
            after: after.map(|value| value.to_string()),
        });
    }
}

fn asset_change_audit_map(changes: &[AssetFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();

    for change in changes {
        map.insert(
            change.field.to_string(),
            serde_json::json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }

    serde_json::Value::Object(map)
}

fn asset_update_audit_snapshot(asset: &AssetRecord) -> serde_json::Value {
    serde_json::json!({
        "id": asset.id,
        "unit_number": asset.unit_number,
        "asset_type": asset.asset_type,
        "status": asset.status,
        "status_reason": asset.status_reason,
        "current_location": asset.current_location,
        "assigned_driver": asset.assigned_driver,
        "assigned_carrier": asset.assigned_carrier,
        "terminal": asset.terminal,
        "home_base": asset.home_base,
        "yard": asset.yard,
        "operating_region": asset.operating_region,
        "current_load": asset.current_load,
        "next_planned_load": asset.next_planned_load,
        "available_now": asset.available_now,
        "available_after": asset.available_after,
        "out_of_service_reason": asset.out_of_service_reason,
        "maintenance_hold": asset.maintenance_hold,
        "compliance_hold": asset.compliance_hold,
        "dispatch_hold": asset.dispatch_hold,
        "location_confidence": asset.location_confidence,
        "last_known_location": asset.last_known_location,
        "equipment_type": asset.equipment_type,
        "vin_or_serial": asset.vin_or_serial,
        "plate": asset.plate,
        "plate_state": asset.plate_state,
        "make": asset.make,
        "model": asset.model,
        "year": asset.year,
        "equipment_class": asset.equipment_class,
        "dimensions": asset.dimensions,
        "weight_capacity": asset.weight_capacity,
        "length_inches": asset.length_inches,
        "width_inches": asset.width_inches,
        "height_inches": asset.height_inches,
        "door_width_inches": asset.door_width_inches,
        "door_height_inches": asset.door_height_inches,
        "weight_capacity_lbs": asset.weight_capacity_lbs,
        "pallet_capacity": asset.pallet_capacity,
        "volume_capacity_cuft": asset.volume_capacity_cuft,
        "temperature_min_f": asset.temperature_min_f,
        "temperature_max_f": asset.temperature_max_f,
        "capabilities": asset.capabilities,
        "operational_capabilities": asset.operational_capabilities,
        "reefer_capable": asset.reefer_capable,
        "hazmat_capable": asset.hazmat_capable,
        "liftgate": asset.liftgate,
        "pallet_jack": asset.pallet_jack,
        "straps": asset.straps,
        "e_track": asset.e_track,
        "team_capable": asset.team_capable,
        "temperature_controlled": asset.temperature_controlled,
        "high_value_capable": asset.high_value_capable,
        "oversized_capable": asset.oversized_capable,
        "ownership_type": asset.ownership_type,
        "owner": asset.owner,
        "lessor": asset.lessor,
        "lease_start": asset.lease_start,
        "lease_end": asset.lease_end,
        "ownership_notes": asset.ownership_notes,
        "ownership_cost": asset.ownership_cost,
        "dispatch_blocked": asset.dispatch_blocked,
    })
}

fn asset_create_audit_snapshot(asset: &AssetRecord) -> serde_json::Value {
    serde_json::json!({
        "id": asset.id,
        "unit_number": asset.unit_number,
        "asset_type": asset.asset_type,
        "status": asset.status,
        "status_reason": asset.status_reason,
        "ownership_type": asset.ownership_type,
        "owner": asset.owner,
        "lessor": asset.lessor,
        "lease_start": asset.lease_start,
        "lease_end": asset.lease_end,
        "ownership_notes": asset.ownership_notes,
        "ownership_cost": asset.ownership_cost,
        "equipment_class": asset.equipment_class,
        "dimensions": asset.dimensions,
        "weight_capacity": asset.weight_capacity,
        "length_inches": asset.length_inches,
        "width_inches": asset.width_inches,
        "height_inches": asset.height_inches,
        "door_width_inches": asset.door_width_inches,
        "door_height_inches": asset.door_height_inches,
        "weight_capacity_lbs": asset.weight_capacity_lbs,
        "pallet_capacity": asset.pallet_capacity,
        "volume_capacity_cuft": asset.volume_capacity_cuft,
        "temperature_min_f": asset.temperature_min_f,
        "temperature_max_f": asset.temperature_max_f,
        "operational_capabilities": asset.operational_capabilities,
        "reefer_capable": asset.reefer_capable,
        "hazmat_capable": asset.hazmat_capable,
        "liftgate": asset.liftgate,
        "pallet_jack": asset.pallet_jack,
        "straps": asset.straps,
        "e_track": asset.e_track,
        "team_capable": asset.team_capable,
        "temperature_controlled": asset.temperature_controlled,
        "high_value_capable": asset.high_value_capable,
        "oversized_capable": asset.oversized_capable,
        "terminal": asset.terminal,
        "home_base": asset.home_base,
        "yard": asset.yard,
        "operating_region": asset.operating_region,
        "current_location": asset.current_location,
        "assigned_driver": asset.assigned_driver,
        "assigned_carrier": asset.assigned_carrier,
        "current_load": asset.current_load,
        "next_planned_load": asset.next_planned_load,
        "available_now": asset.available_now,
        "available_after": asset.available_after,
        "out_of_service_reason": asset.out_of_service_reason,
        "maintenance_hold": asset.maintenance_hold,
        "compliance_hold": asset.compliance_hold,
        "dispatch_hold": asset.dispatch_hold,
        "location_confidence": asset.location_confidence,
        "last_known_location": asset.last_known_location,
        "dispatch_blocked": asset.dispatch_blocked,
    })
}

#[derive(Debug, Default, Eq, PartialEq)]
struct AssetDirectoryFilters {
    limit: i64,
    cursor: i64,
    sort: String,
    asset_type: Option<String>,
    status: Option<String>,
    equipment_type: Option<String>,
    terminal: Option<String>,
    operating_region: Option<String>,
    ownership_type: Option<String>,
    assigned_state: Option<String>,
    maintenance_due: Option<String>,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: Option<String>,
    out_of_service: bool,
    retired: bool,
}

impl AssetDirectoryFilters {
    fn from_query(query: AssetListQuery) -> Self {
        Self {
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
            sort: asset_sort_token(query.sort),
            asset_type: asset_filter_text(query.asset_type),
            status: asset_filter_text(query.status),
            equipment_type: asset_filter_text(query.equipment_type),
            terminal: asset_filter_text(query.terminal),
            operating_region: asset_filter_text(query.operating_region),
            ownership_type: query
                .ownership_type
                .and_then(|value| normalize_asset_ownership_type(Some(&value))),
            assigned_state: asset_assignment_filter(query.assigned_state),
            maintenance_due: asset_maintenance_filter(query.maintenance_due),
            expired_compliance: query.expired_compliance.unwrap_or(false),
            reefer_capable: query.reefer_capable.unwrap_or(false),
            hazmat_capable: query.hazmat_capable.unwrap_or(false),
            available_now: query.available_now.unwrap_or(false),
            maintenance_hold: query.maintenance_hold.unwrap_or(false),
            compliance_hold: query.compliance_hold.unwrap_or(false),
            dispatch_hold: query.dispatch_hold.unwrap_or(false),
            location_confidence: query
                .location_confidence
                .and_then(|value| normalize_asset_location_confidence(Some(&value))),
            out_of_service: query.out_of_service.unwrap_or(false),
            retired: query.retired.unwrap_or(false),
        }
    }
}

fn asset_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "unit_number_asc"
        | "unit_number_desc"
        | "status_asc"
        | "status_desc"
        | "asset_type_asc"
        | "asset_type_desc"
        | "terminal_asc"
        | "terminal_desc"
        | "maintenance_due_asc"
        | "maintenance_due_desc"
        | "inspection_date_asc"
        | "inspection_date_desc"
        | "last_movement_asc"
        | "last_movement_desc"
        | "owner_asc"
        | "owner_desc"
        | "updated_asc"
        | "updated_desc" => value.trim().to_string(),
        _ => "unit_number_asc".to_string(),
    }
}

fn asset_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn asset_assignment_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "assigned" | "unassigned" => Some(value),
        _ => None,
    }
}

fn asset_maintenance_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "due" | "overdue" | "clear" => Some(value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn asset_shell_route_is_auth_scoped_and_empty_until_storage_exists() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets).post(create_asset))"));
        assert!(source.contains("require_user"));
        assert!(source.contains("SEARCH_NETWORK"));
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("assets: Vec::new()"));
    }

    #[test]
    fn asset_list_query_bounds_page_size() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-5),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
    }

    #[test]
    fn asset_list_contract_exposes_directory_table_fields() {
        let source = include_str!("assets.rs");

        for field in [
            "unit_number",
            "asset_type",
            "status",
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "terminal",
            "home_base",
            "yard",
            "operating_region",
            "current_load",
            "next_planned_load",
            "available_now",
            "available_after",
            "out_of_service_reason",
            "maintenance_hold",
            "compliance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
            "equipment_type",
            "vin_or_serial",
            "plate",
            "compliance_flags",
            "maintenance_due",
            "last_inspection",
            "last_movement",
            "owner",
            "risk_flags",
            "updated_at",
            "plate_state",
            "make",
            "model",
            "year",
            "equipment_class",
            "dimensions",
            "weight_capacity",
            "capabilities",
            "ownership_type",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
        ] {
            assert!(source.contains(field), "missing asset field {field}");
        }
    }

    #[test]
    fn asset_directory_filters_accept_supported_contract_fields() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(25),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            terminal: Some("DFW".to_string()),
            operating_region: Some("south".to_string()),
            assigned_state: Some("assigned".to_string()),
            maintenance_due: Some("due".to_string()),
            expired_compliance: Some(true),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            available_now: Some(true),
            maintenance_hold: Some(true),
            compliance_hold: Some(true),
            dispatch_hold: Some(true),
            location_confidence: Some("telematics".to_string()),
            out_of_service: Some(true),
            retired: Some(true),
            ..Default::default()
        });

        assert_eq!(filters.asset_type.as_deref(), Some("tractor"));
        assert_eq!(filters.status.as_deref(), Some("available"));
        assert_eq!(filters.equipment_type.as_deref(), Some("53 dry van"));
        assert_eq!(filters.terminal.as_deref(), Some("DFW"));
        assert_eq!(filters.operating_region.as_deref(), Some("south"));
        assert_eq!(filters.assigned_state.as_deref(), Some("assigned"));
        assert_eq!(filters.maintenance_due.as_deref(), Some("due"));
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.maintenance_hold);
        assert!(filters.compliance_hold);
        assert!(filters.dispatch_hold);
        assert_eq!(filters.location_confidence.as_deref(), Some("telematics"));
        assert!(filters.out_of_service);
        assert!(filters.retired);
    }

    #[test]
    fn asset_directory_filters_reject_unsupported_tokens() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            assigned_state: Some("drop table".to_string()),
            maintenance_due: Some("soonish".to_string()),
            location_confidence: Some("carrier rumor".to_string()),
            terminal: Some("x".repeat(81)),
            operating_region: Some("x".repeat(81)),
            ..Default::default()
        });

        assert_eq!(filters.assigned_state, None);
        assert_eq!(filters.maintenance_due, None);
        assert_eq!(filters.location_confidence, None);
        assert_eq!(filters.terminal, None);
        assert_eq!(filters.operating_region, None);
    }

    #[test]
    fn asset_sort_and_cursor_contract_is_bounded() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            cursor: Some(20_000),
            sort: Some("updated_desc".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 10_000);
        assert_eq!(filters.sort, "updated_desc");

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-10),
            cursor: Some(-50),
            sort: Some("drop table".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
        assert_eq!(filters.cursor, 0);
        assert_eq!(filters.sort, "unit_number_asc");
    }

    #[test]
    fn asset_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets).post(create_asset))"));
        assert!(source.contains("AssetCreateRequest"));
        assert!(source.contains("validate_asset_create_request"));
        assert!(source.contains("asset_duplicate_unit_exists"));
        assert!(source.contains("write_asset_create_audit"));
        assert!(source.contains("asset_create_audit_failed"));
    }

    #[test]
    fn asset_create_validation_requires_required_fields_and_terminal_or_owner() {
        let empty = super::AssetCreateRequest::default();

        assert_eq!(
            super::validate_asset_create_request(&empty),
            Err("asset_unit_number_required")
        );

        let missing_scope = super::AssetCreateRequest {
            unit_number: Some(" TRK-100 ".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_create_request(&missing_scope),
            Err("asset_terminal_or_owner_required")
        );

        let valid = super::AssetCreateRequest {
            terminal: Some("DFW".to_string()),
            ..missing_scope
        };

        assert_eq!(super::validate_asset_create_request(&valid), Ok(()));
    }

    #[test]
    fn asset_create_duplicate_lookup_is_company_scoped_and_unit_normalized() {
        let sql = super::ASSET_DUPLICATE_UNIT_SQL.to_ascii_lowercase();

        assert!(sql.contains("from assets"));
        assert!(sql.contains("company_name = $1"));
        assert!(sql.contains("lower(trim(unit_number)) = lower(trim($2))"));
    }

    #[test]
    fn asset_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor_id = uuid::Uuid::from_u128(42);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "assets@saber.test".to_string(),
            display_name: "Asset Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let asset = super::AssetRecord {
            id: "00000000-0000-0000-0000-000000000777".to_string(),
            unit_number: "TRK-777".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            equipment_class: Some("sleeper".to_string()),
            ownership_type: Some("company_owned".to_string()),
            owner: Some("Fleet Ops".to_string()),
            ..Default::default()
        };

        let event = super::asset_create_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            Some("corr-assets-1"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.route, "POST /api/assets");
        assert_eq!(event.operation, "asset_created");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        assert_eq!(event.record_id.as_deref(), Some(asset.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-assets-1"));
        assert_eq!(event.filters["after"]["unit_number"], "TRK-777");
        assert_eq!(event.filters["after"]["terminal"], "DFW");
    }

    #[test]
    fn asset_create_storage_migration_defines_unique_company_unit_index() {
        let migration =
            include_str!("../../migrations/0069_assets_create.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists assets"));
        assert!(migration.contains("company_name text not null"));
        assert!(migration.contains("unit_number text not null"));
        assert!(migration.contains("assets_company_unit_number_unique_idx"));
        assert!(migration.contains("lower(trim(unit_number))"));
    }

    #[test]
    fn asset_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id\", patch(update_asset))"));
        assert!(source.contains("AssetUpdateRequest"));
        assert!(source.contains("fetch_asset_record"));
        assert!(source.contains("asset_update_changes"));
        assert!(source.contains("write_asset_update_audit"));
        assert!(source.contains("asset_update_audit_failed"));
        assert!(source.contains("company_name = $2"));
    }

    #[test]
    fn asset_update_validation_requires_at_least_one_controlled_field() {
        let empty = super::AssetUpdateRequest::default();

        assert_eq!(
            super::validate_asset_update_request(&empty),
            Err("asset_update_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("assigned".to_string()),
            ownership_notes: Some("PM due".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_update_changes_record_every_changed_field() {
        let before = super::AssetRecord {
            id: "asset-77".to_string(),
            unit_number: "TRK-77".to_string(),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ownership_type: Some("company_owned".to_string()),
            capabilities: Some("dry_van".to_string()),
            ownership_notes: Some("ready".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_type: Some("leased".to_string()),
            capabilities: Some("reefer hazmat".to_string()),
            ownership_notes: Some("PM due".to_string()),
            assigned_driver: Some("Driver B".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "status",
            "terminal",
            "ownership_type",
            "capabilities",
            "ownership_notes",
            "assigned_driver",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing changed field {field}"
            );
        }
    }

    #[test]
    fn asset_update_audit_event_records_changed_fields() {
        let actor_id = uuid::Uuid::from_u128(43);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-editor@saber.test".to_string(),
            display_name: "Asset Editor".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-88".to_string(),
            unit_number: "TRK-88".to_string(),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ownership_notes: Some("ready".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("out_of_service".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_notes: Some("tire issue".to_string()),
            ..before.clone()
        };
        let changes = super::asset_update_changes(&before, &after);

        let event = super::asset_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-assets-edit"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.route, "PATCH /api/assets/:id");
        assert_eq!(event.operation, "asset_updated");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        assert_eq!(event.record_id.as_deref(), Some("asset-88"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-assets-edit"));
        assert_eq!(event.filters["changes"]["status"]["before"], "available");
        assert_eq!(
            event.filters["changes"]["status"]["after"],
            "out_of_service"
        );
        assert_eq!(
            event.filters["changes"]["ownership_notes"]["after"],
            "tire issue"
        );
    }

    #[test]
    fn asset_edit_storage_migration_adds_profile_ownership_assignment_fields() {
        let migration = include_str!("../../migrations/0070_assets_edit_profile_fields.sql")
            .to_ascii_lowercase();

        for column in [
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "current_load",
            "equipment_type",
            "vin_or_serial",
            "plate_state",
            "capabilities",
            "ownership_cost",
        ] {
            assert!(
                migration.contains(column),
                "missing migration column {column}"
            );
        }
    }

    #[test]
    fn asset_ownership_model_normalizes_supported_types() {
        for (input, expected) in [
            ("owned", "owned"),
            ("leased", "leased"),
            ("carrier-owned", "carrier_owned"),
            ("customer owned", "customer_owned"),
            ("rented", "rented"),
            ("unknown", "unknown"),
        ] {
            assert_eq!(
                super::normalize_asset_ownership_type(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert!(super::normalize_asset_ownership_type(Some("borrowed")).is_none());
    }

    #[test]
    fn asset_ownership_model_validates_lease_dates() {
        let valid = super::AssetCreateRequest {
            unit_number: Some("TRL-LEASE".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("leased".to_string()),
            equipment_class: Some("trailer".to_string()),
            terminal: Some("DFW".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease reviewed".to_string()),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&valid), Ok(()));

        let invalid_order = super::AssetUpdateRequest {
            lease_start: Some("2026-12-31".to_string()),
            lease_end: Some("2026-01-01".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&invalid_order),
            Err("asset_lease_end_before_start")
        );

        let invalid_type = super::AssetUpdateRequest {
            ownership_type: Some("borrowed".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&invalid_type),
            Err("invalid_asset_ownership_type")
        );
    }

    #[test]
    fn asset_ownership_financial_fields_are_permission_gated() {
        let mut asset = super::AssetRecord {
            id: "asset-own-1".to_string(),
            unit_number: "OWN-1".to_string(),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..Default::default()
        };
        let readonly = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(55),
            email: "readonly@saber.test".to_string(),
            display_name: "Read Only".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };

        super::redact_asset_ownership_financials(&mut asset, &readonly);
        assert_eq!(asset.ownership_cost, None);

        asset.ownership_cost = Some("1250.00 monthly".to_string());
        let finance = crate::api::auth::AuthUser {
            permissions: vec!["assets.cost".to_string()],
            ..readonly
        };

        super::redact_asset_ownership_financials(&mut asset, &finance);
        assert_eq!(asset.ownership_cost.as_deref(), Some("1250.00 monthly"));
    }

    #[test]
    fn asset_ownership_audit_records_owner_lessor_lease_and_notes_changes() {
        let before = super::AssetRecord {
            id: "asset-own-2".to_string(),
            unit_number: "OWN-2".to_string(),
            ownership_type: Some("owned".to_string()),
            owner: Some("Fleet Ops".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            ownership_type: Some("leased".to_string()),
            owner: Some("Asset Desk".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease signed".to_string()),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "ownership_type",
            "owner",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing changed ownership field {field}"
            );
        }
    }

    #[test]
    fn asset_ownership_migration_adds_full_model_and_indexes() {
        let migration =
            include_str!("../../migrations/0185_asset_ownership_model.sql").to_ascii_lowercase();

        for token in [
            "owned",
            "leased",
            "carrier_owned",
            "customer_owned",
            "rented",
            "unknown",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
            "assets_company_ownership_type_idx",
            "assets_company_owner_idx",
            "assets_company_lessor_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_terminal_home_base_fields_validate_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TERM-100".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let update = super::AssetUpdateRequest {
            terminal: Some("ATL".to_string()),
            home_base: Some("Atlanta".to_string()),
            yard: Some("Door 7".to_string()),
            operating_region: Some("Southeast".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_terminal_home_base_audit_records_dispatch_location_changes() {
        let before = super::AssetRecord {
            id: "asset-terminal-1".to_string(),
            unit_number: "TERM-1".to_string(),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            terminal: Some("ATL".to_string()),
            home_base: Some("Atlanta".to_string()),
            yard: Some("Door 7".to_string()),
            operating_region: Some("Southeast".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in ["terminal", "home_base", "yard", "operating_region"] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing terminal/home-base changed field {field}"
            );
        }
    }

    #[test]
    fn asset_terminal_home_base_migration_adds_fields_and_indexes() {
        let migration =
            include_str!("../../migrations/0187_asset_terminal_home_base.sql").to_ascii_lowercase();

        for token in [
            "home_base",
            "yard",
            "operating_region",
            "assets_company_home_base_idx",
            "assets_company_yard_idx",
            "assets_company_operating_region_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_availability_model_validates_payloads_and_filters() {
        let create = super::AssetCreateRequest {
            unit_number: Some("AVL-100".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            current_load: Some("LD-100".to_string()),
            next_planned_load: Some("LD-200".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("GPS".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));
        assert_eq!(
            super::normalize_asset_location_confidence(create.location_confidence.as_deref())
                .as_deref(),
            Some("gps")
        );

        let invalid_confidence = super::AssetUpdateRequest {
            location_confidence: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid_confidence),
            Err("invalid_asset_location_confidence")
        );

        let invalid_after = super::AssetUpdateRequest {
            available_after: Some("tomorrow morning".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid_after),
            Err("asset_available_after_invalid")
        );

        let blocked_create_assignment = super::AssetCreateRequest {
            unit_number: Some("AVL-BLOCK".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            current_load: Some("LD-BLOCK".to_string()),
            maintenance_hold: Some(true),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_create_request(&blocked_create_assignment),
            Err("asset_assignment_availability_blocked")
        );
    }

    #[test]
    fn asset_availability_audit_records_state_changes() {
        let before = super::AssetRecord {
            id: "asset-avl-1".to_string(),
            unit_number: "AVL-1".to_string(),
            available_now: Some(true),
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("manual".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: Some("LD-400".to_string()),
            next_planned_load: Some("LD-500".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-07T12:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Fort Worth, TX".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "current_load",
            "next_planned_load",
            "available_now",
            "available_after",
            "out_of_service_reason",
            "maintenance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing availability changed field {field}"
            );
        }
    }

    #[test]
    fn asset_availability_migration_adds_fields_and_indexes() {
        let migration =
            include_str!("../../migrations/0190_asset_availability_model.sql").to_ascii_lowercase();

        for token in [
            "available_now",
            "available_after",
            "next_planned_load",
            "out_of_service_reason",
            "maintenance_hold",
            "compliance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
            "assets_company_available_now_idx",
            "assets_company_available_after_idx",
            "assets_company_current_load_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_assignment_routes_are_registered_and_contract_scoped() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id/assignments\", get(list_asset_assignments).post(create_asset_assignment))"));
        assert!(source.contains("AssetAssignmentCreateRequest"));
        assert!(source.contains("fetch_asset_assignments"));
        assert!(source.contains("write_asset_assignment_audit"));
        assert!(source.contains("asset_assignment_audit_failed"));
        assert!(source.contains("POST /api/assets/:id/assignments"));
    }

    #[test]
    fn asset_assignment_workflow_validates_targets_and_blockers() {
        for (assignment_type, request) in [
            (
                "load",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("load".to_string()),
                    load_id: Some("LD-1".to_string()),
                    ..Default::default()
                },
            ),
            (
                "driver",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("driver".to_string()),
                    driver: Some("R. Driver".to_string()),
                    ..Default::default()
                },
            ),
            (
                "carrier",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("carrier".to_string()),
                    carrier: Some("Blue Line".to_string()),
                    ..Default::default()
                },
            ),
            (
                "terminal",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("terminal".to_string()),
                    terminal: Some("DFW".to_string()),
                    ..Default::default()
                },
            ),
            (
                "yard",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("yard".to_string()),
                    yard: Some("Door 7".to_string()),
                    ..Default::default()
                },
            ),
        ] {
            assert_eq!(
                super::normalize_asset_assignment_type(Some(assignment_type)).as_deref(),
                Some(assignment_type)
            );
            assert_eq!(
                super::validate_asset_assignment_create_request(&request),
                Ok(())
            );
        }

        let missing_load = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_assignment_create_request(&missing_load),
            Err("asset_assignment_load_required")
        );

        let blocked = super::AssetRecord {
            id: "asset-assign-blocked".to_string(),
            unit_number: "BLK-1".to_string(),
            status: Some("maintenance".to_string()),
            status_reason: Some("PM".to_string()),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("driver".to_string()),
            driver: Some("R. Driver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&blocked, &request),
            Err("asset_assignment_status_blocked")
        );

        let held = super::AssetRecord {
            status: Some("available".to_string()),
            maintenance_hold: Some(true),
            ..blocked.clone()
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&held, &request),
            Err("asset_assignment_availability_blocked")
        );

        let capability_blocked = super::AssetRecord {
            status: Some("available".to_string()),
            maintenance_hold: Some(false),
            hazmat_capable: Some(false),
            ..blocked
        };
        let hazmat_request = super::AssetAssignmentCreateRequest {
            hazmat_required: Some(true),
            ..request
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&capability_blocked, &hazmat_request),
            Err("asset_missing_hazmat_capability")
        );
    }

    #[test]
    fn asset_assignment_audit_records_route_assignment_and_changes() {
        let actor_id = uuid::Uuid::from_u128(61);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-dispatch@saber.test".to_string(),
            display_name: "Asset Dispatch".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-assign-1".to_string(),
            unit_number: "ASN-1".to_string(),
            status: Some("available".to_string()),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: Some("LD-77".to_string()),
            available_now: Some(false),
            ..before.clone()
        };
        let assignment = super::AssetAssignmentRecord {
            id: "assignment-1".to_string(),
            asset_id: before.id.clone(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-77".to_string()),
            status: Some("active".to_string()),
            reason: Some("Dispatch tendered".to_string()),
            assigned_at: Some("2026-06-05T10:00:00Z".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            created_by: Some(actor.email.clone()),
            load_href: Some("/loads?selected_id=LD-77".to_string()),
            tracking_href: Some("/tracking?load=LD-77".to_string()),
            ..Default::default()
        };

        let event = super::asset_assignment_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &assignment,
            Some("corr-assign"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "POST /api/assets/:id/assignments");
        assert_eq!(event.operation, "asset_assigned");
        assert_eq!(event.filters["assignment"]["assignment_type"], "load");
        assert_eq!(event.filters["assignment"]["load_id"], "LD-77");
        assert_eq!(
            event.filters["assignment"]["load_href"],
            "/loads?selected_id=LD-77"
        );
        assert_eq!(
            event.filters["assignment"]["tracking_href"],
            "/tracking?load=LD-77"
        );
        assert_eq!(event.filters["changes"]["current_load"]["after"], "LD-77");
        assert_eq!(event.filters["changes"]["available_now"]["after"], "false");
    }

    #[test]
    fn asset_assignment_history_contract_returns_links_and_history_fields() {
        let source = include_str!("assets.rs");

        for token in [
            "assigned_at::text as assigned_at",
            "ended_at::text as ended_at",
            "created_by",
            "reason",
            "status",
            "load_href",
            "tracking_href",
            "order by assigned_at desc",
            "GET /api/assets/:id/assignments",
        ] {
            assert!(source.contains(token), "missing history token {token}");
        }
    }

    #[test]
    fn asset_assignment_migration_adds_workflow_table_and_indexes() {
        let migration = include_str!("../../migrations/0192_asset_assignment_workflow.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_assignments",
            "assignment_type",
            "load_id",
            "driver",
            "carrier",
            "terminal",
            "yard",
            "assigned_at",
            "assets_assignment_company_asset_idx",
            "assets_assignment_company_load_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_unassignment_route_requires_reason_and_preserves_history() {
        let source = include_str!("assets.rs");

        assert!(source.contains(
            ".route(\"/:id/assignments/:assignment_id\", patch(unassign_asset_assignment))"
        ));
        assert!(source.contains("AssetUnassignmentRequest"));
        assert!(source.contains("asset_unassignment_reason_required"));
        assert!(source.contains("status = 'ended'"));
        assert!(source.contains("ended_at = coalesce(ended_at, now())"));
        assert!(source.contains("PATCH /api/assets/:id/assignments/:assignment_id"));

        let active = super::AssetAssignmentRecord {
            status: Some("active".to_string()),
            ..Default::default()
        };
        assert!(active.status.as_deref() == Some("active"));
    }

    #[test]
    fn asset_unassignment_clears_matching_assignment_fields_only() {
        let source = include_str!("assets.rs");

        for token in [
            "current_load = case",
            "assigned_driver = case",
            "assigned_carrier = case",
            "terminal = case",
            "yard = case",
            "is not distinct from",
            "available_now = case",
            "not coalesce(maintenance_hold, false)",
        ] {
            assert!(source.contains(token), "missing clear token {token}");
        }
    }

    #[test]
    fn asset_unassignment_audit_records_route_assignment_and_changes() {
        let actor_id = uuid::Uuid::from_u128(62);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-release@saber.test".to_string(),
            display_name: "Asset Release".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-unassign-1".to_string(),
            unit_number: "UNASN-1".to_string(),
            current_load: Some("LD-88".to_string()),
            available_now: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: None,
            available_now: Some(true),
            ..before.clone()
        };
        let assignment = super::AssetAssignmentRecord {
            id: "assignment-88".to_string(),
            asset_id: before.id.clone(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-88".to_string()),
            status: Some("ended".to_string()),
            reason: Some("Load delivered".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            ..Default::default()
        };

        let event = super::asset_unassignment_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &assignment,
            Some("corr-unassign"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(
            event.route,
            "PATCH /api/assets/:id/assignments/:assignment_id"
        );
        assert_eq!(event.operation, "asset_unassigned");
        assert_eq!(event.filters["assignment"]["status"], "ended");
        assert_eq!(event.filters["assignment"]["reason"], "Load delivered");
        assert_eq!(event.filters["changes"]["current_load"]["before"], "LD-88");
        assert_eq!(event.filters["changes"]["available_now"]["after"], "true");
    }

    #[test]
    fn asset_maintenance_summary_route_contract_joins_availability() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id/maintenance\", get(get_asset_maintenance_summary))"));
        assert!(source.contains("AssetMaintenanceSummaryRecord"));
        assert!(source.contains("asset_maintenance_summary_lookup_failed"));
        assert!(source.contains("left join asset_maintenance_summaries"));
        assert!(source.contains("availability_status"));
        assert!(source.contains("maintenance_due"));
        assert!(source.contains("maintenance_overdue"));

        for field in [
            "pm_schedule",
            "next_service_due",
            "last_service_date",
            "mileage",
            "engine_hours",
            "open_issues",
            "repair_orders",
            "shop_vendor",
            "estimated_return_to_service",
            "documents",
            "maintenance_hold",
            "available_now",
        ] {
            assert!(source.contains(field), "missing maintenance field {field}");
        }
    }

    #[test]
    fn asset_maintenance_summary_migration_adds_table_and_indexes() {
        let migration = include_str!("../../migrations/0211_asset_maintenance_summary.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_maintenance_summaries",
            "maintenance_status",
            "pm_schedule",
            "next_service_due",
            "last_service_date",
            "mileage",
            "engine_hours",
            "open_issues",
            "repair_orders",
            "shop_vendor",
            "estimated_return_to_service",
            "documents",
            "asset_maintenance_summary_company_asset_idx",
            "asset_maintenance_summary_company_due_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_pm_schedule_validates_intervals_and_dates() {
        let valid = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            interval_days: Some(90),
            interval_miles: Some(25_000),
            interval_engine_hours: Some(500),
            interval_reefer_hours: Some(300),
            last_service_date: Some("2026-03-01".to_string()),
            last_service_mileage: Some(100_000),
            last_service_engine_hours: Some(4_500),
            last_service_reefer_hours: Some(900),
            current_mileage: Some(124_500),
            current_engine_hours: Some(4_980),
            current_reefer_hours: Some(1_180),
            reminder_lead_days: Some(14),
            reminder_lead_miles: Some(1_000),
            reminder_lead_engine_hours: Some(50),
            reminder_lead_reefer_hours: Some(25),
            task_queue: Some("maintenance".to_string()),
            notes: Some("Quarterly PM".to_string()),
        };

        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&valid),
            Ok(())
        );

        let missing_interval = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&missing_interval),
            Err("asset_pm_schedule_interval_required")
        );

        let invalid_meter = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            interval_miles: Some(25_000),
            current_mileage: Some(-1),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&invalid_meter),
            Err("asset_pm_schedule_meter_invalid")
        );

        let invalid_date = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            last_service_date: Some("next quarter".to_string()),
            ..valid
        };
        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&invalid_date),
            Err("asset_pm_schedule_last_service_date_invalid")
        );
    }

    #[test]
    fn asset_pm_schedule_calculates_due_soon_and_overdue_states() {
        let schedule = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            interval_days: Some(90),
            interval_miles: Some(25_000),
            interval_engine_hours: Some(500),
            interval_reefer_hours: Some(300),
            last_service_date: Some("2026-03-01".to_string()),
            last_service_mileage: Some(100_000),
            last_service_engine_hours: Some(4_500),
            last_service_reefer_hours: Some(900),
            current_mileage: Some(124_250),
            current_engine_hours: Some(4_990),
            current_reefer_hours: Some(1_205),
            reminder_lead_days: Some(14),
            reminder_lead_miles: Some(1_000),
            reminder_lead_engine_hours: Some(25),
            reminder_lead_reefer_hours: Some(25),
            ..Default::default()
        };

        let computed = super::compute_asset_preventive_maintenance_schedule_on(
            &schedule,
            chrono::NaiveDate::from_ymd_opt(2026, 5, 20).unwrap(),
        );

        assert_eq!(computed.due_state, "overdue");
        assert_eq!(computed.next_service_due.as_deref(), Some("2026-05-30"));
        assert_eq!(computed.next_service_mileage, Some(125_000));
        assert_eq!(computed.next_service_engine_hours, Some(5_000));
        assert_eq!(computed.next_service_reefer_hours, Some(1_200));
        assert!(computed
            .reminders
            .iter()
            .any(|reminder| reminder.trigger == "reefer_hours" && reminder.state == "overdue"));
        assert!(computed
            .reminders
            .iter()
            .any(|reminder| reminder.trigger == "date" && reminder.state == "due_soon"));
    }

    #[test]
    fn asset_pm_schedule_audit_records_schedule_and_reminders() {
        let actor_id = uuid::Uuid::from_u128(65);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let asset = super::AssetRecord {
            id: "asset-pm-1".to_string(),
            unit_number: "PM-1".to_string(),
            ..Default::default()
        };
        let schedule = super::AssetPreventiveMaintenanceScheduleRecord {
            id: "schedule-1".to_string(),
            asset_id: asset.id.clone(),
            schedule_name: "A Service".to_string(),
            interval_days: Some(90),
            interval_miles: Some(25_000),
            due_state: "due_soon".to_string(),
            task_route: Some("/tasks?source=asset_pm_schedule&related=asset-pm-1".to_string()),
            updated_by: Some(actor.email.clone()),
            ..Default::default()
        };
        let reminders = vec![super::AssetPreventiveMaintenanceReminder {
            trigger: "mileage".to_string(),
            state: "due_soon".to_string(),
            due_at: None,
            route: "/tasks?source=asset_pm_schedule".to_string(),
        }];

        let event = super::asset_preventive_maintenance_schedule_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            &schedule,
            &reminders,
            Some("corr-pm"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "PUT /api/assets/:id/maintenance-schedule");
        assert_eq!(event.operation, "asset_pm_schedule_updated");
        assert_eq!(event.filters["schedule"]["schedule_name"], "A Service");
        assert_eq!(event.filters["schedule"]["due_state"], "due_soon");
        assert_eq!(event.filters["reminders"][0]["trigger"], "mileage");
    }

    #[test]
    fn asset_pm_schedule_migration_adds_schedule_table_and_indexes() {
        let migration =
            include_str!("../../migrations/0215_asset_preventive_maintenance_schedules.sql")
                .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_preventive_maintenance_schedules",
            "interval_days",
            "interval_miles",
            "interval_engine_hours",
            "interval_reefer_hours",
            "due_state",
            "task_route",
            "asset_pm_schedule_company_asset_idx",
            "asset_pm_schedule_company_due_idx",
            "asset_pm_schedule_company_reefer_hours_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_pm_schedule_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/maintenance-schedule""#));
        assert!(source.contains("put(update_asset_preventive_maintenance_schedule)"));
    }

    #[test]
    fn asset_maintenance_documents_validate_supported_document_types() {
        let request = super::AssetMaintenanceDocumentsUpdateRequest {
            documents: vec![super::AssetMaintenanceDocumentLinkRequest {
                document_id: Some("00000000-0000-4000-8000-000000000201".to_string()),
                document_type: Some("repair order".to_string()),
                repair_order_number: Some("RO-1024".to_string()),
                vendor: Some("Dallas Fleet Shop".to_string()),
                ..Default::default()
            }],
            reason: Some("Packet updated".to_string()),
        };

        assert_eq!(
            super::validate_asset_maintenance_documents_request(&request),
            Ok(())
        );
        assert_eq!(
            super::normalize_asset_maintenance_document_type(Some("inspection-forms")).as_deref(),
            Some("inspection_form")
        );
        assert_eq!(
            super::normalize_asset_maintenance_document_type(Some("invoice")).as_deref(),
            Some("maintenance_invoice")
        );

        let invalid_type = super::AssetMaintenanceDocumentsUpdateRequest {
            documents: vec![super::AssetMaintenanceDocumentLinkRequest {
                document_id: Some("00000000-0000-4000-8000-000000000201".to_string()),
                document_type: Some("contract".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_documents_request(&invalid_type),
            Err("asset_maintenance_document_type_invalid")
        );
    }

    #[test]
    fn asset_maintenance_documents_surface_blocked_scan_states() {
        let pending = super::AssetMaintenanceDocumentCandidate {
            id: "doc-1".to_string(),
            document_type: "repair_order".to_string(),
            file_name: Some("ro.pdf".to_string()),
            status: Some("uploaded".to_string()),
            virus_scan_status: Some("pending".to_string()),
        };
        let infected = super::AssetMaintenanceDocumentCandidate {
            virus_scan_status: Some("infected".to_string()),
            ..pending.clone()
        };
        let legal_hold = super::AssetMaintenanceDocumentCandidate {
            status: Some("legal_hold".to_string()),
            virus_scan_status: Some("clean".to_string()),
            ..pending
        };

        assert_eq!(
            super::asset_maintenance_document_blocked_state(&infected).as_deref(),
            Some("scan_failed")
        );
        assert_eq!(
            super::asset_maintenance_document_blocked_state(&legal_hold).as_deref(),
            Some("legal_hold")
        );
    }

    #[test]
    fn asset_maintenance_documents_restrict_invoice_metadata_without_accounting_permission() {
        let viewer = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(66),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "search.documents".to_string()],
        };
        let accountant = crate::api::auth::AuthUser {
            permissions: vec![
                "search.network".to_string(),
                "search.documents".to_string(),
                "search.accounting".to_string(),
            ],
            ..viewer.clone()
        };

        assert!(!super::asset_maintenance_document_visible_to_user(
            "maintenance_invoice",
            &viewer
        ));
        assert!(super::asset_maintenance_document_visible_to_user(
            "maintenance_invoice",
            &accountant
        ));
        assert!(super::asset_maintenance_document_visible_to_user(
            "repair_order",
            &viewer
        ));
    }

    #[test]
    fn asset_maintenance_documents_audit_records_document_links() {
        let actor_id = uuid::Uuid::from_u128(67);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "search.documents".to_string()],
        };
        let asset = super::AssetRecord {
            id: "asset-doc-1".to_string(),
            unit_number: "DOC-1".to_string(),
            ..Default::default()
        };
        let documents = vec![super::AssetMaintenanceDocumentRecord {
            id: "asset-doc-link-1".to_string(),
            asset_id: asset.id.clone(),
            document_id: "doc-1".to_string(),
            document_type: "repair_order".to_string(),
            file_name: Some("ro.pdf".to_string()),
            document_status: Some("approved".to_string()),
            virus_scan_status: Some("clean".to_string()),
            repair_order_number: Some("RO-1024".to_string()),
            vendor: Some("Dallas Fleet Shop".to_string()),
            linked_by: Some(actor.email.clone()),
            ..Default::default()
        }];

        let event = super::asset_maintenance_documents_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            &documents,
            Some("Packet updated"),
            Some("corr-docs"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "PUT /api/assets/:id/maintenance-documents");
        assert_eq!(event.operation, "asset_maintenance_documents_updated");
        assert_eq!(event.filters["document_count"], 1);
        assert_eq!(
            event.filters["documents"][0]["document_type"],
            "repair_order"
        );
        assert_eq!(
            event.filters["documents"][0]["repair_order_number"],
            "RO-1024"
        );
    }

    #[test]
    fn asset_maintenance_documents_migration_adds_link_table_and_indexes() {
        let migration = include_str!("../../migrations/0217_asset_maintenance_documents.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_maintenance_documents",
            "repair_order",
            "maintenance_invoice",
            "inspection_form",
            "vendor_document",
            "asset_maintenance_documents_company_asset_document_idx",
            "asset_maintenance_documents_company_repair_order_idx",
            "asset_maintenance_documents_company_invoice_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_documents_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/maintenance-documents""#));
        assert!(source.contains(
            "get(list_asset_maintenance_documents).put(update_asset_maintenance_documents)"
        ));
    }

    #[test]
    fn asset_compliance_summary_route_contract_joins_availability() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/compliance""#));
        assert!(source.contains("get(get_asset_compliance_summary)"));
        assert!(source.contains("AssetComplianceSummaryRecord"));
        assert!(source.contains("asset_compliance_summary_lookup_failed"));
        assert!(source.contains("left join asset_compliance_summaries"));
        assert!(source.contains("registration_expires_at"));
        assert!(source.contains("annual_inspection_expires_at"));
        assert!(source.contains("hazmat_cert_expires_at"));
        assert!(source.contains("reefer_calibration_expires_at"));
        assert!(source.contains("temperature_validation_expires_at"));
        assert!(source.contains("tire_brake_inspection_expires_at"));
        assert!(source.contains("availability_status"));
        assert!(source.contains("compliance_hold_reason"));
    }

    #[test]
    fn asset_compliance_summary_migration_adds_table_and_indexes() {
        let migration =
            include_str!("../../migrations/0218_asset_compliance_summary.sql").to_ascii_lowercase();

        for token in [
            "create table if not exists asset_compliance_summaries",
            "registration_status",
            "annual_inspection_status",
            "insurance_status",
            "lease_agreement_status",
            "ifta_status",
            "permits_status",
            "hazmat_cert_status",
            "reefer_calibration_status",
            "temperature_validation_status",
            "tire_brake_inspection_status",
            "dot_inspection_history",
            "compliance_hold_reason",
            "asset_compliance_summary_company_asset_idx",
            "asset_compliance_summary_company_due_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_compliance_update_validates_status_dates_and_hold_reason() {
        let valid = super::AssetComplianceSummaryUpdateRequest {
            compliance_status: Some("hold".to_string()),
            registration_status: Some("active".to_string()),
            registration_expires_at: Some("2027-06-01".to_string()),
            annual_inspection_status: Some("due soon".to_string()),
            annual_inspection_expires_at: Some("2026-06-20".to_string()),
            compliance_hold: Some(true),
            compliance_hold_reason: Some("Annual inspection review pending".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_compliance_summary_update_request(&valid),
            Ok(())
        );
        assert!(super::asset_compliance_update_requires_hold_reason(&valid));
        assert_eq!(
            super::normalize_asset_compliance_item_status(Some("due-soon")).as_deref(),
            Some("expiring")
        );

        let invalid_status = super::AssetComplianceSummaryUpdateRequest {
            registration_status: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_compliance_summary_update_request(&invalid_status),
            Err("asset_compliance_item_status_invalid")
        );

        let invalid_date = super::AssetComplianceSummaryUpdateRequest {
            registration_expires_at: Some("next year".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_compliance_summary_update_request(&invalid_date),
            Err("asset_compliance_date_invalid")
        );
    }

    #[test]
    fn asset_compliance_update_calculates_expired_and_expiring_counts() {
        let request = super::AssetComplianceSummaryUpdateRequest {
            registration_status: Some("active".to_string()),
            annual_inspection_status: Some("expiring".to_string()),
            insurance_status: Some("expired".to_string()),
            compliance_hold: Some(false),
            ..Default::default()
        };

        let computed = super::compute_asset_compliance_summary(&request, None);

        assert_eq!(computed.status, "expired");
        assert_eq!(computed.expired_items, 1);
        assert_eq!(computed.expiring_items, 1);
        assert!(computed.compliance_due);
        assert!(computed.compliance_expired);
    }

    #[test]
    fn asset_compliance_update_audit_records_changed_fields_and_asset_hold() {
        let actor_id = uuid::Uuid::from_u128(68);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "compliance@saber.test".to_string(),
            display_name: "Compliance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before_asset = super::AssetRecord {
            id: "asset-comp-1".to_string(),
            unit_number: "COMP-1".to_string(),
            compliance_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after_asset = super::AssetRecord {
            compliance_hold: Some(true),
            available_now: Some(false),
            status_reason: Some("Annual inspection review pending".to_string()),
            ..before_asset.clone()
        };
        let before = super::AssetComplianceSummaryRecord {
            asset_id: before_asset.id.clone(),
            unit_number: before_asset.unit_number.clone(),
            compliance_status: Some("clear".to_string()),
            ..Default::default()
        };
        let after = super::AssetComplianceSummaryRecord {
            compliance_status: Some("hold".to_string()),
            annual_inspection_status: Some("expiring".to_string()),
            compliance_hold_reason: Some("Annual inspection review pending".to_string()),
            compliance_hold: Some(true),
            ..before.clone()
        };
        let changed_fields = vec![
            "compliance_status".to_string(),
            "annual_inspection_status".to_string(),
            "compliance_hold".to_string(),
            "compliance_hold_reason".to_string(),
        ];

        let event = super::asset_compliance_update_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &before_asset,
            &after_asset,
            &changed_fields,
            Some("corr-comp"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "PUT /api/assets/:id/compliance");
        assert_eq!(event.operation, "asset_compliance_updated");
        assert_eq!(event.filters["after"]["compliance_status"], "hold");
        assert_eq!(event.filters["changed_fields"][0], "compliance_status");
        assert_eq!(
            event.filters["asset_changes"]["compliance_hold"]["after"],
            "true"
        );
    }

    #[test]
    fn asset_compliance_update_migration_adds_document_link_columns() {
        let migration = include_str!("../../migrations/0221_asset_compliance_update_workflow.sql")
            .to_ascii_lowercase();

        for token in [
            "alter table asset_compliance_summaries",
            "registration_document_id",
            "annual_inspection_document_id",
            "insurance_document_id",
            "lease_agreement_document_id",
            "hazmat_cert_document_id",
            "temperature_validation_document_id",
            "asset_compliance_summary_company_registration_document_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_compliance_update_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/compliance""#));
        assert!(source
            .contains("get(get_asset_compliance_summary).put(update_asset_compliance_summary)"));
    }

    #[test]
    fn asset_compliance_alerts_calculate_due_expired_and_task_keys() {
        let summary = super::AssetComplianceSummaryRecord {
            asset_id: uuid::Uuid::from_u128(70).to_string(),
            unit_number: "COMP-ALERT-1".to_string(),
            registration_status: Some("active".to_string()),
            registration_expires_at: Some("2026-06-20".to_string()),
            annual_inspection_status: Some("expired".to_string()),
            annual_inspection_expires_at: Some("2026-06-01".to_string()),
            insurance_status: Some("active".to_string()),
            insurance_expires_at: Some("2026-12-01".to_string()),
            ..Default::default()
        };

        let alerts = super::asset_compliance_expiration_alerts_for_summary(
            &summary,
            chrono::NaiveDate::from_ymd_opt(2026, 6, 5).unwrap(),
            30,
        );

        assert_eq!(alerts.len(), 2);
        assert_eq!(alerts[0].state, "expired");
        assert_eq!(
            alerts[0].source_record_ref,
            "asset_compliance:COMP-ALERT-1:annual_inspection"
        );
        assert_eq!(alerts[0].priority, "high");
        assert_eq!(alerts[1].state, "expiring");
        assert_eq!(
            alerts[1].source_record_ref,
            "asset_compliance:COMP-ALERT-1:registration"
        );
        assert_eq!(alerts[1].queue, "compliance");
    }

    #[test]
    fn asset_compliance_alert_sync_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/compliance/alerts/sync""#));
        assert!(source.contains("sync_asset_compliance_expiration_alerts"));
        assert!(source.contains("asset_compliance_alert_duplicate_suppressed"));
        assert!(source.contains("asset_compliance_alerts_synced"));
    }

    #[test]
    fn asset_compliance_alert_migration_adds_policy_and_indexes() {
        let migration =
            include_str!("../../migrations/0224_asset_compliance_expiration_alerts.sql")
                .to_ascii_lowercase();

        for token in [
            "asset_compliance_alert_days_before",
            "asset_compliance_alerts_last_synced_at",
            "asset_compliance_alerts_synced_by",
            "tasks_asset_compliance_alert_dedupe_idx",
            "asset_compliance_summary_company_alert_scan_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_document_library_classifies_supported_types_and_sensitive_gate() {
        let supported = [
            ("registration", "registration", false),
            ("insurance", "insurance", true),
            ("inspection", "inspection", false),
            ("lease", "lease", true),
            ("maintenance invoice", "maintenance_invoice", true),
            ("repair-order", "repair_order", false),
            ("photos", "photo", false),
            ("reefer cert", "reefer_cert", false),
            ("permit", "permit", false),
            ("accident document", "accident_document", true),
            ("claim document", "claim_document", true),
        ];

        for (raw, expected_type, expected_sensitive) in supported {
            let classification = super::asset_document_classification(raw).unwrap();
            assert_eq!(classification.document_type, expected_type);
            assert_eq!(classification.sensitive, expected_sensitive);
        }

        assert_eq!(
            super::asset_document_classification("unicorn").unwrap_err(),
            "unsupported_asset_document_type"
        );
    }

    #[test]
    fn asset_document_library_redacts_sensitive_metadata_without_permission() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(71),
            email: "dispatcher@saber.test".to_string(),
            display_name: "Dispatcher".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let permitted = crate::api::auth::AuthUser {
            permissions: vec!["assets.documents.sensitive".to_string()],
            ..user.clone()
        };
        let row = super::AssetDocumentRow {
            id: uuid::Uuid::from_u128(72),
            asset_id: uuid::Uuid::from_u128(73),
            file_name: "insurance policy limits.pdf".to_string(),
            document_type: "insurance".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "clean".to_string(),
            created_at: chrono::DateTime::from_naive_utc_and_offset(
                chrono::NaiveDate::from_ymd_opt(2026, 6, 5)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
                chrono::Utc,
            ),
            updated_at: chrono::DateTime::from_naive_utc_and_offset(
                chrono::NaiveDate::from_ymd_opt(2026, 6, 5)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
                chrono::Utc,
            ),
            link_source: "direct".to_string(),
        };

        let restricted = super::asset_document_record_from_row(row.clone(), &user).unwrap();
        assert!(restricted.sensitive);
        assert!(restricted.restricted);
        assert_eq!(restricted.id, None);
        assert_eq!(restricted.file_name, None);
        assert_eq!(restricted.document_url, None);

        let visible = super::asset_document_record_from_row(row, &permitted).unwrap();
        assert!(visible.sensitive);
        assert!(!visible.restricted);
        assert!(visible.id.is_some());
        assert_eq!(
            visible.file_name.as_deref(),
            Some("insurance policy limits.pdf")
        );
    }

    #[test]
    fn asset_document_library_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/documents""#));
        assert!(source.contains("get(list_asset_documents)"));
        assert!(source.contains("GET /api/assets/:id/documents"));
        assert!(source.contains("asset_documents_query_failed"));
    }

    #[test]
    fn asset_document_library_migration_allows_asset_document_links() {
        let migration =
            include_str!("../../migrations/0225_asset_document_library.sql").to_ascii_lowercase();

        for token in [
            "document_links_record_type_check",
            "'asset'",
            "asset_document_links_company_record_idx",
            "documents_asset_library_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_issue_workflow_validates_create_payloads() {
        let valid = super::AssetMaintenanceIssueCreateRequest {
            issue_type: Some("mechanical".to_string()),
            severity: Some("high".to_string()),
            reported_by: Some("dispatcher@saber.test".to_string()),
            reported_at: Some("2026-06-05T12:00:00Z".to_string()),
            description: Some("Oil pressure warning during pre-trip".to_string()),
            vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return: Some("2026-06-06T18:00:00Z".to_string()),
            hold: Some(true),
        };

        assert_eq!(
            super::validate_asset_maintenance_issue_create_request(&valid),
            Ok(())
        );
        assert_eq!(
            super::normalize_asset_maintenance_issue_type(Some("out of scope")),
            None
        );
        assert_eq!(
            super::normalize_asset_maintenance_severity(Some("out-of-service")).as_deref(),
            Some("out_of_service")
        );

        let invalid = super::AssetMaintenanceIssueCreateRequest {
            issue_type: Some("mechanical".to_string()),
            severity: Some("high".to_string()),
            description: Some(" ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_create_request(&invalid),
            Err("asset_maintenance_description_required")
        );

        let invalid_return = super::AssetMaintenanceIssueCreateRequest {
            estimated_return: Some("soon".to_string()),
            ..valid
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_create_request(&invalid_return),
            Err("asset_maintenance_estimated_return_invalid")
        );
    }

    #[test]
    fn asset_maintenance_issue_audit_records_issue_and_hold_changes() {
        let actor_id = uuid::Uuid::from_u128(63);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-maint-1".to_string(),
            unit_number: "MAIN-1".to_string(),
            maintenance_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            maintenance_hold: Some(true),
            available_now: Some(false),
            out_of_service_reason: Some("Maintenance hold".to_string()),
            ..before.clone()
        };
        let issue = super::AssetMaintenanceIssueRecord {
            id: "issue-1".to_string(),
            asset_id: before.id.clone(),
            issue_type: "mechanical".to_string(),
            severity: "high".to_string(),
            status: Some("open".to_string()),
            reported_by: Some("dispatcher@saber.test".to_string()),
            reported_at: Some("2026-06-05T12:00:00Z".to_string()),
            description: "Oil pressure warning".to_string(),
            vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return: Some("2026-06-06T18:00:00Z".to_string()),
            hold: Some(true),
            created_by: Some(actor.email.clone()),
            ..Default::default()
        };

        let event = super::asset_maintenance_issue_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &issue,
            Some("corr-maint"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "POST /api/assets/:id/maintenance");
        assert_eq!(event.operation, "asset_maintenance_issue_created");
        assert_eq!(event.filters["issue"]["issue_type"], "mechanical");
        assert_eq!(event.filters["issue"]["hold"], true);
        assert_eq!(
            event.filters["changes"]["maintenance_hold"]["after"],
            "true"
        );
        assert_eq!(event.filters["changes"]["available_now"]["after"], "false");
    }

    #[test]
    fn asset_maintenance_issue_edit_workflow_validates_patch_payloads() {
        let valid = super::AssetMaintenanceIssueUpdateRequest {
            status: Some("waiting parts".to_string()),
            vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return: Some("2026-06-06T18:00:00Z".to_string()),
            notes: Some("Waiting on oil pressure sensor".to_string()),
            hold: Some(true),
            reason: None,
        };

        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&valid),
            Ok(())
        );
        assert_eq!(
            super::normalize_asset_maintenance_issue_status(Some("in-progress")).as_deref(),
            Some("in_progress")
        );

        let empty = super::AssetMaintenanceIssueUpdateRequest::default();
        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&empty),
            Err("asset_maintenance_issue_update_required")
        );

        let invalid_status = super::AssetMaintenanceIssueUpdateRequest {
            status: Some("resolved-ish".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&invalid_status),
            Err("asset_maintenance_status_invalid")
        );

        let invalid_return = super::AssetMaintenanceIssueUpdateRequest {
            estimated_return: Some("soon".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&invalid_return),
            Err("asset_maintenance_estimated_return_invalid")
        );
    }

    #[test]
    fn asset_maintenance_issue_edit_workflow_requires_reason_for_close_or_hold_clear() {
        let held_issue = super::AssetMaintenanceIssueRecord {
            id: "issue-1".to_string(),
            asset_id: "asset-1".to_string(),
            issue_type: "mechanical".to_string(),
            severity: "high".to_string(),
            status: Some("open".to_string()),
            description: "Oil pressure warning".to_string(),
            hold: Some(true),
            ..Default::default()
        };

        let clear_hold = super::AssetMaintenanceIssueUpdateRequest {
            hold: Some(false),
            ..Default::default()
        };
        assert!(super::asset_maintenance_issue_update_requires_reason(
            &held_issue,
            &clear_hold
        ));

        let close_issue = super::AssetMaintenanceIssueUpdateRequest {
            status: Some("closed".to_string()),
            ..Default::default()
        };
        assert!(super::asset_maintenance_issue_update_requires_reason(
            &held_issue,
            &close_issue
        ));

        let vendor_update = super::AssetMaintenanceIssueUpdateRequest {
            vendor: Some("Dallas Fleet Shop".to_string()),
            ..Default::default()
        };
        assert!(!super::asset_maintenance_issue_update_requires_reason(
            &held_issue,
            &vendor_update
        ));
    }

    #[test]
    fn asset_maintenance_issue_update_audit_records_reason_and_issue_snapshots() {
        let actor_id = uuid::Uuid::from_u128(64);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before_asset = super::AssetRecord {
            id: "asset-maint-2".to_string(),
            unit_number: "MAIN-2".to_string(),
            maintenance_hold: Some(true),
            available_now: Some(false),
            out_of_service_reason: Some("Maintenance hold".to_string()),
            ..Default::default()
        };
        let after_asset = super::AssetRecord {
            maintenance_hold: Some(false),
            available_now: Some(true),
            out_of_service_reason: None,
            ..before_asset.clone()
        };
        let before_issue = super::AssetMaintenanceIssueRecord {
            id: "issue-2".to_string(),
            asset_id: before_asset.id.clone(),
            issue_type: "mechanical".to_string(),
            severity: "critical".to_string(),
            status: Some("open".to_string()),
            description: "Oil pressure warning".to_string(),
            hold: Some(true),
            ..Default::default()
        };
        let after_issue = super::AssetMaintenanceIssueRecord {
            status: Some("closed".to_string()),
            hold: Some(false),
            notes: Some("Repair complete and road-tested".to_string()),
            closed_at: Some("2026-06-06 18:00:00+00".to_string()),
            updated_by: Some(actor.email.clone()),
            updated_at: Some("2026-06-06 18:05:00+00".to_string()),
            ..before_issue.clone()
        };

        let event = super::asset_maintenance_issue_update_audit_event(
            &actor,
            "Saber Logistics",
            &before_asset,
            &after_asset,
            &before_issue,
            &after_issue,
            Some("Repair complete"),
            Some("corr-maint-edit"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(
            event.route,
            "PATCH /api/assets/:id/maintenance/:maintenance_id"
        );
        assert_eq!(event.operation, "asset_maintenance_issue_updated");
        assert_eq!(event.filters["reason"], "Repair complete");
        assert_eq!(event.filters["issue_before"]["hold"], true);
        assert_eq!(event.filters["issue_after"]["status"], "closed");
        assert_eq!(
            event.filters["issue_after"]["notes"],
            "Repair complete and road-tested"
        );
        assert_eq!(
            event.filters["changes"]["maintenance_hold"]["after"],
            "false"
        );
    }

    #[test]
    fn asset_maintenance_issue_migration_adds_issue_table_and_indexes() {
        let migration =
            include_str!("../../migrations/0212_asset_maintenance_issues.sql").to_ascii_lowercase();

        for token in [
            "create table if not exists asset_maintenance_issues",
            "issue_type",
            "severity",
            "reported_by",
            "reported_at",
            "description",
            "vendor",
            "estimated_return",
            "hold",
            "asset_maintenance_issues_company_asset_idx",
            "asset_maintenance_issues_company_hold_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_issue_edit_migration_adds_update_fields_and_indexes() {
        let migration = include_str!("../../migrations/0213_asset_maintenance_issue_updates.sql")
            .to_ascii_lowercase();

        for token in [
            "alter table asset_maintenance_issues",
            "notes text",
            "closed_at timestamptz",
            "updated_by text",
            "asset_maintenance_issues_company_closed_idx",
            "asset_maintenance_issues_company_updated_idx",
            "asset_maintenance_issues_company_updated_by_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_issue_edit_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/maintenance/:maintenance_id""#));
        assert!(source.contains("patch(update_asset_maintenance_issue)"));
    }

    #[test]
    fn asset_status_controls_normalize_supported_states_and_reject_unknowns() {
        for (input, expected) in [
            ("Available", "available"),
            ("assigned", "assigned"),
            ("In Service", "in_service"),
            ("out-of-service", "out_of_service"),
            ("maintenance", "maintenance"),
            ("Retired", "retired"),
            ("Compliance Hold", "compliance_hold"),
        ] {
            assert_eq!(
                super::normalize_asset_status(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert!(super::normalize_asset_status(Some("dispatching")).is_none());
    }

    #[test]
    fn asset_status_controls_require_reason_for_blocking_terminal_states() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-900".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("maintenance".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("sleeper".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_create_request(&create),
            Err("asset_status_reason_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("retired".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&update),
            Err("asset_status_reason_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("compliance_hold".to_string()),
            status_reason: Some("Registration expired".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_status_controls_prevent_assignment_when_dispatch_blocked() {
        assert!(super::asset_status_blocks_dispatch("out_of_service"));
        assert!(super::asset_status_blocks_dispatch("maintenance"));
        assert!(super::asset_status_blocks_dispatch("compliance_hold"));
        assert!(super::asset_status_blocks_dispatch("retired"));
        assert!(!super::asset_status_blocks_dispatch("available"));

        let update = super::AssetUpdateRequest {
            status: Some("out_of_service".to_string()),
            status_reason: Some("Tire failure".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&update),
            Err("asset_assignment_status_blocked")
        );
    }

    #[test]
    fn asset_status_audit_records_status_reason_and_dispatch_blocked_change() {
        let before = super::AssetRecord {
            id: "asset-status-1".to_string(),
            unit_number: "TRK-901".to_string(),
            status: Some("available".to_string()),
            status_reason: None,
            dispatch_blocked: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            status_reason: Some("PM overdue".to_string()),
            dispatch_blocked: Some(true),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes.iter().any(|change| change.field == "status"));
        assert!(changes.iter().any(|change| change.field == "status_reason"));
        assert!(changes
            .iter()
            .any(|change| change.field == "dispatch_blocked"));
    }

    #[test]
    fn asset_status_controls_migration_adds_reason_and_dispatch_blocked() {
        let migration =
            include_str!("../../migrations/0071_assets_status_controls.sql").to_ascii_lowercase();

        assert!(migration.contains("status_reason"));
        assert!(migration.contains("dispatch_blocked"));
        assert!(migration.contains("assets_company_dispatch_blocked_idx"));
    }

    #[test]
    fn asset_equipment_classification_supports_required_labels_and_tokens() {
        for (input, token, label) in [
            ("Tractor", "tractor", "Tractor"),
            ("box truck", "box_truck", "Box truck"),
            ("Straight-Truck", "straight_truck", "Straight truck"),
            ("sprinter", "sprinter", "Sprinter"),
            ("flatbed", "flatbed", "Flatbed"),
            ("tanker", "tanker", "Tanker"),
        ] {
            let classification = super::asset_equipment_classification(input)
                .unwrap_or_else(|| panic!("missing classification {input}"));

            assert_eq!(classification.token, token);
            assert_eq!(classification.label, label);
        }

        assert!(super::asset_equipment_classification("spaceship").is_none());
    }

    #[test]
    fn asset_equipment_classification_validates_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-1000".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };
        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let invalid = super::AssetUpdateRequest {
            equipment_class: Some("rocket".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid),
            Err("invalid_asset_equipment_class")
        );
    }

    #[test]
    fn asset_equipment_classification_links_to_new_load_and_assignment_equipment() {
        let tractor = super::asset_equipment_classification("tractor").expect("tractor");
        let reefer = super::asset_equipment_classification("reefer").expect("reefer");

        assert_eq!(tractor.asset_type, "tractor");
        assert_eq!(tractor.new_load_equipment, "power_unit");
        assert_eq!(tractor.load_assignment_role, "tractor");
        assert!(tractor.operational_capabilities.contains(&"power_unit"));

        assert_eq!(reefer.asset_type, "trailer");
        assert_eq!(reefer.new_load_equipment, "reefer");
        assert_eq!(reefer.load_assignment_role, "trailer");
        assert!(reefer
            .operational_capabilities
            .contains(&"temperature_controlled"));
    }

    #[test]
    fn asset_equipment_classification_migration_stores_operational_capabilities() {
        let migration = include_str!("../../migrations/0073_assets_equipment_classification.sql")
            .to_ascii_lowercase();

        assert!(migration.contains("operational_capabilities"));
        assert!(migration.contains("assets_company_equipment_class_idx"));
        assert!(migration.contains("assets_company_equipment_type_idx"));
    }

    #[test]
    fn asset_capability_flags_build_stable_badge_text() {
        let flags = super::AssetCapabilityFlags {
            reefer: true,
            hazmat: true,
            liftgate: true,
            pallet_jack: true,
            straps: true,
            e_track: true,
            team_capable: true,
            temperature_controlled: true,
            high_value_capable: true,
            oversized_capable: true,
        };

        assert_eq!(
            super::asset_capability_badges(&flags),
            "Reefer, Hazmat, Liftgate, Pallet jack, Straps, E-track, Team, Temp controlled, High value, Oversized"
        );
    }

    #[test]
    fn asset_capability_flags_apply_to_create_and_update_contracts() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-1200".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("reefer".to_string()),
            terminal: Some("DFW".to_string()),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));
        let flags = super::AssetCapabilityFlags::from_create_request(&create);
        assert_eq!(super::asset_capability_badges(&flags), "Reefer, Hazmat");

        let update = super::AssetUpdateRequest {
            liftgate: Some(true),
            pallet_jack: Some(true),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
        assert_eq!(
            super::asset_capability_badges(&super::AssetCapabilityFlags::from_update_request(
                &update
            )),
            "Liftgate, Pallet jack"
        );
    }

    #[test]
    fn asset_capability_assignment_validation_requires_matching_flags() {
        let asset = super::AssetRecord {
            id: "asset-cap-1".to_string(),
            unit_number: "RF-1".to_string(),
            reefer_capable: Some(true),
            hazmat_capable: Some(false),
            liftgate: Some(true),
            ..Default::default()
        };
        let requirements = super::AssetAssignmentCapabilityRequirements {
            reefer_required: true,
            hazmat_required: true,
            liftgate_required: true,
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_capabilities(&asset, &requirements),
            Err("asset_missing_hazmat_capability")
        );
    }

    #[test]
    fn asset_capability_audit_records_flag_changes() {
        let before = super::AssetRecord {
            id: "asset-cap-2".to_string(),
            unit_number: "TRK-1201".to_string(),
            reefer_capable: Some(false),
            hazmat_capable: Some(false),
            capabilities: Some("".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            capabilities: Some("Reefer, Hazmat".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes
            .iter()
            .any(|change| change.field == "reefer_capable"));
        assert!(changes
            .iter()
            .any(|change| change.field == "hazmat_capable"));
        assert!(changes.iter().any(|change| change.field == "capabilities"));
    }

    #[test]
    fn asset_capability_migration_adds_boolean_flags_and_indexes() {
        let migration =
            include_str!("../../migrations/0075_assets_capability_flags.sql").to_ascii_lowercase();

        for column in [
            "reefer_capable",
            "hazmat_capable",
            "liftgate",
            "pallet_jack",
            "straps",
            "e_track",
            "team_capable",
            "temperature_controlled",
            "high_value_capable",
            "oversized_capable",
        ] {
            assert!(migration.contains(column), "missing {column}");
        }

        assert!(migration.contains("assets_company_reefer_capable_idx"));
        assert!(migration.contains("assets_company_hazmat_capable_idx"));
    }

    #[test]
    fn asset_dimension_profile_builds_stable_summary() {
        let profile = super::AssetDimensionProfile {
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
        };

        assert_eq!(
            super::asset_dimension_summary(&profile),
            "53 ft x 102 in x 162 in; door 100 in x 110 in; 45000 lb; 26 pallets; 3900 cu ft; -10 to 65 F"
        );
    }

    #[test]
    fn asset_dimension_fields_validate_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRL-1300".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("trailer".to_string()),
            terminal: Some("DFW".to_string()),
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let impossible_door = super::AssetUpdateRequest {
            width_inches: Some(96),
            door_width_inches: Some(100),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&impossible_door),
            Err("asset_door_width_exceeds_width")
        );

        let impossible_temperature = super::AssetUpdateRequest {
            temperature_min_f: Some(70),
            temperature_max_f: Some(20),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&impossible_temperature),
            Err("asset_temperature_range_invalid")
        );
    }

    #[test]
    fn asset_dimension_assignment_validation_requires_capacity_and_clearance() {
        let asset = super::AssetRecord {
            id: "asset-dim-1".to_string(),
            unit_number: "TRL-1301".to_string(),
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
            ..Default::default()
        };

        let too_heavy = super::AssetLoadCompatibilityRequirements {
            weight_lbs: Some(46_000),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &too_heavy),
            Err("asset_weight_capacity_exceeded")
        );

        let door_blocked = super::AssetLoadCompatibilityRequirements {
            door_width_inches: Some(101),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &door_blocked),
            Err("asset_door_width_insufficient")
        );

        let compatible = super::AssetLoadCompatibilityRequirements {
            length_inches: Some(600),
            width_inches: Some(96),
            height_inches: Some(100),
            weight_lbs: Some(42_000),
            pallet_count: Some(24),
            volume_cuft: Some(3_500),
            temperature_min_f: Some(0),
            temperature_max_f: Some(40),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &compatible),
            Ok(())
        );
    }

    #[test]
    fn asset_dimension_audit_records_structured_capacity_changes() {
        let before = super::AssetRecord {
            id: "asset-dim-2".to_string(),
            unit_number: "TRL-1302".to_string(),
            length_inches: Some(600),
            weight_capacity_lbs: Some(40_000),
            ..Default::default()
        };
        let after = super::AssetRecord {
            length_inches: Some(636),
            weight_capacity_lbs: Some(45_000),
            dimensions: Some("53 ft x 102 in x 162 in".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes.iter().any(|change| change.field == "length_inches"));
        assert!(changes
            .iter()
            .any(|change| change.field == "weight_capacity_lbs"));
        assert!(changes.iter().any(|change| change.field == "dimensions"));
    }

    #[test]
    fn asset_dimension_migration_adds_capacity_fields_and_indexes() {
        let migration = include_str!("../../migrations/0080_assets_dimensions_capacity.sql")
            .to_ascii_lowercase();

        for column in [
            "length_inches",
            "width_inches",
            "height_inches",
            "door_width_inches",
            "door_height_inches",
            "weight_capacity_lbs",
            "pallet_capacity",
            "volume_capacity_cuft",
            "temperature_min_f",
            "temperature_max_f",
        ] {
            assert!(migration.contains(column), "missing {column}");
        }

        assert!(migration.contains("assets_company_weight_capacity_idx"));
        assert!(migration.contains("assets_company_length_idx"));
    }
}
