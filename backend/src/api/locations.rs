use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use std::collections::HashSet;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{has_permission, require_permission, SEARCH_DOCUMENTS, SEARCH_NETWORK},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn location_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_locations).post(create_location))
        .route("/:id", get(get_location).patch(update_location))
        .route("/:id/address-correction", patch(correct_location_address))
        .route("/:id/geocode", post(update_location_geocode))
        .route("/:id/timezone", post(update_location_timezone))
        .route(
            "/:id/duplicate-candidates",
            get(list_location_duplicate_candidates),
        )
        .route(
            "/:id/duplicate-review",
            post(review_location_duplicate_candidate),
        )
        .route("/:id/merge", post(merge_location))
        .route(
            "/:id/customers",
            get(list_location_customers).put(update_location_customers),
        )
        .route(
            "/:id/carriers",
            get(list_location_carriers).put(update_location_carriers),
        )
        .route("/:id/load-history", get(list_location_load_history))
        .route("/:id/open-loads", get(list_location_open_loads))
        .route(
            "/:id/documents",
            get(list_location_documents).put(update_location_documents),
        )
        .route(
            "/:id/instructions",
            get(get_location_instructions).put(update_location_instructions),
        )
        .route(
            "/:id/contacts",
            get(list_location_contacts).post(create_location_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_location_contact))
        .route(
            "/:id/hours",
            get(get_location_hours).put(update_location_hours),
        )
        .route(
            "/:id/calendar",
            get(get_location_calendar).put(update_location_calendar),
        )
        .route(
            "/:id/appointment-rules",
            get(get_location_appointment_rules).put(update_location_appointment_rules),
        )
        .route(
            "/:id/access-rules",
            get(get_location_access_rules).put(update_location_access_rules),
        )
        .route(
            "/:id/geofence",
            get(get_location_geofence).put(update_location_geofence),
        )
        .route(
            "/:id/restricted-instructions",
            get(get_location_restricted_instructions).put(update_location_restricted_instructions),
        )
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationRecord {
    pub id: Uuid,
    pub name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct LocationListResponse {
    pub locations: Vec<LocationRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCreateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    #[serde(default)]
    pub geocode_lookup: bool,
}

#[derive(Debug, Serialize)]
pub struct LocationCreateResponse {
    pub location: LocationRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationUpdateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub primary_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub dispatch_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub restricted_instructions_reason: Option<String>,
    pub owner: Option<String>,
    pub linked_customer_ids: Option<Vec<Uuid>>,
    pub linked_carrier_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize)]
pub struct LocationUpdateResponse {
    pub location: LocationRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAddressCorrectionRequest {
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAddressCorrectionResponse {
    pub location: LocationRecord,
    pub normalized_address: String,
    pub address_validation_state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct LocationDetailResponse {
    pub location: LocationRecord,
    pub geocode: serde_json::Value,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationLoadHistoryQuery {
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationLoadHistoryRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub activity_type: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub appointment_start_at: Option<DateTime<Utc>>,
    pub appointment_end_at: Option<DateTime<Utc>>,
    pub arrival_at: Option<DateTime<Utc>>,
    pub departure_at: Option<DateTime<Utc>>,
    pub dwell_minutes: Option<i64>,
    pub detention_state: Option<String>,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationLoadHistoryResponse {
    pub location_id: Uuid,
    pub load_history: Vec<LocationLoadHistoryRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationOpenLoadsQuery {
    pub activity: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationOpenLoadRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub tracking_route: String,
    pub activity_type: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub appointment_start_at: Option<DateTime<Utc>>,
    pub appointment_end_at: Option<DateTime<Utc>>,
    pub tracking_state: Option<String>,
    pub next_check_call_due_at: Option<DateTime<Utc>>,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationOpenLoadsResponse {
    pub location_id: Uuid,
    pub open_loads: Vec<LocationOpenLoadRecord>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationDocumentRecord {
    pub link_id: Uuid,
    pub location_id: Uuid,
    pub document_id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub location_document_type: String,
    pub status: String,
    pub virus_scan_status: String,
    pub blocked_state: Option<String>,
    pub source: String,
    pub received_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub document_created_at: DateTime<Utc>,
    pub document_updated_at: DateTime<Utc>,
    pub linked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationDocumentsResponse {
    pub location_id: Uuid,
    pub documents: Vec<LocationDocumentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDocumentsUpdateRequest {
    pub documents: Vec<LocationDocumentLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDocumentLinkUpdateItem {
    pub document_id: Uuid,
    pub location_document_type: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDocumentsUpdateResponse {
    pub location_id: Uuid,
    pub documents: Vec<LocationDocumentRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedLocationDocumentLink {
    document_id: Uuid,
    location_document_type: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationCustomerLinkRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub relationship_type: String,
    pub active: bool,
    pub appointment_rules: serde_json::Value,
    pub access_rules: serde_json::Value,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationCustomerLinkResponse {
    pub location_id: Uuid,
    pub customers: Vec<LocationCustomerLinkRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCustomerLinksUpdateRequest {
    pub customers: Vec<LocationCustomerLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCustomerLinkUpdateItem {
    pub customer_id: Uuid,
    pub relationship_type: Option<String>,
    pub active: Option<bool>,
    pub appointment_rules: Option<serde_json::Value>,
    pub access_rules: Option<serde_json::Value>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationCustomerLinksUpdateResponse {
    pub location_id: Uuid,
    pub customers: Vec<LocationCustomerLinkRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedLocationCustomerLink {
    customer_id: Uuid,
    relationship_type: String,
    active: bool,
    appointment_rules: serde_json::Value,
    access_rules: serde_json::Value,
    notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationCarrierLinkRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub carrier_id: Uuid,
    pub carrier_name: String,
    pub relationship_type: String,
    pub active: bool,
    pub terminal_rules: serde_json::Value,
    pub yard_rules: serde_json::Value,
    pub shop_rules: serde_json::Value,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationCarrierLinkResponse {
    pub location_id: Uuid,
    pub carriers: Vec<LocationCarrierLinkRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCarrierLinksUpdateRequest {
    pub carriers: Vec<LocationCarrierLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCarrierLinkUpdateItem {
    pub carrier_id: Uuid,
    pub relationship_type: Option<String>,
    pub active: Option<bool>,
    pub terminal_rules: Option<serde_json::Value>,
    pub yard_rules: Option<serde_json::Value>,
    pub shop_rules: Option<serde_json::Value>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationCarrierLinksUpdateResponse {
    pub location_id: Uuid,
    pub carriers: Vec<LocationCarrierLinkRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedLocationCarrierLink {
    carrier_id: Uuid,
    relationship_type: String,
    active: bool,
    terminal_rules: serde_json::Value,
    yard_rules: serde_json::Value,
    shop_rules: serde_json::Value,
    notes: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationGeocodeUpdateRequest {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_confidence: Option<f64>,
    pub geocode_source: Option<String>,
    pub geocoded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeocodeUpdateResponse {
    pub location: LocationRecord,
    pub geocode: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationGeofenceRecord {
    pub location_id: Uuid,
    pub center_latitude: Option<f64>,
    pub center_longitude: Option<f64>,
    pub radius_meters: Option<i32>,
    pub confidence: Option<f64>,
    pub enabled: bool,
    pub source: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeofenceResponse {
    pub geofence: LocationGeofenceRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationGeofenceUpdateRequest {
    pub center_latitude: Option<f64>,
    pub center_longitude: Option<f64>,
    pub radius_meters: Option<i32>,
    pub confidence: Option<f64>,
    pub enabled: Option<bool>,
    pub source: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeofenceUpdateResponse {
    pub geofence: LocationGeofenceRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct NormalizedLocationGeofenceUpdate {
    center_latitude: Option<f64>,
    center_longitude: Option<f64>,
    radius_meters: Option<i32>,
    confidence: Option<f64>,
    enabled: Option<bool>,
    source: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationTimezoneUpdateRequest {
    pub timezone: Option<String>,
    pub timezone_override_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationTimezoneUpdateResponse {
    pub location: LocationRecord,
    pub timezone: Option<String>,
    pub timezone_source: String,
    pub timezone_state: String,
    pub timezone_required: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationHoursRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub standard_business_hours: serde_json::Value,
    pub shipping_hours: serde_json::Value,
    pub receiving_hours: serde_json::Value,
    pub appointment_hours: serde_json::Value,
    pub guard_shack_hours: serde_json::Value,
    pub lunch_windows: serde_json::Value,
    pub weekends: serde_json::Value,
    pub holidays: serde_json::Value,
    pub blackout_dates: serde_json::Value,
    pub temporary_closures: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationHoursRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub standard_business_hours: String,
    pub shipping_hours: String,
    pub receiving_hours: String,
    pub appointment_hours: String,
    pub guard_shack_hours: String,
    pub lunch_windows: String,
    pub weekends: String,
    pub holidays: String,
    pub blackout_dates: String,
    pub temporary_closures: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationHoursResponse {
    pub hours: Option<LocationHoursRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationHoursUpdateRequest {
    pub timezone: Option<String>,
    pub standard_business_hours: Option<serde_json::Value>,
    pub shipping_hours: Option<serde_json::Value>,
    pub receiving_hours: Option<serde_json::Value>,
    pub appointment_hours: Option<serde_json::Value>,
    pub guard_shack_hours: Option<serde_json::Value>,
    pub lunch_windows: Option<serde_json::Value>,
    pub weekends: Option<serde_json::Value>,
    pub holidays: Option<serde_json::Value>,
    pub blackout_dates: Option<serde_json::Value>,
    pub temporary_closures: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct LocationHoursUpdateResponse {
    pub hours: LocationHoursRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationHoursUpdate {
    timezone: Option<String>,
    standard_business_hours: Option<String>,
    shipping_hours: Option<String>,
    receiving_hours: Option<String>,
    appointment_hours: Option<String>,
    guard_shack_hours: Option<String>,
    lunch_windows: Option<String>,
    weekends: Option<String>,
    holidays: Option<String>,
    blackout_dates: Option<String>,
    temporary_closures: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationCalendarRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub holidays: serde_json::Value,
    pub temporary_closures: serde_json::Value,
    pub blackout_dates: serde_json::Value,
    pub special_operating_windows: serde_json::Value,
    pub linked_workflows: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationCalendarRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub holidays: String,
    pub temporary_closures: String,
    pub blackout_dates: String,
    pub special_operating_windows: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationCalendarResponse {
    pub calendar: Option<LocationCalendarRecord>,
    pub setup_blockers: Vec<&'static str>,
    pub linked_workflows: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCalendarUpdateRequest {
    pub timezone: Option<String>,
    pub holidays: Option<serde_json::Value>,
    pub temporary_closures: Option<serde_json::Value>,
    pub blackout_dates: Option<serde_json::Value>,
    pub special_operating_windows: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct LocationCalendarUpdateResponse {
    pub calendar: LocationCalendarRecord,
    pub setup_blockers: Vec<&'static str>,
    pub linked_workflows: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationCalendarUpdate {
    timezone: Option<String>,
    holidays: Option<String>,
    temporary_closures: Option<String>,
    blackout_dates: Option<String>,
    special_operating_windows: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocationCalendarRange {
    start: NaiveDate,
    end: NaiveDate,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationAppointmentRulesRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub appointment_required: bool,
    pub fcfs_allowed: bool,
    pub appointment_method: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub reschedule_rules: serde_json::Value,
    pub late_arrival_rules: serde_json::Value,
    pub cutoff_times: serde_json::Value,
    pub check_in_requirements: serde_json::Value,
    pub confirmation_number_required: bool,
    pub appointment_contact_id: Option<Uuid>,
    pub appointment_contact: Option<String>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub credentials_reference_present: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationAppointmentRulesRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub appointment_required: bool,
    pub fcfs_allowed: bool,
    pub appointment_method: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub reschedule_rules: String,
    pub late_arrival_rules: String,
    pub cutoff_times: String,
    pub check_in_requirements: String,
    pub confirmation_number_required: bool,
    pub appointment_contact_id: Option<Uuid>,
    pub appointment_contact: Option<String>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationAppointmentRulesResponse {
    pub appointment_rules: Option<LocationAppointmentRulesRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAppointmentRulesUpdateRequest {
    pub appointment_required: Option<bool>,
    pub fcfs_allowed: Option<bool>,
    pub appointment_method: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub reschedule_rules: Option<serde_json::Value>,
    pub late_arrival_rules: Option<serde_json::Value>,
    pub cutoff_times: Option<serde_json::Value>,
    pub check_in_requirements: Option<serde_json::Value>,
    pub confirmation_number_required: Option<bool>,
    pub appointment_contact_id: Option<Uuid>,
    pub appointment_contact: Option<String>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAppointmentRulesUpdateResponse {
    pub appointment_rules: LocationAppointmentRulesRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationAppointmentRulesUpdate {
    appointment_required: Option<bool>,
    fcfs_allowed: Option<bool>,
    appointment_method: Option<String>,
    scheduling_lead_time_hours: Option<i32>,
    reschedule_rules: Option<String>,
    late_arrival_rules: Option<String>,
    cutoff_times: Option<String>,
    check_in_requirements: Option<String>,
    confirmation_number_required: Option<bool>,
    appointment_contact_id: Option<Uuid>,
    appointment_contact: Option<String>,
    scheduling_portal_url: Option<String>,
    credentials_reference: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationAccessRulesRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub dock_count: Option<i32>,
    pub dock_hours: serde_json::Value,
    pub trailer_drop_allowed: bool,
    pub overnight_parking_allowed: bool,
    pub driver_restroom_available: bool,
    pub lumper_required: bool,
    pub scale_on_site: bool,
    pub pallet_exchange_required: bool,
    pub load_locks_required: bool,
    pub straps_required: bool,
    pub ppe_required: bool,
    pub ppe_requirements: Option<String>,
    pub truck_route_notes: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: bool,
    pub reefer_plugin_instructions: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationAccessRulesRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub dock_count: Option<i32>,
    pub dock_hours: String,
    pub trailer_drop_allowed: bool,
    pub overnight_parking_allowed: bool,
    pub driver_restroom_available: bool,
    pub lumper_required: bool,
    pub scale_on_site: bool,
    pub pallet_exchange_required: bool,
    pub load_locks_required: bool,
    pub straps_required: bool,
    pub ppe_required: bool,
    pub ppe_requirements: Option<String>,
    pub truck_route_notes: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: bool,
    pub reefer_plugin_instructions: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationAccessRulesResponse {
    pub access_rules: Option<LocationAccessRulesRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAccessRulesUpdateRequest {
    pub dock_count: Option<i32>,
    pub dock_hours: Option<serde_json::Value>,
    pub trailer_drop_allowed: Option<bool>,
    pub overnight_parking_allowed: Option<bool>,
    pub driver_restroom_available: Option<bool>,
    pub lumper_required: Option<bool>,
    pub scale_on_site: Option<bool>,
    pub pallet_exchange_required: Option<bool>,
    pub load_locks_required: Option<bool>,
    pub straps_required: Option<bool>,
    pub ppe_required: Option<bool>,
    pub ppe_requirements: Option<String>,
    pub truck_route_notes: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: Option<bool>,
    pub reefer_plugin_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAccessRulesUpdateResponse {
    pub access_rules: LocationAccessRulesRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationAccessRulesUpdate {
    dock_count: Option<i32>,
    dock_hours: Option<String>,
    trailer_drop_allowed: Option<bool>,
    overnight_parking_allowed: Option<bool>,
    driver_restroom_available: Option<bool>,
    lumper_required: Option<bool>,
    scale_on_site: Option<bool>,
    pallet_exchange_required: Option<bool>,
    load_locks_required: Option<bool>,
    straps_required: Option<bool>,
    ppe_required: Option<bool>,
    ppe_requirements: Option<String>,
    truck_route_notes: Option<String>,
    hazmat_restrictions: Option<String>,
    reefer_plugin_available: Option<bool>,
    reefer_plugin_instructions: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationRestrictedInstructionsRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_facility_instructions: Option<String>,
    pub restricted_fields_redacted: bool,
    pub redaction_reason: Option<&'static str>,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationRestrictedInstructionsRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_facility_instructions: Option<String>,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationRestrictedInstructionsResponse {
    pub restricted_instructions: Option<LocationRestrictedInstructionsRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationRestrictedInstructionsUpdateRequest {
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_facility_instructions: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationRestrictedInstructionsUpdateResponse {
    pub restricted_instructions: LocationRestrictedInstructionsRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationRestrictedInstructionsUpdate {
    gate_code: Option<String>,
    security_instructions: Option<String>,
    restricted_routing_notes: Option<String>,
    sensitive_facility_instructions: Option<String>,
    reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationInstructionsRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub internal_dispatch_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub restricted_fields_redacted: bool,
    pub redaction_reason: Option<&'static str>,
    pub link_to_loads: bool,
    pub link_to_new_load: bool,
    pub loads_route: String,
    pub new_load_route: String,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationInstructionsRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub internal_dispatch_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub link_to_loads: bool,
    pub link_to_new_load: bool,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationInstructionsResponse {
    pub instructions: Option<LocationInstructionsRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationInstructionsUpdateRequest {
    pub internal_dispatch_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub link_to_loads: Option<bool>,
    pub link_to_new_load: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationInstructionsUpdateResponse {
    pub instructions: LocationInstructionsRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationInstructionsUpdate {
    internal_dispatch_instructions: Option<String>,
    driver_facing_instructions: Option<String>,
    restricted_instructions: Option<String>,
    link_to_loads: Option<bool>,
    link_to_new_load: Option<bool>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationDuplicateCandidate {
    pub candidate_location_id: Uuid,
    pub duplicate_state: &'static str,
    pub score: i32,
    pub match_reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDuplicateCandidateResponse {
    pub candidates: Vec<LocationDuplicateCandidate>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDuplicateReviewRequest {
    pub candidate_location_id: Option<Uuid>,
    pub action: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDuplicateReviewResponse {
    pub location_id: Uuid,
    pub candidate_location_id: Uuid,
    pub action: String,
    pub merge_performed: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationMergeRequest {
    pub duplicate_location_id: Option<Uuid>,
    pub reason: Option<String>,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationMergeImpactSummary {
    pub affected_loads: i64,
    pub affected_customers: i64,
    pub affected_carriers: i64,
    pub affected_documents: i64,
    pub affected_tasks: i64,
    pub affected_geofence_events: i64,
    pub affected_audit_records: i64,
}

#[derive(Clone, Debug)]
pub struct LocationMergeDecision {
    pub duplicate_location_id: Uuid,
    pub reason: String,
    pub confirm: bool,
}

#[derive(Debug, Serialize)]
pub struct LocationMergeResponse {
    pub retained_location_id: Uuid,
    pub duplicate_location_id: Uuid,
    pub merge_state: &'static str,
    pub irreversible: bool,
    pub impact: LocationMergeImpactSummary,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationContactRecord {
    pub id: Uuid,
    #[sqlx(rename = "entity_id")]
    pub location_id: Option<Uuid>,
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
pub struct LocationContactListResponse {
    pub contacts: Vec<LocationContactRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationContactCreateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub inactive: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LocationContactCreateResponse {
    pub contact: LocationContactRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LocationContactUpdateResponse {
    pub contact: LocationContactRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationGeocodeSummary {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[sqlx(rename = "geocode_confidence")]
    pub confidence: Option<f64>,
    #[sqlx(rename = "geocode_source")]
    pub source: Option<String>,
    pub geocoded_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "geocode_state")]
    pub state: String,
    #[sqlx(rename = "geocode_required")]
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocationGeocodeValidation {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_confidence: Option<f64>,
    pub geocode_source: Option<String>,
    pub geocode_state: &'static str,
    pub geocode_required: bool,
    pub geocoded_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocationTimezoneValidation {
    pub timezone: Option<String>,
    pub timezone_source: &'static str,
    pub timezone_state: &'static str,
    pub timezone_required: bool,
    pub timezone_override_reason: Option<String>,
}

#[derive(Clone, Debug, FromRow)]
pub struct LocationDuplicateProfile {
    pub id: Uuid,
    pub name: String,
    pub normalized_address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[sqlx(default)]
    pub linked_customer_ids: Vec<Uuid>,
    #[sqlx(default)]
    pub linked_carrier_ids: Vec<Uuid>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationAddressValidation {
    pub original_address: String,
    pub normalized_address: String,
    pub normalized_city: String,
    pub normalized_state: String,
    pub normalized_postal_code: String,
    pub normalized_country: String,
    pub validation_state: &'static str,
    pub correction_required: bool,
    pub correction_route: Option<String>,
    pub validation_errors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationFieldChange {
    pub field: &'static str,
    pub before: Option<String>,
    pub after: Option<String>,
}

async fn create_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LocationCreateRequest>,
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

    if let Err(error) = validate_location_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    let address_validation = match validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let facility_name =
        normalize_location_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_location_type(request.location_type.as_deref()).unwrap_or_default();
    let status = normalize_location_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_location_text(request.status_reason.as_deref());
    let city = Some(address_validation.normalized_city.clone());
    let state_value = Some(address_validation.normalized_state.clone());
    let postal_code = Some(address_validation.normalized_postal_code.clone());
    let country = address_validation.normalized_country.clone();

    match location_duplicate_exists(
        db,
        company_name,
        &facility_name,
        city.as_deref().unwrap_or_default(),
        state_value.as_deref().unwrap_or_default(),
        postal_code.as_deref().unwrap_or_default(),
        &country,
    )
    .await
    {
        Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_location"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_check_failed",
            );
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, LocationRecord>(
        r#"
        insert into locations (
            id,
            company_name,
            name,
            location_type,
            status,
            status_reason,
            address,
            original_address,
            normalized_address,
            address_validation_state,
            address_correction_required,
            address_correction_route,
            address_validation_errors,
            geocode_state,
            geocode_required,
            city,
            state,
            postal_code,
            country
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'missing', true, $14, $15, $16, $17)
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
    .bind(&location_type)
    .bind(&status)
    .bind(&status_reason)
    .bind(&address_validation.original_address)
    .bind(&address_validation.original_address)
    .bind(&address_validation.normalized_address)
    .bind(address_validation.validation_state)
    .bind(address_validation.correction_required)
    .bind(&address_validation.correction_route)
    .bind(&address_validation.validation_errors)
    .bind(&city)
    .bind(&state_value)
    .bind(&postal_code)
    .bind(&country)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_create_failed"),
    };

    if write_location_create_audit(
        db,
        &user,
        company_name,
        &location,
        &request,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationCreateResponse { location }),
    )
        .into_response()
}

async fn update_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationUpdateRequest>,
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

    if let Err(error) = validate_location_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if request.restricted_instructions.is_some() && !location_restricted_instructions_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "location_restricted_instructions_forbidden",
        );
    }
    let address_validation = if location_update_has_address_changes(&request) {
        match validate_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        ) {
            Ok(validation) => Some(validation),
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        }
    } else {
        None
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let changes = location_update_changes(&before, &request);
    let final_name = normalize_location_text(request.facility_name.as_deref())
        .unwrap_or_else(|| before.name.clone());
    let final_city = address_validation
        .as_ref()
        .map(|validation| validation.normalized_city.clone())
        .or_else(|| normalize_location_text(request.city.as_deref()))
        .or(before.city.clone());
    let final_state = address_validation
        .as_ref()
        .map(|validation| validation.normalized_state.clone())
        .or_else(|| normalize_location_text(request.state.as_deref()))
        .or(before.state.clone());
    let final_postal_code = address_validation
        .as_ref()
        .map(|validation| validation.normalized_postal_code.clone())
        .or_else(|| normalize_location_text(request.postal_code.as_deref()))
        .or(before.postal_code.clone());
    let final_country = address_validation
        .as_ref()
        .map(|validation| validation.normalized_country.clone())
        .or_else(|| normalize_location_text(request.country.as_deref()))
        .unwrap_or_else(|| before.country.clone());

    match location_update_duplicate_exists(
        db,
        company_name,
        id,
        &final_name,
        final_city.as_deref().unwrap_or_default(),
        final_state.as_deref().unwrap_or_default(),
        final_postal_code.as_deref().unwrap_or_default(),
        &final_country,
    )
    .await
    {
        Ok(true) => return api_error(StatusCode::CONFLICT, "location_update_duplicate"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_check_failed",
            );
        }
    }

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set name = $3,
            city = $4,
            state = $5,
            postal_code = $6,
            country = $7,
            location_type = case when $8 then $9 else location_type end,
            status = case when $10 then $11 else status end,
            status_reason = case when $12 then $13 else status_reason end,
            address = case when $14 then $15 else address end,
            original_address = case when $14 then $16 else original_address end,
            normalized_address = case when $14 then $17 else normalized_address end,
            address_validation_state = case when $14 then $18 else address_validation_state end,
            address_correction_required = case when $14 then $19 else address_correction_required end,
            address_correction_route = case when $14 then $20 else address_correction_route end,
            address_validation_errors = case when $14 then $21 else address_validation_errors end,
            timezone = case when $22 then $23 else timezone end,
            primary_contact = case when $24 then $25 else primary_contact end,
            after_hours_contact = case when $26 then $27 else after_hours_contact end,
            dispatch_instructions = case when $28 then $29 else dispatch_instructions end,
            restricted_instructions = case when $30 then $31 else restricted_instructions end,
            owner = case when $32 then $33 else owner end,
            linked_customer_ids = case when $34 then $35 else linked_customer_ids end,
            linked_carrier_ids = case when $36 then $37 else linked_carrier_ids end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&final_name)
    .bind(&final_city)
    .bind(&final_state)
    .bind(&final_postal_code)
    .bind(&final_country)
    .bind(request.location_type.is_some())
    .bind(normalize_location_type(request.location_type.as_deref()))
    .bind(request.status.is_some())
    .bind(normalize_location_status(request.status.as_deref()))
    .bind(request.status_reason.is_some())
    .bind(normalize_location_text(request.status_reason.as_deref()))
    .bind(request.address.is_some())
    .bind(address_validation.as_ref().map(|validation| validation.original_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.original_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.normalized_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.validation_state))
    .bind(address_validation.as_ref().map(|validation| validation.correction_required))
    .bind(address_validation.as_ref().and_then(|validation| validation.correction_route.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.validation_errors.clone()))
    .bind(request.timezone.is_some())
    .bind(normalize_location_text(request.timezone.as_deref()))
    .bind(request.primary_contact.is_some())
    .bind(normalize_location_text(request.primary_contact.as_deref()))
    .bind(request.after_hours_contact.is_some())
    .bind(normalize_location_text(
        request.after_hours_contact.as_deref(),
    ))
    .bind(request.dispatch_instructions.is_some())
    .bind(normalize_location_text(
        request.dispatch_instructions.as_deref(),
    ))
    .bind(request.restricted_instructions.is_some())
    .bind(normalize_location_text(
        request.restricted_instructions.as_deref(),
    ))
    .bind(request.owner.is_some())
    .bind(normalize_location_text(request.owner.as_deref()))
    .bind(request.linked_customer_ids.is_some())
    .bind(request.linked_customer_ids.clone())
    .bind(request.linked_carrier_ids.is_some())
    .bind(request.linked_carrier_ids.clone())
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_update_failed"),
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let restricted_instructions_reason =
        normalize_location_text(request.restricted_instructions_reason.as_deref());
    if write_location_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &changes,
        restricted_instructions_reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_update_audit_failed",
        );
    }

    let changed_fields = changes.iter().map(|change| change.field).collect();
    (
        StatusCode::OK,
        Json(LocationUpdateResponse {
            location: after,
            changed_fields,
        }),
    )
        .into_response()
}

async fn correct_location_address(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAddressCorrectionRequest>,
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

    if let Err(error) = validate_location_address_correction_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let address_validation = match validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set address = $3,
            original_address = $4,
            normalized_address = $5,
            address_validation_state = $6,
            address_correction_required = $7,
            address_correction_route = $8,
            address_validation_errors = $9,
            city = $10,
            state = $11,
            postal_code = $12,
            country = $13,
            latitude = null,
            longitude = null,
            geocode_confidence = null,
            geocode_source = null,
            geocoded_at = null,
            geocode_state = 'missing',
            geocode_required = true,
            timezone_source = 'address',
            timezone_state = case when timezone is null then 'missing' else 'valid' end,
            timezone_required = timezone is null,
            timezone_override_reason = null,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&address_validation.original_address)
    .bind(&address_validation.original_address)
    .bind(&address_validation.normalized_address)
    .bind(address_validation.validation_state)
    .bind(address_validation.correction_required)
    .bind(&address_validation.correction_route)
    .bind(&address_validation.validation_errors)
    .bind(&address_validation.normalized_city)
    .bind(&address_validation.normalized_state)
    .bind(&address_validation.normalized_postal_code)
    .bind(&address_validation.normalized_country)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_address_correction_failed",
            );
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_address_correction_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &address_validation,
        normalize_location_text(request.reason.as_deref()).as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_address_correction_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LocationAddressCorrectionResponse {
            location: after,
            normalized_address: address_validation.normalized_address,
            address_validation_state: address_validation.validation_state,
        }),
    )
        .into_response()
}

async fn update_location_geocode(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationGeocodeUpdateRequest>,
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

    let mut validation = match validate_location_geocode(
        request.latitude,
        request.longitude,
        request.geocode_confidence,
        request.geocode_source.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    validation.geocoded_at = request.geocoded_at.or(validation.geocoded_at);

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set latitude = $3,
            longitude = $4,
            geocode_confidence = $5,
            geocode_source = $6,
            geocoded_at = $7,
            geocode_state = $8,
            geocode_required = $9,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(validation.latitude)
    .bind(validation.longitude)
    .bind(validation.geocode_confidence)
    .bind(&validation.geocode_source)
    .bind(validation.geocoded_at)
    .bind(validation.geocode_state)
    .bind(validation.geocode_required)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geocode_update_failed",
            );
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_geocode_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &validation,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geocode_update_audit_failed",
        );
    }

    let geocode = LocationGeocodeSummary {
        latitude: validation.latitude,
        longitude: validation.longitude,
        confidence: validation.geocode_confidence,
        source: validation.geocode_source,
        geocoded_at: validation.geocoded_at,
        state: validation.geocode_state.to_string(),
        required: validation.geocode_required,
    };

    (
        StatusCode::OK,
        Json(LocationGeocodeUpdateResponse {
            location: after,
            geocode: location_geocode_response(&geocode, &user),
        }),
    )
        .into_response()
}

async fn update_location_timezone(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationTimezoneUpdateRequest>,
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

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let geocode = match fetch_location_geocode_for_company(db, id, company_name).await {
        Ok(summary) => summary,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let derived =
        derive_location_timezone(geocode.latitude, geocode.longitude, before.state.as_deref());
    let validation = match validate_location_timezone(
        request.timezone.as_deref().or_else(|| {
            derived
                .as_ref()
                .and_then(|timezone| timezone.timezone.as_deref())
        }),
        derived
            .as_ref()
            .and_then(|timezone| timezone.timezone.as_deref()),
        request.timezone_override_reason.as_deref(),
    ) {
        Ok(mut validation) => {
            if request.timezone.is_none() {
                if let Some(derived) = derived {
                    validation.timezone_source = derived.timezone_source;
                    validation.timezone_state = derived.timezone_state;
                    validation.timezone_required = derived.timezone_required;
                }
            }
            validation
        }
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set timezone = $3,
            timezone_source = $4,
            timezone_state = $5,
            timezone_required = $6,
            timezone_override_reason = $7,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&validation.timezone)
    .bind(validation.timezone_source)
    .bind(validation.timezone_state)
    .bind(validation.timezone_required)
    .bind(&validation.timezone_override_reason)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_timezone_update_failed",
            );
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_timezone_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &validation,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_timezone_update_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LocationTimezoneUpdateResponse {
            location: after,
            timezone: validation.timezone,
            timezone_source: validation.timezone_source.to_string(),
            timezone_state: validation.timezone_state.to_string(),
            timezone_required: validation.timezone_required,
        }),
    )
        .into_response()
}

async fn list_location_duplicate_candidates(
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

    let profile = match fetch_location_duplicate_profile(db, id, company_name).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_lookup_failed",
            );
        }
    };

    let candidates = match fetch_location_duplicate_candidates(db, id, company_name).await {
        Ok(candidates) => candidates,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_lookup_failed",
            );
        }
    };
    let mut candidates = candidates
        .iter()
        .filter_map(|candidate| location_duplicate_candidate_match(&profile, candidate))
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| right.score.cmp(&left.score));

    Json(LocationDuplicateCandidateResponse { candidates }).into_response()
}

async fn review_location_duplicate_candidate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationDuplicateReviewRequest>,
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

    let Some(candidate_location_id) = request.candidate_location_id else {
        return api_error(StatusCode::BAD_REQUEST, "duplicate_candidate_required");
    };
    if candidate_location_id == id {
        return api_error(
            StatusCode::BAD_REQUEST,
            "duplicate_candidate_self_reference",
        );
    }
    let Some(action) = normalize_duplicate_review_action(request.action.as_deref()) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_duplicate_review_action");
    };
    let reason = normalize_location_text(request.reason.as_deref());

    let profile = match fetch_location_duplicate_profile(db, id, company_name).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let candidate =
        match fetch_location_duplicate_profile(db, candidate_location_id, company_name).await {
            Ok(Some(profile)) => profile,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "duplicate_candidate_not_found"),
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
        };
    let candidate_match = location_duplicate_candidate_match(&profile, &candidate).unwrap_or(
        LocationDuplicateCandidate {
            candidate_location_id,
            duplicate_state: "reviewed",
            score: 0,
            match_reasons: Vec::new(),
        },
    );

    let inserted = sqlx::query(
        r#"
        insert into location_duplicate_reviews (
            id,
            company_name,
            location_id,
            candidate_location_id,
            action,
            reason,
            score,
            match_reasons,
            reviewed_by,
            reviewed_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(candidate_location_id)
    .bind(action)
    .bind(&reason)
    .bind(candidate_match.score)
    .bind(&candidate_match.match_reasons)
    .bind(&user.email)
    .execute(db)
    .await;

    if inserted.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_duplicate_review_failed",
        );
    }

    if write_location_duplicate_review_audit(
        db,
        &user,
        company_name,
        id,
        candidate_location_id,
        action,
        reason.as_deref(),
        &candidate_match,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_duplicate_review_audit_failed",
        );
    }

    Json(LocationDuplicateReviewResponse {
        location_id: id,
        candidate_location_id,
        action: action.to_string(),
        merge_performed: false,
    })
    .into_response()
}

async fn merge_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationMergeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !location_can_merge(&user) {
        return api_error(StatusCode::FORBIDDEN, "location_merge_admin_required");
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

    let decision = match validate_location_merge_request(id, &request) {
        Ok(decision) => decision,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let retained = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let duplicate =
        match fetch_location_for_company(db, decision.duplicate_location_id, company_name).await {
            Ok(Some(location)) => location,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "duplicate_location_not_found"),
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
        };

    let impact =
        match fetch_location_merge_impact(db, company_name, id, decision.duplicate_location_id)
            .await
        {
            Ok(impact) => impact,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_merge_impact_failed",
                );
            }
        };

    if !decision.confirm {
        if write_location_merge_audit(
            db,
            &user,
            company_name,
            &retained,
            &duplicate,
            &decision,
            &impact,
            "location_merge_preview",
            correlation_id_from_headers(&headers).as_deref(),
        )
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_merge_audit_failed",
            );
        }
        return Json(LocationMergeResponse {
            retained_location_id: id,
            duplicate_location_id: decision.duplicate_location_id,
            merge_state: "preview",
            irreversible: false,
            impact,
        })
        .into_response();
    }

    let inserted = sqlx::query(
        r#"
        insert into location_merges (
            id,
            company_name,
            retained_location_id,
            duplicate_location_id,
            reason,
            impact,
            merged_by,
            merged_at,
            irreversible
        )
        values ($1, $2, $3, $4, $5, $6, $7, now(), true)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(decision.duplicate_location_id)
    .bind(&decision.reason)
    .bind(location_merge_impact_json(&impact))
    .bind(&user.email)
    .execute(db)
    .await;

    if inserted.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_merge_commit_failed",
        );
    }

    if write_location_merge_audit(
        db,
        &user,
        company_name,
        &retained,
        &duplicate,
        &decision,
        &impact,
        "location_merge_committed",
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_merge_audit_failed",
        );
    }

    Json(LocationMergeResponse {
        retained_location_id: id,
        duplicate_location_id: decision.duplicate_location_id,
        merge_state: "committed",
        irreversible: true,
        impact,
    })
    .into_response()
}

async fn list_location_customers(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let customers = match fetch_location_customer_links(db, company_name, id).await {
        Ok(customers) => customers,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_query_failed",
            )
        }
    };

    Json(LocationCustomerLinkResponse {
        location_id: id,
        customers,
    })
    .into_response()
}

async fn update_location_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationCustomerLinksUpdateRequest>,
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

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let links = match validate_location_customer_links_update(&request) {
        Ok(links) => links,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_location_customer_company_scope(db, company_name, &links).await {
        return match error {
            LocationCustomerScopeError::NotFound => {
                api_error(StatusCode::NOT_FOUND, "location_customer_not_found")
            }
            LocationCustomerScopeError::QueryFailed => api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customer_scope_query_failed",
            ),
        };
    }

    let before = match fetch_location_customer_links(db, company_name, id).await {
        Ok(customers) => customers,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_query_failed",
            )
        }
    };
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    if sqlx::query(
        "delete from location_customer_links where company_name = $1 and location_id = $2",
    )
    .bind(company_name)
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_customers_update_failed",
        );
    }
    for link in &links {
        if sqlx::query(
            r#"
            insert into location_customer_links (
                id, company_name, location_id, customer_id, relationship_type,
                active, appointment_rules, access_rules, notes, created_by, updated_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(id)
        .bind(link.customer_id)
        .bind(&link.relationship_type)
        .bind(link.active)
        .bind(&link.appointment_rules)
        .bind(&link.access_rules)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_update_failed",
            );
        }
    }
    let linked_customer_ids = links
        .iter()
        .map(|link| link.customer_id)
        .collect::<Vec<_>>();
    if sqlx::query(
        r#"
        update locations
        set linked_customer_ids = $3,
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&linked_customer_ids)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_customers_update_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let after = match fetch_location_customer_links(db, company_name, id).await {
        Ok(customers) => customers,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_query_failed",
            )
        }
    };
    let changes = location_customer_link_changes(&before, &after);
    if write_location_customers_update_audit(
        db,
        &user,
        company_name,
        &location,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_customers_audit_failed",
        );
    }

    Json(LocationCustomerLinksUpdateResponse {
        location_id: id,
        customers: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn list_location_carriers(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let carriers = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(carriers) => carriers,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_query_failed",
            )
        }
    };

    Json(LocationCarrierLinkResponse {
        location_id: id,
        carriers,
    })
    .into_response()
}

async fn update_location_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationCarrierLinksUpdateRequest>,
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

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let links = match validate_location_carrier_links_update(&request) {
        Ok(links) => links,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_location_carrier_company_scope(db, company_name, &links).await {
        return match error {
            LocationCarrierScopeError::NotFound => {
                api_error(StatusCode::NOT_FOUND, "location_carrier_not_found")
            }
            LocationCarrierScopeError::QueryFailed => api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carrier_scope_query_failed",
            ),
        };
    }

    let before = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(carriers) => carriers,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_query_failed",
            )
        }
    };
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };
    if sqlx::query(
        "delete from location_carrier_links where company_name = $1 and location_id = $2",
    )
    .bind(company_name)
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_carriers_update_failed",
        );
    }
    for link in &links {
        if sqlx::query(
            r#"
            insert into location_carrier_links (
                id, company_name, location_id, carrier_id, relationship_type,
                active, terminal_rules, yard_rules, shop_rules, notes, created_by, updated_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(id)
        .bind(link.carrier_id)
        .bind(&link.relationship_type)
        .bind(link.active)
        .bind(&link.terminal_rules)
        .bind(&link.yard_rules)
        .bind(&link.shop_rules)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_update_failed",
            );
        }
    }
    let linked_carrier_ids = links.iter().map(|link| link.carrier_id).collect::<Vec<_>>();
    if sqlx::query(
        r#"
        update locations
        set linked_carrier_ids = $3,
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&linked_carrier_ids)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_carriers_update_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let after = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(carriers) => carriers,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_query_failed",
            )
        }
    };
    let changes = location_carrier_link_changes(&before, &after);
    if write_location_carriers_update_audit(
        db,
        &user,
        company_name,
        &location,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_carriers_audit_failed",
        );
    }

    Json(LocationCarrierLinksUpdateResponse {
        location_id: id,
        carriers: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn list_location_load_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LocationLoadHistoryQuery>,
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let load_history = match fetch_location_load_history(
        db,
        company_name,
        id,
        location_load_history_limit(query.limit),
    )
    .await
    {
        Ok(load_history) => load_history,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_load_history_query_failed",
            )
        }
    };

    Json(LocationLoadHistoryResponse {
        location_id: id,
        load_history,
    })
    .into_response()
}

async fn list_location_open_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LocationOpenLoadsQuery>,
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

    let activity = match normalize_location_open_load_activity(query.activity.as_deref()) {
        Ok(activity) => activity,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let open_loads = match fetch_location_open_loads(
        db,
        company_name,
        id,
        activity.as_deref(),
        location_open_loads_limit(query.limit),
    )
    .await
    {
        Ok(open_loads) => open_loads,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_open_loads_query_failed",
            )
        }
    };

    Json(LocationOpenLoadsResponse {
        location_id: id,
        open_loads,
    })
    .into_response()
}

async fn list_location_documents(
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
    if !location_documents_allowed(&user) {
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_documents(db, company_name, id).await {
        Ok(documents) => Json(LocationDocumentsResponse {
            location_id: id,
            documents,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_query_failed",
        ),
    }
}

async fn update_location_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationDocumentsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !location_documents_allowed(&user) {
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

    let links = match validate_location_documents_update(&request) {
        Ok(links) => links,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    if let Err(error) = validate_location_document_company_scope(db, company_name, &links).await {
        return match error {
            LocationDocumentScopeError::NotFound => {
                api_error(StatusCode::NOT_FOUND, "location_document_not_found")
            }
            LocationDocumentScopeError::QueryFailed => api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_document_scope_query_failed",
            ),
        };
    }

    let before = match fetch_location_documents(db, company_name, id).await {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_query_failed",
            )
        }
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    if sqlx::query(
        "delete from location_document_links where company_name = $1 and location_id = $2",
    )
    .bind(company_name)
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_update_failed",
        );
    }

    if sqlx::query(
        r#"
        update document_links
        set removed_at = now(),
            removed_by_user_id = $3,
            remove_reason = 'location_documents_replaced',
            updated_at = now()
        where company_name = $1
          and linked_record_type = 'location'
          and linked_record_id = $2
          and removed_at is null
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_update_failed",
        );
    }

    for link in &links {
        if sqlx::query(
            r#"
            insert into location_document_links (
                id, company_name, location_id, document_id, location_document_type,
                notes, linked_by_user_id
            )
            values ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(id)
        .bind(link.document_id)
        .bind(&link.location_document_type)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_update_failed",
            );
        }

        if sqlx::query(
            r#"
            insert into document_links (
                id, company_name, document_id, linked_record_type, linked_record_id,
                linked_by_user_id, reason
            )
            values ($1, $2, $3, 'location', $4, $5, $6)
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
        .bind(id)
        .bind(user.id)
        .bind(&link.location_document_type)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_update_failed",
            );
        }
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let after = match fetch_location_documents(db, company_name, id).await {
        Ok(documents) => documents,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_query_failed",
            )
        }
    };
    let changes = location_document_link_changes(&before, &after);
    if write_location_documents_update_audit(
        db,
        &user,
        company_name,
        &location,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_audit_failed",
        );
    }

    Json(LocationDocumentsUpdateResponse {
        location_id: id,
        documents: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn list_location_contacts(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match sqlx::query_as::<_, LocationContactRecord>(
        r#"
        select id,
               entity_id,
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
          and entity_type = 'location'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(name) asc, id asc
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(LocationContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contacts_query_failed",
        ),
    }
}

async fn create_location_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationContactCreateRequest>,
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

    if let Err(error) = validate_location_contact_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let contact_id = Uuid::new_v4();
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    let role = normalize_location_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_location_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| location_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive.unwrap_or(false);
    let do_not_contact = request.do_not_contact.unwrap_or(false);

    let inserted = sqlx::query_as::<_, LocationContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'location', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id,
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
    .bind(normalize_location_text(request.name.as_deref()).unwrap_or_default())
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(active)
    .bind(do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_contact_create_failed",
            );
        }
    };

    if write_location_contact_create_audit(
        db,
        &user,
        company_name,
        id,
        &contact,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_location_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LocationContactUpdateRequest>,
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

    if let Err(error) = validate_location_contact_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_location_contact_update_permission(&user, &request) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let before = match fetch_location_contact_for_company(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_contact_query_failed",
            )
        }
    };

    let name_changed = request.name.is_some();
    let email_changed = request.email.is_some();
    let phone_changed = request.phone.is_some();
    let role_changed = request.role.is_some();
    let preferred_method_changed = request.preferred_communication_method.is_some();
    let active_changed = request.active.is_some();
    let do_not_contact_changed = request.do_not_contact.is_some();

    let updated = sqlx::query_as::<_, LocationContactRecord>(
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
          and entity_type = 'location'
          and entity_id = $2
          and id = $3
        returning id,
                  entity_id,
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
    .bind(normalize_location_text(request.name.as_deref()))
    .bind(email_changed)
    .bind(normalize_location_contact_email(request.email.as_deref()))
    .bind(phone_changed)
    .bind(normalize_location_contact_phone(request.phone.as_deref()))
    .bind(role_changed)
    .bind(normalize_location_contact_role(request.role.as_deref()))
    .bind(preferred_method_changed)
    .bind(normalize_location_contact_method(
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
                "location_contact_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = location_contact_record_changes(&before, &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_contact_update_no_changes",
        );
    }

    if write_location_contact_update_audit(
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
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contact_update_audit_failed",
        );
    }

    let changed_fields = changes
        .into_iter()
        .map(|change| change.field.to_string())
        .collect::<Vec<_>>();

    Json(LocationContactUpdateResponse {
        contact: after,
        changed_fields,
    })
    .into_response()
}

async fn get_location_hours(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_hours_for_company(db, company_name, id).await {
        Ok(Some(row)) => Json(LocationHoursResponse {
            hours: Some(location_hours_record_from_row(row)),
            setup_blockers: Vec::new(),
        })
        .into_response(),
        Ok(None) => Json(LocationHoursResponse {
            hours: None,
            setup_blockers: vec!["missing_location_hours"],
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_hours_query_failed",
        ),
    }
}

async fn update_location_hours(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationHoursUpdateRequest>,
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

    let normalized = match validate_location_hours_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let before = match fetch_location_hours_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_hours_record_from_row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_hours_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_hours_project_update(existing, &normalized);
        if location_hours_record_changes(Some(existing), &projected).is_empty() {
            return api_error(StatusCode::BAD_REQUEST, "location_hours_update_no_changes");
        }
    }

    let hours_id = before
        .as_ref()
        .map(|hours| hours.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationHoursRow>(
        r#"
        insert into location_hours (
            id,
            company_name,
            location_id,
            timezone,
            standard_business_hours,
            shipping_hours,
            receiving_hours,
            appointment_hours,
            guard_shack_hours,
            lunch_windows,
            weekends,
            holidays,
            blackout_dates,
            temporary_closures
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        on conflict (company_name, location_id) do update
        set timezone = coalesce(excluded.timezone, location_hours.timezone),
            standard_business_hours = case when $15 then excluded.standard_business_hours else location_hours.standard_business_hours end,
            shipping_hours = case when $16 then excluded.shipping_hours else location_hours.shipping_hours end,
            receiving_hours = case when $17 then excluded.receiving_hours else location_hours.receiving_hours end,
            appointment_hours = case when $18 then excluded.appointment_hours else location_hours.appointment_hours end,
            guard_shack_hours = case when $19 then excluded.guard_shack_hours else location_hours.guard_shack_hours end,
            lunch_windows = case when $20 then excluded.lunch_windows else location_hours.lunch_windows end,
            weekends = case when $21 then excluded.weekends else location_hours.weekends end,
            holidays = case when $22 then excluded.holidays else location_hours.holidays end,
            blackout_dates = case when $23 then excluded.blackout_dates else location_hours.blackout_dates end,
            temporary_closures = case when $24 then excluded.temporary_closures else location_hours.temporary_closures end,
            updated_at = now()
        returning id,
                  location_id,
                  timezone,
                  standard_business_hours,
                  shipping_hours,
                  receiving_hours,
                  appointment_hours,
                  guard_shack_hours,
                  lunch_windows,
                  weekends,
                  holidays,
                  blackout_dates,
                  temporary_closures,
                  created_at,
                  updated_at
        "#,
    )
    .bind(hours_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.timezone)
    .bind(
        normalized
            .standard_business_hours
            .as_deref()
            .unwrap_or("{}"),
    )
    .bind(normalized.shipping_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.receiving_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.appointment_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.guard_shack_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.lunch_windows.as_deref().unwrap_or("[]"))
    .bind(normalized.weekends.as_deref().unwrap_or("{}"))
    .bind(normalized.holidays.as_deref().unwrap_or("[]"))
    .bind(normalized.blackout_dates.as_deref().unwrap_or("[]"))
    .bind(normalized.temporary_closures.as_deref().unwrap_or("[]"))
    .bind(normalized.standard_business_hours.is_some())
    .bind(normalized.shipping_hours.is_some())
    .bind(normalized.receiving_hours.is_some())
    .bind(normalized.appointment_hours.is_some())
    .bind(normalized.guard_shack_hours.is_some())
    .bind(normalized.lunch_windows.is_some())
    .bind(normalized.weekends.is_some())
    .bind(normalized.holidays.is_some())
    .bind(normalized.blackout_dates.is_some())
    .bind(normalized.temporary_closures.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_hours_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_hours_update_failed",
            )
        }
    };

    let changes = location_hours_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "location_hours_update_no_changes");
    }

    if write_location_hours_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_hours_update_audit_failed",
        );
    }

    Json(LocationHoursUpdateResponse {
        hours: after,
        setup_blockers: Vec::new(),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_calendar(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_calendar_for_company(db, company_name, id).await {
        Ok(Some(row)) => Json(LocationCalendarResponse {
            calendar: Some(location_calendar_record_from_row(row)),
            setup_blockers: Vec::new(),
            linked_workflows: location_calendar_linked_workflows(),
        })
        .into_response(),
        Ok(None) => Json(LocationCalendarResponse {
            calendar: None,
            setup_blockers: vec!["missing_location_calendar"],
            linked_workflows: location_calendar_linked_workflows(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_calendar_query_failed",
        ),
    }
}

async fn update_location_calendar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationCalendarUpdateRequest>,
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

    let normalized = match validate_location_calendar_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let before = match fetch_location_calendar_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_calendar_record_from_row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_calendar_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_calendar_project_update(existing, &normalized);
        if location_calendar_record_changes(Some(existing), &projected).is_empty() {
            return api_error(
                StatusCode::BAD_REQUEST,
                "location_calendar_update_no_changes",
            );
        }
    }

    let calendar_id = before
        .as_ref()
        .map(|calendar| calendar.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationCalendarRow>(
        r#"
        insert into location_calendars (
            id,
            company_name,
            location_id,
            timezone,
            holidays,
            temporary_closures,
            blackout_dates,
            special_operating_windows
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, location_id) do update
        set timezone = coalesce(excluded.timezone, location_calendars.timezone),
            holidays = case when $9 then excluded.holidays else location_calendars.holidays end,
            temporary_closures = case when $10 then excluded.temporary_closures else location_calendars.temporary_closures end,
            blackout_dates = case when $11 then excluded.blackout_dates else location_calendars.blackout_dates end,
            special_operating_windows = case when $12 then excluded.special_operating_windows else location_calendars.special_operating_windows end,
            updated_at = now()
        returning id,
                  location_id,
                  timezone,
                  holidays,
                  temporary_closures,
                  blackout_dates,
                  special_operating_windows,
                  created_at,
                  updated_at
        "#,
    )
    .bind(calendar_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.timezone)
    .bind(normalized.holidays.as_deref().unwrap_or("[]"))
    .bind(normalized.temporary_closures.as_deref().unwrap_or("[]"))
    .bind(normalized.blackout_dates.as_deref().unwrap_or("[]"))
    .bind(
        normalized
            .special_operating_windows
            .as_deref()
            .unwrap_or("[]"),
    )
    .bind(normalized.holidays.is_some())
    .bind(normalized.temporary_closures.is_some())
    .bind(normalized.blackout_dates.is_some())
    .bind(normalized.special_operating_windows.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_calendar_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_calendar_update_failed",
            )
        }
    };

    let changes = location_calendar_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_calendar_update_no_changes",
        );
    }

    if write_location_calendar_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_calendar_update_audit_failed",
        );
    }

    Json(LocationCalendarUpdateResponse {
        calendar: after,
        setup_blockers: Vec::new(),
        linked_workflows: location_calendar_linked_workflows(),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_appointment_rules(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_appointment_rules_for_company(db, company_name, id).await {
        Ok(Some(row)) => {
            let rules = location_appointment_rules_record_from_row(row);
            Json(LocationAppointmentRulesResponse {
                setup_blockers: location_appointment_rule_setup_blockers(Some(&rules)),
                appointment_rules: Some(location_appointment_rules_response_record(&rules, &user)),
            })
            .into_response()
        }
        Ok(None) => Json(LocationAppointmentRulesResponse {
            appointment_rules: None,
            setup_blockers: vec!["missing_location_appointment_rules"],
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_appointment_rules_query_failed",
        ),
    }
}

async fn update_location_appointment_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAppointmentRulesUpdateRequest>,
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

    let normalized = match validate_location_appointment_rules_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if normalized.credentials_reference.is_some()
        && !location_appointment_credentials_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "location_appointment_credentials_forbidden",
        );
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    if let Some(contact_id) = normalized.appointment_contact_id {
        match fetch_location_contact_for_company(db, company_name, id, contact_id).await {
            Ok(Some(_)) => {}
            Ok(None) => {
                return api_error(
                    StatusCode::BAD_REQUEST,
                    "linked_appointment_contact_not_found",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_appointment_contact_lookup_failed",
                )
            }
        }
    }

    let before = match fetch_location_appointment_rules_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_appointment_rules_record_from_row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_appointment_rules_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_appointment_rules_project_update(existing, &normalized);
        if location_appointment_rules_record_changes(Some(existing), &projected).is_empty() {
            return api_error(
                StatusCode::BAD_REQUEST,
                "location_appointment_rules_update_no_changes",
            );
        }
    }

    let rule_id = before
        .as_ref()
        .map(|rules| rules.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationAppointmentRulesRow>(
        r#"
        insert into location_appointment_rules (
            id,
            company_name,
            location_id,
            appointment_required,
            fcfs_allowed,
            appointment_method,
            scheduling_lead_time_hours,
            reschedule_rules,
            late_arrival_rules,
            cutoff_times,
            check_in_requirements,
            confirmation_number_required,
            appointment_contact_id,
            appointment_contact,
            scheduling_portal_url,
            credentials_reference
        )
        values ($1, $2, $3, coalesce($4, false), coalesce($5, false), $6, $7, $8, $9, $10, $11, coalesce($12, false), $13, $14, $15, $16)
        on conflict (company_name, location_id) do update
        set appointment_required = case when $17 then excluded.appointment_required else location_appointment_rules.appointment_required end,
            fcfs_allowed = case when $18 then excluded.fcfs_allowed else location_appointment_rules.fcfs_allowed end,
            appointment_method = case when $19 then excluded.appointment_method else location_appointment_rules.appointment_method end,
            scheduling_lead_time_hours = case when $20 then excluded.scheduling_lead_time_hours else location_appointment_rules.scheduling_lead_time_hours end,
            reschedule_rules = case when $21 then excluded.reschedule_rules else location_appointment_rules.reschedule_rules end,
            late_arrival_rules = case when $22 then excluded.late_arrival_rules else location_appointment_rules.late_arrival_rules end,
            cutoff_times = case when $23 then excluded.cutoff_times else location_appointment_rules.cutoff_times end,
            check_in_requirements = case when $24 then excluded.check_in_requirements else location_appointment_rules.check_in_requirements end,
            confirmation_number_required = case when $25 then excluded.confirmation_number_required else location_appointment_rules.confirmation_number_required end,
            appointment_contact_id = case when $26 then excluded.appointment_contact_id else location_appointment_rules.appointment_contact_id end,
            appointment_contact = case when $27 then excluded.appointment_contact else location_appointment_rules.appointment_contact end,
            scheduling_portal_url = case when $28 then excluded.scheduling_portal_url else location_appointment_rules.scheduling_portal_url end,
            credentials_reference = case when $29 then excluded.credentials_reference else location_appointment_rules.credentials_reference end,
            updated_at = now()
        returning id,
                  location_id,
                  appointment_required,
                  fcfs_allowed,
                  appointment_method,
                  scheduling_lead_time_hours,
                  reschedule_rules,
                  late_arrival_rules,
                  cutoff_times,
                  check_in_requirements,
                  confirmation_number_required,
                  appointment_contact_id,
                  appointment_contact,
                  scheduling_portal_url,
                  credentials_reference,
                  created_at,
                  updated_at
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(id)
    .bind(normalized.appointment_required)
    .bind(normalized.fcfs_allowed)
    .bind(&normalized.appointment_method)
    .bind(normalized.scheduling_lead_time_hours)
    .bind(normalized.reschedule_rules.as_deref().unwrap_or("{}"))
    .bind(normalized.late_arrival_rules.as_deref().unwrap_or("{}"))
    .bind(normalized.cutoff_times.as_deref().unwrap_or("{}"))
    .bind(normalized.check_in_requirements.as_deref().unwrap_or("{}"))
    .bind(normalized.confirmation_number_required)
    .bind(normalized.appointment_contact_id)
    .bind(&normalized.appointment_contact)
    .bind(&normalized.scheduling_portal_url)
    .bind(&normalized.credentials_reference)
    .bind(normalized.appointment_required.is_some())
    .bind(normalized.fcfs_allowed.is_some())
    .bind(normalized.appointment_method.is_some())
    .bind(normalized.scheduling_lead_time_hours.is_some())
    .bind(normalized.reschedule_rules.is_some())
    .bind(normalized.late_arrival_rules.is_some())
    .bind(normalized.cutoff_times.is_some())
    .bind(normalized.check_in_requirements.is_some())
    .bind(normalized.confirmation_number_required.is_some())
    .bind(normalized.appointment_contact_id.is_some())
    .bind(normalized.appointment_contact.is_some())
    .bind(normalized.scheduling_portal_url.is_some())
    .bind(normalized.credentials_reference.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_appointment_rules_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_appointment_rules_update_failed",
            )
        }
    };

    let changes = location_appointment_rules_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_appointment_rules_update_no_changes",
        );
    }

    if write_location_appointment_rules_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_appointment_rules_update_audit_failed",
        );
    }

    Json(LocationAppointmentRulesUpdateResponse {
        setup_blockers: location_appointment_rule_setup_blockers(Some(&after)),
        appointment_rules: location_appointment_rules_response_record(&after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_access_rules(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_access_rules_for_company(db, company_name, id).await {
        Ok(Some(row)) => {
            let rules = location_access_rules_record_from_row(row);
            Json(LocationAccessRulesResponse {
                setup_blockers: location_access_rule_setup_blockers(Some(&rules)),
                access_rules: Some(rules),
            })
            .into_response()
        }
        Ok(None) => Json(LocationAccessRulesResponse {
            access_rules: None,
            setup_blockers: vec!["missing_location_access_rules"],
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_access_rules_query_failed",
        ),
    }
}

async fn update_location_access_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAccessRulesUpdateRequest>,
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

    let normalized = match validate_location_access_rules_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let before = match fetch_location_access_rules_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_access_rules_record_from_row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_access_rules_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_access_rules_project_update(existing, &normalized);
        if location_access_rules_record_changes(Some(existing), &projected).is_empty() {
            return api_error(
                StatusCode::BAD_REQUEST,
                "location_access_rules_update_no_changes",
            );
        }
    }

    let rule_id = before
        .as_ref()
        .map(|rules| rules.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationAccessRulesRow>(
        r#"
        insert into location_access_rules (
            id,
            company_name,
            location_id,
            dock_count,
            dock_hours,
            trailer_drop_allowed,
            overnight_parking_allowed,
            driver_restroom_available,
            lumper_required,
            scale_on_site,
            pallet_exchange_required,
            load_locks_required,
            straps_required,
            ppe_required,
            ppe_requirements,
            truck_route_notes,
            hazmat_restrictions,
            reefer_plugin_available,
            reefer_plugin_instructions
        )
        values ($1, $2, $3, $4, coalesce($5, '{}'), coalesce($6, false), coalesce($7, false), coalesce($8, false), coalesce($9, false), coalesce($10, false), coalesce($11, false), coalesce($12, false), coalesce($13, false), coalesce($14, false), $15, $16, $17, coalesce($18, false), $19)
        on conflict (company_name, location_id) do update
        set dock_count = case when $20 then excluded.dock_count else location_access_rules.dock_count end,
            dock_hours = case when $21 then excluded.dock_hours else location_access_rules.dock_hours end,
            trailer_drop_allowed = case when $22 then excluded.trailer_drop_allowed else location_access_rules.trailer_drop_allowed end,
            overnight_parking_allowed = case when $23 then excluded.overnight_parking_allowed else location_access_rules.overnight_parking_allowed end,
            driver_restroom_available = case when $24 then excluded.driver_restroom_available else location_access_rules.driver_restroom_available end,
            lumper_required = case when $25 then excluded.lumper_required else location_access_rules.lumper_required end,
            scale_on_site = case when $26 then excluded.scale_on_site else location_access_rules.scale_on_site end,
            pallet_exchange_required = case when $27 then excluded.pallet_exchange_required else location_access_rules.pallet_exchange_required end,
            load_locks_required = case when $28 then excluded.load_locks_required else location_access_rules.load_locks_required end,
            straps_required = case when $29 then excluded.straps_required else location_access_rules.straps_required end,
            ppe_required = case when $30 then excluded.ppe_required else location_access_rules.ppe_required end,
            ppe_requirements = case when $31 then excluded.ppe_requirements else location_access_rules.ppe_requirements end,
            truck_route_notes = case when $32 then excluded.truck_route_notes else location_access_rules.truck_route_notes end,
            hazmat_restrictions = case when $33 then excluded.hazmat_restrictions else location_access_rules.hazmat_restrictions end,
            reefer_plugin_available = case when $34 then excluded.reefer_plugin_available else location_access_rules.reefer_plugin_available end,
            reefer_plugin_instructions = case when $35 then excluded.reefer_plugin_instructions else location_access_rules.reefer_plugin_instructions end,
            updated_at = now()
        returning id,
                  location_id,
                  dock_count,
                  dock_hours,
                  trailer_drop_allowed,
                  overnight_parking_allowed,
                  driver_restroom_available,
                  lumper_required,
                  scale_on_site,
                  pallet_exchange_required,
                  load_locks_required,
                  straps_required,
                  ppe_required,
                  ppe_requirements,
                  truck_route_notes,
                  hazmat_restrictions,
                  reefer_plugin_available,
                  reefer_plugin_instructions,
                  created_at,
                  updated_at
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(id)
    .bind(normalized.dock_count)
    .bind(normalized.dock_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.trailer_drop_allowed)
    .bind(normalized.overnight_parking_allowed)
    .bind(normalized.driver_restroom_available)
    .bind(normalized.lumper_required)
    .bind(normalized.scale_on_site)
    .bind(normalized.pallet_exchange_required)
    .bind(normalized.load_locks_required)
    .bind(normalized.straps_required)
    .bind(normalized.ppe_required)
    .bind(&normalized.ppe_requirements)
    .bind(&normalized.truck_route_notes)
    .bind(&normalized.hazmat_restrictions)
    .bind(normalized.reefer_plugin_available)
    .bind(&normalized.reefer_plugin_instructions)
    .bind(normalized.dock_count.is_some())
    .bind(normalized.dock_hours.is_some())
    .bind(normalized.trailer_drop_allowed.is_some())
    .bind(normalized.overnight_parking_allowed.is_some())
    .bind(normalized.driver_restroom_available.is_some())
    .bind(normalized.lumper_required.is_some())
    .bind(normalized.scale_on_site.is_some())
    .bind(normalized.pallet_exchange_required.is_some())
    .bind(normalized.load_locks_required.is_some())
    .bind(normalized.straps_required.is_some())
    .bind(normalized.ppe_required.is_some())
    .bind(normalized.ppe_requirements.is_some())
    .bind(normalized.truck_route_notes.is_some())
    .bind(normalized.hazmat_restrictions.is_some())
    .bind(normalized.reefer_plugin_available.is_some())
    .bind(normalized.reefer_plugin_instructions.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_access_rules_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_access_rules_update_failed",
            )
        }
    };

    let changes = location_access_rules_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_access_rules_update_no_changes",
        );
    }

    if write_location_access_rules_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_access_rules_update_audit_failed",
        );
    }

    Json(LocationAccessRulesUpdateResponse {
        setup_blockers: location_access_rule_setup_blockers(Some(&after)),
        access_rules: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_geofence(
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

    match fetch_location_geofence_for_company(db, company_name, id).await {
        Ok(Some(geofence)) => Json(LocationGeofenceResponse { geofence }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geofence_query_failed",
        ),
    }
}

async fn update_location_geofence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationGeofenceUpdateRequest>,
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

    let normalized = match validate_location_geofence_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_geofence_for_company(db, company_name, id).await {
        Ok(Some(geofence)) => geofence,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geofence_query_failed",
            )
        }
    };

    let projected = location_geofence_project_update(&before, &normalized);
    if let Err(error) = validate_projected_location_geofence(&projected) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if location_geofence_record_changes(&before, &projected).is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_geofence_update_no_changes",
        );
    }

    let updated = sqlx::query_as::<_, LocationGeofenceRecord>(
        r#"
        update locations
        set latitude = case when $3 then $4 else latitude end,
            longitude = case when $5 then $6 else longitude end,
            geofence_radius_meters = case when $7 then $8 else geofence_radius_meters end,
            geofence_confidence = case when $9 then $10 else geofence_confidence end,
            geofence_enabled = case when $11 then $12 else geofence_enabled end,
            geofence_source = case when $13 then $14 else geofence_source end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id as location_id,
                  latitude as center_latitude,
                  longitude as center_longitude,
                  geofence_radius_meters as radius_meters,
                  geofence_confidence as confidence,
                  coalesce(geofence_enabled, false) as enabled,
                  geofence_source as source,
                  updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(normalized.center_latitude.is_some())
    .bind(normalized.center_latitude)
    .bind(normalized.center_longitude.is_some())
    .bind(normalized.center_longitude)
    .bind(normalized.radius_meters.is_some())
    .bind(normalized.radius_meters)
    .bind(normalized.confidence.is_some())
    .bind(normalized.confidence)
    .bind(normalized.enabled.is_some())
    .bind(normalized.enabled)
    .bind(normalized.source.is_some())
    .bind(&normalized.source)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(geofence) => geofence,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geofence_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = location_geofence_record_changes(&before, &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_geofence_update_no_changes",
        );
    }

    if write_location_geofence_update_audit(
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
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geofence_update_audit_failed",
        );
    }

    Json(LocationGeofenceUpdateResponse {
        geofence: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_restricted_instructions(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_restricted_instructions_for_company(db, company_name, id).await {
        Ok(Some(row)) => {
            let record = location_restricted_instructions_record_from_row(row);
            Json(LocationRestrictedInstructionsResponse {
                restricted_instructions: Some(location_restricted_instructions_response_record(
                    &record, &user,
                )),
            })
            .into_response()
        }
        Ok(None) => Json(LocationRestrictedInstructionsResponse {
            restricted_instructions: None,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_restricted_instructions_query_failed",
        ),
    }
}

async fn update_location_restricted_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationRestrictedInstructionsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !location_restricted_instructions_allowed(&user) {
        return api_error(
            StatusCode::FORBIDDEN,
            "location_restricted_instructions_forbidden",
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

    let normalized = match validate_location_restricted_instructions_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let before =
        match fetch_location_restricted_instructions_for_company(db, company_name, id).await {
            Ok(row) => row.map(location_restricted_instructions_record_from_row),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_restricted_instructions_query_failed",
                )
            }
        };

    if let Some(existing) = &before {
        let projected = location_restricted_instructions_project_update(existing, &normalized);
        if location_restricted_instructions_record_changes(Some(existing), &projected).is_empty() {
            return api_error(
                StatusCode::BAD_REQUEST,
                "location_restricted_instructions_update_no_changes",
            );
        }
    }

    let rule_id = before
        .as_ref()
        .map(|record| record.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationRestrictedInstructionsRow>(
        r#"
        insert into location_restricted_instructions (
            id,
            company_name,
            location_id,
            gate_code,
            security_instructions,
            restricted_routing_notes,
            sensitive_facility_instructions,
            last_update_reason
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, location_id) do update
        set gate_code = case when $9 then excluded.gate_code else location_restricted_instructions.gate_code end,
            security_instructions = case when $10 then excluded.security_instructions else location_restricted_instructions.security_instructions end,
            restricted_routing_notes = case when $11 then excluded.restricted_routing_notes else location_restricted_instructions.restricted_routing_notes end,
            sensitive_facility_instructions = case when $12 then excluded.sensitive_facility_instructions else location_restricted_instructions.sensitive_facility_instructions end,
            last_update_reason = excluded.last_update_reason,
            updated_at = now()
        returning id,
                  location_id,
                  gate_code,
                  security_instructions,
                  restricted_routing_notes,
                  sensitive_facility_instructions,
                  last_update_reason,
                  created_at,
                  updated_at
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.gate_code)
    .bind(&normalized.security_instructions)
    .bind(&normalized.restricted_routing_notes)
    .bind(&normalized.sensitive_facility_instructions)
    .bind(&normalized.reason)
    .bind(normalized.gate_code.is_some())
    .bind(normalized.security_instructions.is_some())
    .bind(normalized.restricted_routing_notes.is_some())
    .bind(normalized.sensitive_facility_instructions.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_restricted_instructions_record_from_row(row),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_restricted_instructions_update_failed",
            )
        }
    };

    let changes = location_restricted_instructions_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_restricted_instructions_update_no_changes",
        );
    }

    if write_location_restricted_instructions_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        &normalized.reason,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_restricted_instructions_update_audit_failed",
        );
    }

    Json(LocationRestrictedInstructionsUpdateResponse {
        restricted_instructions: location_restricted_instructions_response_record(&after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_instructions(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match fetch_location_instructions_for_company(db, company_name, id).await {
        Ok(Some(row)) => Json(LocationInstructionsResponse {
            instructions: Some(location_instructions_response_record(&row, &user)),
        })
        .into_response(),
        Ok(None) => Json(LocationInstructionsResponse { instructions: None }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_instructions_query_failed",
        ),
    }
}

async fn update_location_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationInstructionsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if request.restricted_instructions.is_some() && !location_restricted_instructions_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "location_restricted_instructions_forbidden",
        );
    }

    let normalized = match validate_location_instructions_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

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

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let before = match fetch_location_instructions_for_company(db, company_name, id).await {
        Ok(row) => row,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_instructions_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_instructions_project_update(existing, &normalized);
        if location_instructions_record_changes(Some(existing), &projected).is_empty() {
            return api_error(
                StatusCode::BAD_REQUEST,
                "location_instructions_update_no_changes",
            );
        }
    }

    let instruction_id = before
        .as_ref()
        .map(|record| record.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationInstructionsRow>(
        r#"
        insert into location_instructions (
            id,
            company_name,
            location_id,
            internal_dispatch_instructions,
            driver_facing_instructions,
            restricted_instructions,
            link_to_loads,
            link_to_new_load,
            last_update_reason,
            updated_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, coalesce($7, true), coalesce($8, true), $9, $10)
        on conflict (company_name, location_id) do update
        set internal_dispatch_instructions = case when $11 then excluded.internal_dispatch_instructions else location_instructions.internal_dispatch_instructions end,
            driver_facing_instructions = case when $12 then excluded.driver_facing_instructions else location_instructions.driver_facing_instructions end,
            restricted_instructions = case when $13 then excluded.restricted_instructions else location_instructions.restricted_instructions end,
            link_to_loads = case when $14 then excluded.link_to_loads else location_instructions.link_to_loads end,
            link_to_new_load = case when $15 then excluded.link_to_new_load else location_instructions.link_to_new_load end,
            last_update_reason = excluded.last_update_reason,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_at = now()
        returning id,
                  location_id,
                  internal_dispatch_instructions,
                  driver_facing_instructions,
                  restricted_instructions,
                  link_to_loads,
                  link_to_new_load,
                  last_update_reason,
                  created_at,
                  updated_at
        "#,
    )
    .bind(instruction_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.internal_dispatch_instructions)
    .bind(&normalized.driver_facing_instructions)
    .bind(&normalized.restricted_instructions)
    .bind(normalized.link_to_loads)
    .bind(normalized.link_to_new_load)
    .bind(normalized.reason.as_deref())
    .bind(user.id)
    .bind(normalized.internal_dispatch_instructions.is_some())
    .bind(normalized.driver_facing_instructions.is_some())
    .bind(normalized.restricted_instructions.is_some())
    .bind(normalized.link_to_loads.is_some())
    .bind(normalized.link_to_new_load.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => row,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_instructions_update_failed",
            )
        }
    };
    let changes = location_instructions_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "location_instructions_update_no_changes",
        );
    }

    if write_location_instructions_update_audit(
        db,
        &user,
        company_name,
        &location,
        before.as_ref(),
        &after,
        &changes,
        normalized.reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_instructions_audit_failed",
        );
    }

    Json(LocationInstructionsUpdateResponse {
        instructions: location_instructions_response_record(&after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn list_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LocationListQuery>,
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

    let term = query.q.unwrap_or_default();
    let search = term.trim();
    if search.chars().count() < 2 {
        return Json(LocationListResponse {
            locations: Vec::new(),
        })
        .into_response();
    }
    let limit = query.limit.unwrap_or(10).clamp(1, 25);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );

    match sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where company_name = $1
          and (
              name ilike $2 escape '\'
              or coalesce(city, '') ilike $2 escape '\'
              or coalesce(state, '') ilike $2 escape '\'
              or coalesce(postal_code, '') ilike $2 escape '\'
          )
        order by lower(name) asc, id asc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(pattern)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(locations) => Json(LocationListResponse { locations }).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }
}

async fn get_location(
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

    let location = match sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let geocode = match fetch_location_geocode_for_company(db, id, company_name).await {
        Ok(summary) => summary,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    Json(LocationDetailResponse {
        location,
        geocode: location_geocode_response(&geocode, &user),
    })
    .into_response()
}

async fn fetch_location_for_company(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Option<LocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_location_contact_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<LocationContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationContactRecord>(
        r#"
        select id,
               entity_id,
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
          and entity_type = 'location'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn fetch_location_customer_links(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Vec<LocationCustomerLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationCustomerLinkRecord>(
        r#"
        select link.id,
               link.location_id,
               link.customer_id,
               customers.name as customer_name,
               link.relationship_type,
               link.active,
               link.appointment_rules,
               link.access_rules,
               link.notes,
               link.created_at,
               link.updated_at
        from location_customer_links link
        join customers
          on customers.id = link.customer_id
         and customers.company_name = link.company_name
        where link.company_name = $1 and link.location_id = $2
        order by link.active desc, lower(customers.name), link.customer_id
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_all(db)
    .await
}

async fn fetch_location_carrier_links(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Vec<LocationCarrierLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationCarrierLinkRecord>(
        r#"
        select link.id,
               link.location_id,
               link.carrier_id,
               carriers.name as carrier_name,
               link.relationship_type,
               link.active,
               link.terminal_rules,
               link.yard_rules,
               link.shop_rules,
               link.notes,
               link.created_at,
               link.updated_at
        from location_carrier_links link
        join carriers
          on carriers.id = link.carrier_id
         and carriers.company_name = link.company_name
        where link.company_name = $1 and link.location_id = $2
        order by link.active desc, lower(carriers.name), link.carrier_id
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_all(db)
    .await
}

async fn fetch_location_load_history(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    limit: i64,
) -> Result<Vec<LocationLoadHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationLoadHistoryRecord>(
        r#"
        with matched_stops as (
            select loads.id as load_id,
                   'pickup'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.origin_location_id = $2

            union all

            select loads.id as load_id,
                   'delivery'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.destination_location_id = $2

            union all

            select loads.id as load_id,
                   lower(geofences.geofence_type) as activity_type,
                   max(load_events.created_at) as activity_updated_at
            from loads
            join load_events
              on load_events.load_id = loads.id
            join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.location_id = $2
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where loads.company_name = $1
              and lower(geofences.geofence_type) in ('pickup', 'delivery', 'yard', 'terminal', 'shop')
            group by loads.id, lower(geofences.geofence_type)
        ),
        ranked_stops as (
            select distinct on (load_id, activity_type)
                   load_id,
                   activity_type,
                   activity_updated_at
            from matched_stops
            order by load_id, activity_type, activity_updated_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               ranked_stops.activity_type,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               appointment_event.appointment_start_at,
               appointment_event.appointment_end_at,
               arrival_event.arrival_at,
               departure_event.departure_at,
               detention_event.dwell_minutes,
               detention_event.detention_state,
               loads.status,
               loads.updated_at
        from ranked_stops
        join loads
          on loads.id = ranked_stops.load_id
         and loads.company_name = $1
        left join customers
          on customers.id = loads.customer_id
         and customers.company_name = loads.company_name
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
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.id = carrier_identity.carrier_id
             and carriers.company_name = loads.company_name
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state,
                   coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) as appointment_start_at,
                   coalesce(load_appointments.confirmed_end_at, load_appointments.requested_end_at) as appointment_end_at
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = ranked_stops.activity_type
              and ranked_stops.activity_type in ('pickup', 'delivery')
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
            where load_events.load_id = loads.id
              and (
                  geofences.location_id = $2
                  or load_events.event_data->>'location_id' = $2::text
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
            where load_events.load_id = loads.id
              and (
                  geofences.location_id = $2
                  or load_events.event_data->>'location_id' = $2::text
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
              and load_detention_events.stop_type = ranked_stops.activity_type
              and ranked_stops.activity_type in ('pickup', 'delivery')
            order by load_detention_events.updated_at desc
            limit 1
        ) detention_event on true
        order by coalesce(
                     departure_event.departure_at,
                     arrival_event.arrival_at,
                     appointment_event.appointment_start_at,
                     ranked_stops.activity_updated_at,
                     loads.updated_at
                 ) desc,
                 loads.updated_at desc,
                 loads.id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_location_open_loads(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    activity: Option<&str>,
    limit: i64,
) -> Result<Vec<LocationOpenLoadRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationOpenLoadRecord>(
        r#"
        with matched_stops as (
            select loads.id as load_id,
                   'pickup'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.origin_location_id = $2
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')

            union all

            select loads.id as load_id,
                   'delivery'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.destination_location_id = $2
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')

            union all

            select loads.id as load_id,
                   lower(geofences.geofence_type) as activity_type,
                   max(load_events.created_at) as activity_updated_at
            from loads
            join load_events
              on load_events.load_id = loads.id
            join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.location_id = $2
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where loads.company_name = $1
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')
              and lower(geofences.geofence_type) in ('yard', 'terminal')
            group by loads.id, lower(geofences.geofence_type)
        ),
        ranked_stops as (
            select distinct on (load_id, activity_type)
                   load_id,
                   activity_type,
                   activity_updated_at
            from matched_stops
            order by load_id, activity_type, activity_updated_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               '/tracking?selected_id=' || loads.id::text as tracking_route,
               ranked_stops.activity_type,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               appointment_event.appointment_start_at,
               appointment_event.appointment_end_at,
               tracking_event.tracking_state,
               tracking_event.next_check_call_due_at,
               loads.status,
               loads.updated_at
        from ranked_stops
        join loads
          on loads.id = ranked_stops.load_id
         and loads.company_name = $1
        left join customers
          on customers.id = loads.customer_id
         and customers.company_name = loads.company_name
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
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.id = carrier_identity.carrier_id
             and carriers.company_name = loads.company_name
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state,
                   coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) as appointment_start_at,
                   coalesce(load_appointments.confirmed_end_at, load_appointments.requested_end_at) as appointment_end_at
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = ranked_stops.activity_type
              and ranked_stops.activity_type in ('pickup', 'delivery')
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
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'next_check_call_due_at'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        where (
            $3::text is null
            or ranked_stops.activity_type = $3
            or ($3::text = 'appointment' and appointment_event.appointment_id is not null)
        )
        order by coalesce(
                     appointment_event.appointment_start_at,
                     tracking_event.next_check_call_due_at,
                     ranked_stops.activity_updated_at,
                     loads.updated_at
                 ) asc nulls last,
                 loads.updated_at desc,
                 loads.id
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(activity)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_location_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Vec<LocationDocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationDocumentRecord>(
        r#"
        select link.id as link_id,
               link.location_id,
               documents.id as document_id,
               documents.file_name,
               documents.document_type,
               link.location_document_type,
               documents.status,
               coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
               case
                   when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                   when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                   when lower(documents.status) in ('rejected', 'deleted', 'purged', 'archived', 'legal_hold') then 'blocked_status'
                   else null::text
               end as blocked_state,
               coalesce(nullif(documents.source, ''), 'upload') as source,
               documents.received_at,
               link.notes,
               documents.created_at as document_created_at,
               documents.updated_at as document_updated_at,
               link.created_at as linked_at
        from location_document_links link
        join documents
          on documents.id = link.document_id
         and documents.company_name = link.company_name
        where link.company_name = $1
          and link.location_id = $2
        order by
            case link.location_document_type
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
    .bind(location_id)
    .fetch_all(db)
    .await
}

async fn fetch_location_hours_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationHoursRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationHoursRow>(
        r#"
        select id,
               location_id,
               timezone,
               standard_business_hours,
               shipping_hours,
               receiving_hours,
               appointment_hours,
               guard_shack_hours,
               lunch_windows,
               weekends,
               holidays,
               blackout_dates,
               temporary_closures,
               created_at,
               updated_at
        from location_hours
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_hours_record_from_row(row: LocationHoursRow) -> LocationHoursRecord {
    LocationHoursRecord {
        id: row.id,
        location_id: row.location_id,
        timezone: row.timezone,
        standard_business_hours: location_hours_json(&row.standard_business_hours, "{}"),
        shipping_hours: location_hours_json(&row.shipping_hours, "{}"),
        receiving_hours: location_hours_json(&row.receiving_hours, "{}"),
        appointment_hours: location_hours_json(&row.appointment_hours, "{}"),
        guard_shack_hours: location_hours_json(&row.guard_shack_hours, "{}"),
        lunch_windows: location_hours_json(&row.lunch_windows, "[]"),
        weekends: location_hours_json(&row.weekends, "{}"),
        holidays: location_hours_json(&row.holidays, "[]"),
        blackout_dates: location_hours_json(&row.blackout_dates, "[]"),
        temporary_closures: location_hours_json(&row.temporary_closures, "[]"),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_hours_project_update(
    before: &LocationHoursRecord,
    update: &NormalizedLocationHoursUpdate,
) -> LocationHoursRecord {
    let mut projected = before.clone();
    if update.timezone.is_some() {
        projected.timezone = update.timezone.clone();
    }
    if let Some(value) = update.standard_business_hours.as_deref() {
        projected.standard_business_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.shipping_hours.as_deref() {
        projected.shipping_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.receiving_hours.as_deref() {
        projected.receiving_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.appointment_hours.as_deref() {
        projected.appointment_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.guard_shack_hours.as_deref() {
        projected.guard_shack_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.lunch_windows.as_deref() {
        projected.lunch_windows = location_hours_json(value, "[]");
    }
    if let Some(value) = update.weekends.as_deref() {
        projected.weekends = location_hours_json(value, "{}");
    }
    if let Some(value) = update.holidays.as_deref() {
        projected.holidays = location_hours_json(value, "[]");
    }
    if let Some(value) = update.blackout_dates.as_deref() {
        projected.blackout_dates = location_hours_json(value, "[]");
    }
    if let Some(value) = update.temporary_closures.as_deref() {
        projected.temporary_closures = location_hours_json(value, "[]");
    }
    projected
}

fn location_hours_json(value: &str, default_value: &str) -> serde_json::Value {
    serde_json::from_str(value)
        .or_else(|_| serde_json::from_str(default_value))
        .unwrap_or(serde_json::Value::Null)
}

async fn fetch_location_calendar_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationCalendarRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationCalendarRow>(
        r#"
        select id,
               location_id,
               timezone,
               holidays,
               temporary_closures,
               blackout_dates,
               special_operating_windows,
               created_at,
               updated_at
        from location_calendars
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_calendar_record_from_row(row: LocationCalendarRow) -> LocationCalendarRecord {
    LocationCalendarRecord {
        id: row.id,
        location_id: row.location_id,
        timezone: row.timezone,
        holidays: location_hours_json(&row.holidays, "[]"),
        temporary_closures: location_hours_json(&row.temporary_closures, "[]"),
        blackout_dates: location_hours_json(&row.blackout_dates, "[]"),
        special_operating_windows: location_hours_json(&row.special_operating_windows, "[]"),
        linked_workflows: location_calendar_linked_workflows()
            .into_iter()
            .map(str::to_string)
            .collect(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_calendar_project_update(
    before: &LocationCalendarRecord,
    update: &NormalizedLocationCalendarUpdate,
) -> LocationCalendarRecord {
    let mut projected = before.clone();
    if update.timezone.is_some() {
        projected.timezone = update.timezone.clone();
    }
    if let Some(value) = update.holidays.as_deref() {
        projected.holidays = location_hours_json(value, "[]");
    }
    if let Some(value) = update.temporary_closures.as_deref() {
        projected.temporary_closures = location_hours_json(value, "[]");
    }
    if let Some(value) = update.blackout_dates.as_deref() {
        projected.blackout_dates = location_hours_json(value, "[]");
    }
    if let Some(value) = update.special_operating_windows.as_deref() {
        projected.special_operating_windows = location_hours_json(value, "[]");
    }
    projected
}

fn location_calendar_linked_workflows() -> Vec<&'static str> {
    vec!["appointments", "detention", "tracking", "tasks"]
}

async fn fetch_location_appointment_rules_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationAppointmentRulesRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationAppointmentRulesRow>(
        r#"
        select id,
               location_id,
               appointment_required,
               fcfs_allowed,
               appointment_method,
               scheduling_lead_time_hours,
               reschedule_rules,
               late_arrival_rules,
               cutoff_times,
               check_in_requirements,
               confirmation_number_required,
               appointment_contact_id,
               appointment_contact,
               scheduling_portal_url,
               credentials_reference,
               created_at,
               updated_at
        from location_appointment_rules
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_appointment_rules_record_from_row(
    row: LocationAppointmentRulesRow,
) -> LocationAppointmentRulesRecord {
    LocationAppointmentRulesRecord {
        id: row.id,
        location_id: row.location_id,
        appointment_required: row.appointment_required,
        fcfs_allowed: row.fcfs_allowed,
        appointment_method: row.appointment_method,
        scheduling_lead_time_hours: row.scheduling_lead_time_hours,
        reschedule_rules: location_hours_json(&row.reschedule_rules, "{}"),
        late_arrival_rules: location_hours_json(&row.late_arrival_rules, "{}"),
        cutoff_times: location_hours_json(&row.cutoff_times, "{}"),
        check_in_requirements: location_hours_json(&row.check_in_requirements, "{}"),
        confirmation_number_required: row.confirmation_number_required,
        appointment_contact_id: row.appointment_contact_id,
        appointment_contact: row.appointment_contact,
        scheduling_portal_url: row.scheduling_portal_url,
        credentials_reference_present: row.credentials_reference.is_some(),
        credentials_reference: row.credentials_reference,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_appointment_rules_project_update(
    before: &LocationAppointmentRulesRecord,
    update: &NormalizedLocationAppointmentRulesUpdate,
) -> LocationAppointmentRulesRecord {
    let mut projected = before.clone();
    if let Some(value) = update.appointment_required {
        projected.appointment_required = value;
    }
    if let Some(value) = update.fcfs_allowed {
        projected.fcfs_allowed = value;
    }
    if update.appointment_method.is_some() {
        projected.appointment_method = update.appointment_method.clone();
    }
    if let Some(value) = update.scheduling_lead_time_hours {
        projected.scheduling_lead_time_hours = Some(value);
    }
    if let Some(value) = update.reschedule_rules.as_deref() {
        projected.reschedule_rules = location_hours_json(value, "{}");
    }
    if let Some(value) = update.late_arrival_rules.as_deref() {
        projected.late_arrival_rules = location_hours_json(value, "{}");
    }
    if let Some(value) = update.cutoff_times.as_deref() {
        projected.cutoff_times = location_hours_json(value, "{}");
    }
    if let Some(value) = update.check_in_requirements.as_deref() {
        projected.check_in_requirements = location_hours_json(value, "{}");
    }
    if let Some(value) = update.confirmation_number_required {
        projected.confirmation_number_required = value;
    }
    if update.appointment_contact_id.is_some() {
        projected.appointment_contact_id = update.appointment_contact_id;
    }
    if update.appointment_contact.is_some() {
        projected.appointment_contact = update.appointment_contact.clone();
    }
    if update.scheduling_portal_url.is_some() {
        projected.scheduling_portal_url = update.scheduling_portal_url.clone();
    }
    if update.credentials_reference.is_some() {
        projected.credentials_reference = update.credentials_reference.clone();
        projected.credentials_reference_present = projected.credentials_reference.is_some();
    }
    projected
}

fn location_appointment_rules_response_record(
    rules: &LocationAppointmentRulesRecord,
    user: &AuthUser,
) -> LocationAppointmentRulesRecord {
    let mut response = rules.clone();
    response.credentials_reference_present = response.credentials_reference.is_some();
    if !location_appointment_credentials_allowed(user) {
        response.credentials_reference = None;
    }
    response
}

fn location_appointment_rule_setup_blockers(
    rules: Option<&LocationAppointmentRulesRecord>,
) -> Vec<&'static str> {
    let Some(rules) = rules else {
        return vec!["missing_location_appointment_rules"];
    };
    if !rules.appointment_required {
        return Vec::new();
    }
    let mut blockers = Vec::new();
    if rules.appointment_method.is_none() {
        blockers.push("missing_location_appointment_method");
    }
    if rules.scheduling_lead_time_hours.is_none() {
        blockers.push("missing_location_appointment_lead_time");
    }
    if rules.appointment_contact_id.is_none() && rules.appointment_contact.is_none() {
        blockers.push("missing_location_appointment_contact");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.scheduling_portal_url.is_none()
    {
        blockers.push("missing_location_scheduling_portal_url");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.credentials_reference.is_none()
    {
        blockers.push("missing_location_credentials_reference");
    }
    blockers
}

async fn fetch_location_access_rules_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationAccessRulesRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationAccessRulesRow>(
        r#"
        select id,
               location_id,
               dock_count,
               dock_hours,
               trailer_drop_allowed,
               overnight_parking_allowed,
               driver_restroom_available,
               lumper_required,
               scale_on_site,
               pallet_exchange_required,
               load_locks_required,
               straps_required,
               ppe_required,
               ppe_requirements,
               truck_route_notes,
               hazmat_restrictions,
               reefer_plugin_available,
               reefer_plugin_instructions,
               created_at,
               updated_at
        from location_access_rules
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_access_rules_record_from_row(row: LocationAccessRulesRow) -> LocationAccessRulesRecord {
    LocationAccessRulesRecord {
        id: row.id,
        location_id: row.location_id,
        dock_count: row.dock_count,
        dock_hours: location_hours_json(&row.dock_hours, "{}"),
        trailer_drop_allowed: row.trailer_drop_allowed,
        overnight_parking_allowed: row.overnight_parking_allowed,
        driver_restroom_available: row.driver_restroom_available,
        lumper_required: row.lumper_required,
        scale_on_site: row.scale_on_site,
        pallet_exchange_required: row.pallet_exchange_required,
        load_locks_required: row.load_locks_required,
        straps_required: row.straps_required,
        ppe_required: row.ppe_required,
        ppe_requirements: row.ppe_requirements,
        truck_route_notes: row.truck_route_notes,
        hazmat_restrictions: row.hazmat_restrictions,
        reefer_plugin_available: row.reefer_plugin_available,
        reefer_plugin_instructions: row.reefer_plugin_instructions,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_access_rules_project_update(
    before: &LocationAccessRulesRecord,
    update: &NormalizedLocationAccessRulesUpdate,
) -> LocationAccessRulesRecord {
    let mut projected = before.clone();
    if let Some(value) = update.dock_count {
        projected.dock_count = Some(value);
    }
    if let Some(value) = update.dock_hours.as_deref() {
        projected.dock_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.trailer_drop_allowed {
        projected.trailer_drop_allowed = value;
    }
    if let Some(value) = update.overnight_parking_allowed {
        projected.overnight_parking_allowed = value;
    }
    if let Some(value) = update.driver_restroom_available {
        projected.driver_restroom_available = value;
    }
    if let Some(value) = update.lumper_required {
        projected.lumper_required = value;
    }
    if let Some(value) = update.scale_on_site {
        projected.scale_on_site = value;
    }
    if let Some(value) = update.pallet_exchange_required {
        projected.pallet_exchange_required = value;
    }
    if let Some(value) = update.load_locks_required {
        projected.load_locks_required = value;
    }
    if let Some(value) = update.straps_required {
        projected.straps_required = value;
    }
    if let Some(value) = update.ppe_required {
        projected.ppe_required = value;
    }
    if update.ppe_requirements.is_some() {
        projected.ppe_requirements = update.ppe_requirements.clone();
    }
    if update.truck_route_notes.is_some() {
        projected.truck_route_notes = update.truck_route_notes.clone();
    }
    if update.hazmat_restrictions.is_some() {
        projected.hazmat_restrictions = update.hazmat_restrictions.clone();
    }
    if let Some(value) = update.reefer_plugin_available {
        projected.reefer_plugin_available = value;
    }
    if update.reefer_plugin_instructions.is_some() {
        projected.reefer_plugin_instructions = update.reefer_plugin_instructions.clone();
    }
    projected
}

fn location_access_rule_setup_blockers(
    rules: Option<&LocationAccessRulesRecord>,
) -> Vec<&'static str> {
    let Some(rules) = rules else {
        return vec!["missing_location_access_rules"];
    };
    let mut blockers = Vec::new();
    if rules.dock_count.is_none() {
        blockers.push("missing_location_dock_count");
    }
    if rules.ppe_required && rules.ppe_requirements.is_none() {
        blockers.push("missing_location_ppe_requirements");
    }
    if rules.reefer_plugin_available && rules.reefer_plugin_instructions.is_none() {
        blockers.push("missing_location_reefer_plugin_instructions");
    }
    blockers
}

async fn fetch_location_restricted_instructions_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationRestrictedInstructionsRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationRestrictedInstructionsRow>(
        r#"
        select id,
               location_id,
               gate_code,
               security_instructions,
               restricted_routing_notes,
               sensitive_facility_instructions,
               last_update_reason,
               created_at,
               updated_at
        from location_restricted_instructions
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn fetch_location_instructions_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationInstructionsRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationInstructionsRow>(
        r#"
        select id,
               location_id,
               internal_dispatch_instructions,
               driver_facing_instructions,
               restricted_instructions,
               link_to_loads,
               link_to_new_load,
               last_update_reason,
               created_at,
               updated_at
        from location_instructions
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_restricted_instructions_record_from_row(
    row: LocationRestrictedInstructionsRow,
) -> LocationRestrictedInstructionsRecord {
    LocationRestrictedInstructionsRecord {
        id: row.id,
        location_id: row.location_id,
        gate_code: row.gate_code,
        security_instructions: row.security_instructions,
        restricted_routing_notes: row.restricted_routing_notes,
        sensitive_facility_instructions: row.sensitive_facility_instructions,
        restricted_fields_redacted: false,
        redaction_reason: None,
        last_update_reason: row.last_update_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_instructions_response_record(
    row: &LocationInstructionsRow,
    user: &AuthUser,
) -> LocationInstructionsRecord {
    let restricted_allowed = location_restricted_instructions_allowed(user);
    LocationInstructionsRecord {
        id: row.id,
        location_id: row.location_id,
        internal_dispatch_instructions: row.internal_dispatch_instructions.clone(),
        driver_facing_instructions: row.driver_facing_instructions.clone(),
        restricted_instructions: if restricted_allowed {
            row.restricted_instructions.clone()
        } else {
            row.restricted_instructions
                .as_ref()
                .map(|_| "[restricted]".to_string())
        },
        restricted_fields_redacted: !restricted_allowed && row.restricted_instructions.is_some(),
        redaction_reason: (!restricted_allowed && row.restricted_instructions.is_some())
            .then_some("location_restricted_instructions_permission_required"),
        link_to_loads: row.link_to_loads,
        link_to_new_load: row.link_to_new_load,
        loads_route: format!("/loads?location_id={}", row.location_id),
        new_load_route: format!("/loads/new?location_id={}", row.location_id),
        last_update_reason: row.last_update_reason.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_instructions_project_update(
    existing: &LocationInstructionsRow,
    update: &NormalizedLocationInstructionsUpdate,
) -> LocationInstructionsRow {
    let mut projected = existing.clone();
    if update.internal_dispatch_instructions.is_some() {
        projected.internal_dispatch_instructions = update.internal_dispatch_instructions.clone();
    }
    if update.driver_facing_instructions.is_some() {
        projected.driver_facing_instructions = update.driver_facing_instructions.clone();
    }
    if update.restricted_instructions.is_some() {
        projected.restricted_instructions = update.restricted_instructions.clone();
    }
    if let Some(value) = update.link_to_loads {
        projected.link_to_loads = value;
    }
    if let Some(value) = update.link_to_new_load {
        projected.link_to_new_load = value;
    }
    if update.reason.is_some() {
        projected.last_update_reason = update.reason.clone();
    }
    projected
}

fn location_restricted_instructions_response_record(
    record: &LocationRestrictedInstructionsRecord,
    user: &AuthUser,
) -> LocationRestrictedInstructionsRecord {
    let mut response = record.clone();
    if !location_restricted_instructions_allowed(user) {
        response.gate_code = record
            .gate_code
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.security_instructions = record
            .security_instructions
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.restricted_routing_notes = record
            .restricted_routing_notes
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.sensitive_facility_instructions = record
            .sensitive_facility_instructions
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.restricted_fields_redacted = true;
        response.redaction_reason = Some("location_restricted_instructions_permission_required");
    }
    response
}

fn location_restricted_instructions_project_update(
    before: &LocationRestrictedInstructionsRecord,
    update: &NormalizedLocationRestrictedInstructionsUpdate,
) -> LocationRestrictedInstructionsRecord {
    let mut projected = before.clone();
    if update.gate_code.is_some() {
        projected.gate_code = update.gate_code.clone();
    }
    if update.security_instructions.is_some() {
        projected.security_instructions = update.security_instructions.clone();
    }
    if update.restricted_routing_notes.is_some() {
        projected.restricted_routing_notes = update.restricted_routing_notes.clone();
    }
    if update.sensitive_facility_instructions.is_some() {
        projected.sensitive_facility_instructions = update.sensitive_facility_instructions.clone();
    }
    projected.last_update_reason = Some(update.reason.clone());
    projected
}

async fn fetch_location_geofence_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationGeofenceRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationGeofenceRecord>(
        r#"
        select id as location_id,
               latitude as center_latitude,
               longitude as center_longitude,
               geofence_radius_meters as radius_meters,
               geofence_confidence as confidence,
               coalesce(geofence_enabled, false) as enabled,
               geofence_source as source,
               updated_at
        from locations
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_geofence_project_update(
    before: &LocationGeofenceRecord,
    update: &NormalizedLocationGeofenceUpdate,
) -> LocationGeofenceRecord {
    let mut projected = before.clone();
    if update.center_latitude.is_some() {
        projected.center_latitude = update.center_latitude;
    }
    if update.center_longitude.is_some() {
        projected.center_longitude = update.center_longitude;
    }
    if update.radius_meters.is_some() {
        projected.radius_meters = update.radius_meters;
    }
    if update.confidence.is_some() {
        projected.confidence = update.confidence;
    }
    if let Some(enabled) = update.enabled {
        projected.enabled = enabled;
    }
    if update.source.is_some() {
        projected.source = update.source.clone();
    }
    projected
}

async fn fetch_location_geocode_for_company(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<LocationGeocodeSummary, sqlx::Error> {
    let summary = sqlx::query_as::<_, LocationGeocodeSummary>(
        r#"
        select latitude,
               longitude,
               geocode_confidence,
               geocode_source,
               geocoded_at,
               coalesce(geocode_state, 'missing') as geocode_state,
               coalesce(geocode_required, true) as geocode_required
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    Ok(summary.unwrap_or_else(missing_location_geocode_summary))
}

async fn fetch_location_duplicate_profile(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Option<LocationDuplicateProfile>, sqlx::Error> {
    sqlx::query_as::<_, LocationDuplicateProfile>(
        r#"
        select id,
               name,
               normalized_address,
               latitude,
               longitude,
               coalesce(linked_customer_ids, '{}'::uuid[]) as linked_customer_ids,
               coalesce(linked_carrier_ids, '{}'::uuid[]) as linked_carrier_ids
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_location_duplicate_candidates(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Vec<LocationDuplicateProfile>, sqlx::Error> {
    sqlx::query_as::<_, LocationDuplicateProfile>(
        r#"
        select id,
               name,
               normalized_address,
               latitude,
               longitude,
               coalesce(linked_customer_ids, '{}'::uuid[]) as linked_customer_ids,
               coalesce(linked_carrier_ids, '{}'::uuid[]) as linked_carrier_ids
        from locations
        where company_name = $1 and id <> $2
        order by updated_at desc, id asc
        limit 50
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
}

fn validate_location_create_request(request: &LocationCreateRequest) -> Result<(), &'static str> {
    if normalize_location_text(request.facility_name.as_deref()).is_none() {
        return Err("missing_location_facility_name");
    }
    if normalize_location_text(request.location_type.as_deref()).is_none() {
        return Err("missing_location_type");
    }
    if normalize_location_type(request.location_type.as_deref()).is_none() {
        return Err("invalid_location_type");
    }
    if normalize_location_text(request.status.as_deref()).is_none() {
        return Err("missing_location_status");
    }
    let Some(status) = normalize_location_status(request.status.as_deref()) else {
        return Err("invalid_location_status");
    };
    if location_status_requires_reason(&status)
        && normalize_location_text(request.status_reason.as_deref()).is_none()
    {
        return Err("location_status_reason_required");
    }
    if normalize_location_text(request.address.as_deref()).is_none() {
        return Err("missing_location_address");
    }
    if normalize_location_text(request.city.as_deref()).is_none() {
        return Err("missing_location_city");
    }
    if normalize_location_text(request.state.as_deref()).is_none() {
        return Err("missing_location_state");
    }
    if normalize_location_text(request.postal_code.as_deref()).is_none() {
        return Err("missing_location_postal_code");
    }
    if normalize_location_text(request.country.as_deref()).is_none() {
        return Err("missing_location_country");
    }
    validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )?;
    if normalize_location_text(request.timezone.as_deref()).is_none() && !request.geocode_lookup {
        return Err("missing_location_timezone_or_geocode");
    }

    Ok(())
}

fn validate_location_update_request(request: &LocationUpdateRequest) -> Result<(), &'static str> {
    if !location_update_has_changes(request) {
        return Err("location_update_no_changes");
    }

    for (field, value, error) in [
        (
            "facility_name",
            request.facility_name.as_deref(),
            "missing_location_facility_name",
        ),
        (
            "location_type",
            request.location_type.as_deref(),
            "missing_location_type",
        ),
        (
            "status",
            request.status.as_deref(),
            "missing_location_status",
        ),
        (
            "status_reason",
            request.status_reason.as_deref(),
            "missing_location_status_reason",
        ),
        (
            "address",
            request.address.as_deref(),
            "missing_location_address",
        ),
        ("city", request.city.as_deref(), "missing_location_city"),
        ("state", request.state.as_deref(), "missing_location_state"),
        (
            "postal_code",
            request.postal_code.as_deref(),
            "missing_location_postal_code",
        ),
        (
            "country",
            request.country.as_deref(),
            "missing_location_country",
        ),
        (
            "timezone",
            request.timezone.as_deref(),
            "missing_location_timezone",
        ),
        (
            "primary_contact",
            request.primary_contact.as_deref(),
            "missing_location_primary_contact",
        ),
        (
            "after_hours_contact",
            request.after_hours_contact.as_deref(),
            "missing_location_after_hours_contact",
        ),
        (
            "dispatch_instructions",
            request.dispatch_instructions.as_deref(),
            "missing_location_dispatch_instructions",
        ),
        (
            "restricted_instructions",
            request.restricted_instructions.as_deref(),
            "missing_location_restricted_instructions",
        ),
        ("owner", request.owner.as_deref(), "missing_location_owner"),
    ] {
        if request.location_text_field_is_supplied(field)
            && normalize_location_text(value).is_none()
        {
            return Err(error);
        }
    }
    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_location_status(Some(status)) else {
            return Err("invalid_location_status");
        };
        if location_status_requires_reason(&status)
            && normalize_location_text(request.status_reason.as_deref()).is_none()
        {
            return Err("location_status_reason_required");
        }
    }
    if request.restricted_instructions.is_some()
        && normalize_location_text(request.restricted_instructions_reason.as_deref()).is_none()
    {
        return Err("location_restricted_instructions_reason_required");
    }
    if request
        .location_type
        .as_deref()
        .is_some_and(|value| normalize_location_type(Some(value)).is_none())
    {
        return Err("invalid_location_type");
    }
    if location_update_has_address_changes(request) {
        for (field, supplied, error) in [
            (
                "address",
                request.address.is_some(),
                "missing_location_address",
            ),
            ("city", request.city.is_some(), "missing_location_city"),
            ("state", request.state.is_some(), "missing_location_state"),
            (
                "postal_code",
                request.postal_code.is_some(),
                "missing_location_postal_code",
            ),
            (
                "country",
                request.country.is_some(),
                "missing_location_country",
            ),
        ] {
            if !supplied {
                let _ = field;
                return Err(error);
            }
        }
        validate_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        )?;
    }

    Ok(())
}

fn validate_location_address_correction_request(
    request: &LocationAddressCorrectionRequest,
) -> Result<(), &'static str> {
    if normalize_location_text(request.reason.as_deref()).is_none() {
        return Err("location_address_correction_reason_required");
    }
    validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )?;

    Ok(())
}

fn validate_location_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> Result<LocationAddressValidation, &'static str> {
    let Some(original_address) = normalize_location_text(address) else {
        return Err("missing_location_address");
    };
    let Some(city) = normalize_location_text(city) else {
        return Err("missing_location_city");
    };
    let Some(state) = normalize_location_text(state) else {
        return Err("missing_location_state");
    };
    let Some(postal_code) = normalize_location_text(postal_code) else {
        return Err("missing_location_postal_code");
    };
    let Some(country) = normalize_location_text(country) else {
        return Err("missing_location_country");
    };

    let Some(normalized_country) = normalize_location_country(&country) else {
        return Err("invalid_location_country");
    };
    let Some(normalized_state) = normalize_location_state(&state, &normalized_country) else {
        return Err("invalid_location_state");
    };
    let Some(normalized_postal_code) =
        normalize_location_postal_code(&postal_code, &normalized_country)
    else {
        return Err("invalid_location_postal_code");
    };
    let normalized_street = collapse_location_whitespace(&original_address);
    let normalized_city = normalize_location_city(&city);

    if normalized_street.len() < 3 || normalized_city.len() < 2 {
        return Err("location_address_incomplete");
    }

    Ok(LocationAddressValidation {
        original_address,
        normalized_address: format!(
            "{normalized_street}, {normalized_city}, {normalized_state} {normalized_postal_code}, {normalized_country}"
        ),
        normalized_city,
        normalized_state,
        normalized_postal_code,
        normalized_country,
        validation_state: "valid",
        correction_required: false,
        correction_route: None,
        validation_errors: Vec::new(),
    })
}

fn normalize_location_country(country: &str) -> Option<String> {
    let token = collapse_location_whitespace(country).to_ascii_lowercase();
    match token.as_str() {
        "us" | "usa" | "u.s." | "u.s.a." | "united states" => Some("US".to_string()),
        "ca" | "can" | "canada" => Some("CA".to_string()),
        value
            if value.len() == 2
                && value
                    .chars()
                    .all(|character| character.is_ascii_alphabetic()) =>
        {
            Some(value.to_ascii_uppercase())
        }
        _ => None,
    }
}

fn normalize_location_state(state: &str, country: &str) -> Option<String> {
    let token = collapse_location_whitespace(state);
    if matches!(country, "US" | "CA") {
        if token.len() == 2
            && token
                .chars()
                .all(|character| character.is_ascii_alphabetic())
        {
            return Some(token.to_ascii_uppercase());
        }
        return None;
    }

    if token.len() >= 2
        && token.len() <= 64
        && token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-'))
    {
        return Some(token);
    }

    None
}

fn normalize_location_postal_code(postal_code: &str, country: &str) -> Option<String> {
    let token = collapse_location_whitespace(postal_code).to_ascii_uppercase();
    if country == "US" {
        let parts = token.split('-').collect::<Vec<_>>();
        return match parts.as_slice() {
            [zip] if zip.len() == 5 && zip.chars().all(|character| character.is_ascii_digit()) => {
                Some(token)
            }
            [zip, plus_four]
                if zip.len() == 5
                    && plus_four.len() == 4
                    && zip.chars().all(|character| character.is_ascii_digit())
                    && plus_four
                        .chars()
                        .all(|character| character.is_ascii_digit()) =>
            {
                Some(token)
            }
            _ => None,
        };
    }

    if (3..=12).contains(&token.len())
        && token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-'))
    {
        return Some(token);
    }

    None
}

fn normalize_location_city(city: &str) -> String {
    collapse_location_whitespace(city)
        .split(' ')
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => {
                    format!(
                        "{}{}",
                        first.to_ascii_uppercase(),
                        characters.as_str().to_ascii_lowercase()
                    )
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn collapse_location_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn location_update_has_address_changes(request: &LocationUpdateRequest) -> bool {
    request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
}

fn validate_location_geofence_update_request(
    request: &LocationGeofenceUpdateRequest,
) -> Result<NormalizedLocationGeofenceUpdate, &'static str> {
    if request.center_latitude.is_none()
        && request.center_longitude.is_none()
        && request.radius_meters.is_none()
        && request.confidence.is_none()
        && request.enabled.is_none()
        && request.source.is_none()
    {
        return Err("missing_location_geofence_update_fields");
    }

    let mut normalized = NormalizedLocationGeofenceUpdate::default();
    if let Some(latitude) = request.center_latitude {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err("invalid_location_geofence_latitude");
        }
        normalized.center_latitude = Some(latitude);
    }
    if let Some(longitude) = request.center_longitude {
        if !(-180.0..=180.0).contains(&longitude) {
            return Err("invalid_location_geofence_longitude");
        }
        normalized.center_longitude = Some(longitude);
    }
    if let Some(radius) = request.radius_meters {
        if !(50..=10000).contains(&radius) {
            return Err("invalid_location_geofence_radius");
        }
        normalized.radius_meters = Some(radius);
    }
    if let Some(confidence) = request.confidence {
        if !(0.0..=1.0).contains(&confidence) {
            return Err("invalid_location_geofence_confidence");
        }
        normalized.confidence = Some(confidence);
    }
    if let Some(source) = normalize_location_text(request.source.as_deref()) {
        normalized.source = Some(source);
    } else if request.source.is_some() {
        return Err("missing_location_geofence_source");
    }
    normalized.enabled = request.enabled;

    Ok(normalized)
}

fn validate_projected_location_geofence(
    geofence: &LocationGeofenceRecord,
) -> Result<(), &'static str> {
    if !geofence.enabled {
        return Ok(());
    }
    if geofence.center_latitude.is_none() || geofence.center_longitude.is_none() {
        return Err("location_geofence_coordinates_required");
    }
    if geofence.radius_meters.is_none() {
        return Err("location_geofence_radius_required");
    }
    if geofence.source.is_none() {
        return Err("location_geofence_source_required");
    }

    Ok(())
}

fn validate_location_geocode(
    latitude: Option<f64>,
    longitude: Option<f64>,
    confidence: Option<f64>,
    source: Option<&str>,
) -> Result<LocationGeocodeValidation, &'static str> {
    if latitude.is_none() && longitude.is_none() && confidence.is_none() {
        return Ok(LocationGeocodeValidation {
            latitude: None,
            longitude: None,
            geocode_confidence: None,
            geocode_source: normalize_location_text(source),
            geocode_state: "missing",
            geocode_required: true,
            geocoded_at: None,
        });
    }

    let Some(latitude) = latitude else {
        return Err("missing_location_latitude");
    };
    if !(-90.0..=90.0).contains(&latitude) {
        return Err("invalid_location_latitude");
    }

    let Some(longitude) = longitude else {
        return Err("missing_location_longitude");
    };
    if !(-180.0..=180.0).contains(&longitude) {
        return Err("invalid_location_longitude");
    }

    let Some(confidence) = confidence else {
        return Err("missing_location_geocode_confidence");
    };
    if !(0.0..=1.0).contains(&confidence) {
        return Err("invalid_location_geocode_confidence");
    }

    let Some(source) = normalize_location_text(source) else {
        return Err("missing_location_geocode_source");
    };

    let (geocode_state, geocode_required) = if confidence < 0.75 {
        ("low_confidence", true)
    } else {
        ("valid", false)
    };

    Ok(LocationGeocodeValidation {
        latitude: Some(latitude),
        longitude: Some(longitude),
        geocode_confidence: Some(confidence),
        geocode_source: Some(source),
        geocode_state,
        geocode_required,
        geocoded_at: Some(Utc::now()),
    })
}

fn missing_location_geocode_summary() -> LocationGeocodeSummary {
    LocationGeocodeSummary {
        latitude: None,
        longitude: None,
        confidence: None,
        source: None,
        geocoded_at: None,
        state: "missing".to_string(),
        required: true,
    }
}

fn location_can_view_precise_coordinates(user: &AuthUser) -> bool {
    has_permission(user, "locations.coordinates")
        || has_permission(user, "locations.admin")
        || has_permission(user, "search.admin")
}

fn location_geocode_response(
    geocode: &LocationGeocodeSummary,
    user: &AuthUser,
) -> serde_json::Value {
    let can_view_coordinates = location_can_view_precise_coordinates(user);
    json!({
        "latitude": can_view_coordinates.then_some(geocode.latitude).flatten(),
        "longitude": can_view_coordinates.then_some(geocode.longitude).flatten(),
        "coordinates_restricted": geocode.latitude.is_some() && geocode.longitude.is_some() && !can_view_coordinates,
        "confidence": geocode.confidence,
        "source": geocode.source,
        "geocoded_at": geocode.geocoded_at,
        "state": geocode.state,
        "required": geocode.required,
    })
}

fn validate_location_timezone(
    timezone: Option<&str>,
    derived_timezone: Option<&str>,
    override_reason: Option<&str>,
) -> Result<LocationTimezoneValidation, &'static str> {
    let Some(timezone) = normalize_location_text(timezone) else {
        return Ok(LocationTimezoneValidation {
            timezone: None,
            timezone_source: "missing",
            timezone_state: "missing",
            timezone_required: true,
            timezone_override_reason: None,
        });
    };
    if !location_timezone_is_supported(&timezone) {
        return Err("invalid_location_timezone");
    }

    let derived_timezone = normalize_location_text(derived_timezone);
    let override_reason = normalize_location_text(override_reason);
    let is_override = derived_timezone
        .as_deref()
        .is_some_and(|derived| derived != timezone);
    if is_override && override_reason.is_none() {
        return Err("location_timezone_override_reason_required");
    }

    Ok(LocationTimezoneValidation {
        timezone: Some(timezone),
        timezone_source: if is_override { "manual" } else { "derived" },
        timezone_state: if is_override {
            "manual_override"
        } else {
            "valid"
        },
        timezone_required: false,
        timezone_override_reason: override_reason,
    })
}

fn derive_location_timezone(
    latitude: Option<f64>,
    longitude: Option<f64>,
    state: Option<&str>,
) -> Option<LocationTimezoneValidation> {
    if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
        let timezone =
            if (-107.0..=-102.0).contains(&longitude) && (25.0..=37.0).contains(&latitude) {
                Some("America/Denver")
            } else if (-105.0..=-82.0).contains(&longitude) && (25.0..=50.0).contains(&latitude) {
                Some("America/Chicago")
            } else if (-82.0..=-66.0).contains(&longitude) && (24.0..=48.0).contains(&latitude) {
                Some("America/New_York")
            } else if (-125.0..=-114.0).contains(&longitude) && (32.0..=49.0).contains(&latitude) {
                Some("America/Los_Angeles")
            } else {
                None
            };
        if let Some(timezone) = timezone {
            return Some(LocationTimezoneValidation {
                timezone: Some(timezone.to_string()),
                timezone_source: "geocode",
                timezone_state: "valid",
                timezone_required: false,
                timezone_override_reason: None,
            });
        }
    }

    let timezone = match normalize_location_text(state).as_deref() {
        Some(
            "TX" | "OK" | "KS" | "NE" | "IA" | "MO" | "IL" | "WI" | "MN" | "LA" | "AR" | "MS"
            | "AL",
        ) => Some("America/Chicago"),
        Some(
            "NY" | "NJ" | "PA" | "MA" | "CT" | "RI" | "ME" | "VT" | "NH" | "FL" | "GA" | "SC"
            | "NC" | "VA" | "MD" | "DE" | "OH" | "MI" | "IN" | "KY" | "TN",
        ) => Some("America/New_York"),
        Some("CO" | "WY" | "MT" | "NM" | "UT" | "AZ" | "ID") => Some("America/Denver"),
        Some("CA" | "OR" | "WA" | "NV") => Some("America/Los_Angeles"),
        _ => None,
    }?;

    Some(LocationTimezoneValidation {
        timezone: Some(timezone.to_string()),
        timezone_source: "address",
        timezone_state: "valid",
        timezone_required: false,
        timezone_override_reason: None,
    })
}

fn location_timezone_is_supported(timezone: &str) -> bool {
    matches!(
        timezone,
        "America/Chicago" | "America/New_York" | "America/Denver" | "America/Los_Angeles"
    )
}

fn validate_location_hours_update_request(
    request: &LocationHoursUpdateRequest,
) -> Result<NormalizedLocationHoursUpdate, &'static str> {
    let mut normalized = NormalizedLocationHoursUpdate::default();
    if let Some(timezone) = normalize_location_text(request.timezone.as_deref()) {
        if !location_timezone_is_supported(&timezone) {
            return Err("invalid_location_hours_timezone");
        }
        normalized.timezone = Some(timezone);
    } else if request.timezone.is_some() {
        return Err("invalid_location_hours_timezone");
    }

    normalized.standard_business_hours = normalize_location_hours_value(
        "standard_business_hours",
        request.standard_business_hours.as_ref(),
    )?;
    normalized.shipping_hours =
        normalize_location_hours_value("shipping_hours", request.shipping_hours.as_ref())?;
    normalized.receiving_hours =
        normalize_location_hours_value("receiving_hours", request.receiving_hours.as_ref())?;
    normalized.appointment_hours =
        normalize_location_hours_value("appointment_hours", request.appointment_hours.as_ref())?;
    normalized.guard_shack_hours =
        normalize_location_hours_value("guard_shack_hours", request.guard_shack_hours.as_ref())?;
    normalized.lunch_windows =
        normalize_location_hours_value("lunch_windows", request.lunch_windows.as_ref())?;
    normalized.weekends = normalize_location_hours_value("weekends", request.weekends.as_ref())?;
    normalized.holidays = normalize_location_hours_value("holidays", request.holidays.as_ref())?;
    normalized.blackout_dates =
        normalize_location_hours_value("blackout_dates", request.blackout_dates.as_ref())?;
    normalized.temporary_closures =
        normalize_location_hours_value("temporary_closures", request.temporary_closures.as_ref())?;

    let has_update = normalized.timezone.is_some()
        || normalized.standard_business_hours.is_some()
        || normalized.shipping_hours.is_some()
        || normalized.receiving_hours.is_some()
        || normalized.appointment_hours.is_some()
        || normalized.guard_shack_hours.is_some()
        || normalized.lunch_windows.is_some()
        || normalized.weekends.is_some()
        || normalized.holidays.is_some()
        || normalized.blackout_dates.is_some()
        || normalized.temporary_closures.is_some();
    if !has_update {
        return Err("missing_location_hours_update_fields");
    }

    Ok(normalized)
}

fn validate_location_calendar_update_request(
    request: &LocationCalendarUpdateRequest,
) -> Result<NormalizedLocationCalendarUpdate, &'static str> {
    let mut normalized = NormalizedLocationCalendarUpdate::default();
    if let Some(timezone) = normalize_location_text(request.timezone.as_deref()) {
        if !location_timezone_is_supported(&timezone) {
            return Err("invalid_location_calendar_timezone");
        }
        normalized.timezone = Some(timezone);
    } else if request.timezone.is_some() {
        return Err("invalid_location_calendar_timezone");
    }

    normalized.holidays = normalize_location_calendar_value("holidays", request.holidays.as_ref())?;
    normalized.temporary_closures = normalize_location_calendar_value(
        "temporary_closures",
        request.temporary_closures.as_ref(),
    )?;
    normalized.blackout_dates =
        normalize_location_calendar_value("blackout_dates", request.blackout_dates.as_ref())?;
    normalized.special_operating_windows = normalize_location_calendar_value(
        "special_operating_windows",
        request.special_operating_windows.as_ref(),
    )?;

    let has_update = normalized.timezone.is_some()
        || normalized.holidays.is_some()
        || normalized.temporary_closures.is_some()
        || normalized.blackout_dates.is_some()
        || normalized.special_operating_windows.is_some();
    if !has_update {
        return Err("missing_location_calendar_update_fields");
    }

    let mut ranges = Vec::new();
    collect_location_calendar_ranges("holidays", request.holidays.as_ref(), &mut ranges)?;
    collect_location_calendar_ranges(
        "temporary_closures",
        request.temporary_closures.as_ref(),
        &mut ranges,
    )?;
    collect_location_calendar_ranges(
        "blackout_dates",
        request.blackout_dates.as_ref(),
        &mut ranges,
    )?;
    collect_location_calendar_ranges(
        "special_operating_windows",
        request.special_operating_windows.as_ref(),
        &mut ranges,
    )?;
    validate_location_calendar_no_overlaps(&ranges)?;

    Ok(normalized)
}

fn validate_location_appointment_rules_update_request(
    request: &LocationAppointmentRulesUpdateRequest,
) -> Result<NormalizedLocationAppointmentRulesUpdate, &'static str> {
    let appointment_method =
        normalize_location_appointment_method(request.appointment_method.as_deref())?;
    let scheduling_portal_url =
        normalize_location_scheduling_portal_url(request.scheduling_portal_url.as_deref())?;
    let credentials_reference =
        normalize_location_credentials_reference(request.credentials_reference.as_deref())?;
    let appointment_contact =
        normalize_location_appointment_contact(request.appointment_contact.as_deref())?;
    let reschedule_rules = normalize_location_appointment_rules_value(
        "reschedule_rules",
        request.reschedule_rules.as_ref(),
    )?;
    let late_arrival_rules = normalize_location_appointment_rules_value(
        "late_arrival_rules",
        request.late_arrival_rules.as_ref(),
    )?;
    let cutoff_times =
        normalize_location_appointment_rules_value("cutoff_times", request.cutoff_times.as_ref())?;
    let check_in_requirements = normalize_location_appointment_rules_value(
        "check_in_requirements",
        request.check_in_requirements.as_ref(),
    )?;

    if let Some(lead_time) = request.scheduling_lead_time_hours {
        if !(0..=720).contains(&lead_time) {
            return Err("invalid_location_appointment_lead_time");
        }
    }

    let normalized = NormalizedLocationAppointmentRulesUpdate {
        appointment_required: request.appointment_required,
        fcfs_allowed: request.fcfs_allowed,
        appointment_method,
        scheduling_lead_time_hours: request.scheduling_lead_time_hours,
        reschedule_rules,
        late_arrival_rules,
        cutoff_times,
        check_in_requirements,
        confirmation_number_required: request.confirmation_number_required,
        appointment_contact_id: request.appointment_contact_id,
        appointment_contact,
        scheduling_portal_url,
        credentials_reference,
    };

    let has_update = normalized.appointment_required.is_some()
        || normalized.fcfs_allowed.is_some()
        || normalized.appointment_method.is_some()
        || normalized.scheduling_lead_time_hours.is_some()
        || normalized.reschedule_rules.is_some()
        || normalized.late_arrival_rules.is_some()
        || normalized.cutoff_times.is_some()
        || normalized.check_in_requirements.is_some()
        || normalized.confirmation_number_required.is_some()
        || normalized.appointment_contact_id.is_some()
        || normalized.appointment_contact.is_some()
        || normalized.scheduling_portal_url.is_some()
        || normalized.credentials_reference.is_some();
    if !has_update {
        return Err("missing_location_appointment_rules_update_fields");
    }

    Ok(normalized)
}

fn validate_location_access_rules_update_request(
    request: &LocationAccessRulesUpdateRequest,
) -> Result<NormalizedLocationAccessRulesUpdate, &'static str> {
    if let Some(dock_count) = request.dock_count {
        if !(0..=999).contains(&dock_count) {
            return Err("invalid_location_access_dock_count");
        }
    }

    let dock_hours =
        normalize_location_access_rules_value("dock_hours", request.dock_hours.as_ref())?;
    let ppe_requirements = normalize_location_text(request.ppe_requirements.as_deref());
    let truck_route_notes = normalize_location_text(request.truck_route_notes.as_deref());
    let hazmat_restrictions = normalize_location_text(request.hazmat_restrictions.as_deref());
    let reefer_plugin_instructions =
        normalize_location_text(request.reefer_plugin_instructions.as_deref());

    let normalized = NormalizedLocationAccessRulesUpdate {
        dock_count: request.dock_count,
        dock_hours,
        trailer_drop_allowed: request.trailer_drop_allowed,
        overnight_parking_allowed: request.overnight_parking_allowed,
        driver_restroom_available: request.driver_restroom_available,
        lumper_required: request.lumper_required,
        scale_on_site: request.scale_on_site,
        pallet_exchange_required: request.pallet_exchange_required,
        load_locks_required: request.load_locks_required,
        straps_required: request.straps_required,
        ppe_required: request.ppe_required,
        ppe_requirements,
        truck_route_notes,
        hazmat_restrictions,
        reefer_plugin_available: request.reefer_plugin_available,
        reefer_plugin_instructions,
    };

    let has_update = normalized.dock_count.is_some()
        || normalized.dock_hours.is_some()
        || normalized.trailer_drop_allowed.is_some()
        || normalized.overnight_parking_allowed.is_some()
        || normalized.driver_restroom_available.is_some()
        || normalized.lumper_required.is_some()
        || normalized.scale_on_site.is_some()
        || normalized.pallet_exchange_required.is_some()
        || normalized.load_locks_required.is_some()
        || normalized.straps_required.is_some()
        || normalized.ppe_required.is_some()
        || normalized.ppe_requirements.is_some()
        || normalized.truck_route_notes.is_some()
        || normalized.hazmat_restrictions.is_some()
        || normalized.reefer_plugin_available.is_some()
        || normalized.reefer_plugin_instructions.is_some();
    if !has_update {
        return Err("missing_location_access_rules_update_fields");
    }

    Ok(normalized)
}

fn validate_location_restricted_instructions_update_request(
    request: &LocationRestrictedInstructionsUpdateRequest,
) -> Result<NormalizedLocationRestrictedInstructionsUpdate, &'static str> {
    let gate_code = normalize_location_text(request.gate_code.as_deref());
    let security_instructions = normalize_location_text(request.security_instructions.as_deref());
    let restricted_routing_notes =
        normalize_location_text(request.restricted_routing_notes.as_deref());
    let sensitive_facility_instructions =
        normalize_location_text(request.sensitive_facility_instructions.as_deref());
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_restricted_instructions_reason_required");
    };

    let normalized = NormalizedLocationRestrictedInstructionsUpdate {
        gate_code,
        security_instructions,
        restricted_routing_notes,
        sensitive_facility_instructions,
        reason,
    };

    for (supplied, normalized_value, error) in [
        (
            request.gate_code.is_some(),
            normalized.gate_code.as_deref(),
            "missing_location_gate_code",
        ),
        (
            request.security_instructions.is_some(),
            normalized.security_instructions.as_deref(),
            "missing_location_security_instructions",
        ),
        (
            request.restricted_routing_notes.is_some(),
            normalized.restricted_routing_notes.as_deref(),
            "missing_location_restricted_routing_notes",
        ),
        (
            request.sensitive_facility_instructions.is_some(),
            normalized.sensitive_facility_instructions.as_deref(),
            "missing_location_sensitive_facility_instructions",
        ),
    ] {
        if supplied && normalized_value.is_none() {
            return Err(error);
        }
    }

    let has_update = normalized.gate_code.is_some()
        || normalized.security_instructions.is_some()
        || normalized.restricted_routing_notes.is_some()
        || normalized.sensitive_facility_instructions.is_some();
    if !has_update {
        return Err("missing_location_restricted_instructions_update_fields");
    }

    Ok(normalized)
}

fn validate_location_instructions_update_request(
    request: &LocationInstructionsUpdateRequest,
) -> Result<NormalizedLocationInstructionsUpdate, &'static str> {
    let internal_dispatch_instructions =
        normalize_location_text(request.internal_dispatch_instructions.as_deref());
    let driver_facing_instructions =
        normalize_location_text(request.driver_facing_instructions.as_deref());
    let restricted_instructions =
        normalize_location_text(request.restricted_instructions.as_deref());
    let reason = normalize_location_text(request.reason.as_deref());

    for (supplied, normalized_value, error) in [
        (
            request.internal_dispatch_instructions.is_some(),
            internal_dispatch_instructions.as_deref(),
            "missing_location_internal_dispatch_instructions",
        ),
        (
            request.driver_facing_instructions.is_some(),
            driver_facing_instructions.as_deref(),
            "missing_location_driver_facing_instructions",
        ),
        (
            request.restricted_instructions.is_some(),
            restricted_instructions.as_deref(),
            "missing_location_restricted_instructions",
        ),
    ] {
        if supplied && normalized_value.is_none() {
            return Err(error);
        }
    }
    if request.restricted_instructions.is_some() && reason.is_none() {
        return Err("location_restricted_instructions_reason_required");
    }

    let normalized = NormalizedLocationInstructionsUpdate {
        internal_dispatch_instructions,
        driver_facing_instructions,
        restricted_instructions,
        link_to_loads: request.link_to_loads,
        link_to_new_load: request.link_to_new_load,
        reason,
    };
    let has_update = normalized.internal_dispatch_instructions.is_some()
        || normalized.driver_facing_instructions.is_some()
        || normalized.restricted_instructions.is_some()
        || normalized.link_to_loads.is_some()
        || normalized.link_to_new_load.is_some();
    if !has_update {
        return Err("missing_location_instructions_update_fields");
    }

    Ok(normalized)
}

fn normalize_location_access_rules_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_object() && !value.is_array() {
        return Err("invalid_location_access_rules_payload");
    }
    validate_location_hours_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn normalize_location_appointment_method(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    match normalize_location_token(Some(raw)).as_deref() {
        Some(
            "phone" | "email" | "portal" | "edi" | "customer_managed" | "facility_managed"
            | "not_required" | "fcfs",
        ) => Ok(normalize_location_token(Some(raw))),
        _ => Err("invalid_location_appointment_method"),
    }
}

fn normalize_location_scheduling_portal_url(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let Some(url) = normalize_location_text(Some(raw)) else {
        return Err("invalid_location_scheduling_portal_url");
    };
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(Some(url))
    } else {
        Err("invalid_location_scheduling_portal_url")
    }
}

fn normalize_location_credentials_reference(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let Some(reference) = normalize_location_text(Some(raw)) else {
        return Err("invalid_location_credentials_reference");
    };
    let lower = reference.to_ascii_lowercase();
    let blocked = [
        "password=",
        "passwd=",
        "token=",
        "api_key=",
        "apikey=",
        "client_secret=",
        "username:",
        "login:",
    ];
    if blocked.iter().any(|needle| lower.contains(needle))
        || reference.chars().any(char::is_whitespace)
    {
        return Err("invalid_location_credentials_reference");
    }
    Ok(Some(reference))
}

fn normalize_location_appointment_contact(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    normalize_location_text(Some(raw))
        .map(Some)
        .ok_or("missing_location_appointment_contact")
}

fn normalize_location_appointment_rules_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_object() && !value.is_array() {
        return Err("invalid_location_appointment_rule_payload");
    }
    validate_location_hours_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn normalize_location_calendar_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_array() {
        return Err("invalid_location_calendar_payload");
    }
    validate_location_calendar_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn validate_location_calendar_value(
    field: &'static str,
    value: &serde_json::Value,
) -> Result<(), &'static str> {
    let Some(items) = value.as_array() else {
        return Err("invalid_location_calendar_payload");
    };
    for item in items {
        let Some(map) = item.as_object() else {
            return Err("invalid_location_calendar_payload");
        };
        match field {
            "holidays" => {
                location_calendar_date_from_value(map.get("date"))?;
            }
            "temporary_closures" | "blackout_dates" => {
                location_calendar_entry_range(map)?;
            }
            "special_operating_windows" => {
                location_calendar_entry_range(map)?;
                validate_location_calendar_special_window_times(map)?;
            }
            _ => return Err("invalid_location_calendar_payload"),
        }
    }
    Ok(())
}

fn validate_location_calendar_special_window_times(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), &'static str> {
    let pairs = [
        (map.get("start_time"), map.get("end_time")),
        (map.get("open_time"), map.get("close_time")),
        (map.get("start"), map.get("end")),
        (map.get("open"), map.get("close")),
    ];
    let mut has_pair = false;
    for (start, end) in pairs {
        if start.is_some() || end.is_some() {
            has_pair = true;
        }
        validate_location_hours_time_pair(start, end)?;
    }
    if has_pair {
        Ok(())
    } else {
        Err("invalid_location_calendar_operating_window")
    }
}

fn collect_location_calendar_ranges(
    source: &'static str,
    value: Option<&serde_json::Value>,
    ranges: &mut Vec<LocationCalendarRange>,
) -> Result<(), &'static str> {
    let Some(value) = value else {
        return Ok(());
    };
    let Some(items) = value.as_array() else {
        return Err("invalid_location_calendar_payload");
    };
    for item in items {
        let Some(map) = item.as_object() else {
            return Err("invalid_location_calendar_payload");
        };
        let (start, end) = if source == "holidays" {
            let date = location_calendar_date_from_value(map.get("date"))?;
            (date, date)
        } else {
            location_calendar_entry_range(map)?
        };
        ranges.push(LocationCalendarRange { start, end });
    }
    Ok(())
}

fn validate_location_calendar_no_overlaps(
    ranges: &[LocationCalendarRange],
) -> Result<(), &'static str> {
    for (index, current) in ranges.iter().enumerate() {
        for candidate in ranges.iter().skip(index + 1) {
            if current.start <= candidate.end && candidate.start <= current.end {
                return Err("location_calendar_entries_overlap");
            }
        }
    }
    Ok(())
}

fn location_calendar_entry_range(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<(NaiveDate, NaiveDate), &'static str> {
    let start = map
        .get("start_date")
        .or_else(|| map.get("date"))
        .ok_or("invalid_location_calendar_date")?;
    let start = location_calendar_date_from_value(Some(start))?;
    let end = match map.get("end_date") {
        Some(value) => location_calendar_date_from_value(Some(value))?,
        None => start,
    };
    if start > end {
        return Err("invalid_location_calendar_date_range");
    }
    Ok((start, end))
}

fn location_calendar_date_from_value(
    value: Option<&serde_json::Value>,
) -> Result<NaiveDate, &'static str> {
    let Some(value) = value else {
        return Err("invalid_location_calendar_date");
    };
    let Some(date) = value.as_str() else {
        return Err("invalid_location_calendar_date");
    };
    NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| "invalid_location_calendar_date")
}

fn normalize_location_hours_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_object() && !value.is_array() {
        return Err("invalid_location_hours_payload");
    }
    validate_location_hours_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn validate_location_hours_value(
    _field: &'static str,
    value: &serde_json::Value,
) -> Result<(), &'static str> {
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                validate_location_hours_value(_field, item)?;
            }
        }
        serde_json::Value::Object(map) => {
            validate_location_hours_day(map.get("day").or_else(|| map.get("day_of_week")))?;
            validate_location_hours_date_pair(map.get("start_date"), map.get("end_date"))?;
            validate_location_hours_time_pair(map.get("start_time"), map.get("end_time"))?;
            validate_location_hours_time_pair(map.get("open_time"), map.get("close_time"))?;
            validate_location_hours_time_pair(map.get("start"), map.get("end"))?;
            validate_location_hours_time_pair(map.get("open"), map.get("close"))?;
            for nested in map.values() {
                if nested.is_object() || nested.is_array() {
                    validate_location_hours_value(_field, nested)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_location_hours_day(value: Option<&serde_json::Value>) -> Result<(), &'static str> {
    let Some(value) = value else {
        return Ok(());
    };
    let Some(day) = value.as_str() else {
        return Err("invalid_location_hours_day");
    };
    match normalize_location_token(Some(day)).as_deref() {
        Some(
            "monday" | "mon" | "tuesday" | "tue" | "wednesday" | "wed" | "thursday" | "thu"
            | "friday" | "fri" | "saturday" | "sat" | "sunday" | "sun",
        ) => Ok(()),
        _ => Err("invalid_location_hours_day"),
    }
}

fn validate_location_hours_date_pair(
    start: Option<&serde_json::Value>,
    end: Option<&serde_json::Value>,
) -> Result<(), &'static str> {
    let start = location_hours_date_string(start)?;
    let end = location_hours_date_string(end)?;
    if let (Some(start), Some(end)) = (start, end) {
        if start > end {
            return Err("invalid_location_hours_date_range");
        }
    }
    Ok(())
}

fn location_hours_date_string(
    value: Option<&serde_json::Value>,
) -> Result<Option<&str>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(date) = value.as_str() else {
        return Err("invalid_location_hours_date");
    };
    let bytes = date.as_bytes();
    let valid = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    if valid {
        Ok(Some(date))
    } else {
        Err("invalid_location_hours_date")
    }
}

fn validate_location_hours_time_pair(
    start: Option<&serde_json::Value>,
    end: Option<&serde_json::Value>,
) -> Result<(), &'static str> {
    let start = location_hours_time_minutes(start)?;
    let end = location_hours_time_minutes(end)?;
    if let (Some(start), Some(end)) = (start, end) {
        if start >= end {
            return Err("invalid_location_hours_window");
        }
    }
    Ok(())
}

fn location_hours_time_minutes(
    value: Option<&serde_json::Value>,
) -> Result<Option<u16>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(time) = value.as_str() else {
        return Err("invalid_location_hours_time");
    };
    let Some((hour, minute)) = time.split_once(':') else {
        return Err("invalid_location_hours_time");
    };
    if hour.len() != 2 || minute.len() != 2 {
        return Err("invalid_location_hours_time");
    }
    let Ok(hour) = hour.parse::<u16>() else {
        return Err("invalid_location_hours_time");
    };
    let Ok(minute) = minute.parse::<u16>() else {
        return Err("invalid_location_hours_time");
    };
    if hour > 23 || minute > 59 {
        return Err("invalid_location_hours_time");
    }
    Ok(Some(hour * 60 + minute))
}

fn location_duplicate_candidate_match(
    profile: &LocationDuplicateProfile,
    candidate: &LocationDuplicateProfile,
) -> Option<LocationDuplicateCandidate> {
    if profile.id == candidate.id {
        return None;
    }

    let mut score = 0;
    let mut match_reasons = Vec::new();

    if profile
        .normalized_address
        .as_deref()
        .zip(candidate.normalized_address.as_deref())
        .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
    {
        score += 40;
        match_reasons.push("normalized_address".to_string());
    }

    if normalize_duplicate_token(&profile.name) == normalize_duplicate_token(&candidate.name) {
        score += 20;
        match_reasons.push("facility_name".to_string());
    }

    if location_coordinates_match(profile, candidate) {
        score += 20;
        match_reasons.push("coordinates".to_string());
    }

    if location_uuid_lists_overlap(&profile.linked_customer_ids, &candidate.linked_customer_ids) {
        score += 10;
        match_reasons.push("linked_customer".to_string());
    }

    if location_uuid_lists_overlap(&profile.linked_carrier_ids, &candidate.linked_carrier_ids) {
        score += 10;
        match_reasons.push("linked_carrier".to_string());
    }

    (score >= 40).then_some(LocationDuplicateCandidate {
        candidate_location_id: candidate.id,
        duplicate_state: "candidate",
        score,
        match_reasons,
    })
}

fn normalize_duplicate_token(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn location_coordinates_match(
    profile: &LocationDuplicateProfile,
    candidate: &LocationDuplicateProfile,
) -> bool {
    let (Some(left_latitude), Some(left_longitude), Some(right_latitude), Some(right_longitude)) = (
        profile.latitude,
        profile.longitude,
        candidate.latitude,
        candidate.longitude,
    ) else {
        return false;
    };
    (left_latitude - right_latitude).abs() <= 0.001
        && (left_longitude - right_longitude).abs() <= 0.001
}

fn location_uuid_lists_overlap(left: &[Uuid], right: &[Uuid]) -> bool {
    left.iter().any(|id| right.contains(id))
}

fn normalize_duplicate_review_action(action: Option<&str>) -> Option<&'static str> {
    match normalize_location_token(action)?.as_str() {
        "reviewed" | "notduplicate" | "not_duplicate" => Some("reviewed"),
        "ignored" | "ignore" => Some("ignored"),
        "mergeready" | "merge_ready" => Some("merge_ready"),
        _ => None,
    }
}

fn validate_location_merge_request(
    retained_location_id: Uuid,
    request: &LocationMergeRequest,
) -> Result<LocationMergeDecision, &'static str> {
    let Some(duplicate_location_id) = request.duplicate_location_id else {
        return Err("location_merge_duplicate_required");
    };
    if duplicate_location_id == retained_location_id {
        return Err("location_merge_self_reference");
    }
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_merge_reason_required");
    };

    Ok(LocationMergeDecision {
        duplicate_location_id,
        reason,
        confirm: request.confirm,
    })
}

fn validate_location_contact_create_request(
    request: &LocationContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_location_text(request.name.as_deref()).is_none() {
        return Err("location_contact_name_required");
    }
    if normalize_location_text(request.role.as_deref()).is_none() {
        return Err("location_contact_role_required");
    }
    if normalize_location_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_location_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|value| normalize_location_contact_method(Some(value)).is_none())
    {
        return Err("invalid_location_contact_method");
    }
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    if request
        .email
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_some() && email.is_none())
    {
        return Err("invalid_location_contact_email");
    }
    if request
        .phone
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_some() && phone.is_none())
    {
        return Err("invalid_location_contact_phone");
    }
    if !request.do_not_contact.unwrap_or(false) && email.is_none() && phone.is_none() {
        return Err("location_contact_channel_required");
    }

    Ok(())
}

fn validate_location_contact_update_request(
    request: &LocationContactUpdateRequest,
) -> Result<(), &'static str> {
    let has_changes = request.name.is_some()
        || request.email.is_some()
        || request.phone.is_some()
        || request.role.is_some()
        || request.preferred_communication_method.is_some()
        || request.active.is_some()
        || request.do_not_contact.is_some();
    if !has_changes {
        return Err("location_contact_update_no_changes");
    }
    if request
        .name
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_none())
    {
        return Err("location_contact_name_required");
    }
    if request
        .role
        .as_deref()
        .is_some_and(|value| normalize_location_contact_role(Some(value)).is_none())
    {
        return Err("invalid_location_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|value| normalize_location_contact_method(Some(value)).is_none())
    {
        return Err("invalid_location_contact_method");
    }
    if request.email.as_deref().is_some_and(|value| {
        normalize_location_text(Some(value)).is_some()
            && normalize_location_contact_email(Some(value)).is_none()
    }) {
        return Err("invalid_location_contact_email");
    }
    if request.phone.as_deref().is_some_and(|value| {
        normalize_location_text(Some(value)).is_some()
            && normalize_location_contact_phone(Some(value)).is_none()
    }) {
        return Err("invalid_location_contact_phone");
    }
    if request.email.is_some()
        && request.phone.is_some()
        && normalize_location_contact_email(request.email.as_deref()).is_none()
        && normalize_location_contact_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact.unwrap_or(false)
    {
        return Err("location_contact_channel_required");
    }

    Ok(())
}

fn validate_location_contact_update_permission(
    user: &AuthUser,
    request: &LocationContactUpdateRequest,
) -> Result<(), &'static str> {
    if (request.email.is_some() || request.phone.is_some())
        && !location_contact_sensitive_allowed(user)
    {
        return Err("location_contact_sensitive_forbidden");
    }

    Ok(())
}

fn location_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.contacts.sensitive")
        || has_permission(user, "locations.admin")
        || has_permission(user, "search.admin")
}

fn location_appointment_credentials_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.appointment.credentials")
        || has_permission(user, "locations.admin")
        || has_permission(user, "search.admin")
}

fn location_restricted_instructions_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.instructions")
        || has_permission(user, "locations.restricted_instructions")
        || has_permission(user, "locations.admin")
        || has_permission(user, "search.admin")
}

fn normalize_location_contact_role(value: Option<&str>) -> Option<String> {
    match normalize_location_token(value)?.as_str() {
        "shipping" => Some("shipping".to_string()),
        "receiving" => Some("receiving".to_string()),
        "appointmentdesk" | "appointment_desk" => Some("appointment_desk".to_string()),
        "guardshack" | "guard_shack" => Some("guard_shack".to_string()),
        "docksupervisor" | "dock_supervisor" => Some("dock_supervisor".to_string()),
        "afterhours" | "after_hours" => Some("after_hours".to_string()),
        "billingadmin" | "billing_admin" => Some("billing_admin".to_string()),
        "escalation" => Some("escalation".to_string()),
        _ => None,
    }
}

fn normalize_location_contact_method(value: Option<&str>) -> Option<String> {
    match normalize_location_token(value)?.as_str() {
        "email" => Some("email".to_string()),
        "phone" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        "none" => Some("none".to_string()),
        _ => None,
    }
}

fn normalize_location_contact_email(value: Option<&str>) -> Option<String> {
    let email = normalize_location_text(value)?.to_ascii_lowercase();
    (email.contains('@') && email.contains('.') && !email.contains(' ')).then_some(email)
}

fn normalize_location_contact_phone(value: Option<&str>) -> Option<String> {
    let phone = normalize_location_text(value)?;
    let digits = phone
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect::<String>();
    (digits.len() >= 7).then_some(phone)
}

fn location_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        None
    }
}

fn location_can_merge(user: &AuthUser) -> bool {
    has_permission(user, "locations.admin") || has_permission(user, "search.admin")
}

async fn fetch_location_merge_impact(
    db: &sqlx::PgPool,
    company_name: &str,
    retained_location_id: Uuid,
    duplicate_location_id: Uuid,
) -> Result<LocationMergeImpactSummary, sqlx::Error> {
    let affected_loads = count_location_references(
        db,
        "loads",
        "company_name = $1 and (origin_location_id = $2 or destination_location_id = $2)",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_customers = count_location_array_references(
        db,
        "customers",
        "company_name = $1 and $2 = any(coalesce(linked_location_ids, '{}'::uuid[]))",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_carriers = count_location_array_references(
        db,
        "carriers",
        "company_name = $1 and $2 = any(coalesce(linked_location_ids, '{}'::uuid[]))",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_documents = count_location_references(
        db,
        "documents",
        "company_name = $1 and entity_type = 'location' and entity_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_tasks = count_location_references(
        db,
        "tasks",
        "company_name = $1 and related_type = 'location' and related_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_geofence_events = count_location_references(
        db,
        "location_geofence_events",
        "company_name = $1 and location_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_audit_records = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)
        from search_audit_log
        where company_name = $1
          and (
              record_id = $2
              or record_id = $3
          )
        "#,
    )
    .bind(company_name)
    .bind(duplicate_location_id.to_string())
    .bind(retained_location_id.to_string())
    .fetch_one(db)
    .await
    .unwrap_or(0);

    Ok(LocationMergeImpactSummary {
        affected_loads,
        affected_customers,
        affected_carriers,
        affected_documents,
        affected_tasks,
        affected_geofence_events,
        affected_audit_records,
    })
}

async fn count_location_references(
    db: &sqlx::PgPool,
    table: &str,
    predicate: &str,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    let sql = format!("select count(*) from {table} where {predicate}");
    sqlx::query_scalar::<_, i64>(&sql)
        .bind(company_name)
        .bind(location_id)
        .fetch_one(db)
        .await
        .or(Ok(0))
}

async fn count_location_array_references(
    db: &sqlx::PgPool,
    table: &str,
    predicate: &str,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    count_location_references(db, table, predicate, company_name, location_id).await
}

fn location_merge_impact_json(impact: &LocationMergeImpactSummary) -> serde_json::Value {
    json!({
        "affected_loads": impact.affected_loads,
        "affected_customers": impact.affected_customers,
        "affected_carriers": impact.affected_carriers,
        "affected_documents": impact.affected_documents,
        "affected_tasks": impact.affected_tasks,
        "affected_geofence_events": impact.affected_geofence_events,
        "affected_audit_records": impact.affected_audit_records,
    })
}

fn location_update_has_changes(request: &LocationUpdateRequest) -> bool {
    request.facility_name.is_some()
        || request.location_type.is_some()
        || request.status.is_some()
        || request.status_reason.is_some()
        || request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
        || request.timezone.is_some()
        || request.primary_contact.is_some()
        || request.after_hours_contact.is_some()
        || request.dispatch_instructions.is_some()
        || request.restricted_instructions.is_some()
        || request.owner.is_some()
        || request.linked_customer_ids.is_some()
        || request.linked_carrier_ids.is_some()
}

impl LocationUpdateRequest {
    fn location_text_field_is_supplied(&self, field: &str) -> bool {
        match field {
            "facility_name" => self.facility_name.is_some(),
            "location_type" => self.location_type.is_some(),
            "status" => self.status.is_some(),
            "status_reason" => self.status_reason.is_some(),
            "address" => self.address.is_some(),
            "city" => self.city.is_some(),
            "state" => self.state.is_some(),
            "postal_code" => self.postal_code.is_some(),
            "country" => self.country.is_some(),
            "timezone" => self.timezone.is_some(),
            "primary_contact" => self.primary_contact.is_some(),
            "after_hours_contact" => self.after_hours_contact.is_some(),
            "dispatch_instructions" => self.dispatch_instructions.is_some(),
            "restricted_instructions" => self.restricted_instructions.is_some(),
            "owner" => self.owner.is_some(),
            _ => false,
        }
    }
}

async fn location_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    facility_name: &str,
    city: &str,
    state_value: &str,
    postal_code: &str,
    country: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
              and lower(trim(coalesce(city, ''))) = lower(trim($3))
              and lower(trim(coalesce(state, ''))) = lower(trim($4))
              and lower(trim(coalesce(postal_code, ''))) = lower(trim($5))
              and lower(trim(country)) = lower(trim($6))
        )
        "#,
    )
    .bind(company_name)
    .bind(facility_name)
    .bind(city)
    .bind(state_value)
    .bind(postal_code)
    .bind(country)
    .fetch_one(db)
    .await
}

async fn location_update_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    facility_name: &str,
    city: &str,
    state_value: &str,
    postal_code: &str,
    country: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and id <> $2
              and lower(trim(name)) = lower(trim($3))
              and lower(trim(coalesce(city, ''))) = lower(trim($4))
              and lower(trim(coalesce(state, ''))) = lower(trim($5))
              and lower(trim(coalesce(postal_code, ''))) = lower(trim($6))
              and lower(trim(country)) = lower(trim($7))
        )
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(facility_name)
    .bind(city)
    .bind(state_value)
    .bind(postal_code)
    .bind(country)
    .fetch_one(db)
    .await
}

async fn write_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    request: &LocationCreateRequest,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_create_audit_event(actor, company_name, location, request, correlation_id),
    )
    .await
}

async fn write_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    changes: &[LocationFieldChange],
    restricted_instructions_reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_update_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            restricted_instructions_reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_address_correction_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    validation: &LocationAddressValidation,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_address_correction_audit_event(
            actor,
            company_name,
            before,
            after,
            validation,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_geocode_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    geocode: &LocationGeocodeValidation,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_geocode_update_audit_event(
            actor,
            company_name,
            before,
            after,
            geocode,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_timezone_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    timezone: &LocationTimezoneValidation,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_timezone_update_audit_event(
            actor,
            company_name,
            before,
            after,
            timezone,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    candidate_location_id: Uuid,
    action: &str,
    reason: Option<&str>,
    candidate: &LocationDuplicateCandidate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_duplicate_review_audit_event(
            actor,
            company_name,
            location_id,
            candidate_location_id,
            action,
            reason,
            candidate,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_merge_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    retained: &LocationRecord,
    duplicate: &LocationRecord,
    decision: &LocationMergeDecision,
    impact: &LocationMergeImpactSummary,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_merge_audit_event(
            actor,
            company_name,
            retained,
            duplicate,
            decision,
            impact,
            operation,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    contact: &LocationContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_contact_create_audit_event(
            actor,
            company_name,
            location_id,
            contact,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationContactRecord,
    after: &LocationContactRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_contact_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_customers_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCustomerLinkRecord],
    after: &[LocationCustomerLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_customers_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_carriers_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCarrierLinkRecord],
    after: &[LocationCarrierLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_carriers_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_documents_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationDocumentRecord],
    after: &[LocationDocumentRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_documents_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_hours_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationHoursRecord>,
    after: &LocationHoursRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_hours_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_calendar_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationCalendarRecord>,
    after: &LocationCalendarRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_calendar_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_appointment_rules_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAppointmentRulesRecord>,
    after: &LocationAppointmentRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_appointment_rules_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_access_rules_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAccessRulesRecord>,
    after: &LocationAccessRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_access_rules_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_restricted_instructions_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationRestrictedInstructionsRecord>,
    after: &LocationRestrictedInstructionsRecord,
    changes: &[LocationFieldChange],
    reason: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_restricted_instructions_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_instructions_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: Option<&LocationInstructionsRow>,
    after: &LocationInstructionsRow,
    changes: &[LocationFieldChange],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_instructions_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_geofence_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationGeofenceRecord,
    after: &LocationGeofenceRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_geofence_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    request: &LocationCreateRequest,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations",
            "operation": "location_create",
            "after": location_create_audit_snapshot(location, request),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations")
    .with_operation("location_create")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_create_audit_snapshot(
    location: &LocationRecord,
    request: &LocationCreateRequest,
) -> serde_json::Value {
    let address_validation = validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )
    .ok();
    json!({
        "id": location.id,
        "facility_name": location.name,
        "location_type": normalize_location_type(request.location_type.as_deref()),
        "location_type_label": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.label),
        "appointment_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.appointment_profile),
        "access_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.access_profile),
        "geofence_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.geofence_profile),
        "load_workflow": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.load_workflow),
        "status": normalize_location_text(request.status.as_deref()),
        "status_reason": normalize_location_text(request.status_reason.as_deref()),
        "address": normalize_location_text(request.address.as_deref()),
        "original_address": address_validation
            .as_ref()
            .map(|validation| validation.original_address.clone()),
        "normalized_address": address_validation
            .as_ref()
            .map(|validation| validation.normalized_address.clone()),
        "address_validation_state": address_validation
            .as_ref()
            .map(|validation| validation.validation_state),
        "address_correction_required": address_validation
            .as_ref()
            .map(|validation| validation.correction_required),
        "address_correction_route": address_validation
            .as_ref()
            .and_then(|validation| validation.correction_route.clone()),
        "address_validation_errors": address_validation
            .as_ref()
            .map(|validation| validation.validation_errors.clone()),
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "timezone": normalize_location_text(request.timezone.as_deref()),
        "geocode_lookup": request.geocode_lookup,
    })
}

fn location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    changes: &[LocationFieldChange],
    restricted_instructions_reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id",
            "operation": "location_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
            "restricted_instructions_reason": restricted_instructions_reason,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id")
    .with_operation("location_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_address_correction_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    validation: &LocationAddressValidation,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id/address-correction",
            "operation": "location_address_correction",
            "reason": reason,
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "address": {
                "original_address": validation.original_address,
                "normalized_address": validation.normalized_address,
                "address_validation_state": validation.validation_state,
                "address_correction_required": validation.correction_required,
                "address_correction_route": validation.correction_route,
                "address_validation_errors": validation.validation_errors,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id/address-correction")
    .with_operation("location_address_correction")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_geocode_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    geocode: &LocationGeocodeValidation,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/geocode",
            "operation": "location_geocode_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "geocode": {
                "latitude": geocode.latitude,
                "longitude": geocode.longitude,
                "geocode_confidence": geocode.geocode_confidence,
                "geocode_source": geocode.geocode_source,
                "geocoded_at": geocode.geocoded_at,
                "geocode_state": geocode.geocode_state,
                "geocode_required": geocode.geocode_required,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/geocode")
    .with_operation("location_geocode_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_timezone_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    timezone: &LocationTimezoneValidation,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/timezone",
            "operation": "location_timezone_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "timezone": {
                "timezone": timezone.timezone,
                "timezone_source": timezone.timezone_source,
                "timezone_state": timezone.timezone_state,
                "timezone_required": timezone.timezone_required,
                "timezone_override_reason": timezone.timezone_override_reason,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/timezone")
    .with_operation("location_timezone_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    candidate_location_id: Uuid,
    action: &str,
    reason: Option<&str>,
    candidate: &LocationDuplicateCandidate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/duplicate-review",
            "operation": "location_duplicate_review",
            "location_id": location_id,
            "candidate_location_id": candidate_location_id,
            "duplicate_review_action": action,
            "reason": reason,
            "score": candidate.score,
            "match_reasons": candidate.match_reasons,
            "merge_performed": false,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/duplicate-review")
    .with_operation("location_duplicate_review")
    .with_record(Some("location"), Some(&location_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_merge_audit_event(
    actor: &AuthUser,
    company_name: &str,
    retained: &LocationRecord,
    duplicate: &LocationRecord,
    decision: &LocationMergeDecision,
    impact: &LocationMergeImpactSummary,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/merge",
            "operation": operation,
            "retained_location": location_record_audit_snapshot(retained),
            "duplicate_location": location_record_audit_snapshot(duplicate),
            "duplicate_location_id": decision.duplicate_location_id,
            "reason": decision.reason,
            "confirmed": decision.confirm,
            "irreversible": decision.confirm,
            "impact": location_merge_impact_json(impact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/merge")
    .with_operation(operation)
    .with_record(Some("location"), Some(&retained.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    contact: &LocationContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/contacts",
            "operation": "location_contact_create",
            "location_id": location_id,
            "contact_id": contact.id,
            "after": location_contact_audit_snapshot(contact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/contacts")
    .with_operation("location_contact_create")
    .with_record(Some("location_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationContactRecord,
    after: &LocationContactRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id/contacts/:contact_id",
            "operation": "location_contact_update",
            "location_id": location_id,
            "contact_id": after.id,
            "before": location_contact_audit_snapshot(before),
            "after": location_contact_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_contact_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id/contacts/:contact_id")
    .with_operation("location_contact_update")
    .with_record(Some("location_contact"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_hours_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationHoursRecord>,
    after: &LocationHoursRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/hours",
            "operation": "location_hours_update",
            "location_id": location_id,
            "hours_id": after.id,
            "before": before.map(location_hours_audit_snapshot),
            "after": location_hours_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/hours")
    .with_operation("location_hours_update")
    .with_record(Some("location_hours"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_calendar_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationCalendarRecord>,
    after: &LocationCalendarRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/calendar",
            "operation": "location_calendar_update",
            "location_id": location_id,
            "calendar_id": after.id,
            "linked_workflows": location_calendar_linked_workflows(),
            "before": before.map(location_calendar_audit_snapshot),
            "after": location_calendar_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/calendar")
    .with_operation("location_calendar_update")
    .with_record(Some("location_calendar"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_appointment_rules_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAppointmentRulesRecord>,
    after: &LocationAppointmentRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let mut change_map = location_change_audit_map(changes);
    if let serde_json::Value::Object(values) = &mut change_map {
        if let Some(credentials_change) = values.get_mut("credentials_reference") {
            *credentials_change = json!({
                "before": before
                    .and_then(|rules| rules.credentials_reference.as_ref())
                    .map(|_| "present"),
                "after": after.credentials_reference.as_ref().map(|_| "present"),
            });
        }
        let before_credentials_present = before
            .and_then(|rules| rules.credentials_reference.as_ref())
            .is_some();
        let after_credentials_present = after.credentials_reference.is_some();
        if before_credentials_present != after_credentials_present {
            values.insert(
                "credentials_reference_presence".to_string(),
                json!({
                    "before": before_credentials_present.then_some("present"),
                    "after": after_credentials_present.then_some("present"),
                }),
            );
        }
    }
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/appointment-rules",
            "operation": "location_appointment_rules_update",
            "location_id": location_id,
            "appointment_rules_id": after.id,
            "setup_blockers": location_appointment_rule_setup_blockers(Some(after)),
            "before": before.map(location_appointment_rules_audit_snapshot),
            "after": location_appointment_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": change_map,
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/appointment-rules")
    .with_operation("location_appointment_rules_update")
    .with_record(
        Some("location_appointment_rules"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn location_access_rules_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAccessRulesRecord>,
    after: &LocationAccessRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/access-rules",
            "operation": "location_access_rules_update",
            "location_id": location_id,
            "access_rules_id": after.id,
            "setup_blockers": location_access_rule_setup_blockers(Some(after)),
            "before": before.map(location_access_rules_audit_snapshot),
            "after": location_access_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/access-rules")
    .with_operation("location_access_rules_update")
    .with_record(Some("location_access_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_geofence_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationGeofenceRecord,
    after: &LocationGeofenceRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/geofence",
            "operation": "location_geofence_update",
            "location_id": location_id,
            "before": location_geofence_audit_snapshot(before),
            "after": location_geofence_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/geofence")
    .with_operation("location_geofence_update")
    .with_record(Some("location_geofence"), Some(&location_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_restricted_instructions_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationRestrictedInstructionsRecord>,
    after: &LocationRestrictedInstructionsRecord,
    changes: &[LocationFieldChange],
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/restricted-instructions",
            "operation": "location_restricted_instructions_update",
            "location_id": location_id,
            "restricted_instructions_id": after.id,
            "reason": reason,
            "before": before.map(location_restricted_instructions_audit_snapshot),
            "after": location_restricted_instructions_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_restricted_instructions_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/restricted-instructions")
    .with_operation("location_restricted_instructions_update")
    .with_record(
        Some("location_restricted_instructions"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn location_instructions_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: Option<&LocationInstructionsRow>,
    after: &LocationInstructionsRow,
    changes: &[LocationFieldChange],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/instructions",
            "operation": "location_instructions_update",
            "location_id": location.id,
            "location_name": location.name,
            "instructions_id": after.id,
            "reason": reason,
            "before": before.map(location_instructions_audit_snapshot),
            "after": location_instructions_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_instructions_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/instructions")
    .with_operation("location_instructions_update")
    .with_record(Some("location_instructions"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_audit_snapshot(contact: &LocationContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "location_id": contact.location_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

fn location_contact_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        let redacted = matches!(change.field, "email" | "phone");
        values.insert(
            change.field.to_string(),
            json!({
                "before": if redacted { Some("[redacted]".to_string()) } else { change.before.clone() },
                "after": if redacted { Some("[redacted]".to_string()) } else { change.after.clone() },
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_customers_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCustomerLinkRecord],
    after: &[LocationCustomerLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/customers",
            "operation": "location_customers_update",
            "location_id": location.id,
            "location_name": location.name,
            "before": location_customer_link_audit_snapshot(before),
            "after": location_customer_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/customers")
    .with_operation("location_customers_update")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_customer_link_audit_snapshot(
    links: &[LocationCustomerLinkRecord],
) -> serde_json::Value {
    json!(
        links
            .iter()
            .map(|link| {
                json!({
                    "customer_id": link.customer_id,
                    "customer_name": link.customer_name,
                    "relationship_type": link.relationship_type,
                    "active": link.active,
                    "appointment_rules_present": link.appointment_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "access_rules_present": link.access_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "notes_present": link.notes.is_some(),
                })
            })
            .collect::<Vec<_>>()
    )
}

fn location_carriers_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCarrierLinkRecord],
    after: &[LocationCarrierLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/carriers",
            "operation": "location_carriers_update",
            "location_id": location.id,
            "location_name": location.name,
            "before": location_carrier_link_audit_snapshot(before),
            "after": location_carrier_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/carriers")
    .with_operation("location_carriers_update")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_carrier_link_audit_snapshot(links: &[LocationCarrierLinkRecord]) -> serde_json::Value {
    json!(
        links
            .iter()
            .map(|link| {
                json!({
                    "carrier_id": link.carrier_id,
                    "carrier_name": link.carrier_name,
                    "relationship_type": link.relationship_type,
                    "active": link.active,
                    "terminal_rules_present": link.terminal_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "yard_rules_present": link.yard_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "shop_rules_present": link.shop_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "notes_present": link.notes.is_some(),
                })
            })
            .collect::<Vec<_>>()
    )
}

fn location_documents_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationDocumentRecord],
    after: &[LocationDocumentRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/documents",
            "operation": "location_documents_update",
            "location_id": location.id,
            "location_name": location.name,
            "before": location_document_link_audit_snapshot(before),
            "after": location_document_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/documents")
    .with_operation("location_documents_update")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_document_link_audit_snapshot(links: &[LocationDocumentRecord]) -> serde_json::Value {
    json!(links
        .iter()
        .map(|link| {
            json!({
                "document_id": link.document_id,
                "document_type": link.document_type,
                "location_document_type": link.location_document_type,
                "status": link.status,
                "virus_scan_status": link.virus_scan_status,
                "blocked_state": link.blocked_state,
                "notes_present": link.notes.is_some(),
            })
        })
        .collect::<Vec<_>>())
}

fn location_hours_audit_snapshot(hours: &LocationHoursRecord) -> serde_json::Value {
    json!({
        "id": hours.id,
        "location_id": hours.location_id,
        "timezone": hours.timezone,
        "standard_business_hours": hours.standard_business_hours,
        "shipping_hours": hours.shipping_hours,
        "receiving_hours": hours.receiving_hours,
        "appointment_hours": hours.appointment_hours,
        "guard_shack_hours": hours.guard_shack_hours,
        "lunch_windows": hours.lunch_windows,
        "weekends": hours.weekends,
        "holidays": hours.holidays,
        "blackout_dates": hours.blackout_dates,
        "temporary_closures": hours.temporary_closures,
    })
}

fn location_calendar_audit_snapshot(calendar: &LocationCalendarRecord) -> serde_json::Value {
    json!({
        "id": calendar.id,
        "location_id": calendar.location_id,
        "timezone": calendar.timezone,
        "holidays": calendar.holidays,
        "temporary_closures": calendar.temporary_closures,
        "blackout_dates": calendar.blackout_dates,
        "special_operating_windows": calendar.special_operating_windows,
        "linked_workflows": calendar.linked_workflows,
    })
}

fn location_appointment_rules_audit_snapshot(
    rules: &LocationAppointmentRulesRecord,
) -> serde_json::Value {
    json!({
        "id": rules.id,
        "location_id": rules.location_id,
        "appointment_required": rules.appointment_required,
        "fcfs_allowed": rules.fcfs_allowed,
        "appointment_method": rules.appointment_method,
        "scheduling_lead_time_hours": rules.scheduling_lead_time_hours,
        "reschedule_rules": rules.reschedule_rules,
        "late_arrival_rules": rules.late_arrival_rules,
        "cutoff_times": rules.cutoff_times,
        "check_in_requirements": rules.check_in_requirements,
        "confirmation_number_required": rules.confirmation_number_required,
        "appointment_contact_id": rules.appointment_contact_id,
        "appointment_contact": rules.appointment_contact,
        "scheduling_portal_url": rules.scheduling_portal_url,
        "credentials_reference_present": rules.credentials_reference.is_some(),
    })
}

fn location_access_rules_audit_snapshot(rules: &LocationAccessRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "location_id": rules.location_id,
        "dock_count": rules.dock_count,
        "dock_hours": rules.dock_hours,
        "trailer_drop_allowed": rules.trailer_drop_allowed,
        "overnight_parking_allowed": rules.overnight_parking_allowed,
        "driver_restroom_available": rules.driver_restroom_available,
        "lumper_required": rules.lumper_required,
        "scale_on_site": rules.scale_on_site,
        "pallet_exchange_required": rules.pallet_exchange_required,
        "load_locks_required": rules.load_locks_required,
        "straps_required": rules.straps_required,
        "ppe_required": rules.ppe_required,
        "ppe_requirements_present": rules.ppe_requirements.is_some(),
        "truck_route_notes_present": rules.truck_route_notes.is_some(),
        "hazmat_restrictions_present": rules.hazmat_restrictions.is_some(),
        "reefer_plugin_available": rules.reefer_plugin_available,
        "reefer_plugin_instructions_present": rules.reefer_plugin_instructions.is_some(),
    })
}

fn location_geofence_audit_snapshot(geofence: &LocationGeofenceRecord) -> serde_json::Value {
    json!({
        "location_id": geofence.location_id,
        "center_latitude": geofence.center_latitude,
        "center_longitude": geofence.center_longitude,
        "radius_meters": geofence.radius_meters,
        "confidence": geofence.confidence,
        "enabled": geofence.enabled,
        "source": geofence.source,
    })
}

fn location_restricted_instructions_audit_snapshot(
    record: &LocationRestrictedInstructionsRecord,
) -> serde_json::Value {
    json!({
        "id": record.id,
        "location_id": record.location_id,
        "gate_code_present": record.gate_code.is_some(),
        "security_instructions_present": record.security_instructions.is_some(),
        "restricted_routing_notes_present": record.restricted_routing_notes.is_some(),
        "sensitive_facility_instructions_present": record.sensitive_facility_instructions.is_some(),
        "last_update_reason": record.last_update_reason,
    })
}

fn location_restricted_instructions_change_audit_map(
    changes: &[LocationFieldChange],
) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        values.insert(
            change.field.to_string(),
            json!({
                "before": change.before.as_ref().map(|_| "[redacted]"),
                "after": change.after.as_ref().map(|_| "[redacted]"),
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_record_audit_snapshot(location: &LocationRecord) -> serde_json::Value {
    json!({
        "id": location.id,
        "facility_name": location.name,
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
    })
}

fn location_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        let restricted = change.field == "restricted_instructions";
        let before = if restricted && change.before.is_some() {
            Some("[redacted]".to_string())
        } else {
            change.before.clone()
        };
        let after = if restricted && change.after.is_some() {
            Some("[redacted]".to_string())
        } else {
            change.after.clone()
        };
        values.insert(
            change.field.to_string(),
            json!({
                "before": before,
                "after": after,
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_instructions_audit_snapshot(row: &LocationInstructionsRow) -> serde_json::Value {
    json!({
        "id": row.id,
        "location_id": row.location_id,
        "internal_dispatch_instructions_present": row.internal_dispatch_instructions.is_some(),
        "driver_facing_instructions_present": row.driver_facing_instructions.is_some(),
        "restricted_instructions_present": row.restricted_instructions.is_some(),
        "link_to_loads": row.link_to_loads,
        "link_to_new_load": row.link_to_new_load,
        "last_update_reason_present": row.last_update_reason.is_some(),
    })
}

fn location_instructions_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        let redacted = matches!(
            change.field,
            "internal_dispatch_instructions"
                | "driver_facing_instructions"
                | "restricted_instructions"
        );
        values.insert(
            change.field.to_string(),
            json!({
                "before": if redacted { change.before.as_ref().map(|_| "[redacted]".to_string()) } else { change.before.clone() },
                "after": if redacted { change.after.as_ref().map(|_| "[redacted]".to_string()) } else { change.after.clone() },
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_hours_record_changes(
    before: Option<&LocationHoursRecord>,
    after: &LocationHoursRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "timezone",
        before.and_then(|hours| hours.timezone.clone()),
        after.timezone.clone(),
    );
    push_location_json_change(
        &mut changes,
        "standard_business_hours",
        before.map(|hours| &hours.standard_business_hours),
        &after.standard_business_hours,
    );
    push_location_json_change(
        &mut changes,
        "shipping_hours",
        before.map(|hours| &hours.shipping_hours),
        &after.shipping_hours,
    );
    push_location_json_change(
        &mut changes,
        "receiving_hours",
        before.map(|hours| &hours.receiving_hours),
        &after.receiving_hours,
    );
    push_location_json_change(
        &mut changes,
        "appointment_hours",
        before.map(|hours| &hours.appointment_hours),
        &after.appointment_hours,
    );
    push_location_json_change(
        &mut changes,
        "guard_shack_hours",
        before.map(|hours| &hours.guard_shack_hours),
        &after.guard_shack_hours,
    );
    push_location_json_change(
        &mut changes,
        "lunch_windows",
        before.map(|hours| &hours.lunch_windows),
        &after.lunch_windows,
    );
    push_location_json_change(
        &mut changes,
        "weekends",
        before.map(|hours| &hours.weekends),
        &after.weekends,
    );
    push_location_json_change(
        &mut changes,
        "holidays",
        before.map(|hours| &hours.holidays),
        &after.holidays,
    );
    push_location_json_change(
        &mut changes,
        "blackout_dates",
        before.map(|hours| &hours.blackout_dates),
        &after.blackout_dates,
    );
    push_location_json_change(
        &mut changes,
        "temporary_closures",
        before.map(|hours| &hours.temporary_closures),
        &after.temporary_closures,
    );
    changes
}

fn location_calendar_record_changes(
    before: Option<&LocationCalendarRecord>,
    after: &LocationCalendarRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "timezone",
        before.and_then(|calendar| calendar.timezone.clone()),
        after.timezone.clone(),
    );
    push_location_json_change(
        &mut changes,
        "holidays",
        before.map(|calendar| &calendar.holidays),
        &after.holidays,
    );
    push_location_json_change(
        &mut changes,
        "temporary_closures",
        before.map(|calendar| &calendar.temporary_closures),
        &after.temporary_closures,
    );
    push_location_json_change(
        &mut changes,
        "blackout_dates",
        before.map(|calendar| &calendar.blackout_dates),
        &after.blackout_dates,
    );
    push_location_json_change(
        &mut changes,
        "special_operating_windows",
        before.map(|calendar| &calendar.special_operating_windows),
        &after.special_operating_windows,
    );
    changes
}

fn location_appointment_rules_record_changes(
    before: Option<&LocationAppointmentRulesRecord>,
    after: &LocationAppointmentRulesRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "appointment_required",
        before.map(|rules| rules.appointment_required.to_string()),
        Some(after.appointment_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "fcfs_allowed",
        before.map(|rules| rules.fcfs_allowed.to_string()),
        Some(after.fcfs_allowed.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "appointment_method",
        before.and_then(|rules| rules.appointment_method.clone()),
        after.appointment_method.clone(),
    );
    push_location_record_change(
        &mut changes,
        "scheduling_lead_time_hours",
        before.and_then(|rules| {
            rules
                .scheduling_lead_time_hours
                .map(|lead_time| lead_time.to_string())
        }),
        after
            .scheduling_lead_time_hours
            .map(|lead_time| lead_time.to_string()),
    );
    push_location_json_change(
        &mut changes,
        "reschedule_rules",
        before.map(|rules| &rules.reschedule_rules),
        &after.reschedule_rules,
    );
    push_location_json_change(
        &mut changes,
        "late_arrival_rules",
        before.map(|rules| &rules.late_arrival_rules),
        &after.late_arrival_rules,
    );
    push_location_json_change(
        &mut changes,
        "cutoff_times",
        before.map(|rules| &rules.cutoff_times),
        &after.cutoff_times,
    );
    push_location_json_change(
        &mut changes,
        "check_in_requirements",
        before.map(|rules| &rules.check_in_requirements),
        &after.check_in_requirements,
    );
    push_location_record_change(
        &mut changes,
        "confirmation_number_required",
        before.map(|rules| rules.confirmation_number_required.to_string()),
        Some(after.confirmation_number_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "appointment_contact_id",
        before.and_then(|rules| rules.appointment_contact_id.map(|id| id.to_string())),
        after.appointment_contact_id.map(|id| id.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "appointment_contact",
        before.and_then(|rules| rules.appointment_contact.clone()),
        after.appointment_contact.clone(),
    );
    push_location_record_change(
        &mut changes,
        "scheduling_portal_url",
        before.and_then(|rules| rules.scheduling_portal_url.clone()),
        after.scheduling_portal_url.clone(),
    );
    push_location_record_change(
        &mut changes,
        "credentials_reference",
        before.and_then(|rules| {
            rules
                .credentials_reference
                .as_ref()
                .map(|_| "present".to_string())
        }),
        after
            .credentials_reference
            .as_ref()
            .map(|_| "present".to_string()),
    );
    changes
}

fn location_access_rules_record_changes(
    before: Option<&LocationAccessRulesRecord>,
    after: &LocationAccessRulesRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "dock_count",
        before.and_then(|rules| rules.dock_count.map(|value| value.to_string())),
        after.dock_count.map(|value| value.to_string()),
    );
    push_location_json_change(
        &mut changes,
        "dock_hours",
        before.map(|rules| &rules.dock_hours),
        &after.dock_hours,
    );
    push_location_record_change(
        &mut changes,
        "trailer_drop_allowed",
        before.map(|rules| rules.trailer_drop_allowed.to_string()),
        Some(after.trailer_drop_allowed.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "overnight_parking_allowed",
        before.map(|rules| rules.overnight_parking_allowed.to_string()),
        Some(after.overnight_parking_allowed.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "driver_restroom_available",
        before.map(|rules| rules.driver_restroom_available.to_string()),
        Some(after.driver_restroom_available.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "lumper_required",
        before.map(|rules| rules.lumper_required.to_string()),
        Some(after.lumper_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "scale_on_site",
        before.map(|rules| rules.scale_on_site.to_string()),
        Some(after.scale_on_site.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "pallet_exchange_required",
        before.map(|rules| rules.pallet_exchange_required.to_string()),
        Some(after.pallet_exchange_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "load_locks_required",
        before.map(|rules| rules.load_locks_required.to_string()),
        Some(after.load_locks_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "straps_required",
        before.map(|rules| rules.straps_required.to_string()),
        Some(after.straps_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "ppe_required",
        before.map(|rules| rules.ppe_required.to_string()),
        Some(after.ppe_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "ppe_requirements",
        before.and_then(|rules| rules.ppe_requirements.clone()),
        after.ppe_requirements.clone(),
    );
    push_location_record_change(
        &mut changes,
        "truck_route_notes",
        before.and_then(|rules| rules.truck_route_notes.clone()),
        after.truck_route_notes.clone(),
    );
    push_location_record_change(
        &mut changes,
        "hazmat_restrictions",
        before.and_then(|rules| rules.hazmat_restrictions.clone()),
        after.hazmat_restrictions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "reefer_plugin_available",
        before.map(|rules| rules.reefer_plugin_available.to_string()),
        Some(after.reefer_plugin_available.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "reefer_plugin_instructions",
        before.and_then(|rules| rules.reefer_plugin_instructions.clone()),
        after.reefer_plugin_instructions.clone(),
    );
    changes
}

fn location_geofence_record_changes(
    before: &LocationGeofenceRecord,
    after: &LocationGeofenceRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "center_latitude",
        before.center_latitude.map(|value| value.to_string()),
        after.center_latitude.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "center_longitude",
        before.center_longitude.map(|value| value.to_string()),
        after.center_longitude.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "radius_meters",
        before.radius_meters.map(|value| value.to_string()),
        after.radius_meters.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "confidence",
        before.confidence.map(|value| value.to_string()),
        after.confidence.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "enabled",
        Some(before.enabled.to_string()),
        Some(after.enabled.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "source",
        before.source.clone(),
        after.source.clone(),
    );
    changes
}

fn location_restricted_instructions_record_changes(
    before: Option<&LocationRestrictedInstructionsRecord>,
    after: &LocationRestrictedInstructionsRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "gate_code",
        before.and_then(|record| record.gate_code.clone()),
        after.gate_code.clone(),
    );
    push_location_record_change(
        &mut changes,
        "security_instructions",
        before.and_then(|record| record.security_instructions.clone()),
        after.security_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "restricted_routing_notes",
        before.and_then(|record| record.restricted_routing_notes.clone()),
        after.restricted_routing_notes.clone(),
    );
    push_location_record_change(
        &mut changes,
        "sensitive_facility_instructions",
        before.and_then(|record| record.sensitive_facility_instructions.clone()),
        after.sensitive_facility_instructions.clone(),
    );
    changes
}

fn location_instructions_record_changes(
    before: Option<&LocationInstructionsRow>,
    after: &LocationInstructionsRow,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "internal_dispatch_instructions",
        before.and_then(|record| record.internal_dispatch_instructions.clone()),
        after.internal_dispatch_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "driver_facing_instructions",
        before.and_then(|record| record.driver_facing_instructions.clone()),
        after.driver_facing_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "restricted_instructions",
        before.and_then(|record| record.restricted_instructions.clone()),
        after.restricted_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "link_to_loads",
        before.map(|record| record.link_to_loads.to_string()),
        Some(after.link_to_loads.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "link_to_new_load",
        before.map(|record| record.link_to_new_load.to_string()),
        Some(after.link_to_new_load.to_string()),
    );
    changes
}

fn push_location_json_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<&serde_json::Value>,
    after: &serde_json::Value,
) {
    if before != Some(after) {
        changes.push(LocationFieldChange {
            field,
            before: before.map(serde_json::Value::to_string),
            after: Some(after.to_string()),
        });
    }
}

fn location_contact_record_changes(
    before: &LocationContactRecord,
    after: &LocationContactRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "name",
        Some(before.name.clone()),
        Some(after.name.clone()),
    );
    push_location_record_change(
        &mut changes,
        "email",
        before.email.clone(),
        after.email.clone(),
    );
    push_location_record_change(
        &mut changes,
        "phone",
        before.phone.clone(),
        after.phone.clone(),
    );
    push_location_record_change(
        &mut changes,
        "role",
        before.role.clone(),
        after.role.clone(),
    );
    push_location_record_change(
        &mut changes,
        "preferred_communication_method",
        before.preferred_communication_method.clone(),
        after.preferred_communication_method.clone(),
    );
    push_location_record_change(
        &mut changes,
        "active",
        Some(before.active.to_string()),
        Some(after.active.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "do_not_contact",
        Some(before.do_not_contact.to_string()),
        Some(after.do_not_contact.to_string()),
    );
    changes
}

fn push_location_record_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(LocationFieldChange {
            field,
            before,
            after,
        });
    }
}

fn location_update_changes(
    before: &LocationRecord,
    request: &LocationUpdateRequest,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_change(
        &mut changes,
        "facility_name",
        Some(before.name.clone()),
        normalize_location_text(request.facility_name.as_deref()),
    );
    push_location_change(
        &mut changes,
        "location_type",
        None,
        normalize_location_type(request.location_type.as_deref()),
    );
    push_location_change(
        &mut changes,
        "status",
        None,
        normalize_location_status(request.status.as_deref()),
    );
    push_location_change(
        &mut changes,
        "status_reason",
        None,
        normalize_location_text(request.status_reason.as_deref()),
    );
    push_location_change(
        &mut changes,
        "address",
        None,
        normalize_location_text(request.address.as_deref()),
    );
    push_location_change(
        &mut changes,
        "city",
        before.city.clone(),
        normalize_location_text(request.city.as_deref()),
    );
    push_location_change(
        &mut changes,
        "state",
        before.state.clone(),
        normalize_location_text(request.state.as_deref()),
    );
    push_location_change(
        &mut changes,
        "postal_code",
        before.postal_code.clone(),
        normalize_location_text(request.postal_code.as_deref()),
    );
    push_location_change(
        &mut changes,
        "country",
        Some(before.country.clone()),
        normalize_location_text(request.country.as_deref()),
    );
    push_location_change(
        &mut changes,
        "timezone",
        None,
        normalize_location_text(request.timezone.as_deref()),
    );
    push_location_change(
        &mut changes,
        "primary_contact",
        None,
        normalize_location_text(request.primary_contact.as_deref()),
    );
    push_location_change(
        &mut changes,
        "after_hours_contact",
        None,
        normalize_location_text(request.after_hours_contact.as_deref()),
    );
    push_location_change(
        &mut changes,
        "dispatch_instructions",
        None,
        normalize_location_text(request.dispatch_instructions.as_deref()),
    );
    push_location_change(
        &mut changes,
        "restricted_instructions",
        None,
        normalize_location_text(request.restricted_instructions.as_deref()),
    );
    push_location_change(
        &mut changes,
        "owner",
        None,
        normalize_location_text(request.owner.as_deref()),
    );
    push_location_change(
        &mut changes,
        "linked_customer_ids",
        None,
        request.linked_customer_ids.as_ref().map(location_uuid_list),
    );
    push_location_change(
        &mut changes,
        "linked_carrier_ids",
        None,
        request.linked_carrier_ids.as_ref().map(location_uuid_list),
    );
    changes
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationCustomerScopeError {
    NotFound,
    QueryFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationCarrierScopeError {
    NotFound,
    QueryFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationDocumentScopeError {
    NotFound,
    QueryFailed,
}

fn validate_location_customer_links_update(
    request: &LocationCustomerLinksUpdateRequest,
) -> Result<Vec<NormalizedLocationCustomerLink>, &'static str> {
    if request.customers.len() > 100 {
        return Err("location_customer_link_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut links = Vec::with_capacity(request.customers.len());
    for item in &request.customers {
        if item.customer_id == Uuid::nil() {
            return Err("invalid_location_customer_id");
        }
        if !seen.insert(item.customer_id) {
            return Err("duplicate_location_customer_link");
        }
        let relationship_type =
            validate_location_customer_relationship(item.relationship_type.as_deref())?;
        let appointment_rules = validate_location_customer_rules(
            item.appointment_rules.as_ref(),
            "invalid_location_customer_appointment_rules",
        )?;
        let access_rules = validate_location_customer_rules(
            item.access_rules.as_ref(),
            "invalid_location_customer_access_rules",
        )?;
        let notes = normalize_location_text(item.notes.as_deref());
        links.push(NormalizedLocationCustomerLink {
            customer_id: item.customer_id,
            relationship_type,
            active: item.active.unwrap_or(true),
            appointment_rules,
            access_rules,
            notes,
        });
    }
    Ok(links)
}

fn validate_location_customer_relationship(value: Option<&str>) -> Result<String, &'static str> {
    let relationship = normalize_location_token(value).unwrap_or_else(|| "facility".to_string());
    match relationship.as_str() {
        "facility" | "shipper" | "receiver" | "bill_to" | "consignee" | "third_party"
        | "preferred" | "restricted" => Ok(relationship),
        _ => Err("invalid_location_customer_relationship"),
    }
}

fn validate_location_customer_rules(
    value: Option<&serde_json::Value>,
    code: &'static str,
) -> Result<serde_json::Value, &'static str> {
    let Some(value) = value else {
        return Ok(json!({}));
    };
    if !value.is_object() {
        return Err(code);
    }
    Ok(value.clone())
}

async fn validate_location_customer_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedLocationCustomerLink],
) -> Result<(), LocationCustomerScopeError> {
    if links.is_empty() {
        return Ok(());
    }
    let customer_ids = links
        .iter()
        .map(|link| link.customer_id)
        .collect::<Vec<_>>();
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from customers
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&customer_ids)
    .fetch_one(db)
    .await
    .map_err(|_| LocationCustomerScopeError::QueryFailed)?;
    if count == customer_ids.len() as i64 {
        Ok(())
    } else {
        Err(LocationCustomerScopeError::NotFound)
    }
}

fn location_customer_link_changes(
    before: &[LocationCustomerLinkRecord],
    after: &[LocationCustomerLinkRecord],
) -> Vec<&'static str> {
    if location_customer_link_audit_snapshot(before) == location_customer_link_audit_snapshot(after)
    {
        Vec::new()
    } else {
        vec!["linked_customers"]
    }
}

fn validate_location_carrier_links_update(
    request: &LocationCarrierLinksUpdateRequest,
) -> Result<Vec<NormalizedLocationCarrierLink>, &'static str> {
    if request.carriers.len() > 100 {
        return Err("location_carrier_link_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut links = Vec::with_capacity(request.carriers.len());
    for item in &request.carriers {
        if item.carrier_id == Uuid::nil() {
            return Err("invalid_location_carrier_id");
        }
        if !seen.insert(item.carrier_id) {
            return Err("duplicate_location_carrier_link");
        }
        let relationship_type =
            validate_location_carrier_relationship(item.relationship_type.as_deref())?;
        let terminal_rules = validate_location_carrier_rules(
            item.terminal_rules.as_ref(),
            "invalid_location_carrier_terminal_rules",
        )?;
        let yard_rules = validate_location_carrier_rules(
            item.yard_rules.as_ref(),
            "invalid_location_carrier_yard_rules",
        )?;
        let shop_rules = validate_location_carrier_rules(
            item.shop_rules.as_ref(),
            "invalid_location_carrier_shop_rules",
        )?;
        let notes = normalize_location_text(item.notes.as_deref());
        links.push(NormalizedLocationCarrierLink {
            carrier_id: item.carrier_id,
            relationship_type,
            active: item.active.unwrap_or(true),
            terminal_rules,
            yard_rules,
            shop_rules,
            notes,
        });
    }
    Ok(links)
}

fn validate_location_carrier_relationship(value: Option<&str>) -> Result<String, &'static str> {
    let relationship = normalize_location_token(value).unwrap_or_else(|| "terminal".to_string());
    match relationship.as_str() {
        "terminal" | "yard" | "shop" | "home_terminal" | "maintenance_shop" | "drop_yard"
        | "preferred" | "restricted" | "facility" => Ok(relationship),
        _ => Err("invalid_location_carrier_relationship"),
    }
}

fn validate_location_carrier_rules(
    value: Option<&serde_json::Value>,
    code: &'static str,
) -> Result<serde_json::Value, &'static str> {
    let Some(value) = value else {
        return Ok(json!({}));
    };
    if !value.is_object() {
        return Err(code);
    }
    Ok(value.clone())
}

async fn validate_location_carrier_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedLocationCarrierLink],
) -> Result<(), LocationCarrierScopeError> {
    if links.is_empty() {
        return Ok(());
    }
    let carrier_ids = links.iter().map(|link| link.carrier_id).collect::<Vec<_>>();
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from carriers
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&carrier_ids)
    .fetch_one(db)
    .await
    .map_err(|_| LocationCarrierScopeError::QueryFailed)?;
    if count == carrier_ids.len() as i64 {
        Ok(())
    } else {
        Err(LocationCarrierScopeError::NotFound)
    }
}

fn location_carrier_link_changes(
    before: &[LocationCarrierLinkRecord],
    after: &[LocationCarrierLinkRecord],
) -> Vec<&'static str> {
    if location_carrier_link_audit_snapshot(before) == location_carrier_link_audit_snapshot(after) {
        Vec::new()
    } else {
        vec!["linked_carriers"]
    }
}

fn validate_location_documents_update(
    request: &LocationDocumentsUpdateRequest,
) -> Result<Vec<NormalizedLocationDocumentLink>, &'static str> {
    if request.documents.len() > 100 {
        return Err("location_document_link_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut links = Vec::with_capacity(request.documents.len());
    for item in &request.documents {
        if item.document_id == Uuid::nil() {
            return Err("invalid_location_document_id");
        }
        if !seen.insert(item.document_id) {
            return Err("duplicate_location_document_link");
        }
        let location_document_type =
            validate_location_document_type(item.location_document_type.as_deref())?;
        links.push(NormalizedLocationDocumentLink {
            document_id: item.document_id,
            location_document_type,
            notes: normalize_location_text(item.notes.as_deref()),
        });
    }
    Ok(links)
}

fn validate_location_document_type(value: Option<&str>) -> Result<String, &'static str> {
    let document_type =
        normalize_location_token(value).unwrap_or_else(|| "facility_instructions".to_string());
    match document_type.as_str() {
        "facility_instructions"
        | "routing_guide"
        | "security_procedure"
        | "dock_map"
        | "appointment_instructions"
        | "photo"
        | "permit"
        | "custom" => Ok(document_type),
        _ => Err("invalid_location_document_type"),
    }
}

async fn validate_location_document_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedLocationDocumentLink],
) -> Result<(), LocationDocumentScopeError> {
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
    .map_err(|_| LocationDocumentScopeError::QueryFailed)?;
    if count == document_ids.len() as i64 {
        Ok(())
    } else {
        Err(LocationDocumentScopeError::NotFound)
    }
}

fn location_document_link_changes(
    before: &[LocationDocumentRecord],
    after: &[LocationDocumentRecord],
) -> Vec<&'static str> {
    if location_document_link_audit_snapshot(before) == location_document_link_audit_snapshot(after)
    {
        Vec::new()
    } else {
        vec!["linked_documents"]
    }
}

fn location_documents_allowed(user: &AuthUser) -> bool {
    has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "documents.view")
        || has_permission(user, "documents.link")
        || has_permission(user, "documents.admin")
        || has_permission(user, "locations.documents")
        || has_permission(user, "locations.admin")
        || has_permission(user, "search.admin")
}

fn location_load_history_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if value > 0 => value.min(100),
        _ => 25,
    }
}

fn location_open_loads_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if value > 0 => value.min(100),
        _ => 25,
    }
}

fn normalize_location_open_load_activity(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(activity) = normalize_location_token(value) else {
        return Ok(None);
    };
    match activity.as_str() {
        "all" => Ok(None),
        "pickup" | "delivery" | "yard" | "terminal" | "appointment" => Ok(Some(activity)),
        _ => Err("invalid_location_open_load_activity"),
    }
}

fn push_location_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if after.is_some() {
        changes.push(LocationFieldChange {
            field,
            before,
            after,
        });
    }
}

fn location_uuid_list(values: &Vec<Uuid>) -> String {
    values
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocationTypeClassification {
    pub token: &'static str,
    pub label: &'static str,
    pub appointment_profile: &'static str,
    pub access_profile: &'static str,
    pub geofence_profile: &'static str,
    pub load_workflow: &'static str,
}

fn normalize_location_type(value: Option<&str>) -> Option<String> {
    location_type_classification(value?).map(|classification| classification.token.to_string())
}

fn location_type_label(value: &str) -> &'static str {
    location_type_classification(value)
        .map(|classification| classification.label)
        .unwrap_or("Unknown")
}

fn location_type_classification(value: &str) -> Option<LocationTypeClassification> {
    let token = normalize_location_token(Some(value))?;
    match token.as_str() {
        "shipper" => Some(LocationTypeClassification {
            token: "shipper",
            label: "Shipper",
            appointment_profile: "pickup",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "origin",
        }),
        "receiver" => Some(LocationTypeClassification {
            token: "receiver",
            label: "Receiver",
            appointment_profile: "delivery",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "destination",
        }),
        "yard" => Some(LocationTypeClassification {
            token: "yard",
            label: "Yard",
            appointment_profile: "yard_slot",
            access_profile: "yard_check_in",
            geofence_profile: "yard_boundary",
            load_workflow: "yard_move",
        }),
        "terminal" => Some(LocationTypeClassification {
            token: "terminal",
            label: "Terminal",
            appointment_profile: "terminal_slot",
            access_profile: "terminal_check_in",
            geofence_profile: "terminal_boundary",
            load_workflow: "terminal",
        }),
        "port" => Some(LocationTypeClassification {
            token: "port",
            label: "Port",
            appointment_profile: "gate_appointment",
            access_profile: "credentialed_gate",
            geofence_profile: "port_boundary",
            load_workflow: "drayage",
        }),
        "rail_ramp" | "railramp" => Some(LocationTypeClassification {
            token: "rail_ramp",
            label: "Rail ramp",
            appointment_profile: "rail_cutoff",
            access_profile: "credentialed_gate",
            geofence_profile: "ramp_boundary",
            load_workflow: "intermodal",
        }),
        "warehouse" => Some(LocationTypeClassification {
            token: "warehouse",
            label: "Warehouse",
            appointment_profile: "dock_appointment",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "warehouse",
        }),
        "cross_dock" | "crossdock" => Some(LocationTypeClassification {
            token: "cross_dock",
            label: "Cross-dock",
            appointment_profile: "dock_appointment",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "cross_dock",
        }),
        "shop" => Some(LocationTypeClassification {
            token: "shop",
            label: "Shop",
            appointment_profile: "service",
            access_profile: "shop_check_in",
            geofence_profile: "service_boundary",
            load_workflow: "maintenance",
        }),
        "customer_facility" | "customerfacility" => Some(LocationTypeClassification {
            token: "customer_facility",
            label: "Customer facility",
            appointment_profile: "customer_rules",
            access_profile: "customer_access",
            geofence_profile: "customer_boundary",
            load_workflow: "customer",
        }),
        "carrier_facility" | "carrierfacility" => Some(LocationTypeClassification {
            token: "carrier_facility",
            label: "Carrier facility",
            appointment_profile: "carrier_rules",
            access_profile: "carrier_access",
            geofence_profile: "carrier_boundary",
            load_workflow: "carrier",
        }),
        "other" => Some(LocationTypeClassification {
            token: "other",
            label: "Other",
            appointment_profile: "manual",
            access_profile: "manual",
            geofence_profile: "manual",
            load_workflow: "manual",
        }),
        _ => None,
    }
}

fn normalize_location_token(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    let value = value.trim_matches('_').to_string();
    (!value.is_empty()).then_some(value)
}

fn normalize_location_status(value: Option<&str>) -> Option<String> {
    let token = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();

    match token.as_str() {
        "active" => Some("active".to_string()),
        "inactive" => Some("inactive".to_string()),
        "blocked" => Some("blocked".to_string()),
        "needs_review" | "needsreview" => Some("needs_review".to_string()),
        "archived" => Some("archived".to_string()),
        "geocode_review" | "geocodereview" => Some("geocode_review".to_string()),
        _ => None,
    }
}

fn location_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "needs_review" | "archived")
}

fn normalize_location_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn location_detail_response_preserves_address_fields() {
        let record = LocationRecord {
            id: Uuid::from_u128(3),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.city.as_deref(), Some("Dallas"));
        assert_eq!(record.country, "US");
    }

    #[test]
    fn location_routes_mount_detail_endpoint() {
        let source = include_str!("locations.rs");
        assert!(source.contains(".route(\"/\", get(list_locations).post(create_location))"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("name ilike"));
        assert!(source.contains("city ilike"));
        assert!(source.contains("limit $3"));
        let _routes = location_routes();
    }

    #[test]
    fn location_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/\", get(list_locations).post(create_location))"));
        assert!(source.contains("struct LocationCreateRequest"));
        assert!(source.contains("missing_location_facility_name"));
        assert!(source.contains("missing_location_type"));
        assert!(source.contains("missing_location_status"));
        assert!(source.contains("missing_location_address"));
        assert!(source.contains("missing_location_city"));
        assert!(source.contains("missing_location_state"));
        assert!(source.contains("missing_location_postal_code"));
        assert!(source.contains("missing_location_country"));
        assert!(source.contains("missing_location_timezone_or_geocode"));
        assert!(source.contains("duplicate_location"));
        assert!(source.contains("write_location_create_audit"));
    }

    #[test]
    fn location_create_validation_requires_core_fields_and_timezone_or_geocode() {
        let request = LocationCreateRequest {
            facility_name: Some("  ".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        assert_eq!(
            validate_location_create_request(&request).unwrap_err(),
            "missing_location_facility_name"
        );

        let mut request = request;
        request.facility_name = Some("Dock 9".to_string());
        request.timezone = Some(" ".to_string());
        request.geocode_lookup = false;

        assert_eq!(
            validate_location_create_request(&request).unwrap_err(),
            "missing_location_timezone_or_geocode"
        );

        request.geocode_lookup = true;
        assert!(validate_location_create_request(&request).is_ok());
    }

    #[test]
    fn location_create_audit_event_records_route_operation_company_and_required_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(191),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let record = LocationRecord {
            id: Uuid::from_u128(192),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        let event = location_create_audit_event(
            &user,
            "Saber Logistics",
            &record,
            &request,
            Some("corr-9"),
        );

        assert_eq!(event.route, "POST /api/locations");
        assert_eq!(event.operation, "location_create");
        assert_eq!(event.result_type.as_deref(), Some("location"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-9"));
        assert_eq!(event.filters["after"]["facility_name"], "Dock 9");
        assert_eq!(event.filters["after"]["location_type"], "warehouse");
        assert_eq!(event.filters["after"]["location_type_label"], "Warehouse");
        assert_eq!(event.filters["after"]["status"], "Active");
        assert_eq!(event.filters["after"]["address"], "100 Market St");
        assert_eq!(event.filters["after"]["timezone"], "America/Chicago");
    }

    #[test]
    fn location_address_validation_normalizes_original_and_flags_invalid_components() {
        let valid = validate_location_address(
            Some("  100   Market St  "),
            Some("  dallas "),
            Some(" tx "),
            Some(" 75001-1234 "),
            Some(" united states "),
        )
        .expect("valid address");

        assert_eq!(valid.original_address, "100   Market St");
        assert_eq!(
            valid.normalized_address,
            "100 Market St, Dallas, TX 75001-1234, US"
        );
        assert_eq!(valid.validation_state, "valid");
        assert!(!valid.correction_required);
        assert!(valid.validation_errors.is_empty());

        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("Texas"),
                Some("75001"),
                Some("US")
            )
            .unwrap_err(),
            "invalid_location_state"
        );
        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("TX"),
                Some("7500"),
                Some("US")
            )
            .unwrap_err(),
            "invalid_location_postal_code"
        );
        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("TX"),
                Some("75001"),
                Some("United States of America")
            )
            .unwrap_err(),
            "invalid_location_country"
        );
    }

    #[test]
    fn location_create_audit_records_address_validation_evidence() {
        let record = LocationRecord {
            id: Uuid::from_u128(193),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("  100   Market St  ".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        let snapshot = location_create_audit_snapshot(&record, &request);

        assert_eq!(snapshot["original_address"], "100   Market St");
        assert_eq!(
            snapshot["normalized_address"],
            "100 Market St, Dallas, TX 75001, US"
        );
        assert_eq!(snapshot["address_validation_state"], "valid");
        assert_eq!(snapshot["address_correction_required"], false);
        assert_eq!(
            snapshot["address_correction_route"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn location_address_correction_route_contract_validates_persists_and_audits() {
        let source = include_str!("locations.rs");

        assert!(
            source.contains(".route(\"/:id/address-correction\", patch(correct_location_address))")
        );
        assert!(source.contains("struct LocationAddressCorrectionRequest"));
        assert!(source.contains("validate_location_address_correction_request"));
        assert!(source.contains("location_address_correction_reason_required"));
        assert!(source.contains("location_address_correction"));
        assert!(source.contains("original_address"));
        assert!(source.contains("normalized_address"));
        assert!(source.contains("address_validation_state"));
        assert!(source.contains("address_correction_required"));
        assert!(source.contains("address_validation_errors"));
    }

    #[test]
    fn location_geocode_validation_classifies_missing_low_confidence_and_valid_results() {
        let missing =
            validate_location_geocode(None, None, None, Some("mapbox")).expect("missing geocode");
        assert_eq!(missing.geocode_state, "missing");
        assert!(missing.geocode_required);

        assert_eq!(
            validate_location_geocode(Some(95.0), Some(-96.8), Some(0.9), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_latitude"
        );
        assert_eq!(
            validate_location_geocode(Some(32.9), Some(-181.0), Some(0.9), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_longitude"
        );
        assert_eq!(
            validate_location_geocode(Some(32.9), Some(-96.8), Some(1.4), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_geocode_confidence"
        );

        let low = validate_location_geocode(Some(32.9), Some(-96.8), Some(0.61), Some("mapbox"))
            .expect("low confidence geocode");
        assert_eq!(low.geocode_state, "low_confidence");
        assert!(low.geocode_required);
        assert_eq!(low.geocode_source.as_deref(), Some("mapbox"));

        let valid = validate_location_geocode(Some(32.9), Some(-96.8), Some(0.92), Some("mapbox"))
            .expect("valid geocode");
        assert_eq!(valid.geocode_state, "valid");
        assert!(!valid.geocode_required);
    }

    #[test]
    fn location_geocode_redacts_precise_coordinates_without_permission() {
        let geocode = LocationGeocodeSummary {
            latitude: Some(32.9),
            longitude: Some(-96.8),
            confidence: Some(0.92),
            source: Some("mapbox".to_string()),
            geocoded_at: Some(chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap()),
            state: "valid".to_string(),
            required: false,
        };
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(2101),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.coordinates".to_string()],
            ..restricted.clone()
        };

        let redacted = location_geocode_response(&geocode, &restricted);
        assert_eq!(redacted["latitude"], serde_json::Value::Null);
        assert_eq!(redacted["longitude"], serde_json::Value::Null);
        assert_eq!(redacted["coordinates_restricted"], true);

        let visible = location_geocode_response(&geocode, &allowed);
        assert_eq!(visible["latitude"], 32.9);
        assert_eq!(visible["longitude"], -96.8);
        assert_eq!(visible["coordinates_restricted"], false);
    }

    #[test]
    fn location_geocode_route_contract_persists_and_audits_lookup_results() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/geocode\", post(update_location_geocode))"));
        assert!(source.contains("struct LocationGeocodeUpdateRequest"));
        assert!(source.contains("latitude"));
        assert!(source.contains("longitude"));
        assert!(source.contains("geocode_confidence"));
        assert!(source.contains("geocode_source"));
        assert!(source.contains("geocoded_at"));
        assert!(source.contains("geocode_state"));
        assert!(source.contains("geocode_required"));
        assert!(source.contains("location_geocode_update"));
        assert!(source.contains("locations.coordinates"));
    }

    #[test]
    fn location_timezone_validation_derives_flags_invalid_and_requires_override_reason() {
        assert_eq!(
            validate_location_timezone(Some("America/Chicago"), None, None)
                .expect("valid timezone")
                .timezone_state,
            "valid"
        );
        assert_eq!(
            validate_location_timezone(Some("Mars/Base"), None, None).unwrap_err(),
            "invalid_location_timezone"
        );

        let derived_from_geocode = derive_location_timezone(Some(32.9), Some(-96.8), None)
            .expect("timezone from coordinates");
        assert_eq!(
            derived_from_geocode.timezone.as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(derived_from_geocode.timezone_source, "geocode");
        assert!(!derived_from_geocode.timezone_required);

        let derived_from_address =
            derive_location_timezone(None, None, Some("TX")).expect("timezone from address");
        assert_eq!(
            derived_from_address.timezone.as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(derived_from_address.timezone_source, "address");

        assert_eq!(
            validate_location_timezone(Some("America/Denver"), Some("America/Chicago"), None)
                .unwrap_err(),
            "location_timezone_override_reason_required"
        );
        let override_timezone = validate_location_timezone(
            Some("America/Denver"),
            Some("America/Chicago"),
            Some("Facility uses mountain dispatch schedule"),
        )
        .expect("manual override with reason");
        assert_eq!(override_timezone.timezone_state, "manual_override");
        assert_eq!(
            override_timezone.timezone_override_reason.as_deref(),
            Some("Facility uses mountain dispatch schedule")
        );
    }

    #[test]
    fn location_timezone_route_contract_persists_and_audits_manual_overrides() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/timezone\", post(update_location_timezone))"));
        assert!(source.contains("struct LocationTimezoneUpdateRequest"));
        assert!(source.contains("timezone_source"));
        assert!(source.contains("timezone_state"));
        assert!(source.contains("timezone_required"));
        assert!(source.contains("timezone_override_reason"));
        assert!(source.contains("location_timezone_update"));
        assert!(source.contains("location_timezone_override_reason_required"));
        assert!(source.contains("invalid_location_timezone"));
    }

    #[test]
    fn location_duplicate_detection_scores_address_name_coordinates_and_links() {
        let base_customer = Uuid::from_u128(3001);
        let base_carrier = Uuid::from_u128(3002);
        let profile = LocationDuplicateProfile {
            id: Uuid::from_u128(3003),
            name: "Dock 9".to_string(),
            normalized_address: Some("100 Market St, Dallas, TX 75001, US".to_string()),
            latitude: Some(32.91),
            longitude: Some(-96.81),
            linked_customer_ids: vec![base_customer],
            linked_carrier_ids: vec![base_carrier],
        };
        let candidate = LocationDuplicateProfile {
            id: Uuid::from_u128(3004),
            name: "dock 9".to_string(),
            normalized_address: Some("100 Market St, Dallas, TX 75001, US".to_string()),
            latitude: Some(32.9102),
            longitude: Some(-96.8102),
            linked_customer_ids: vec![base_customer],
            linked_carrier_ids: vec![base_carrier],
        };

        let result =
            location_duplicate_candidate_match(&profile, &candidate).expect("duplicate candidate");

        assert_eq!(result.candidate_location_id, candidate.id);
        assert_eq!(result.duplicate_state, "candidate");
        assert!(result.score >= 90);
        assert!(result
            .match_reasons
            .contains(&"normalized_address".to_string()));
        assert!(result.match_reasons.contains(&"facility_name".to_string()));
        assert!(result.match_reasons.contains(&"coordinates".to_string()));
        assert!(result
            .match_reasons
            .contains(&"linked_customer".to_string()));
        assert!(result.match_reasons.contains(&"linked_carrier".to_string()));
    }

    #[test]
    fn location_duplicate_review_route_contract_records_decisions_without_merging() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/duplicate-candidates\""));
        assert!(source.contains("get(list_location_duplicate_candidates)"));
        assert!(source.contains("\"/:id/duplicate-review\""));
        assert!(source.contains("post(review_location_duplicate_candidate)"));
        assert!(source.contains("struct LocationDuplicateCandidate"));
        assert!(source.contains("struct LocationDuplicateReviewRequest"));
        assert!(source.contains("location_duplicate_review"));
        assert!(source.contains("duplicate_review_action"));
        assert!(source.contains("merge_ready"));
        assert!(source.contains("ignored"));
        assert!(source.contains("merge_performed: false"));
    }

    #[test]
    fn location_merge_validation_requires_distinct_duplicate_reason_and_confirmation() {
        let retained = Uuid::from_u128(4001);
        let duplicate = Uuid::from_u128(4002);

        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: None,
                    reason: Some("Duplicate facility".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_duplicate_required"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(retained),
                    reason: Some("Duplicate facility".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_self_reference"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(duplicate),
                    reason: Some(" ".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_reason_required"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(duplicate),
                    reason: Some("Duplicate facility".to_string()),
                    confirm: false,
                },
            )
            .expect("preview request")
            .confirm,
            false
        );
    }

    #[test]
    fn location_merge_route_contract_requires_admin_preview_and_irreversible_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/merge\", post(merge_location))"));
        assert!(source.contains("struct LocationMergeRequest"));
        assert!(source.contains("struct LocationMergeImpactSummary"));
        assert!(source.contains("location_can_merge"));
        assert!(source.contains("locations.admin"));
        assert!(source.contains("location_merge_preview"));
        assert!(source.contains("location_merge_committed"));
        assert!(source.contains("irreversible"));
        assert!(source.contains("affected_loads"));
        assert!(source.contains("affected_customers"));
        assert!(source.contains("affected_carriers"));
        assert!(source.contains("affected_documents"));
        assert!(source.contains("affected_tasks"));
        assert!(source.contains("affected_geofence_events"));
        assert!(source.contains("affected_audit_records"));
    }

    #[test]
    fn location_contact_validation_supports_required_roles_methods_and_flags() {
        for (input, expected) in [
            ("shipping", "shipping"),
            ("receiving", "receiving"),
            ("appointment desk", "appointment_desk"),
            ("guard shack", "guard_shack"),
            ("dock supervisor", "dock_supervisor"),
            ("after-hours", "after_hours"),
            ("billing/admin", "billing_admin"),
            ("escalation", "escalation"),
        ] {
            assert_eq!(
                normalize_location_contact_role(Some(input)).as_deref(),
                Some(expected)
            );
        }
        assert!(normalize_location_contact_role(Some("driver")).is_none());
        assert_eq!(
            normalize_location_contact_method(Some("sms")).as_deref(),
            Some("sms")
        );
        assert!(normalize_location_contact_method(Some("fax")).is_none());

        let missing_name = LocationContactCreateRequest {
            role: Some("shipping".to_string()),
            email: Some("ship@example.com".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_create_request(&missing_name).unwrap_err(),
            "location_contact_name_required"
        );

        let invalid_role = LocationContactCreateRequest {
            name: Some("Dock desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("ship@example.com".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_create_request(&invalid_role).unwrap_err(),
            "invalid_location_contact_role"
        );

        let valid = LocationContactCreateRequest {
            name: Some("Dock desk".to_string()),
            role: Some("Appointment Desk".to_string()),
            email: Some("dock@example.com".to_string()),
            preferred_communication_method: Some("email".to_string()),
            inactive: Some(true),
            do_not_contact: Some(false),
            ..Default::default()
        };
        assert!(validate_location_contact_create_request(&valid).is_ok());
    }

    #[test]
    fn location_contact_routes_mount_list_create_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/contacts\""));
        assert!(source.contains("get(list_location_contacts).post(create_location_contact)"));
        assert!(source.contains("struct LocationContactRecord"));
        assert!(source.contains("struct LocationContactCreateRequest"));
        assert!(source.contains("location_contact_create"));
        assert!(source.contains("preferred_communication_method"));
        assert!(source.contains("do_not_contact"));
        assert!(source.contains("active"));
        assert!(source.contains("entity_type = 'location'"));
    }

    #[test]
    fn location_contact_update_validation_checks_fields_and_noop_state() {
        let empty = LocationContactUpdateRequest::default();
        assert_eq!(
            validate_location_contact_update_request(&empty).unwrap_err(),
            "location_contact_update_no_changes"
        );

        let invalid_email = LocationContactUpdateRequest {
            email: Some("bad email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_update_request(&invalid_email).unwrap_err(),
            "invalid_location_contact_email"
        );

        let invalid_phone = LocationContactUpdateRequest {
            phone: Some("12".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_update_request(&invalid_phone).unwrap_err(),
            "invalid_location_contact_phone"
        );

        let invalid_method = LocationContactUpdateRequest {
            preferred_communication_method: Some("fax".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_update_request(&invalid_method).unwrap_err(),
            "invalid_location_contact_method"
        );

        let valid = LocationContactUpdateRequest {
            role: Some("guard shack".to_string()),
            preferred_communication_method: Some("phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            ..Default::default()
        };
        assert!(validate_location_contact_update_request(&valid).is_ok());
    }

    #[test]
    fn location_contact_update_permission_gates_sensitive_contact_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(840),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let sensitive_update = LocationContactUpdateRequest {
            email: Some("dock@example.com".to_string()),
            phone: Some("2145550100".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_location_contact_update_permission(&user, &sensitive_update).unwrap_err(),
            "location_contact_sensitive_forbidden"
        );
    }

    #[test]
    fn location_contact_update_routes_mount_validation_scope_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/contacts/:contact_id\""));
        assert!(source.contains("patch(update_location_contact)"));
        assert!(source.contains("struct LocationContactUpdateRequest"));
        assert!(source.contains("struct LocationContactUpdateResponse"));
        assert!(source.contains("validate_location_contact_update_request"));
        assert!(source.contains("validate_location_contact_update_permission"));
        assert!(source.contains("locations.contacts.sensitive"));
        assert!(source.contains("and entity_type = 'location'"));
        assert!(source.contains("and entity_id = $2"));
        assert!(source.contains("and id = $3"));
        assert!(source.contains("location_contact_update"));
        assert!(source.contains("PATCH /api/locations/:id/contacts/:contact_id"));
        assert!(source.contains("location_contact_update_audit_failed"));
    }

    #[test]
    fn location_customer_links_are_route_owned_scoped_rule_aware_and_audited() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0211_location_customer_links.sql");

        for expected in [
            "\"/:id/customers\"",
            "get(list_location_customers).put(update_location_customers)",
            "struct LocationCustomerLinkRecord",
            "struct LocationCustomerLinksUpdateRequest",
            "location_customer_links",
            "validate_location_customer_company_scope",
            "location_customer_not_found",
            "appointment_rules",
            "access_rules",
            "linked_customer_ids = $3",
            "location_customers_update",
            "PUT /api/locations/:id/customers",
            "location_customers_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location customer link contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/customers",
            "PUT  /api/locations/:id/customers",
            "Location linked customers",
            "location_customer_links",
            "location_customer_not_found",
            "backend/migrations/0211_location_customer_links.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location customer route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_customer_links",
            "location_id uuid not null references locations(id) on delete cascade",
            "customer_id uuid not null references customers(id) on delete cascade",
            "location_customer_links_unique_idx",
            "location_customer_links_location_idx",
            "location_customer_links_customer_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location customer migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_customer_link_validation_rejects_duplicates_bad_rules_and_relationships() {
        let customer_id = Uuid::from_u128(901);
        let valid = LocationCustomerLinksUpdateRequest {
            customers: vec![LocationCustomerLinkUpdateItem {
                customer_id,
                relationship_type: Some("preferred".to_string()),
                active: Some(true),
                appointment_rules: Some(json!({"appointment_required": true})),
                access_rules: Some(json!({"gate": "north"})),
                notes: Some("Customer-specific gate".to_string()),
            }],
        };
        let normalized = validate_location_customer_links_update(&valid).expect("valid links");
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].relationship_type, "preferred");
        assert_eq!(
            normalized[0].notes.as_deref(),
            Some("Customer-specific gate")
        );

        let duplicate = LocationCustomerLinksUpdateRequest {
            customers: vec![
                LocationCustomerLinkUpdateItem {
                    customer_id,
                    ..Default::default()
                },
                LocationCustomerLinkUpdateItem {
                    customer_id,
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_location_customer_links_update(&duplicate).unwrap_err(),
            "duplicate_location_customer_link"
        );

        let bad_relationship = LocationCustomerLinksUpdateRequest {
            customers: vec![LocationCustomerLinkUpdateItem {
                customer_id,
                relationship_type: Some("mystery".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_customer_links_update(&bad_relationship).unwrap_err(),
            "invalid_location_customer_relationship"
        );

        let bad_rules = LocationCustomerLinksUpdateRequest {
            customers: vec![LocationCustomerLinkUpdateItem {
                customer_id,
                appointment_rules: Some(json!(["not", "object"])),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_customer_links_update(&bad_rules).unwrap_err(),
            "invalid_location_customer_appointment_rules"
        );
    }

    #[test]
    fn location_carrier_links_are_route_owned_scoped_rule_aware_and_audited() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../../backend/migrations/0216_location_carrier_links.sql");

        for expected in [
            "\"/:id/carriers\"",
            "get(list_location_carriers).put(update_location_carriers)",
            "struct LocationCarrierLinkRecord",
            "struct LocationCarrierLinksUpdateRequest",
            "location_carrier_links",
            "validate_location_carrier_company_scope",
            "location_carrier_not_found",
            "terminal_rules",
            "yard_rules",
            "shop_rules",
            "linked_carrier_ids = $3",
            "location_carriers_update",
            "PUT /api/locations/:id/carriers",
            "location_carriers_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location carrier link contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/carriers",
            "PUT  /api/locations/:id/carriers",
            "Location linked carriers",
            "location_carrier_links",
            "location_carrier_not_found",
            "backend/migrations/0216_location_carrier_links.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location carrier route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_carrier_links",
            "location_id uuid not null references locations(id) on delete cascade",
            "carrier_id uuid not null references carriers(id) on delete cascade",
            "terminal_rules jsonb not null default '{}'::jsonb",
            "yard_rules jsonb not null default '{}'::jsonb",
            "shop_rules jsonb not null default '{}'::jsonb",
            "location_carrier_links_unique_idx",
            "location_carrier_links_location_idx",
            "location_carrier_links_carrier_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location carrier migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_carrier_link_validation_rejects_duplicates_bad_rules_and_relationships() {
        let carrier_id = Uuid::from_u128(951);
        let valid = LocationCarrierLinksUpdateRequest {
            carriers: vec![LocationCarrierLinkUpdateItem {
                carrier_id,
                relationship_type: Some("maintenance shop".to_string()),
                active: Some(true),
                terminal_rules: Some(json!({"dispatch_window": "24x7"})),
                yard_rules: Some(json!({"drop_trailer_allowed": true})),
                shop_rules: Some(json!({"pm_slots": true})),
                notes: Some("Carrier-specific terminal".to_string()),
            }],
        };
        let normalized = validate_location_carrier_links_update(&valid).expect("valid links");
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].relationship_type, "maintenance_shop");
        assert_eq!(
            normalized[0].notes.as_deref(),
            Some("Carrier-specific terminal")
        );

        let duplicate = LocationCarrierLinksUpdateRequest {
            carriers: vec![
                LocationCarrierLinkUpdateItem {
                    carrier_id,
                    ..Default::default()
                },
                LocationCarrierLinkUpdateItem {
                    carrier_id,
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_location_carrier_links_update(&duplicate).unwrap_err(),
            "duplicate_location_carrier_link"
        );

        let bad_relationship = LocationCarrierLinksUpdateRequest {
            carriers: vec![LocationCarrierLinkUpdateItem {
                carrier_id,
                relationship_type: Some("mystery".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_carrier_links_update(&bad_relationship).unwrap_err(),
            "invalid_location_carrier_relationship"
        );

        let bad_rules = LocationCarrierLinksUpdateRequest {
            carriers: vec![LocationCarrierLinkUpdateItem {
                carrier_id,
                shop_rules: Some(json!(["not", "object"])),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_carrier_links_update(&bad_rules).unwrap_err(),
            "invalid_location_carrier_shop_rules"
        );
    }

    #[test]
    fn location_load_history_is_bounded_route_owned_and_documented() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/load-history\"",
            "get(list_location_load_history)",
            "struct LocationLoadHistoryRecord",
            "struct LocationLoadHistoryQuery",
            "fetch_location_load_history",
            "origin_location_id = $2",
            "destination_location_id = $2",
            "tracking_geofence_configurations",
            "load_appointments",
            "load_detention_events",
            "dwell_minutes",
            "load_history_limit",
            "\"/loads/\" || loads.id::text as load_route",
            "location_load_history_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location load history contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/load-history",
            "GET /api/locations/:id/load-history",
            "Location load history",
            "pickup, delivery, yard, terminal, and shop",
            "load_history_limit",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location load history route doc {expected}"
            );
        }
    }

    #[test]
    fn location_load_history_limit_is_clamped_for_bounded_rows() {
        assert_eq!(location_load_history_limit(None), 25);
        assert_eq!(location_load_history_limit(Some(0)), 25);
        assert_eq!(location_load_history_limit(Some(10)), 10);
        assert_eq!(location_load_history_limit(Some(500)), 100);
    }

    #[test]
    fn location_open_loads_are_bounded_filtered_route_owned_and_documented() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/open-loads\"",
            "get(list_location_open_loads)",
            "struct LocationOpenLoadRecord",
            "struct LocationOpenLoadsQuery",
            "fetch_location_open_loads",
            "normalize_location_open_load_activity",
            "location_open_loads_limit",
            "not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')",
            "ranked_stops.activity_type = $3",
            "$3::text = 'appointment'",
            "\"/loads/\" || loads.id::text as load_route",
            "\"/tracking?selected_id=\" || loads.id::text as tracking_route",
            "location_open_loads_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location open loads contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/open-loads",
            "GET /api/locations/:id/open-loads",
            "Location open loads",
            "activity={pickup|delivery|yard|terminal|appointment|all}",
            "tracking_route",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location open loads route doc {expected}"
            );
        }
    }

    #[test]
    fn location_open_load_filters_and_limits_are_normalized() {
        assert_eq!(location_open_loads_limit(None), 25);
        assert_eq!(location_open_loads_limit(Some(-3)), 25);
        assert_eq!(location_open_loads_limit(Some(75)), 75);
        assert_eq!(location_open_loads_limit(Some(250)), 100);
        assert_eq!(
            normalize_location_open_load_activity(Some(" Pickup ")).unwrap(),
            Some("pickup".to_string())
        );
        assert_eq!(
            normalize_location_open_load_activity(Some("all")).unwrap(),
            None
        );
        assert_eq!(
            normalize_location_open_load_activity(Some("appointment")).unwrap(),
            Some("appointment".to_string())
        );
        assert_eq!(
            normalize_location_open_load_activity(Some("shop")).unwrap_err(),
            "invalid_location_open_load_activity"
        );
    }

    #[test]
    fn location_documents_are_route_owned_scan_aware_permissioned_and_audited() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let documents_source = include_str!("documents.rs");
        let migration =
            include_str!("../../../backend/migrations/0220_location_document_links.sql");

        for expected in [
            "\"/:id/documents\"",
            "get(list_location_documents).put(update_location_documents)",
            "struct LocationDocumentRecord",
            "struct LocationDocumentsUpdateRequest",
            "location_document_links",
            "document_links",
            "linked_record_type = 'location'",
            "location_documents_allowed",
            "SEARCH_DOCUMENTS",
            "virus_scan_status",
            "blocked_state",
            "scan_pending",
            "scan_failed",
            "validate_location_document_company_scope",
            "location_document_not_found",
            "location_documents_update",
            "PUT /api/locations/:id/documents",
            "location_documents_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location document contract {expected}"
            );
        }

        for expected in [
            "\"location\"",
            "from locations where company_name = $1 and id = $2",
            "\"load\" | \"carrier\" | \"customer\" | \"location\"",
        ] {
            assert!(
                documents_source.contains(expected),
                "missing generic document location support {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/documents",
            "PUT  /api/locations/:id/documents",
            "Location documents",
            "facility_instructions",
            "location_documents_update",
            "backend/migrations/0220_location_document_links.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location document route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_document_links",
            "'location'",
            "location_document_links_unique_idx",
            "location_document_links_location_idx",
            "location_document_links_document_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location document migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_document_validation_rejects_duplicates_bad_types_and_nil_ids() {
        let document_id = Uuid::from_u128(971);
        let valid = LocationDocumentsUpdateRequest {
            documents: vec![LocationDocumentLinkUpdateItem {
                document_id,
                location_document_type: Some("routing guide".to_string()),
                notes: Some("Use for north gate".to_string()),
            }],
        };
        let normalized = validate_location_documents_update(&valid).expect("valid document links");
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].location_document_type, "routing_guide");
        assert_eq!(normalized[0].notes.as_deref(), Some("Use for north gate"));

        let duplicate = LocationDocumentsUpdateRequest {
            documents: vec![
                LocationDocumentLinkUpdateItem {
                    document_id,
                    ..Default::default()
                },
                LocationDocumentLinkUpdateItem {
                    document_id,
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_location_documents_update(&duplicate).unwrap_err(),
            "duplicate_location_document_link"
        );

        let bad_type = LocationDocumentsUpdateRequest {
            documents: vec![LocationDocumentLinkUpdateItem {
                document_id,
                location_document_type: Some("menu".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_documents_update(&bad_type).unwrap_err(),
            "invalid_location_document_type"
        );

        let nil_id = LocationDocumentsUpdateRequest {
            documents: vec![LocationDocumentLinkUpdateItem {
                document_id: Uuid::nil(),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_documents_update(&nil_id).unwrap_err(),
            "invalid_location_document_id"
        );
    }

    #[test]
    fn location_contact_update_audit_records_changed_fields_with_redacted_sensitive_values() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(841),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "locations.contacts.sensitive".to_string(),
            ],
        };
        let before = LocationContactRecord {
            id: Uuid::from_u128(842),
            location_id: Some(Uuid::from_u128(843)),
            name: "Dock Desk".to_string(),
            email: Some("old@example.com".to_string()),
            phone: Some("2145550100".to_string()),
            role: Some("shipping".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let mut after = before.clone();
        after.email = Some("new@example.com".to_string());
        after.do_not_contact = true;
        let changes = location_contact_record_changes(&before, &after);

        let event = location_contact_update_audit_event(
            &user,
            "Saber Logistics",
            before.location_id.unwrap(),
            &before,
            &after,
            &changes,
            Some("corr-contacts"),
        );

        assert_eq!(event.route, "PATCH /api/locations/:id/contacts/:contact_id");
        assert_eq!(event.operation, "location_contact_update");
        assert_eq!(event.result_type.as_deref(), Some("location_contact"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["email", "do_not_contact"])
        );
        assert_eq!(event.filters["changes"]["email"]["before"], "[redacted]");
        assert_eq!(event.filters["changes"]["email"]["after"], "[redacted]");
        assert_eq!(event.filters["changes"]["do_not_contact"]["after"], "true");
    }

    #[test]
    fn location_hours_validation_covers_supported_hours_and_closure_payloads() {
        let request = LocationHoursUpdateRequest {
            timezone: Some("America/Chicago".to_string()),
            standard_business_hours: Some(json!([
                {"day": "monday", "open_time": "08:00", "close_time": "17:00"},
                {"day": "friday", "open": "08:00", "close": "15:00"}
            ])),
            shipping_hours: Some(json!({"weekday": {"start_time": "07:00", "end_time": "16:00"}})),
            receiving_hours: Some(json!({"weekday": {"start": "09:00", "end": "18:00"}})),
            appointment_hours: Some(
                json!({"lead_window": {"start_time": "10:00", "end_time": "14:00"}}),
            ),
            guard_shack_hours: Some(
                json!({"monday": {"open_time": "06:00", "close_time": "20:00"}}),
            ),
            lunch_windows: Some(
                json!([{"day_of_week": "mon", "start_time": "12:00", "end_time": "12:30"}]),
            ),
            weekends: Some(
                json!({"saturday": {"open_time": "08:00", "close_time": "12:00"}, "sunday": "closed"}),
            ),
            holidays: Some(json!([{"date": "2026-12-25", "label": "Christmas", "closed": true}])),
            blackout_dates: Some(
                json!([{"start_date": "2026-07-01", "end_date": "2026-07-03", "reason": "inventory"}]),
            ),
            temporary_closures: Some(
                json!([{"start_date": "2026-08-10", "end_date": "2026-08-11", "reason": "storm"}]),
            ),
        };
        let normalized = validate_location_hours_update_request(&request).expect("valid hours");

        assert_eq!(normalized.timezone.as_deref(), Some("America/Chicago"));
        assert!(normalized.standard_business_hours.is_some());
        assert!(normalized.temporary_closures.is_some());

        let invalid_time = LocationHoursUpdateRequest {
            standard_business_hours: Some(
                json!([{"day": "monday", "open_time": "8:00", "close_time": "17:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_time).unwrap_err(),
            "invalid_location_hours_time"
        );

        let invalid_window = LocationHoursUpdateRequest {
            shipping_hours: Some(
                json!([{"day": "monday", "start_time": "18:00", "end_time": "17:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_window).unwrap_err(),
            "invalid_location_hours_window"
        );

        let invalid_day = LocationHoursUpdateRequest {
            receiving_hours: Some(
                json!([{"day": "funday", "start_time": "08:00", "end_time": "17:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_day).unwrap_err(),
            "invalid_location_hours_day"
        );

        let invalid_date_range = LocationHoursUpdateRequest {
            temporary_closures: Some(
                json!([{"start_date": "2026-09-10", "end_date": "2026-09-01"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_date_range).unwrap_err(),
            "invalid_location_hours_date_range"
        );
    }

    #[test]
    fn location_hours_routes_mount_get_put_contract_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/hours\""));
        assert!(source.contains("get(get_location_hours).put(update_location_hours)"));
        assert!(source.contains("struct LocationHoursUpdateRequest"));
        assert!(source.contains("struct LocationHoursUpdateResponse"));
        assert!(source.contains("location_hours_update"));
        assert!(source.contains("PUT /api/locations/:id/hours"));
        assert!(source.contains("GET /api/locations/:id/hours"));
        assert!(source.contains("missing_location_hours"));
        assert!(source.contains("location_hours_update_audit_failed"));
        assert!(source.contains("location_hours"));
        assert!(source.contains("standard_business_hours"));
        assert!(source.contains("temporary_closures"));
    }

    #[test]
    fn location_hours_update_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(850),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let hours = LocationHoursRecord {
            id: Uuid::from_u128(851),
            location_id: Uuid::from_u128(852),
            timezone: Some("America/Chicago".to_string()),
            standard_business_hours: json!([{"day": "monday", "open_time": "08:00", "close_time": "17:00"}]),
            shipping_hours: json!({}),
            receiving_hours: json!({}),
            appointment_hours: json!({}),
            guard_shack_hours: json!({}),
            lunch_windows: json!([]),
            weekends: json!({}),
            holidays: json!([]),
            blackout_dates: json!([]),
            temporary_closures: json!([]),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_hours_record_changes(None, &hours);

        let event = location_hours_update_audit_event(
            &user,
            "Saber Logistics",
            hours.location_id,
            None,
            &hours,
            &changes,
            Some("corr-hours"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/hours");
        assert_eq!(event.operation, "location_hours_update");
        assert_eq!(event.result_type.as_deref(), Some("location_hours"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-hours"));
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("standard_business_hours")));
        assert_eq!(event.filters["after"]["timezone"], "America/Chicago");
    }

    #[test]
    fn location_calendar_validation_rejects_impossible_dates_and_overlaps() {
        let valid = LocationCalendarUpdateRequest {
            timezone: Some("America/Chicago".to_string()),
            holidays: Some(json!([{"date": "2026-12-25", "label": "Christmas"}])),
            temporary_closures: Some(
                json!([{"start_date": "2026-07-01", "end_date": "2026-07-03", "reason": "inventory"}]),
            ),
            blackout_dates: Some(
                json!([{"start_date": "2026-08-01", "end_date": "2026-08-02", "reason": "maintenance"}]),
            ),
            special_operating_windows: Some(
                json!([{"start_date": "2026-09-01", "end_date": "2026-09-01", "start_time": "09:00", "end_time": "13:00", "reason": "holiday receiving"}]),
            ),
        };
        let normalized = validate_location_calendar_update_request(&valid).expect("valid calendar");

        assert_eq!(normalized.timezone.as_deref(), Some("America/Chicago"));
        assert!(normalized.holidays.is_some());
        assert!(normalized.special_operating_windows.is_some());

        let impossible_date = LocationCalendarUpdateRequest {
            holidays: Some(json!([{"date": "2026-02-31"}])),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&impossible_date).unwrap_err(),
            "invalid_location_calendar_date"
        );

        let reversed_range = LocationCalendarUpdateRequest {
            temporary_closures: Some(
                json!([{"start_date": "2026-07-10", "end_date": "2026-07-01"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&reversed_range).unwrap_err(),
            "invalid_location_calendar_date_range"
        );

        let overlap = LocationCalendarUpdateRequest {
            temporary_closures: Some(
                json!([{"start_date": "2026-07-01", "end_date": "2026-07-03"}]),
            ),
            blackout_dates: Some(json!([{"start_date": "2026-07-03", "end_date": "2026-07-04"}])),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&overlap).unwrap_err(),
            "location_calendar_entries_overlap"
        );

        let bad_window = LocationCalendarUpdateRequest {
            special_operating_windows: Some(
                json!([{"date": "2026-10-01", "start_time": "18:00", "end_time": "08:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&bad_window).unwrap_err(),
            "invalid_location_hours_window"
        );
    }

    #[test]
    fn location_calendar_routes_mount_link_workflows_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/calendar\""));
        assert!(source.contains("get(get_location_calendar).put(update_location_calendar)"));
        assert!(source.contains("struct LocationCalendarUpdateRequest"));
        assert!(source.contains("struct LocationCalendarUpdateResponse"));
        assert!(source.contains("location_calendar_update"));
        assert!(source.contains("GET /api/locations/:id/calendar"));
        assert!(source.contains("PUT /api/locations/:id/calendar"));
        assert!(source.contains("missing_location_calendar"));
        assert!(source.contains("location_calendar_entries_overlap"));
        assert!(source.contains("appointments"));
        assert!(source.contains("detention"));
        assert!(source.contains("tracking"));
        assert!(source.contains("tasks"));
    }

    #[test]
    fn location_calendar_update_audit_records_workflow_links_and_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(860),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let calendar = LocationCalendarRecord {
            id: Uuid::from_u128(861),
            location_id: Uuid::from_u128(862),
            timezone: Some("America/Chicago".to_string()),
            holidays: json!([{"date": "2026-12-25"}]),
            temporary_closures: json!([]),
            blackout_dates: json!([]),
            special_operating_windows: json!([{"date": "2026-12-24", "start_time": "08:00", "end_time": "12:00"}]),
            linked_workflows: location_calendar_linked_workflows()
                .into_iter()
                .map(str::to_string)
                .collect(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_calendar_record_changes(None, &calendar);

        let event = location_calendar_update_audit_event(
            &user,
            "Saber Logistics",
            calendar.location_id,
            None,
            &calendar,
            &changes,
            Some("corr-calendar"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/calendar");
        assert_eq!(event.operation, "location_calendar_update");
        assert_eq!(event.result_type.as_deref(), Some("location_calendar"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-calendar"));
        assert!(event.filters["linked_workflows"]
            .as_array()
            .unwrap()
            .contains(&json!("appointments")));
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("special_operating_windows")));
    }

    #[test]
    fn location_appointment_rules_validation_covers_required_fields_and_payloads() {
        let request = LocationAppointmentRulesUpdateRequest {
            appointment_required: Some(true),
            fcfs_allowed: Some(false),
            appointment_method: Some("Portal".to_string()),
            scheduling_lead_time_hours: Some(24),
            reschedule_rules: Some(json!({"allowed_until_hours_before": 4})),
            late_arrival_rules: Some(json!({"grace_period_minutes": 15})),
            cutoff_times: Some(
                json!({"day": "monday", "start_time": "08:00", "end_time": "16:00"}),
            ),
            check_in_requirements: Some(
                json!(["photo_id", {"open_time": "07:00", "close_time": "18:00"}]),
            ),
            confirmation_number_required: Some(true),
            appointment_contact_id: Some(Uuid::from_u128(870)),
            appointment_contact: Some("Appointment Desk".to_string()),
            scheduling_portal_url: Some("https://schedule.example.test/dock".to_string()),
            credentials_reference: Some("vault://locations/dock-9/appointment".to_string()),
        };
        let normalized =
            validate_location_appointment_rules_update_request(&request).expect("valid rules");

        assert_eq!(normalized.appointment_method.as_deref(), Some("portal"));
        assert_eq!(normalized.scheduling_lead_time_hours, Some(24));
        assert_eq!(
            normalized.credentials_reference.as_deref(),
            Some("vault://locations/dock-9/appointment")
        );
        assert!(normalized.cutoff_times.is_some());

        let invalid_method = LocationAppointmentRulesUpdateRequest {
            appointment_method: Some("unsupported method".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_method).unwrap_err(),
            "invalid_location_appointment_method"
        );

        let invalid_lead_time = LocationAppointmentRulesUpdateRequest {
            scheduling_lead_time_hours: Some(721),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_lead_time).unwrap_err(),
            "invalid_location_appointment_lead_time"
        );

        let invalid_portal = LocationAppointmentRulesUpdateRequest {
            scheduling_portal_url: Some("schedule.example.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_portal).unwrap_err(),
            "invalid_location_scheduling_portal_url"
        );

        let invalid_payload = LocationAppointmentRulesUpdateRequest {
            reschedule_rules: Some(json!("call first")),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_payload).unwrap_err(),
            "invalid_location_appointment_rule_payload"
        );

        let invalid_cutoff_window = LocationAppointmentRulesUpdateRequest {
            cutoff_times: Some(json!({"start_time": "17:00", "end_time": "08:00"})),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_cutoff_window).unwrap_err(),
            "invalid_location_hours_window"
        );

        let raw_credentials = LocationAppointmentRulesUpdateRequest {
            credentials_reference: Some("password=secret123".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&raw_credentials).unwrap_err(),
            "invalid_location_credentials_reference"
        );
    }

    #[test]
    fn location_appointment_rules_route_contract_persists_validates_and_audits() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/appointment-rules\""));
        assert!(source.contains(
            "get(get_location_appointment_rules).put(update_location_appointment_rules)"
        ));
        assert!(source.contains("struct LocationAppointmentRulesUpdateRequest"));
        assert!(source.contains("struct LocationAppointmentRulesUpdateResponse"));
        assert!(source.contains("location_appointment_rules_update"));
        assert!(source.contains("GET /api/locations/:id/appointment-rules"));
        assert!(source.contains("PUT /api/locations/:id/appointment-rules"));
        assert!(source.contains("missing_location_appointment_rules"));
        assert!(source.contains("missing_location_appointment_method"));
        assert!(source.contains("missing_location_appointment_lead_time"));
        assert!(source.contains("missing_location_appointment_contact"));
        assert!(source.contains("missing_location_scheduling_portal_url"));
        assert!(source.contains("missing_location_credentials_reference"));
        assert!(source.contains("location_appointment_credentials_forbidden"));
        assert!(source.contains("locations.appointment.credentials"));
        assert!(source.contains("linked_appointment_contact_not_found"));
        assert!(source.contains("linked_appointment_contact_lookup_failed"));
        assert!(source.contains("location_appointment_rules_update_audit_failed"));
        assert!(source.contains("location_appointment_rules"));
    }

    #[test]
    fn location_appointment_rules_audit_records_setup_blockers_and_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(880),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let rules = LocationAppointmentRulesRecord {
            id: Uuid::from_u128(881),
            location_id: Uuid::from_u128(882),
            appointment_required: true,
            fcfs_allowed: false,
            appointment_method: Some("portal".to_string()),
            scheduling_lead_time_hours: Some(24),
            reschedule_rules: json!({"allowed_until_hours_before": 4}),
            late_arrival_rules: json!({"grace_period_minutes": 15}),
            cutoff_times: json!({"day": "monday", "start_time": "08:00", "end_time": "16:00"}),
            check_in_requirements: json!(["photo_id"]),
            confirmation_number_required: true,
            appointment_contact_id: Some(Uuid::from_u128(883)),
            appointment_contact: Some("Appointment Desk".to_string()),
            scheduling_portal_url: Some("https://schedule.example.test/dock".to_string()),
            credentials_reference: Some("vault://locations/dock-9/appointment".to_string()),
            credentials_reference_present: true,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_appointment_rules_record_changes(None, &rules);

        let event = location_appointment_rules_update_audit_event(
            &user,
            "Saber Logistics",
            rules.location_id,
            None,
            &rules,
            &changes,
            Some("corr-appt"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/appointment-rules");
        assert_eq!(event.operation, "location_appointment_rules_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("location_appointment_rules")
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-appt"));
        assert_eq!(event.filters["setup_blockers"], json!([]));
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("appointment_required")));
        assert_eq!(event.filters["after"]["appointment_method"], "portal");
        assert_eq!(
            event.filters["after"]["credentials_reference_present"],
            true
        );
        assert_eq!(
            event.filters["changes"]["credentials_reference"]["after"],
            "present"
        );
    }

    #[test]
    fn location_appointment_credentials_are_permission_gated_and_redacted() {
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(884),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.appointment.credentials".to_string()],
            ..restricted.clone()
        };
        let rules = LocationAppointmentRulesRecord {
            id: Uuid::from_u128(885),
            location_id: Uuid::from_u128(886),
            appointment_required: true,
            fcfs_allowed: false,
            appointment_method: Some("portal".to_string()),
            scheduling_lead_time_hours: Some(24),
            reschedule_rules: json!({}),
            late_arrival_rules: json!({}),
            cutoff_times: json!({}),
            check_in_requirements: json!({}),
            confirmation_number_required: false,
            appointment_contact_id: None,
            appointment_contact: Some("Appointment Desk".to_string()),
            scheduling_portal_url: Some("https://schedule.example.test/dock".to_string()),
            credentials_reference: Some("vault://locations/dock-9/appointment".to_string()),
            credentials_reference_present: true,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };

        let redacted = location_appointment_rules_response_record(&rules, &restricted);
        assert_eq!(redacted.credentials_reference, None);
        assert!(redacted.credentials_reference_present);

        let visible = location_appointment_rules_response_record(&rules, &allowed);
        assert_eq!(
            visible.credentials_reference.as_deref(),
            Some("vault://locations/dock-9/appointment")
        );
        assert!(location_appointment_rule_setup_blockers(Some(&rules)).is_empty());
    }

    #[test]
    fn location_access_rules_validation_covers_supported_fields_and_bad_inputs() {
        let request = LocationAccessRulesUpdateRequest {
            dock_count: Some(12),
            dock_hours: Some(json!([
                {"day": "monday", "open_time": "06:00", "close_time": "18:00"},
                {"day": "friday", "start_time": "07:00", "end_time": "15:00"}
            ])),
            trailer_drop_allowed: Some(true),
            overnight_parking_allowed: Some(true),
            driver_restroom_available: Some(true),
            lumper_required: Some(true),
            scale_on_site: Some(true),
            pallet_exchange_required: Some(true),
            load_locks_required: Some(true),
            straps_required: Some(true),
            ppe_required: Some(true),
            ppe_requirements: Some("Vest and safety shoes".to_string()),
            truck_route_notes: Some("Use east gate from Industrial Rd".to_string()),
            hazmat_restrictions: Some("No class 1 explosives".to_string()),
            reefer_plugin_available: Some(true),
            reefer_plugin_instructions: Some("Use pedestal 4".to_string()),
        };
        let normalized =
            validate_location_access_rules_update_request(&request).expect("valid access rules");

        assert_eq!(normalized.dock_count, Some(12));
        assert!(normalized.trailer_drop_allowed.unwrap_or(false));
        assert_eq!(
            normalized.truck_route_notes.as_deref(),
            Some("Use east gate from Industrial Rd")
        );
        assert!(normalized.dock_hours.is_some());

        let missing = LocationAccessRulesUpdateRequest::default();
        assert_eq!(
            validate_location_access_rules_update_request(&missing).unwrap_err(),
            "missing_location_access_rules_update_fields"
        );

        let bad_dock_count = LocationAccessRulesUpdateRequest {
            dock_count: Some(1000),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&bad_dock_count).unwrap_err(),
            "invalid_location_access_dock_count"
        );

        let bad_payload = LocationAccessRulesUpdateRequest {
            dock_hours: Some(json!("always open")),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&bad_payload).unwrap_err(),
            "invalid_location_access_rules_payload"
        );

        let bad_window = LocationAccessRulesUpdateRequest {
            dock_hours: Some(json!({"open_time": "18:00", "close_time": "08:00"})),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&bad_window).unwrap_err(),
            "invalid_location_hours_window"
        );
    }

    #[test]
    fn location_access_rules_route_contract_persists_validates_and_audits() {
        let source = include_str!("locations.rs");
        let migration = include_str!("../../migrations/0201_location_access_rules.sql");

        assert!(source.contains("\"/:id/access-rules\""));
        assert!(source.contains("get(get_location_access_rules).put(update_location_access_rules)"));
        assert!(source.contains("struct LocationAccessRulesUpdateRequest"));
        assert!(source.contains("struct LocationAccessRulesUpdateResponse"));
        assert!(source.contains("location_access_rules_update"));
        assert!(source.contains("PUT /api/locations/:id/access-rules"));
        assert!(source.contains("missing_location_access_rules"));
        assert!(source.contains("invalid_location_access_dock_count"));
        assert!(source.contains("location_access_rules_update_audit_failed"));
        for token in [
            "dock_count",
            "dock_hours",
            "trailer_drop_allowed",
            "overnight_parking_allowed",
            "driver_restroom_available",
            "lumper_required",
            "scale_on_site",
            "pallet_exchange_required",
            "load_locks_required",
            "straps_required",
            "ppe_required",
            "truck_route_notes",
            "hazmat_restrictions",
            "reefer_plugin_available",
        ] {
            assert!(source.contains(token), "missing access token {token}");
            assert!(migration.contains(token), "missing migration token {token}");
        }
        assert!(migration.contains("create table if not exists location_access_rules"));
        assert!(migration.contains("location_access_rules_company_location_idx"));
    }

    #[test]
    fn location_access_rules_audit_records_safe_snapshot_and_changes() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(887),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let rules = LocationAccessRulesRecord {
            id: Uuid::from_u128(888),
            location_id: Uuid::from_u128(889),
            dock_count: Some(12),
            dock_hours: json!([{"day": "monday", "open_time": "06:00", "close_time": "18:00"}]),
            trailer_drop_allowed: true,
            overnight_parking_allowed: true,
            driver_restroom_available: true,
            lumper_required: true,
            scale_on_site: true,
            pallet_exchange_required: true,
            load_locks_required: true,
            straps_required: true,
            ppe_required: true,
            ppe_requirements: Some("Vest and safety shoes".to_string()),
            truck_route_notes: Some("Use east gate".to_string()),
            hazmat_restrictions: Some("No class 1 explosives".to_string()),
            reefer_plugin_available: true,
            reefer_plugin_instructions: Some("Use pedestal 4".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_access_rules_record_changes(None, &rules);

        let event = location_access_rules_update_audit_event(
            &user,
            "Saber Logistics",
            rules.location_id,
            None,
            &rules,
            &changes,
            Some("corr-access"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/access-rules");
        assert_eq!(event.operation, "location_access_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("location_access_rules"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-access"));
        assert_eq!(event.filters["after"]["dock_count"], 12);
        assert_eq!(event.filters["after"]["ppe_requirements_present"], true);
        assert_eq!(event.filters["after"]["truck_route_notes_present"], true);
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("dock_count")));
        assert!(location_access_rule_setup_blockers(Some(&rules)).is_empty());
    }

    #[test]
    fn location_geofence_validation_rejects_impossible_values_and_requires_complete_enabled_state()
    {
        let invalid_latitude = LocationGeofenceUpdateRequest {
            center_latitude: Some(91.0),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&invalid_latitude).unwrap_err(),
            "invalid_location_geofence_latitude"
        );

        let invalid_longitude = LocationGeofenceUpdateRequest {
            center_longitude: Some(-181.0),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&invalid_longitude).unwrap_err(),
            "invalid_location_geofence_longitude"
        );

        let invalid_radius = LocationGeofenceUpdateRequest {
            radius_meters: Some(49),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&invalid_radius).unwrap_err(),
            "invalid_location_geofence_radius"
        );

        let empty = LocationGeofenceUpdateRequest::default();
        assert_eq!(
            validate_location_geofence_update_request(&empty).unwrap_err(),
            "missing_location_geofence_update_fields"
        );

        let incomplete_enabled = LocationGeofenceRecord {
            location_id: Uuid::from_u128(893),
            center_latitude: Some(32.7767),
            center_longitude: None,
            radius_meters: Some(250),
            confidence: Some(0.9),
            enabled: true,
            source: Some("manual".to_string()),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        assert_eq!(
            validate_projected_location_geofence(&incomplete_enabled).unwrap_err(),
            "location_geofence_coordinates_required"
        );

        let valid = LocationGeofenceUpdateRequest {
            center_latitude: Some(32.7767),
            center_longitude: Some(-96.7970),
            radius_meters: Some(250),
            confidence: Some(0.9),
            enabled: Some(true),
            source: Some("Manual survey".to_string()),
        };
        let normalized = validate_location_geofence_update_request(&valid).expect("valid geofence");
        assert_eq!(normalized.center_latitude, Some(32.7767));
        assert_eq!(normalized.source.as_deref(), Some("Manual survey"));
    }

    #[test]
    fn location_geofence_route_contract_validates_persists_and_audits() {
        let source = include_str!("locations.rs");
        let migration = include_str!("../../migrations/0194_location_geofence_confidence.sql");

        assert!(source.contains("\"/:id/geofence\""));
        assert!(source.contains("get(get_location_geofence).put(update_location_geofence)"));
        assert!(source.contains("struct LocationGeofenceUpdateRequest"));
        assert!(source.contains("location_geofence_update"));
        assert!(source.contains("PUT /api/locations/:id/geofence"));
        assert!(source.contains("location_geofence_update_no_changes"));
        assert!(source.contains("invalid_location_geofence_latitude"));
        assert!(source.contains("invalid_location_geofence_longitude"));
        assert!(source.contains("invalid_location_geofence_radius"));
        assert!(source.contains("invalid_location_geofence_confidence"));
        assert!(source.contains("location_geofence_update_audit_failed"));
        for token in [
            "center_latitude",
            "center_longitude",
            "radius_meters",
            "confidence",
            "enabled",
            "source",
        ] {
            assert!(source.contains(token), "missing geofence token {token}");
        }
        for token in [
            "geofence_confidence",
            "locations_geofence_latitude_check",
            "locations_geofence_longitude_check",
            "locations_geofence_radius_check",
            "locations_enabled_geofence_complete_check",
        ] {
            assert!(migration.contains(token), "missing migration token {token}");
        }
    }

    #[test]
    fn location_geofence_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(894),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationGeofenceRecord {
            location_id: Uuid::from_u128(895),
            center_latitude: None,
            center_longitude: None,
            radius_meters: None,
            confidence: None,
            enabled: false,
            source: None,
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let after = LocationGeofenceRecord {
            center_latitude: Some(32.7767),
            center_longitude: Some(-96.7970),
            radius_meters: Some(250),
            confidence: Some(0.9),
            enabled: true,
            source: Some("Manual survey".to_string()),
            ..before.clone()
        };
        let changes = location_geofence_record_changes(&before, &after);
        let event = location_geofence_update_audit_event(
            &user,
            "Saber Logistics",
            after.location_id,
            &before,
            &after,
            &changes,
            Some("corr-geofence"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/geofence");
        assert_eq!(event.operation, "location_geofence_update");
        assert_eq!(event.result_type.as_deref(), Some("location_geofence"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-geofence"));
        assert_eq!(event.filters["after"]["enabled"], true);
        assert_eq!(event.filters["after"]["radius_meters"], 250);
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("center_latitude")));
    }

    #[test]
    fn location_restricted_instructions_validation_requires_reason_and_field() {
        let request = LocationRestrictedInstructionsUpdateRequest {
            gate_code: Some("Gate 42".to_string()),
            security_instructions: Some("Check in with guard shack".to_string()),
            restricted_routing_notes: Some("Use east gate only".to_string()),
            sensitive_facility_instructions: Some("Do not stage near tank farm".to_string()),
            reason: Some("New facility security packet".to_string()),
        };
        let normalized = validate_location_restricted_instructions_update_request(&request)
            .expect("valid restricted instructions");

        assert_eq!(normalized.gate_code.as_deref(), Some("Gate 42"));
        assert_eq!(normalized.reason.as_str(), "New facility security packet");

        let missing_reason = LocationRestrictedInstructionsUpdateRequest {
            gate_code: Some("Gate 42".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_restricted_instructions_update_request(&missing_reason).unwrap_err(),
            "location_restricted_instructions_reason_required"
        );

        let missing_field = LocationRestrictedInstructionsUpdateRequest {
            reason: Some("Routine update".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_restricted_instructions_update_request(&missing_field).unwrap_err(),
            "missing_location_restricted_instructions_update_fields"
        );

        let blank_gate_code = LocationRestrictedInstructionsUpdateRequest {
            gate_code: Some(" ".to_string()),
            reason: Some("Routine update".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_restricted_instructions_update_request(&blank_gate_code).unwrap_err(),
            "missing_location_gate_code"
        );
    }

    #[test]
    fn location_restricted_instructions_route_contract_redacts_and_audits() {
        let source = include_str!("locations.rs");
        let migration = include_str!("../../migrations/0193_location_restricted_instructions.sql");

        assert!(source.contains("\"/:id/restricted-instructions\""));
        assert!(source.contains(
            "get(get_location_restricted_instructions).put(update_location_restricted_instructions)"
        ));
        assert!(source.contains("struct LocationRestrictedInstructionsUpdateRequest"));
        assert!(source.contains("location_restricted_instructions_update"));
        assert!(source.contains("PUT /api/locations/:id/restricted-instructions"));
        assert!(source.contains("location_restricted_instructions_forbidden"));
        assert!(source.contains("location_restricted_instructions_reason_required"));
        assert!(source.contains("location_restricted_instructions_change_audit_map"));
        assert!(source.contains("locations.restricted_instructions"));
        for token in [
            "gate_code",
            "security_instructions",
            "restricted_routing_notes",
            "sensitive_facility_instructions",
            "last_update_reason",
        ] {
            assert!(
                source.contains(token),
                "missing restricted instruction token {token}"
            );
            assert!(migration.contains(token), "missing migration token {token}");
        }
        assert!(migration.contains("create table if not exists location_restricted_instructions"));
        assert!(migration.contains("location_restricted_instructions_company_location_idx"));
    }

    #[test]
    fn location_restricted_instructions_response_and_audit_redact_values() {
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(890),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.restricted_instructions".to_string()],
            ..restricted.clone()
        };
        let record = LocationRestrictedInstructionsRecord {
            id: Uuid::from_u128(891),
            location_id: Uuid::from_u128(892),
            gate_code: Some("Gate 42".to_string()),
            security_instructions: Some("Check in with guard shack".to_string()),
            restricted_routing_notes: Some("Use east gate only".to_string()),
            sensitive_facility_instructions: Some("Do not stage near tank farm".to_string()),
            restricted_fields_redacted: false,
            redaction_reason: None,
            last_update_reason: Some("New security packet".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };

        let redacted = location_restricted_instructions_response_record(&record, &restricted);
        assert_eq!(redacted.gate_code.as_deref(), Some("[restricted]"));
        assert!(redacted.restricted_fields_redacted);
        assert_eq!(
            redacted.redaction_reason,
            Some("location_restricted_instructions_permission_required")
        );

        let visible = location_restricted_instructions_response_record(&record, &allowed);
        assert_eq!(visible.gate_code.as_deref(), Some("Gate 42"));
        assert!(!visible.restricted_fields_redacted);

        let changes = location_restricted_instructions_record_changes(None, &record);
        let event = location_restricted_instructions_update_audit_event(
            &allowed,
            "Saber Logistics",
            record.location_id,
            None,
            &record,
            &changes,
            "New security packet",
            Some("corr-restricted"),
        );

        assert_eq!(
            event.route,
            "PUT /api/locations/:id/restricted-instructions"
        );
        assert_eq!(event.operation, "location_restricted_instructions_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("location_restricted_instructions")
        );
        assert_eq!(event.filters["after"]["gate_code_present"], true);
        assert_eq!(event.filters["changes"]["gate_code"]["after"], "[redacted]");
        assert_eq!(event.filters["reason"], "New security packet");
    }

    #[test]
    fn location_instruction_management_validation_requires_fields_and_reasons() {
        let request = LocationInstructionsUpdateRequest {
            internal_dispatch_instructions: Some("Call dispatch before arrival".to_string()),
            driver_facing_instructions: Some("Use door 12".to_string()),
            restricted_instructions: Some("Security escort required".to_string()),
            link_to_loads: Some(true),
            link_to_new_load: Some(false),
            reason: Some("Facility policy update".to_string()),
        };
        let normalized =
            validate_location_instructions_update_request(&request).expect("valid instructions");

        assert_eq!(
            normalized.internal_dispatch_instructions.as_deref(),
            Some("Call dispatch before arrival")
        );
        assert_eq!(
            normalized.driver_facing_instructions.as_deref(),
            Some("Use door 12")
        );
        assert_eq!(
            normalized.restricted_instructions.as_deref(),
            Some("Security escort required")
        );
        assert_eq!(normalized.link_to_loads, Some(true));
        assert_eq!(normalized.link_to_new_load, Some(false));
        assert_eq!(normalized.reason.as_deref(), Some("Facility policy update"));

        let missing_reason = LocationInstructionsUpdateRequest {
            restricted_instructions: Some("Security escort required".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_instructions_update_request(&missing_reason).unwrap_err(),
            "location_restricted_instructions_reason_required"
        );

        let missing_field = LocationInstructionsUpdateRequest::default();
        assert_eq!(
            validate_location_instructions_update_request(&missing_field).unwrap_err(),
            "missing_location_instructions_update_fields"
        );

        let blank_driver = LocationInstructionsUpdateRequest {
            driver_facing_instructions: Some(" ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_instructions_update_request(&blank_driver).unwrap_err(),
            "missing_location_driver_facing_instructions"
        );
    }

    #[test]
    fn location_instruction_management_routes_persist_link_and_audit_contract() {
        let source = include_str!("locations.rs");
        let routes = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0223_location_instructions.sql");

        assert!(source.contains("\"/:id/instructions\""));
        assert!(source.contains("get(get_location_instructions).put(update_location_instructions)"));
        assert!(source.contains("struct LocationInstructionsRecord"));
        assert!(source.contains("struct LocationInstructionsUpdateRequest"));
        assert!(source.contains("location_instructions_update"));
        assert!(source.contains("PUT /api/locations/:id/instructions"));
        assert!(source.contains("location_restricted_instructions_allowed(&user)"));
        assert!(source.contains("location_restricted_instructions_forbidden"));
        assert!(source.contains("location_restricted_instructions_reason_required"));
        assert!(source.contains("location_instructions_record_changes"));
        assert!(source.contains("location_instructions_change_audit_map"));
        assert!(source.contains("location_instructions_audit_failed"));
        assert!(source.contains("loads_route: format!(\"/loads?location_id={}\", row.location_id)"));
        assert!(source
            .contains("new_load_route: format!(\"/loads/new?location_id={}\", row.location_id)"));
        assert!(source.contains("case when $14 then excluded.link_to_loads"));
        assert!(source.contains("case when $15 then excluded.link_to_new_load"));

        for token in [
            "internal_dispatch_instructions",
            "driver_facing_instructions",
            "restricted_instructions",
            "link_to_loads",
            "link_to_new_load",
            "last_update_reason",
        ] {
            assert!(source.contains(token), "missing source token {token}");
            assert!(migration.contains(token), "missing migration token {token}");
        }

        assert!(migration.contains("create table if not exists location_instructions"));
        assert!(migration.contains("location_instructions_company_location_idx"));
        assert!(migration.contains("location_instructions_restricted_reason_required"));

        assert!(routes.contains("GET  /api/locations/:id/instructions"));
        assert!(routes.contains("PUT  /api/locations/:id/instructions"));
        assert!(routes.contains("Location instruction management uses"));
        assert!(routes.contains("backend/migrations/0223_location_instructions.sql"));
        assert!(routes.contains("/loads?location_id=:id"));
        assert!(routes.contains("/loads/new?location_id=:id"));
    }

    #[test]
    fn location_instruction_management_response_and_audit_redact_restricted_values() {
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(901),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.restricted_instructions".to_string()],
            ..restricted.clone()
        };
        let record = LocationInstructionsRow {
            id: Uuid::from_u128(902),
            location_id: Uuid::from_u128(903),
            internal_dispatch_instructions: Some("Call dispatch before arrival".to_string()),
            driver_facing_instructions: Some("Use door 12".to_string()),
            restricted_instructions: Some("Security escort required".to_string()),
            link_to_loads: true,
            link_to_new_load: false,
            last_update_reason: Some("Facility policy update".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };

        let redacted = location_instructions_response_record(&record, &restricted);
        assert_eq!(
            redacted.internal_dispatch_instructions.as_deref(),
            Some("Call dispatch before arrival")
        );
        assert_eq!(
            redacted.restricted_instructions.as_deref(),
            Some("[restricted]")
        );
        assert!(redacted.restricted_fields_redacted);
        assert_eq!(
            redacted.redaction_reason,
            Some("location_restricted_instructions_permission_required")
        );
        assert_eq!(
            redacted.loads_route,
            format!("/loads?location_id={}", record.location_id)
        );
        assert_eq!(
            redacted.new_load_route,
            format!("/loads/new?location_id={}", record.location_id)
        );

        let visible = location_instructions_response_record(&record, &allowed);
        assert_eq!(
            visible.restricted_instructions.as_deref(),
            Some("Security escort required")
        );
        assert!(!visible.restricted_fields_redacted);

        let changes = location_instructions_record_changes(None, &record);
        let location = LocationRecord {
            id: record.location_id,
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let event = location_instructions_update_audit_event(
            &allowed,
            "Saber Logistics",
            &location,
            None,
            &record,
            &changes,
            None,
            Some("corr-location-instructions"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/instructions");
        assert_eq!(event.operation, "location_instructions_update");
        assert_eq!(event.result_type.as_deref(), Some("location_instructions"));
        assert_eq!(
            event.filters["after"]["restricted_instructions_present"],
            true
        );
        assert_eq!(
            event.filters["changes"]["restricted_instructions"]["after"],
            "[redacted]"
        );
        assert_eq!(
            event.correlation_id.as_deref(),
            Some("corr-location-instructions")
        );
    }

    #[test]
    fn location_update_route_contract_supports_controlled_fields_scope_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id\", get(get_location).patch(update_location))"));
        assert!(source.contains("struct LocationUpdateRequest"));
        assert!(source.contains("location_update_no_changes"));
        assert!(source.contains("location_update_duplicate"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("write_location_update_audit"));
        assert!(source.contains("location_update_audit_failed"));
        assert!(source.contains("restricted_instructions_reason"));
        assert!(source.contains("location_restricted_instructions_allowed(&user)"));
        assert!(source.contains("location_restricted_instructions_forbidden"));
        assert!(source.contains("location_restricted_instructions_reason_required"));
        for field in [
            "facility_name",
            "location_type",
            "status",
            "address",
            "timezone",
            "primary_contact",
            "after_hours_contact",
            "dispatch_instructions",
            "restricted_instructions",
            "owner",
            "linked_customer_ids",
            "linked_carrier_ids",
        ] {
            assert!(source.contains(field), "missing update field {field}");
        }
    }

    #[test]
    fn location_update_validation_rejects_empty_controlled_values_and_no_changes() {
        let empty = LocationUpdateRequest::default();
        assert_eq!(
            validate_location_update_request(&empty).unwrap_err(),
            "location_update_no_changes"
        );

        let invalid = LocationUpdateRequest {
            facility_name: Some("  ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&invalid).unwrap_err(),
            "missing_location_facility_name"
        );

        let restricted_without_reason = LocationUpdateRequest {
            restricted_instructions: Some("Use guard shack gate code".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&restricted_without_reason).unwrap_err(),
            "location_restricted_instructions_reason_required"
        );

        let restricted_with_reason = LocationUpdateRequest {
            restricted_instructions: Some("Use guard shack gate code".to_string()),
            restricted_instructions_reason: Some("Security update".to_string()),
            ..Default::default()
        };
        assert!(validate_location_update_request(&restricted_with_reason).is_ok());

        let valid = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            timezone: Some("America/Denver".to_string()),
            linked_customer_ids: Some(vec![Uuid::from_u128(501)]),
            ..Default::default()
        };
        assert!(validate_location_update_request(&valid).is_ok());
    }

    #[test]
    fn location_update_changes_capture_every_supplied_field() {
        let before = LocationRecord {
            id: Uuid::from_u128(602),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            status: Some("Needs Review".to_string()),
            city: Some("Fort Worth".to_string()),
            owner: Some("Ops".to_string()),
            linked_carrier_ids: Some(vec![Uuid::from_u128(701), Uuid::from_u128(702)]),
            ..Default::default()
        };

        let changes = location_update_changes(&before, &request);
        let fields: Vec<_> = changes.iter().map(|change| change.field).collect();

        assert_eq!(
            fields,
            vec![
                "facility_name",
                "status",
                "city",
                "owner",
                "linked_carrier_ids"
            ]
        );
        assert_eq!(changes[0].before.as_deref(), Some("Dock 9"));
        assert_eq!(changes[0].after.as_deref(), Some("Dock 10"));
        assert_eq!(
            changes[4].after.as_deref(),
            Some("00000000-0000-0000-0000-0000000002bd,00000000-0000-0000-0000-0000000002be")
        );
    }

    #[test]
    fn location_update_audit_event_records_every_changed_field() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(801),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationRecord {
            id: Uuid::from_u128(802),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let after = LocationRecord {
            name: "Dock 10".to_string(),
            city: Some("Fort Worth".to_string()),
            ..before.clone()
        };
        let request = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            city: Some("Fort Worth".to_string()),
            dispatch_instructions: Some("Use north gate".to_string()),
            restricted_instructions: Some("Gate code 1234".to_string()),
            restricted_instructions_reason: Some("Security update".to_string()),
            ..Default::default()
        };
        let changes = location_update_changes(&before, &request);

        let event = location_update_audit_event(
            &user,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("Security update"),
            Some("corr-10"),
        );

        assert_eq!(event.route, "PATCH /api/locations/:id");
        assert_eq!(event.operation, "location_update");
        assert_eq!(event.result_type.as_deref(), Some("location"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(before.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-10"));
        assert_eq!(event.filters["changed_fields"][0], "facility_name");
        assert_eq!(event.filters["changed_fields"][1], "city");
        assert_eq!(event.filters["changed_fields"][2], "dispatch_instructions");
        assert_eq!(
            event.filters["changed_fields"][3],
            "restricted_instructions"
        );
        assert_eq!(
            event.filters["changes"]["facility_name"]["before"],
            "Dock 9"
        );
        assert_eq!(
            event.filters["changes"]["facility_name"]["after"],
            "Dock 10"
        );
        assert_eq!(
            event.filters["changes"]["restricted_instructions"]["after"],
            "[redacted]"
        );
        assert_eq!(
            event.filters["restricted_instructions_reason"],
            "Security update"
        );
    }

    #[test]
    fn location_status_controls_normalize_supported_states_and_require_reasons() {
        assert_eq!(
            normalize_location_status(Some("Active")).as_deref(),
            Some("active")
        );
        assert_eq!(
            normalize_location_status(Some("Needs Review")).as_deref(),
            Some("needs_review")
        );
        assert_eq!(
            normalize_location_status(Some("geocode review")).as_deref(),
            Some("geocode_review")
        );
        assert!(normalize_location_status(Some("pending")).is_none());

        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Blocked".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "location_status_reason_required"
        );

        create.status_reason = Some("Facility closed".to_string());
        assert!(validate_location_create_request(&create).is_ok());

        let update = LocationUpdateRequest {
            status: Some("Archived".to_string()),
            status_reason: None,
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&update).unwrap_err(),
            "location_status_reason_required"
        );
    }

    #[test]
    fn location_status_update_audit_records_status_and_reason_changes() {
        let before = LocationRecord {
            id: Uuid::from_u128(902),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationUpdateRequest {
            status: Some("Blocked".to_string()),
            status_reason: Some("Flood damage".to_string()),
            ..Default::default()
        };

        let changes = location_update_changes(&before, &request);
        let fields: Vec<_> = changes.iter().map(|change| change.field).collect();

        assert!(fields.contains(&"status"));
        assert!(fields.contains(&"status_reason"));
        assert_eq!(
            changes
                .iter()
                .find(|change| change.field == "status")
                .and_then(|change| change.after.as_deref()),
            Some("blocked")
        );
        assert_eq!(
            changes
                .iter()
                .find(|change| change.field == "status_reason")
                .and_then(|change| change.after.as_deref()),
            Some("Flood damage")
        );
    }

    #[test]
    fn location_type_classification_normalizes_supported_types_and_labels() {
        let cases = [
            ("shipper", "shipper", "Shipper"),
            ("receiver", "receiver", "Receiver"),
            ("yard", "yard", "Yard"),
            ("terminal", "terminal", "Terminal"),
            ("port", "port", "Port"),
            ("rail ramp", "rail_ramp", "Rail ramp"),
            ("warehouse", "warehouse", "Warehouse"),
            ("cross-dock", "cross_dock", "Cross-dock"),
            ("shop", "shop", "Shop"),
            (
                "customer facility",
                "customer_facility",
                "Customer facility",
            ),
            ("carrier facility", "carrier_facility", "Carrier facility"),
            ("other", "other", "Other"),
        ];

        for (input, token, label) in cases {
            assert_eq!(normalize_location_type(Some(input)).as_deref(), Some(token));
            assert_eq!(location_type_label(token), label);
        }
        assert!(normalize_location_type(Some("random")).is_none());
    }

    #[test]
    fn location_type_classification_links_workflow_behavior() {
        let shipper = location_type_classification("shipper").expect("shipper classification");
        assert_eq!(shipper.appointment_profile, "pickup");
        assert_eq!(shipper.access_profile, "driver_check_in");
        assert_eq!(shipper.geofence_profile, "dock_or_gate");
        assert_eq!(shipper.load_workflow, "origin");

        let receiver = location_type_classification("receiver").expect("receiver classification");
        assert_eq!(receiver.appointment_profile, "delivery");
        assert_eq!(receiver.load_workflow, "destination");

        let shop = location_type_classification("shop").expect("shop classification");
        assert_eq!(shop.appointment_profile, "service");
        assert_eq!(shop.load_workflow, "maintenance");
    }

    #[test]
    fn location_create_and_update_reject_invalid_type_and_audit_canonical_type_label() {
        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("not a type".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "invalid_location_type"
        );

        create.location_type = Some("Rail Ramp".to_string());
        assert!(validate_location_create_request(&create).is_ok());

        let update = LocationUpdateRequest {
            location_type: Some("bad type".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&update).unwrap_err(),
            "invalid_location_type"
        );

        let record = LocationRecord {
            id: Uuid::from_u128(952),
            name: "Ramp 1".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        create.location_type = Some("Rail Ramp".to_string());
        let snapshot = location_create_audit_snapshot(&record, &create);

        assert_eq!(snapshot["location_type"], "rail_ramp");
        assert_eq!(snapshot["location_type_label"], "Rail ramp");
    }
}
