use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{de::Deserializer, Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const ASSET_LIST_ROUTE: &str = "/api/assets?limit=25";
const TABS: &[&str] = &["Directory", "Assignments", "Maintenance", "Compliance"];
const COLUMNS: &[&str] = &[
    "Unit",
    "Type",
    "Status",
    "Location",
    "Driver",
    "Carrier",
    "Terminal",
    "Home base",
    "Yard",
    "Region",
    "Available",
    "Available after",
    "Load",
    "Next load",
    "Holds",
    "Confidence",
    "Equipment",
    "VIN / Serial",
    "Plate",
    "Compliance",
    "Maintenance",
    "Inspection",
    "Movement",
    "Owner",
    "Risk",
    "Setup",
];
const ASSET_TYPE_FILTERS: &[(&str, &str)] = &[
    ("", "All types"),
    ("tractor", "Tractor"),
    ("trailer", "Trailer"),
    ("box_truck", "Box truck"),
    ("reefer", "Reefer"),
    ("chassis", "Chassis"),
    ("container", "Container"),
    ("other", "Other"),
];
const STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("available", "Available"),
    ("assigned", "Assigned"),
    ("in_service", "In service"),
    ("out_of_service", "Out of service"),
    ("maintenance", "Maintenance"),
    ("compliance_hold", "Compliance hold"),
    ("retired", "Retired"),
];
const ASSIGNED_STATE_FILTERS: &[(&str, &str)] = &[
    ("", "Any assignment"),
    ("assigned", "Assigned"),
    ("unassigned", "Unassigned"),
];
const MAINTENANCE_DUE_FILTERS: &[(&str, &str)] = &[
    ("", "Any maintenance"),
    ("due", "Due"),
    ("overdue", "Overdue"),
    ("clear", "Clear"),
];
const SORT_OPTIONS: &[(&str, &str)] = &[
    ("unit_number_asc", "Unit A-Z"),
    ("unit_number_desc", "Unit Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("asset_type_asc", "Type A-Z"),
    ("asset_type_desc", "Type Z-A"),
    ("terminal_asc", "Terminal A-Z"),
    ("terminal_desc", "Terminal Z-A"),
    ("maintenance_due_asc", "Maintenance oldest"),
    ("maintenance_due_desc", "Maintenance newest"),
    ("inspection_date_asc", "Inspection oldest"),
    ("inspection_date_desc", "Inspection newest"),
    ("last_movement_asc", "Movement oldest"),
    ("last_movement_desc", "Movement newest"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("updated_asc", "Updated oldest"),
    ("updated_desc", "Updated newest"),
];
const PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const ASSIGNMENT_HISTORY_COLUMNS: &[&str] = &[
    "Type", "Target", "Status", "Start", "End", "Actor", "Reason", "Loads", "Tracking",
];
const ASSET_INSPECTOR_SECTIONS: &[&str] = &[
    "Profile",
    "Availability",
    "Assignments",
    "Maintenance",
    "Compliance",
    "Documents",
    "Telematics",
    "Utilization",
    "Loads",
    "Activity",
    "Audit",
];

fn empty_vec_on_null<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct AssetListResponse {
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    assets: Vec<AssetRow>,
}

#[derive(Clone, Debug, Deserialize)]
struct AssetCreateResponse {
    asset: AssetRow,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct AssetAssignmentListResponse {
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    assignments: Vec<AssetAssignmentRow>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct AssetAssignmentRow {
    id: String,
    asset_id: String,
    assignment_type: String,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    driver: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    terminal: Option<String>,
    #[serde(default)]
    yard: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    assigned_at: Option<String>,
    #[serde(default)]
    ended_at: Option<String>,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    load_href: Option<String>,
    #[serde(default)]
    tracking_href: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct AssetMaintenanceSummaryResponse {
    maintenance: AssetMaintenanceSummaryRow,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct AssetMaintenanceSummaryRow {
    #[allow(dead_code)]
    asset_id: String,
    unit_number: String,
    #[serde(default)]
    maintenance_status: Option<String>,
    #[serde(default)]
    pm_schedule: Option<String>,
    #[serde(default)]
    next_service_due: Option<String>,
    #[serde(default)]
    last_service_date: Option<String>,
    #[serde(default)]
    mileage: Option<i32>,
    #[serde(default)]
    engine_hours: Option<i32>,
    #[serde(default)]
    open_issues: Option<i32>,
    #[serde(default)]
    repair_orders: Option<String>,
    #[serde(default)]
    shop_vendor: Option<String>,
    #[serde(default)]
    estimated_return_to_service: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    documents: Option<String>,
    #[serde(default)]
    maintenance_due: Option<bool>,
    #[serde(default)]
    maintenance_overdue: Option<bool>,
    #[serde(default)]
    availability_status: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDetailResponse {
    profile: AssetProfileRecord,
    availability: AssetDetailAvailability,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    assignments: Vec<AssetAssignmentRow>,
    #[serde(default)]
    maintenance: Option<AssetMaintenanceSummaryRow>,
    #[serde(default)]
    compliance: Option<AssetComplianceSummaryRow>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    documents: Vec<AssetDocumentRecord>,
    #[serde(default)]
    documents_restricted: bool,
    #[serde(default)]
    tracking_provider: Option<AssetTrackingProviderProfileResponse>,
    #[serde(default)]
    telematics: Option<AssetTelematicsReadModelResponse>,
    #[serde(default)]
    telematics_restricted: bool,
    #[serde(default)]
    location_history: AssetLocationHistoryResponse,
    #[serde(default)]
    utilization: Option<AssetUtilizationSummaryResponse>,
    #[serde(default)]
    load_history: AssetLoadHistoryResponse,
    #[serde(default)]
    risk_summary: Option<AssetRiskFlagsResponse>,
    #[serde(default)]
    audit_summary: AssetDetailAuditSummary,
    #[serde(default)]
    section_limits: AssetDetailSectionLimits,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetProfileRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    asset_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    assigned_driver: Option<String>,
    #[serde(default)]
    assigned_carrier: Option<String>,
    #[serde(default)]
    terminal: Option<String>,
    #[serde(default)]
    home_base: Option<String>,
    #[serde(default)]
    yard: Option<String>,
    #[serde(default)]
    operating_region: Option<String>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    next_planned_load: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    available_after: Option<String>,
    #[serde(default)]
    out_of_service_reason: Option<String>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    dispatch_blocked: Option<bool>,
    #[serde(default)]
    location_confidence: Option<String>,
    #[serde(default)]
    last_known_location: Option<String>,
    #[serde(default)]
    equipment_type: Option<String>,
    #[serde(default)]
    vin_or_serial: Option<String>,
    #[serde(default)]
    plate: Option<String>,
    #[serde(default)]
    plate_state: Option<String>,
    #[serde(default)]
    make: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    year: Option<String>,
    #[serde(default)]
    equipment_class: Option<String>,
    #[serde(default)]
    dimensions: Option<String>,
    #[serde(default)]
    weight_capacity: Option<String>,
    #[serde(default)]
    length_inches: Option<i32>,
    #[serde(default)]
    width_inches: Option<i32>,
    #[serde(default)]
    height_inches: Option<i32>,
    #[serde(default)]
    door_width_inches: Option<i32>,
    #[serde(default)]
    door_height_inches: Option<i32>,
    #[serde(default)]
    weight_capacity_lbs: Option<i32>,
    #[serde(default)]
    pallet_capacity: Option<i32>,
    #[serde(default)]
    volume_capacity_cuft: Option<i32>,
    #[serde(default)]
    temperature_min_f: Option<i32>,
    #[serde(default)]
    temperature_max_f: Option<i32>,
    #[serde(default)]
    capabilities: Option<String>,
    #[serde(default)]
    operational_capabilities: Option<String>,
    #[serde(default)]
    reefer_capable: Option<bool>,
    #[serde(default)]
    hazmat_capable: Option<bool>,
    #[serde(default)]
    liftgate: Option<bool>,
    #[serde(default)]
    pallet_jack: Option<bool>,
    #[serde(default)]
    straps: Option<bool>,
    #[serde(default)]
    e_track: Option<bool>,
    #[serde(default)]
    team_capable: Option<bool>,
    #[serde(default)]
    temperature_controlled: Option<bool>,
    #[serde(default)]
    high_value_capable: Option<bool>,
    #[serde(default)]
    oversized_capable: Option<bool>,
    #[serde(default)]
    ownership_type: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    lease_start: Option<String>,
    #[serde(default)]
    lease_end: Option<String>,
    #[serde(default)]
    lessor: Option<String>,
    #[serde(default)]
    ownership_notes: Option<String>,
    #[serde(default)]
    ownership_cost: Option<String>,
    #[serde(default)]
    compliance_flags: Option<String>,
    #[serde(default)]
    maintenance_due: Option<String>,
    #[serde(default)]
    last_inspection: Option<String>,
    #[serde(default)]
    last_movement: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    setup_blockers: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDetailAvailability {
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    available_after: Option<String>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    next_planned_load: Option<String>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    dispatch_blocked: Option<bool>,
    #[serde(default)]
    out_of_service_reason: Option<String>,
    #[serde(default)]
    location_confidence: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    last_known_location: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetComplianceSummaryResponse {
    compliance: AssetComplianceSummaryRow,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetComplianceSummaryRow {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    compliance_status: Option<String>,
    #[serde(default)]
    registration_status: Option<String>,
    #[serde(default)]
    registration_expires_at: Option<String>,
    #[serde(default)]
    registration_document_id: Option<String>,
    #[serde(default)]
    annual_inspection_status: Option<String>,
    #[serde(default)]
    annual_inspection_expires_at: Option<String>,
    #[serde(default)]
    annual_inspection_document_id: Option<String>,
    #[serde(default)]
    insurance_status: Option<String>,
    #[serde(default)]
    insurance_expires_at: Option<String>,
    #[serde(default)]
    insurance_document_id: Option<String>,
    #[serde(default)]
    lease_agreement_status: Option<String>,
    #[serde(default)]
    lease_agreement_expires_at: Option<String>,
    #[serde(default)]
    lease_agreement_document_id: Option<String>,
    #[serde(default)]
    ifta_status: Option<String>,
    #[serde(default)]
    ifta_expires_at: Option<String>,
    #[serde(default)]
    ifta_document_id: Option<String>,
    #[serde(default)]
    permits_status: Option<String>,
    #[serde(default)]
    permits_expires_at: Option<String>,
    #[serde(default)]
    permits_document_id: Option<String>,
    #[serde(default)]
    hazmat_cert_status: Option<String>,
    #[serde(default)]
    hazmat_cert_expires_at: Option<String>,
    #[serde(default)]
    hazmat_cert_document_id: Option<String>,
    #[serde(default)]
    reefer_calibration_status: Option<String>,
    #[serde(default)]
    reefer_calibration_expires_at: Option<String>,
    #[serde(default)]
    reefer_calibration_document_id: Option<String>,
    #[serde(default)]
    temperature_validation_status: Option<String>,
    #[serde(default)]
    temperature_validation_expires_at: Option<String>,
    #[serde(default)]
    temperature_validation_document_id: Option<String>,
    #[serde(default)]
    tire_brake_inspection_status: Option<String>,
    #[serde(default)]
    tire_brake_inspection_expires_at: Option<String>,
    #[serde(default)]
    tire_brake_inspection_document_id: Option<String>,
    #[serde(default)]
    dot_inspection_history: Option<String>,
    #[serde(default)]
    compliance_hold_reason: Option<String>,
    #[serde(default)]
    expired_items: Option<i32>,
    #[serde(default)]
    expiring_items: Option<i32>,
    #[serde(default)]
    compliance_due: Option<bool>,
    #[serde(default)]
    compliance_expired: Option<bool>,
    #[serde(default)]
    availability_status: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDocumentsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    documents: Vec<AssetDocumentRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDocumentRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    file_name: Option<String>,
    #[serde(default)]
    document_type: String,
    #[serde(default)]
    document_label: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    virus_scan_status: String,
    #[serde(default)]
    uploaded_at: String,
    #[serde(default)]
    updated_at: String,
    #[serde(default)]
    document_url: Option<String>,
    #[serde(default)]
    link_source: String,
    #[serde(default)]
    sensitive: bool,
    #[serde(default)]
    restricted: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetTrackingProviderProfileResponse {
    profile: AssetTrackingProviderProfileRecord,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetTrackingProviderProfileRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    provider_key: String,
    #[serde(default)]
    provider_type: String,
    #[serde(default)]
    provider_status: String,
    #[serde(default)]
    device_id: Option<String>,
    #[serde(default)]
    provider_account_ref: Option<String>,
    #[serde(default)]
    provider_secret_ref_present: bool,
    #[serde(default)]
    last_sync_at: Option<String>,
    #[serde(default)]
    signal_health: String,
    #[serde(default)]
    provider_health_status: Option<String>,
    #[serde(default)]
    tracking_route: String,
    #[serde(default)]
    loads_route: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetTelematicsReadModelResponse {
    telematics: AssetTelematicsReadModelView,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetTelematicsReadModelView {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    provider_key: Option<String>,
    #[serde(default)]
    device_id: Option<String>,
    #[serde(default)]
    last_ping_at: Option<String>,
    #[serde(default)]
    ping_freshness: String,
    #[serde(default)]
    location_label: Option<String>,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
    #[serde(default)]
    precise_location_restricted: bool,
    #[serde(default)]
    odometer_miles: Option<i64>,
    #[serde(default)]
    engine_hours: Option<i64>,
    #[serde(default)]
    reefer_temperature_f: Option<f64>,
    #[serde(default)]
    door_sensor_status: Option<String>,
    #[serde(default)]
    fuel_level_percent: Option<f64>,
    #[serde(default)]
    battery_state: Option<String>,
    #[serde(default)]
    provider_health: Option<String>,
    #[serde(default)]
    provider_status: Option<String>,
    #[serde(default)]
    signal_health: Option<String>,
    #[serde(default)]
    provider_state: String,
    #[serde(default)]
    tracking_route: String,
    #[serde(default)]
    loads_route: String,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLocationHistoryResponse {
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    locations: Vec<AssetLocationHistoryRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLocationHistoryRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    location_timestamp: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    confidence: String,
    #[serde(default)]
    city: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    location_label: String,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
    #[serde(default)]
    precise_location_restricted: bool,
    #[serde(default)]
    related_load_id: Option<String>,
    #[serde(default)]
    load_route: Option<String>,
    #[serde(default)]
    tracking_route: String,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetUtilizationSummaryResponse {
    utilization: AssetUtilizationSummaryView,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetUtilizationSummaryView {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    loads_completed: i64,
    #[serde(default)]
    total_miles: i64,
    #[serde(default)]
    loaded_miles: i64,
    #[serde(default)]
    empty_miles: i64,
    #[serde(default)]
    dwell_minutes: i64,
    #[serde(default)]
    maintenance_downtime_minutes: i64,
    #[serde(default)]
    utilization_percentage: f64,
    #[serde(default)]
    last_active_at: Option<String>,
    #[serde(default)]
    revenue_amount: Option<f64>,
    #[serde(default)]
    margin_amount: Option<f64>,
    #[serde(default)]
    operating_cost_amount: Option<f64>,
    #[serde(default)]
    financials_restricted: bool,
    #[serde(default)]
    loads_route: String,
    #[serde(default)]
    maintenance_route: String,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLoadHistoryResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    loads: Vec<AssetLoadHistoryRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLoadHistoryRecord {
    #[serde(default)]
    assignment_id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    lane: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    pickup_at: Option<String>,
    #[serde(default)]
    delivery_at: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    assigned_at: Option<String>,
    #[serde(default)]
    ended_at: Option<String>,
    #[serde(default)]
    assignment_status: Option<String>,
    #[serde(default)]
    load_route: String,
    #[serde(default)]
    tracking_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetRiskFlagsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    risk_flags: Vec<AssetRiskFlagRecord>,
    #[serde(default)]
    risk_score: i64,
    #[serde(default)]
    table_route: String,
    #[serde(default)]
    inspector_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetRiskFlagRecord {
    #[serde(default)]
    code: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    route: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetDetailAuditSummary {
    #[serde(default)]
    recent_event_count: i64,
    #[serde(default)]
    last_event_at: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    operations: Vec<String>,
    #[serde(default)]
    audit_route: String,
    #[serde(default)]
    bounded_by: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetDetailSectionLimits {
    #[serde(default)]
    assignments: usize,
    #[serde(default)]
    documents: usize,
    #[serde(default)]
    location_history: i64,
    #[serde(default)]
    load_history: i64,
    #[serde(default)]
    audit_events: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetMaintenanceHoldResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    active_holds: Vec<AssetHoldRecord>,
    #[serde(default)]
    banner: Option<String>,
    #[serde(default)]
    asset: AssetProfileRecord,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetComplianceHoldResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    active_holds: Vec<AssetHoldRecord>,
    #[serde(default)]
    banner: Option<String>,
    #[serde(default)]
    asset: AssetProfileRecord,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDispatchHoldResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    banner: Option<String>,
    #[serde(default)]
    dispatch_hold: Option<AssetHoldRecord>,
    #[serde(default)]
    loads_route: String,
    #[serde(default)]
    assignment_route: String,
    #[serde(default)]
    asset: AssetProfileRecord,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetHoldRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    source_type: Option<String>,
    #[serde(default)]
    source_record_id: Option<String>,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    expected_release: Option<String>,
    #[serde(default)]
    released_at: Option<String>,
    #[serde(default)]
    release_reason: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetInspectionsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    inspections: Vec<AssetInspectionRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetInspectionRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    inspection_date: String,
    #[serde(default)]
    inspector: String,
    #[serde(default)]
    result: String,
    #[serde(default)]
    defects: Option<String>,
    #[serde(default)]
    next_due_date: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    document_ids: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    document_routes: Vec<String>,
    #[serde(default)]
    asset_hold_applied: bool,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetApiError {
    #[serde(default)]
    error: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    request_id: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct AssetCreateDraft {
    unit_number: String,
    asset_type: String,
    status: String,
    ownership_type: String,
    lessor: String,
    lease_start: String,
    lease_end: String,
    ownership_notes: String,
    ownership_cost: String,
    equipment_class: String,
    terminal: String,
    home_base: String,
    yard: String,
    operating_region: String,
    current_load: String,
    next_planned_load: String,
    available_now: bool,
    available_after: String,
    out_of_service_reason: String,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: String,
    last_known_location: String,
    owner: String,
}

impl Default for AssetCreateDraft {
    fn default() -> Self {
        Self {
            unit_number: String::new(),
            asset_type: String::new(),
            status: String::new(),
            ownership_type: String::new(),
            lessor: String::new(),
            lease_start: String::new(),
            lease_end: String::new(),
            ownership_notes: String::new(),
            ownership_cost: String::new(),
            equipment_class: String::new(),
            terminal: String::new(),
            home_base: String::new(),
            yard: String::new(),
            operating_region: String::new(),
            current_load: String::new(),
            next_planned_load: String::new(),
            available_now: true,
            available_after: String::new(),
            out_of_service_reason: String::new(),
            maintenance_hold: false,
            compliance_hold: false,
            dispatch_hold: false,
            location_confidence: String::new(),
            last_known_location: String::new(),
            owner: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetSessionResponse {
    user: Option<AssetSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct AssetRow {
    id: String,
    unit_number: String,
    #[serde(default)]
    asset_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    assigned_driver: Option<String>,
    #[serde(default)]
    assigned_carrier: Option<String>,
    #[serde(default)]
    terminal: Option<String>,
    #[serde(default)]
    home_base: Option<String>,
    #[serde(default)]
    yard: Option<String>,
    #[serde(default)]
    operating_region: Option<String>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    next_planned_load: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    available_after: Option<String>,
    #[serde(default)]
    out_of_service_reason: Option<String>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    location_confidence: Option<String>,
    #[serde(default)]
    last_known_location: Option<String>,
    #[serde(default)]
    equipment_type: Option<String>,
    #[serde(default)]
    vin_or_serial: Option<String>,
    #[serde(default)]
    plate: Option<String>,
    #[serde(default)]
    compliance_flags: Option<String>,
    #[serde(default)]
    maintenance_due: Option<String>,
    #[serde(default)]
    last_inspection: Option<String>,
    #[serde(default)]
    last_movement: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    setup_blockers: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    plate_state: Option<String>,
    #[serde(default)]
    make: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    year: Option<String>,
    #[serde(default)]
    equipment_class: Option<String>,
    #[serde(default)]
    dimensions: Option<String>,
    #[serde(default)]
    weight_capacity: Option<String>,
    #[serde(default)]
    capabilities: Option<String>,
    #[serde(default)]
    ownership_type: Option<String>,
    #[serde(default)]
    lease_start: Option<String>,
    #[serde(default)]
    lease_end: Option<String>,
    #[serde(default)]
    lessor: Option<String>,
    #[serde(default)]
    ownership_notes: Option<String>,
    #[serde(default)]
    ownership_cost: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum AssetShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetFilters {
    q: String,
    asset_type: String,
    status: String,
    equipment_type: String,
    terminal: String,
    operating_region: String,
    assigned_state: String,
    maintenance_due: String,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: String,
    out_of_service: bool,
    retired: bool,
    risk: String,
    selected_id: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[component]
pub fn AssetsPage() -> impl IntoView {
    let assets = create_rw_signal(Vec::<AssetRow>::new());
    let state = create_rw_signal(AssetShellState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());
    let create_draft = create_rw_signal(AssetCreateDraft::default());
    let create_feedback = create_rw_signal(Option::<String>::None);
    let asset_detail = create_rw_signal(None::<AssetDetailResponse>);
    let detail_state = create_rw_signal(AssetShellState::Empty);
    let refresh_nonce = create_rw_signal(0_u64);
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| asset_filters_from_query(&query.get().to_query_string()));
    let create_mode = create_memo(move |_| {
        query.with(|query| query.get("mode").map(String::as_str) == Some("create"))
    });

    create_effect(move |_| {
        let _refresh_nonce = refresh_nonce.get();
        let route = asset_filtered_list_route(&filters.get());
        state.set(AssetShellState::Loading);
        assets.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => match response.json::<AssetListResponse>().await {
                    Ok(payload) if payload.assets.is_empty() => {
                        assets.try_set(payload.assets);
                        state.try_set(AssetShellState::Empty);
                    }
                    Ok(payload) => {
                        assets.try_set(payload.assets);
                        state.try_set(AssetShellState::Ready);
                    }
                    Err(_) => {
                        state.try_set(AssetShellState::Error("Assets unavailable.".to_string()));
                    }
                },
                Ok(response) => {
                    let message =
                        asset_response_error_message(response, "Assets unavailable.").await;
                    state.try_set(AssetShellState::Error(message));
                }
                Err(_) => {
                    state.try_set(AssetShellState::Error("Assets unavailable.".to_string()));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<AssetSessionResponse>().await {
                        permissions.try_set(
                            session
                                .user
                                .map(|user| user.permissions)
                                .unwrap_or_default(),
                        );
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        let _refresh_nonce = refresh_nonce.get();
        let selected_id = filters.get().selected_id;
        let can_read = asset_can_read(&permissions.get());

        if selected_id.trim().is_empty() {
            asset_detail.set(None);
            detail_state.set(AssetShellState::Empty);
            return;
        }

        if !can_read {
            asset_detail.set(None);
            detail_state.set(AssetShellState::PermissionDenied);
            return;
        }

        let route = asset_detail_route(&selected_id);
        asset_detail.set(None);
        detail_state.set(AssetShellState::Loading);

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    detail_state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => match response.json::<AssetDetailResponse>().await
                {
                    Ok(payload) => {
                        asset_detail.try_set(Some(payload));
                        detail_state.try_set(AssetShellState::Ready);
                    }
                    Err(_) => {
                        detail_state.try_set(AssetShellState::Error(
                            "Asset detail unavailable.".to_string(),
                        ));
                    }
                },
                Ok(response) if response.status() == 404 => {
                    let message =
                        asset_response_error_message(response, "Asset detail unavailable.").await;
                    detail_state.try_set(AssetShellState::Error(message));
                }
                Ok(response) => {
                    let message =
                        asset_response_error_message(response, "Asset detail unavailable.").await;
                    detail_state.try_set(AssetShellState::Error(message));
                }
                Err(_) => {
                    detail_state.try_set(AssetShellState::Error(
                        "Asset detail unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    view! {
        <section class="feature-page">
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Assets"</h1>
                </div>
                <div class="header-actions">
                    <button
                        class="secondary-action"
                        type="button"
                        disabled=move || !asset_can_read(&permissions.get())
                        on:click=move |_| {
                            refresh_nonce.update(|value| *value = value.saturating_add(1));
                        }
                    >
                        "Refresh"
                    </button>
                    {move || {
                        if asset_can_export(&permissions.get()) {
                            view! {
                                <a
                                    class="secondary-action"
                                    href=asset_export_route(&filters.get())
                                >
                                    "Export"
                                </a>
                            }.into_view()
                        } else {
                            view! {
                                <button class="secondary-action" type="button" disabled=true>
                                    "Export"
                                </button>
                            }.into_view()
                        }
                    }}
                    <button
                        class="primary-action"
                        type="button"
                        disabled=move || !asset_can_create(&permissions.get())
                        on:click={
                            let navigate = navigate.clone();
                            let permissions = permissions;
                            move |_| {
                                if asset_can_create(&permissions.get_untracked()) {
                                    navigate(asset_create_mode_url(), Default::default());
                                }
                            }
                        }
                    >
                        "New Asset"
                    </button>
                </div>
            </div>

            <div class="feature-layout">
                <main class="work-area">
                    <div class="tab-strip" role="tablist" aria-label="Asset views">
                        {TABS.iter().map(|tab| {
                            view! {
                                <button
                                    class="tab-button"
                                    class:active=*tab == "Directory"
                                    type="button"
                                    role="tab"
                                    aria-selected=(*tab == "Directory").to_string()
                                >
                                    {*tab}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <div class="data-panel">
                        <div class="panel-toolbar">
                            <h2>"Directory"</h2>
                        </div>
                        <div class="filter-bar" aria-label="Asset filters">
                            <label>
                                <span>"Search"</span>
                                <input
                                    type="search"
                                    placeholder="Search"
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().q
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "q", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Type"</span>
                                <select
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().asset_type
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "asset_type", &value), Default::default());
                                        }
                                    }
                                >
                                    {ASSET_TYPE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Status"</span>
                                <select
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().status
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "status", &value), Default::default());
                                        }
                                    }
                                >
                                    {STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Equipment"</span>
                                <input
                                    type="search"
                                    placeholder="Equipment"
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().equipment_type
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "equipment_type", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Terminal"</span>
                                <input
                                    type="search"
                                    placeholder="Terminal"
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().terminal
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "terminal", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Region"</span>
                                <input
                                    type="search"
                                    placeholder="Region"
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().operating_region
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "operating_region", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Assigned"</span>
                                <select
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().assigned_state
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "assigned_state", &value), Default::default());
                                        }
                                    }
                                >
                                    {ASSIGNED_STATE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Maintenance"</span>
                                <select
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().maintenance_due
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "maintenance_due", &value), Default::default());
                                        }
                                    }
                                >
                                    {MAINTENANCE_DUE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            {[
                                ("expired_compliance", "Expired compliance"),
                                ("reefer_capable", "Reefer"),
                                ("hazmat_capable", "Hazmat"),
                                ("available_now", "Available now"),
                                ("maintenance_hold", "Maintenance hold"),
                                ("compliance_hold", "Compliance hold"),
                                ("dispatch_hold", "Dispatch hold"),
                                ("out_of_service", "Out of service"),
                                ("retired", "Retired"),
                            ].into_iter().map(|(key, label)| {
                                view! {
                                    <label class="checkbox-filter">
                                        <input
                                            type="checkbox"
                                            disabled=move || !asset_can_read(&permissions.get())
                                            prop:checked=move || asset_filter_flag(&filters.get(), key)
                                            on:change={
                                                let navigate = navigate.clone();
                                                let query = query.clone();
                                                move |event| {
                                                    let value = if event_target_checked(&event) { "true" } else { "" };
                                                    navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), key, value), Default::default());
                                                }
                                            }
                                        />
                                        <span>{label}</span>
                                    </label>
                                }
                            }).collect_view()}
                            <label>
                                <span>"Confidence"</span>
                                <input
                                    type="search"
                                    placeholder="Confidence"
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().location_confidence
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "location_confidence", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Risk"</span>
                                <input
                                    type="search"
                                    placeholder="Risk"
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().risk
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "risk", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <button
                                type="button"
                                disabled=move || !asset_can_read(&permissions.get())
                                on:click={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |_| navigate(&asset_filters_clear_url(&query.get_untracked().to_query_string()), Default::default())
                                }
                            >
                                "Clear"
                            </button>
                        </div>
                        <div class="filter-bar" aria-label="Asset sorting and pagination">
                            <label>
                                <span>"Sort"</span>
                                <select
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().sort
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value), Default::default());
                                        }
                                    }
                                >
                                    {SORT_OPTIONS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Rows"</span>
                                <select
                                    disabled=move || !asset_can_read(&permissions.get())
                                    prop:value=move || filters.get().limit.to_string()
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value), Default::default());
                                        }
                                    }
                                >
                                    {PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                                </select>
                            </label>
                            <div class="carrier-page-actions">
                                <button
                                    type="button"
                                    disabled=move || !asset_can_read(&permissions.get()) || filters.get().cursor == 0
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = current.cursor.saturating_sub(current.limit);
                                            navigate(&asset_pagination_url(&query.get_untracked().to_query_string(), cursor), Default::default());
                                        }
                                    }
                                >
                                    "Previous"
                                </button>
                                <span>{move || format!("{}-{}", filters.get().cursor + 1, filters.get().cursor + filters.get().limit)}</span>
                                <button
                                    type="button"
                                    disabled=move || !asset_can_read(&permissions.get()) || assets.get().len() < filters.get().limit
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = (current.cursor + current.limit).min(10_000);
                                            navigate(&asset_pagination_url(&query.get_untracked().to_query_string(), cursor), Default::default());
                                        }
                                    }
                                >
                                    "Next"
                                </button>
                            </div>
                        </div>
                        <div class="table-scroll">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        {COLUMNS.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {move || {
                                        let selected_id = query.with(|query| query.get("selected_id").cloned());
                                        let visible = asset_visible_rows(&assets.get(), &filters.get());
                                        asset_table_body(state.get(), visible, selected_id)
                                    }}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </main>

                <aside class="inspector-panel">
                    <p class="eyebrow">"Inspector"</p>
                    {move || {
                        if create_mode.get() {
                            if !asset_can_create(&permissions.get()) {
                                return view! {
                                    <div class="asset-profile-inspector">
                                        <h2>"Permission denied"</h2>
                                    </div>
                                }.into_view();
                            }
                            return view! {
                                <div class="asset-profile-inspector">
                                    <h2>"New asset"</h2>
                                    <form
                                        class="asset-create-form"
                                        data-route=asset_create_route()
                                        on:submit={
                                            let create_draft = create_draft;
                                            let create_feedback = create_feedback;
                                            let assets = assets;
                                            let state = state;
                                            let navigate = navigate.clone();
                                            move |event| {
                                                event.prevent_default();
                                                let draft = create_draft.get_untracked();
                                                if let Some(error) = asset_create_validation_error(&draft) {
                                                    create_feedback.set(Some(error));
                                                    return;
                                                }

                                                create_feedback.set(Some("Creating asset...".to_string()));
                                                spawn_local({
                                                    let create_feedback = create_feedback;
                                                    let navigate = navigate.clone();
                                                    async move {
                                                        let request = match Request::post(asset_create_route())
                                                            .header("x-sabertms-csrf", "assets.v1")
                                                            .header("idempotency-key", &asset_idempotency_key("asset-create"))
                                                            .json(&draft) {
                                                            Ok(request) => request,
                                                            Err(_) => {
                                                                create_feedback.try_set(Some("Asset create request could not be prepared.".to_string()));
                                                                return;
                                                            }
                                                        };

                                                        match request.send().await {
                                                            Ok(response) if response.ok() => {
                                                                match response.json::<AssetCreateResponse>().await {
                                                                    Ok(payload) => {
                                                                        let asset_id = payload.asset.id.clone();
                                                                        assets.try_update(|rows| rows.push(payload.asset));
                                                                        state.try_set(AssetShellState::Ready);
                                                                        create_draft.try_set(AssetCreateDraft::default());
                                                                        create_feedback.try_set(None);
                                                                        navigate(&asset_create_success_url(&asset_id), Default::default());
                                                                    }
                                                                    Err(_) => {
                                                                        create_feedback.try_set(Some("Asset create response was unavailable.".to_string()));
                                                                    }
                                                                }
                                                            }
                                                            Ok(response) if response.status() == 409 => {
                                                                let message = asset_response_error_message(response, "Unit number already exists.").await;
                                                                create_feedback.try_set(Some(message));
                                                            }
                                                            Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                                let message = asset_response_error_message(response, "Permission denied.").await;
                                                                create_feedback.try_set(Some(message));
                                                            }
                                                            Ok(response) => {
                                                                let message = asset_response_error_message(response, "Asset could not be created.").await;
                                                                create_feedback.try_set(Some(message));
                                                            }
                                                            Err(_) => {
                                                                create_feedback.try_set(Some("Asset could not be created.".to_string()));
                                                            }
                                                        }
                                                    }
                                                });
                                            }
                                        }
                                    >
                                        <label>
                                            <span>"Unit"</span>
                                            <input
                                                required=true
                                                prop:value=move || create_draft.get().unit_number
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.unit_number = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Type"</span>
                                            <select
                                                required=true
                                                prop:value=move || create_draft.get().asset_type
                                                on:change=move |event| {
                                                    create_draft.update(|draft| draft.asset_type = event_target_value(&event));
                                                }
                                            >
                                                <option value="">"Select type"</option>
                                                {ASSET_TYPE_FILTERS.iter().filter(|(value, _)| !value.is_empty()).map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Status"</span>
                                            <select
                                                required=true
                                                prop:value=move || create_draft.get().status
                                                on:change=move |event| {
                                                    create_draft.update(|draft| draft.status = event_target_value(&event));
                                                }
                                            >
                                                <option value="">"Select status"</option>
                                                {STATUS_FILTERS.iter().filter(|(value, _)| !value.is_empty()).map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Ownership"</span>
                                            <select
                                                required=true
                                                prop:value=move || create_draft.get().ownership_type
                                                on:change=move |event| {
                                                    create_draft.update(|draft| draft.ownership_type = event_target_value(&event));
                                                }
                                            >
                                                <option value="">"Select ownership"</option>
                                                <option value="owned">"Owned"</option>
                                                <option value="leased">"Leased"</option>
                                                <option value="carrier_owned">"Carrier owned"</option>
                                                <option value="customer_owned">"Customer owned"</option>
                                                <option value="rented">"Rented"</option>
                                                <option value="unknown">"Unknown"</option>
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Lessor"</span>
                                            <input
                                                prop:value=move || create_draft.get().lessor
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.lessor = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Lease start"</span>
                                            <input
                                                type="date"
                                                prop:value=move || create_draft.get().lease_start
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.lease_start = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Lease end"</span>
                                            <input
                                                type="date"
                                                prop:value=move || create_draft.get().lease_end
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.lease_end = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Ownership notes"</span>
                                            <input
                                                prop:value=move || create_draft.get().ownership_notes
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.ownership_notes = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Ownership cost"</span>
                                            <input
                                                prop:value=move || create_draft.get().ownership_cost
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.ownership_cost = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Class"</span>
                                            <input
                                                required=true
                                                prop:value=move || create_draft.get().equipment_class
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.equipment_class = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Terminal"</span>
                                            <input
                                                prop:value=move || create_draft.get().terminal
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.terminal = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Home base"</span>
                                            <input
                                                prop:value=move || create_draft.get().home_base
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.home_base = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Yard"</span>
                                            <input
                                                prop:value=move || create_draft.get().yard
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.yard = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Region"</span>
                                            <input
                                                prop:value=move || create_draft.get().operating_region
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.operating_region = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Current load"</span>
                                            <input
                                                prop:value=move || create_draft.get().current_load
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.current_load = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Next load"</span>
                                            <input
                                                prop:value=move || create_draft.get().next_planned_load
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.next_planned_load = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Available after"</span>
                                            <input
                                                type="datetime-local"
                                                prop:value=move || create_draft.get().available_after
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.available_after = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Last known location"</span>
                                            <input
                                                prop:value=move || create_draft.get().last_known_location
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.last_known_location = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Confidence"</span>
                                            <input
                                                prop:value=move || create_draft.get().location_confidence
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.location_confidence = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"OOS reason"</span>
                                            <input
                                                prop:value=move || create_draft.get().out_of_service_reason
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.out_of_service_reason = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        {[
                                            ("available_now", "Available now"),
                                            ("maintenance_hold", "Maintenance hold"),
                                            ("compliance_hold", "Compliance hold"),
                                            ("dispatch_hold", "Dispatch hold"),
                                        ].into_iter().map(|(key, label)| {
                                            view! {
                                                <label class="checkbox-filter">
                                                    <input
                                                        type="checkbox"
                                                        prop:checked=move || asset_create_flag(&create_draft.get(), key)
                                                        on:change=move |event| {
                                                            create_draft.update(|draft| asset_set_create_flag(draft, key, event_target_checked(&event)));
                                                        }
                                                    />
                                                    <span>{label}</span>
                                                </label>
                                            }
                                        }).collect_view()}
                                        <label>
                                            <span>"Owner"</span>
                                            <input
                                                prop:value=move || create_draft.get().owner
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.owner = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <div class="carrier-page-actions">
                                            <button type="submit">"Create"</button>
                                            <button
                                                type="button"
                                                on:click={
                                                    let navigate = navigate.clone();
                                                    move |_| navigate("/assets", Default::default())
                                                }
                                            >
                                                "Cancel"
                                            </button>
                                        </div>
                                        {move || create_feedback.get().map(|message| view! { <p class="form-feedback">{message}</p> })}
                                    </form>
                                </div>
                            }.into_view();
                        }

                        let rows = asset_visible_rows(&assets.get(), &filters.get());
                        let selected_id = filters.get().selected_id;
                        match selected_asset_row(&rows, &selected_id) {
                            Some(asset) => asset_inspector_view(
                                asset,
                                asset_detail.get(),
                                detail_state.get(),
                                permissions.get(),
                            ),
                            None => view! {
                                <>
                                    <h2>{asset_shell_state_label(&state.get())}</h2>
                                    <dl class="detail-list">
                                        <dt>"Route"</dt>
                                        <dd>{asset_list_route()}</dd>
                                        <dt>"Records"</dt>
                                        <dd>{assets.get().len().to_string()}</dd>
                                    </dl>
                                </>
                            }.into_view(),
                        }
                    }}
                </aside>
            </div>
        </section>
    }
}

#[component]
pub fn AssetAssignmentsPage() -> impl IntoView {
    let params = use_params_map();
    let assignments = create_rw_signal(Vec::<AssetAssignmentRow>::new());
    let state = create_rw_signal(AssetShellState::Loading);
    let asset_id = create_memo(move |_| {
        params.with(|params| params.get("asset_id").cloned().unwrap_or_default())
    });

    create_effect(move |_| {
        let asset_id = asset_id.get();
        if asset_id.trim().is_empty() {
            state.set(AssetShellState::Error(
                "Asset assignment history unavailable.".to_string(),
            ));
            assignments.set(Vec::new());
            return;
        }

        let route = asset_assignments_route(&asset_id);
        state.set(AssetShellState::Loading);
        assignments.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<AssetAssignmentListResponse>().await {
                        Ok(payload) if payload.assignments.is_empty() => {
                            assignments.try_set(payload.assignments);
                            state.try_set(AssetShellState::Empty);
                        }
                        Ok(payload) => {
                            assignments.try_set(payload.assignments);
                            state.try_set(AssetShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(AssetShellState::Error(
                                "Asset assignment history unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(AssetShellState::Error(
                        "Asset assignment history unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    view! {
        <section class="feature-page">
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Assets"</p>
                    <h1>"Assignment History"</h1>
                </div>
                <div class="header-actions">
                    <a class="secondary-action" href="/assets">"Assets"</a>
                </div>
            </div>
            <main class="work-area">
                <div class="data-panel">
                    <div class="panel-toolbar">
                        <h2>{move || asset_id.get()}</h2>
                    </div>
                    <div class="table-scroll">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    {ASSIGNMENT_HISTORY_COLUMNS.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || asset_assignment_history_body(state.get(), assignments.get())}
                            </tbody>
                        </table>
                    </div>
                </div>
            </main>
        </section>
    }
}

#[component]
pub fn AssetMaintenancePage() -> impl IntoView {
    let params = use_params_map();
    let maintenance = create_rw_signal(Option::<AssetMaintenanceSummaryRow>::None);
    let state = create_rw_signal(AssetShellState::Loading);
    let asset_id = create_memo(move |_| {
        params.with(|params| params.get("asset_id").cloned().unwrap_or_default())
    });

    create_effect(move |_| {
        let asset_id = asset_id.get();
        if asset_id.trim().is_empty() {
            state.set(AssetShellState::Error(
                "Asset maintenance summary unavailable.".to_string(),
            ));
            maintenance.set(None);
            return;
        }

        let route = asset_maintenance_route(&asset_id);
        state.set(AssetShellState::Loading);
        maintenance.set(None);

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<AssetMaintenanceSummaryResponse>().await {
                        Ok(payload) => {
                            maintenance.try_set(Some(payload.maintenance));
                            state.try_set(AssetShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(AssetShellState::Error(
                                "Asset maintenance summary unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(AssetShellState::Error(
                        "Asset maintenance summary unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    view! {
        <section class="feature-page">
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Assets"</p>
                    <h1>"Maintenance"</h1>
                </div>
                <div class="header-actions">
                    <a class="secondary-action" href="/assets">"Assets"</a>
                </div>
            </div>
            <main class="work-area">
                <div class="data-panel">
                    <div class="panel-toolbar">
                        <h2>{move || asset_id.get()}</h2>
                    </div>
                    {move || match maintenance.get() {
                        Some(summary) => view! {
                            <dl class="detail-list">
                                {asset_maintenance_rows(&summary).into_iter().map(|(label, value)| view! {
                                    <>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </>
                                }).collect_view()}
                            </dl>
                        }.into_view(),
                        None => view! {
                            <p class="empty-state">{asset_shell_state_label(&state.get())}</p>
                        }.into_view(),
                    }}
                </div>
            </main>
        </section>
    }
}

fn asset_table_body(
    state: AssetShellState,
    assets: Vec<AssetRow>,
    selected_id: Option<String>,
) -> View {
    match state {
        AssetShellState::Loading => asset_state_row("Loading assets"),
        AssetShellState::Empty => asset_state_row("No assets returned."),
        AssetShellState::PermissionDenied => asset_state_row("Permission denied"),
        AssetShellState::Error(message) => asset_state_row(&message),
        AssetShellState::Ready => assets
            .into_iter()
            .map(|asset| {
                let is_selected = selected_id.as_deref() == Some(asset.id.as_str());
                let href = asset_selected_href(&asset);
                let cells = asset_directory_cells(&asset);
                view! {
                    <tr class:selected=is_selected>
                        <td><a href=href>{cells[0].clone()}</a></td>
                        {cells.into_iter().skip(1).map(|cell| view! { <td>{cell}</td> }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
    }
}

fn asset_state_row(message: &str) -> View {
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-state">{message.to_string()}</td>
        </tr>
    }
    .into_view()
}

fn asset_assignment_history_body(
    state: AssetShellState,
    assignments: Vec<AssetAssignmentRow>,
) -> View {
    if assignments.is_empty() {
        return view! {
            <tr>
                <td colspan=ASSIGNMENT_HISTORY_COLUMNS.len().to_string() class="empty-state">
                    {asset_shell_state_label(&state)}
                </td>
            </tr>
        }
        .into_view();
    }

    assignments
        .into_iter()
        .map(|assignment| {
            let load_href = asset_assignment_load_href(&assignment);
            let tracking_href = asset_assignment_tracking_href(&assignment);
            view! {
                <tr data-assignment-id=assignment.id.clone()>
                    <td>{asset_cell(Some(assignment.assignment_type.clone()))}</td>
                    <td>{asset_assignment_target(&assignment)}</td>
                    <td>{asset_cell(assignment.status.clone())}</td>
                    <td>{asset_cell(assignment.assigned_at.clone())}</td>
                    <td>{asset_cell(assignment.ended_at.clone())}</td>
                    <td>{asset_cell(assignment.created_by.clone())}</td>
                    <td>{asset_cell(assignment.reason.clone())}</td>
                    <td>{asset_assignment_link(load_href, "Loads")}</td>
                    <td>{asset_assignment_link(tracking_href, "Tracking")}</td>
                </tr>
            }
        })
        .collect_view()
}

fn asset_assignment_link(href: Option<String>, label: &'static str) -> View {
    match href {
        Some(href) => view! { <a href=href>{label}</a> }.into_view(),
        None => view! { <span>"-"</span> }.into_view(),
    }
}

fn asset_assignment_target(assignment: &AssetAssignmentRow) -> String {
    match assignment.assignment_type.as_str() {
        "load" => asset_cell(assignment.load_id.clone()),
        "driver" => asset_cell(assignment.driver.clone()),
        "carrier" => asset_cell(assignment.carrier.clone()),
        "terminal" => asset_cell(assignment.terminal.clone()),
        "yard" => asset_cell(assignment.yard.clone()),
        _ => "-".to_string(),
    }
}

fn asset_assignments_route(asset_id: &str) -> String {
    format!(
        "/api/assets/{}/assignments",
        urlencoding::encode(asset_id.trim())
    )
}

fn asset_maintenance_route(asset_id: &str) -> String {
    format!(
        "/api/assets/{}/maintenance",
        urlencoding::encode(asset_id.trim())
    )
}

fn asset_maintenance_rows(summary: &AssetMaintenanceSummaryRow) -> Vec<(String, String)> {
    vec![
        (
            "Unit".to_string(),
            asset_cell(Some(summary.unit_number.clone())),
        ),
        (
            "Maintenance status".to_string(),
            asset_cell(summary.maintenance_status.clone()),
        ),
        (
            "PM schedule".to_string(),
            asset_cell(summary.pm_schedule.clone()),
        ),
        (
            "Next service due".to_string(),
            asset_cell(summary.next_service_due.clone()),
        ),
        (
            "Last service date".to_string(),
            asset_cell(summary.last_service_date.clone()),
        ),
        ("Mileage".to_string(), asset_i32_cell(summary.mileage)),
        (
            "Engine hours".to_string(),
            asset_i32_cell(summary.engine_hours),
        ),
        (
            "Open issues".to_string(),
            asset_i32_cell(summary.open_issues),
        ),
        (
            "Repair orders".to_string(),
            asset_cell(summary.repair_orders.clone()),
        ),
        (
            "Shop / vendor".to_string(),
            asset_cell(summary.shop_vendor.clone()),
        ),
        (
            "Estimated return".to_string(),
            asset_cell(summary.estimated_return_to_service.clone()),
        ),
        (
            "Maintenance due".to_string(),
            asset_bool_cell(summary.maintenance_due, "Yes", "No"),
        ),
        (
            "Maintenance overdue".to_string(),
            asset_bool_cell(summary.maintenance_overdue, "Yes", "No"),
        ),
        (
            "Availability".to_string(),
            asset_cell(summary.availability_status.clone()),
        ),
        (
            "Available now".to_string(),
            asset_bool_cell(summary.available_now, "Yes", "No"),
        ),
        (
            "Maintenance hold".to_string(),
            asset_bool_cell(summary.maintenance_hold, "Yes", "No"),
        ),
        (
            "Compliance hold".to_string(),
            asset_bool_cell(summary.compliance_hold, "Yes", "No"),
        ),
        (
            "Dispatch hold".to_string(),
            asset_bool_cell(summary.dispatch_hold, "Yes", "No"),
        ),
        (
            "Current load".to_string(),
            asset_cell(summary.current_load.clone()),
        ),
        (
            "Documents".to_string(),
            asset_cell(summary.documents.clone()),
        ),
        ("Notes".to_string(), asset_cell(summary.notes.clone())),
        (
            "Updated".to_string(),
            asset_cell(summary.updated_at.clone()),
        ),
    ]
}

fn asset_i32_cell(value: Option<i32>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn asset_i64_cell(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn asset_f64_cell(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.1}"))
        .unwrap_or_else(|| "-".to_string())
}

fn asset_money_cell(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.2}"))
        .unwrap_or_else(|| "-".to_string())
}

fn asset_lat_lon_cell(latitude: Option<f64>, longitude: Option<f64>) -> String {
    match (latitude, longitude) {
        (Some(latitude), Some(longitude)) => format!("{latitude:.5}, {longitude:.5}"),
        _ => "-".to_string(),
    }
}

fn asset_assignment_load_href(assignment: &AssetAssignmentRow) -> Option<String> {
    if assignment
        .load_href
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return assignment.load_href.clone();
    }

    assignment
        .load_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|load_id| format!("/loads?selected_id={}", urlencoding::encode(load_id)))
}

fn asset_assignment_tracking_href(assignment: &AssetAssignmentRow) -> Option<String> {
    if assignment
        .tracking_href
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return assignment.tracking_href.clone();
    }

    assignment
        .load_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|load_id| format!("/tracking?load={}", urlencoding::encode(load_id)))
        .or_else(|| {
            (!assignment.asset_id.trim().is_empty()).then(|| {
                format!(
                    "/tracking?asset={}",
                    urlencoding::encode(assignment.asset_id.trim())
                )
            })
        })
}

fn asset_cell(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn asset_bool_cell(value: Option<bool>, yes: &str, no: &str) -> String {
    match value {
        Some(true) => yes.to_string(),
        Some(false) => no.to_string(),
        None => "-".to_string(),
    }
}

fn asset_hold_cell(asset: &AssetRow) -> String {
    let mut holds = Vec::new();
    if asset.maintenance_hold.unwrap_or(false) {
        holds.push("Maintenance");
    }
    if asset.compliance_hold.unwrap_or(false) {
        holds.push("Compliance");
    }
    if asset.dispatch_hold.unwrap_or(false) {
        holds.push("Dispatch");
    }
    if holds.is_empty() {
        "-".to_string()
    } else {
        holds.join(", ")
    }
}

fn asset_directory_cells(asset: &AssetRow) -> Vec<String> {
    vec![
        asset.unit_number.clone(),
        asset_cell(asset.asset_type.clone()),
        asset_cell(asset.status.clone()),
        asset_cell(asset.current_location.clone()),
        asset_cell(asset.assigned_driver.clone()),
        asset_cell(asset.assigned_carrier.clone()),
        asset_cell(asset.terminal.clone()),
        asset_cell(asset.home_base.clone()),
        asset_cell(asset.yard.clone()),
        asset_cell(asset.operating_region.clone()),
        asset_bool_cell(asset.available_now, "Now", "No"),
        asset_cell(asset.available_after.clone()),
        asset_cell(asset.current_load.clone()),
        asset_cell(asset.next_planned_load.clone()),
        asset_hold_cell(asset),
        asset_cell(asset.location_confidence.clone()),
        asset_cell(asset.equipment_type.clone()),
        asset_cell(asset.vin_or_serial.clone()),
        asset_cell(asset.plate.clone()),
        asset_cell(asset.compliance_flags.clone()),
        asset_cell(asset.maintenance_due.clone()),
        asset_cell(asset.last_inspection.clone()),
        asset_cell(asset.last_movement.clone()),
        asset_cell(asset.owner.clone()),
        asset_cell(asset.risk_flags.clone()),
        asset_cell(asset.setup_blockers.clone()),
    ]
}

fn asset_selected_href(asset: &AssetRow) -> String {
    format!(
        "/assets?selected_id={}",
        urlencoding::encode(asset.id.as_str())
    )
}

fn selected_asset_row(rows: &[AssetRow], selected_id: &str) -> Option<AssetRow> {
    rows.iter()
        .find(|asset| asset.id == selected_id)
        .cloned()
        .or_else(|| rows.first().cloned())
}

async fn asset_response_error_message(
    response: gloo_net::http::Response,
    fallback: &str,
) -> String {
    match response.json::<AssetApiError>().await {
        Ok(error) => asset_api_error_copy(&error, fallback),
        Err(_) => fallback.to_string(),
    }
}

fn asset_api_error_copy(error: &AssetApiError, fallback: &str) -> String {
    let code = error
        .code
        .as_deref()
        .or_else(|| (!error.error.trim().is_empty()).then_some(error.error.as_str()))
        .unwrap_or_default();

    match code {
        "authentication_required" | "invalid_session" => "Sign in again.".to_string(),
        "forbidden" | "missing_company_scope" => "Permission denied.".to_string(),
        "not_found" => "Asset not found.".to_string(),
        "database_unconfigured" => "Assets unavailable.".to_string(),
        "asset_unit_number_required" => "Unit number is required.".to_string(),
        "asset_unit_number_duplicate" => "Unit number already exists.".to_string(),
        "invalid_asset_type" => "Choose a valid asset type.".to_string(),
        "invalid_asset_status" => "Choose a valid status.".to_string(),
        "invalid_asset_vin" => "VIN or serial is invalid.".to_string(),
        "invalid_asset_plate" => "Plate is invalid.".to_string(),
        "invalid_asset_assignment_type" => "Choose a valid assignment type.".to_string(),
        "asset_assignment_maintenance_hold" => "Maintenance hold blocks assignment.".to_string(),
        "asset_assignment_compliance_hold" => "Compliance hold blocks assignment.".to_string(),
        "asset_assignment_dispatch_hold" => "Dispatch hold blocks assignment.".to_string(),
        "asset_assignment_status_blocked" => "Asset status blocks assignment.".to_string(),
        "asset_retired" => "Retired assets cannot be assigned.".to_string(),
        "asset_retirement_restore_admin_required" => "Permission denied.".to_string(),
        _ => error
            .message
            .as_deref()
            .map(str::trim)
            .filter(|message| asset_safe_error_message(message))
            .map(ToString::to_string)
            .unwrap_or_else(|| fallback.to_string()),
    }
}

fn asset_safe_error_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    !message.is_empty()
        && message.len() <= 120
        && !lower.contains("stack")
        && !lower.contains("sql")
        && !lower.contains("token")
        && !lower.contains("secret")
        && !lower.contains("password")
        && !lower.contains("database_url")
}

fn asset_inspector_view(
    asset: AssetRow,
    detail: Option<AssetDetailResponse>,
    detail_state: AssetShellState,
    permissions: Vec<String>,
) -> View {
    let detail =
        detail.and_then(|detail| (detail.profile.id.trim() == asset.id.trim()).then_some(detail));
    let sections = asset_inspector_sections(&asset, detail.as_ref(), &permissions, &detail_state);

    view! {
        <div
            class="asset-profile-inspector asset-inspector-sections"
            data-selected-id=asset.id.clone()
            data-detail-route=asset_detail_route(&asset.id)
        >
            <h2>{asset.unit_number.clone()}</h2>
            {asset_inspector_state_notice(&detail_state)}
            {sections.into_iter().map(|(title, rows)| asset_inspector_section(title, rows)).collect_view()}
            <nav class="carrier-profile-links" aria-label="Asset profile links">
                {asset_profile_links(&asset, &permissions).into_iter().map(|(label, href)| view! {
                    <a href=href>{label}</a>
                }).collect_view()}
            </nav>
        </div>
    }
    .into_view()
}

fn asset_inspector_state_notice(state: &AssetShellState) -> View {
    match state {
        AssetShellState::Loading => {
            view! { <p class="form-feedback">"Loading detail..."</p> }.into_view()
        }
        AssetShellState::Error(message) => {
            view! { <p class="form-feedback">{message.clone()}</p> }.into_view()
        }
        AssetShellState::PermissionDenied => {
            view! { <p class="form-feedback">"Detail permission denied."</p> }.into_view()
        }
        AssetShellState::Empty => {
            view! { <p class="form-feedback">"Detail unavailable."</p> }.into_view()
        }
        AssetShellState::Ready => view! {}.into_view(),
    }
}

fn asset_inspector_section(title: &'static str, rows: Vec<(String, String)>) -> View {
    view! {
        <section class="asset-inspector-section" data-section=title>
            <h3>{title}</h3>
            <dl class="detail-list">
                {rows.into_iter().map(|(label, value)| view! {
                    <>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </>
                }).collect_view()}
            </dl>
        </section>
    }
    .into_view()
}

fn asset_inspector_sections(
    asset: &AssetRow,
    detail: Option<&AssetDetailResponse>,
    permissions: &[String],
    detail_state: &AssetShellState,
) -> Vec<(&'static str, Vec<(String, String)>)> {
    ASSET_INSPECTOR_SECTIONS
        .iter()
        .copied()
        .map(|section| {
            let rows = match section {
                "Profile" => detail
                    .map(|detail| asset_profile_record_rows(&detail.profile, permissions))
                    .unwrap_or_else(|| asset_profile_rows(asset, permissions)),
                "Availability" => detail
                    .map(|detail| asset_availability_rows(&detail.availability))
                    .unwrap_or_else(|| asset_availability_rows_from_asset(asset)),
                "Assignments" => detail
                    .map(asset_assignment_summary_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Maintenance" => detail
                    .map(asset_maintenance_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Compliance" => detail
                    .map(asset_compliance_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Documents" => detail
                    .map(asset_document_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Telematics" => detail
                    .map(asset_telematics_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Utilization" => detail
                    .map(asset_utilization_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Loads" => detail
                    .map(asset_load_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Activity" => detail
                    .map(asset_activity_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Audit" => detail
                    .map(asset_audit_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                _ => asset_pending_detail_rows(detail_state),
            };
            (section, rows)
        })
        .collect()
}

fn asset_pending_detail_rows(state: &AssetShellState) -> Vec<(String, String)> {
    vec![("State".to_string(), asset_shell_state_label(state))]
}

fn asset_profile_record_rows(
    profile: &AssetProfileRecord,
    permissions: &[String],
) -> Vec<(String, String)> {
    let can_view_sensitive = asset_has_permission(permissions, "assets.sensitive")
        || asset_has_permission(permissions, "assets.admin")
        || asset_has_permission(permissions, "search.admin");
    let sensitive = |value: Option<String>| {
        if can_view_sensitive {
            asset_cell(value)
        } else {
            "Restricted".to_string()
        }
    };

    vec![
        (
            "Unit".to_string(),
            asset_cell(Some(profile.unit_number.clone())),
        ),
        (
            "VIN / Serial".to_string(),
            asset_cell(profile.vin_or_serial.clone()),
        ),
        ("Plate".to_string(), asset_cell(profile.plate.clone())),
        (
            "Plate state".to_string(),
            asset_cell(profile.plate_state.clone()),
        ),
        ("Make".to_string(), asset_cell(profile.make.clone())),
        ("Model".to_string(), asset_cell(profile.model.clone())),
        ("Year".to_string(), asset_cell(profile.year.clone())),
        ("Type".to_string(), asset_cell(profile.asset_type.clone())),
        (
            "Equipment class".to_string(),
            asset_cell(profile.equipment_class.clone()),
        ),
        (
            "Dimensions".to_string(),
            asset_cell(profile.dimensions.clone()),
        ),
        (
            "Length inches".to_string(),
            asset_i32_cell(profile.length_inches),
        ),
        (
            "Weight capacity".to_string(),
            asset_cell(profile.weight_capacity.clone()),
        ),
        (
            "Capabilities".to_string(),
            asset_cell(profile.capabilities.clone()),
        ),
        (
            "Ownership type".to_string(),
            asset_cell(profile.ownership_type.clone()),
        ),
        ("Owner".to_string(), asset_cell(profile.owner.clone())),
        ("Lessor".to_string(), sensitive(profile.lessor.clone())),
        (
            "Lease start".to_string(),
            asset_cell(profile.lease_start.clone()),
        ),
        (
            "Lease end".to_string(),
            asset_cell(profile.lease_end.clone()),
        ),
        ("Terminal".to_string(), asset_cell(profile.terminal.clone())),
        (
            "Home base".to_string(),
            asset_cell(profile.home_base.clone()),
        ),
        ("Yard".to_string(), asset_cell(profile.yard.clone())),
        (
            "Region".to_string(),
            asset_cell(profile.operating_region.clone()),
        ),
        (
            "Ownership notes".to_string(),
            asset_cell(profile.ownership_notes.clone()),
        ),
        (
            "Ownership cost".to_string(),
            sensitive(profile.ownership_cost.clone()),
        ),
        (
            "Setup blockers".to_string(),
            asset_cell(profile.setup_blockers.clone()),
        ),
        (
            "Updated".to_string(),
            asset_cell(profile.updated_at.clone()),
        ),
    ]
}

fn asset_availability_rows(availability: &AssetDetailAvailability) -> Vec<(String, String)> {
    vec![
        (
            "Status".to_string(),
            asset_cell(availability.status.clone()),
        ),
        (
            "Available now".to_string(),
            asset_bool_cell(availability.available_now, "Yes", "No"),
        ),
        (
            "Available after".to_string(),
            asset_cell(availability.available_after.clone()),
        ),
        (
            "Current load".to_string(),
            asset_cell(availability.current_load.clone()),
        ),
        (
            "Next planned load".to_string(),
            asset_cell(availability.next_planned_load.clone()),
        ),
        (
            "Maintenance hold".to_string(),
            asset_bool_cell(availability.maintenance_hold, "Yes", "No"),
        ),
        (
            "Compliance hold".to_string(),
            asset_bool_cell(availability.compliance_hold, "Yes", "No"),
        ),
        (
            "Dispatch hold".to_string(),
            asset_bool_cell(availability.dispatch_hold, "Yes", "No"),
        ),
        (
            "Dispatch blocked".to_string(),
            asset_bool_cell(availability.dispatch_blocked, "Yes", "No"),
        ),
        (
            "Out-of-service reason".to_string(),
            asset_cell(availability.out_of_service_reason.clone()),
        ),
        (
            "Location confidence".to_string(),
            asset_cell(availability.location_confidence.clone()),
        ),
        (
            "Current location".to_string(),
            asset_cell(availability.current_location.clone()),
        ),
        (
            "Last known location".to_string(),
            asset_cell(availability.last_known_location.clone()),
        ),
    ]
}

fn asset_availability_rows_from_asset(asset: &AssetRow) -> Vec<(String, String)> {
    vec![
        ("Status".to_string(), asset_cell(asset.status.clone())),
        (
            "Available now".to_string(),
            asset_bool_cell(asset.available_now, "Yes", "No"),
        ),
        (
            "Available after".to_string(),
            asset_cell(asset.available_after.clone()),
        ),
        (
            "Current load".to_string(),
            asset_cell(asset.current_load.clone()),
        ),
        (
            "Next planned load".to_string(),
            asset_cell(asset.next_planned_load.clone()),
        ),
        ("Availability holds".to_string(), asset_hold_cell(asset)),
        (
            "Out-of-service reason".to_string(),
            asset_cell(asset.out_of_service_reason.clone()),
        ),
        (
            "Location confidence".to_string(),
            asset_cell(asset.location_confidence.clone()),
        ),
        (
            "Current location".to_string(),
            asset_cell(asset.current_location.clone()),
        ),
        (
            "Last known location".to_string(),
            asset_cell(asset.last_known_location.clone()),
        ),
    ]
}

fn asset_assignment_summary_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let mut rows = vec![(
        "Assignments shown".to_string(),
        format!(
            "{} of {}",
            detail.assignments.len(),
            detail.section_limits.assignments
        ),
    )];

    if detail.assignments.is_empty() {
        rows.push(("Latest".to_string(), "None".to_string()));
    } else {
        rows.extend(detail.assignments.iter().take(5).map(|assignment| {
            (
                format!(
                    "{} {}",
                    asset_cell(Some(assignment.assignment_type.clone())),
                    asset_cell(assignment.assigned_at.clone())
                ),
                format!(
                    "{} / {}",
                    asset_assignment_target(assignment),
                    asset_cell(assignment.status.clone())
                ),
            )
        }));
    }

    rows
}

fn asset_maintenance_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    detail
        .maintenance
        .as_ref()
        .map(asset_maintenance_rows)
        .unwrap_or_else(|| vec![("State".to_string(), "No maintenance summary".to_string())])
}

fn asset_compliance_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(summary) = detail.compliance.as_ref() else {
        return vec![("State".to_string(), "No compliance summary".to_string())];
    };

    vec![
        (
            "Compliance status".to_string(),
            asset_cell(summary.compliance_status.clone()),
        ),
        (
            "Registration".to_string(),
            format!(
                "{} / {}",
                asset_cell(summary.registration_status.clone()),
                asset_cell(summary.registration_expires_at.clone())
            ),
        ),
        (
            "Annual inspection".to_string(),
            format!(
                "{} / {}",
                asset_cell(summary.annual_inspection_status.clone()),
                asset_cell(summary.annual_inspection_expires_at.clone())
            ),
        ),
        (
            "Insurance".to_string(),
            format!(
                "{} / {}",
                asset_cell(summary.insurance_status.clone()),
                asset_cell(summary.insurance_expires_at.clone())
            ),
        ),
        (
            "IFTA".to_string(),
            format!(
                "{} / {}",
                asset_cell(summary.ifta_status.clone()),
                asset_cell(summary.ifta_expires_at.clone())
            ),
        ),
        (
            "Permits".to_string(),
            format!(
                "{} / {}",
                asset_cell(summary.permits_status.clone()),
                asset_cell(summary.permits_expires_at.clone())
            ),
        ),
        (
            "Hazmat cert".to_string(),
            format!(
                "{} / {}",
                asset_cell(summary.hazmat_cert_status.clone()),
                asset_cell(summary.hazmat_cert_expires_at.clone())
            ),
        ),
        (
            "Expired items".to_string(),
            asset_i32_cell(summary.expired_items),
        ),
        (
            "Expiring items".to_string(),
            asset_i32_cell(summary.expiring_items),
        ),
        (
            "Compliance due".to_string(),
            asset_bool_cell(summary.compliance_due, "Yes", "No"),
        ),
        (
            "Compliance expired".to_string(),
            asset_bool_cell(summary.compliance_expired, "Yes", "No"),
        ),
        (
            "Hold reason".to_string(),
            asset_cell(summary.compliance_hold_reason.clone()),
        ),
        (
            "Updated".to_string(),
            asset_cell(summary.updated_at.clone()),
        ),
    ]
}

fn asset_document_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let mut rows = vec![
        (
            "Documents shown".to_string(),
            format!(
                "{} of {}",
                detail.documents.len(),
                detail.section_limits.documents
            ),
        ),
        (
            "Restricted".to_string(),
            asset_bool_cell(Some(detail.documents_restricted), "Yes", "No"),
        ),
    ];

    if detail.documents.is_empty() {
        rows.push(("Latest".to_string(), "None".to_string()));
    } else {
        rows.extend(detail.documents.iter().take(5).map(|document| {
            (
                asset_cell(Some(document.document_label.clone())),
                format!(
                    "{} / {} / {}",
                    asset_cell(Some(document.status.clone())),
                    asset_cell(Some(document.virus_scan_status.clone())),
                    asset_cell(Some(document.uploaded_at.clone()))
                ),
            )
        }));
    }

    rows
}

fn asset_telematics_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let mut rows = vec![(
        "Restricted".to_string(),
        asset_bool_cell(Some(detail.telematics_restricted), "Yes", "No"),
    )];

    if let Some(provider) = detail.tracking_provider.as_ref() {
        let provider = &provider.profile;
        rows.extend([
            (
                "Provider".to_string(),
                asset_cell(Some(provider.provider_key.clone())),
            ),
            (
                "Provider status".to_string(),
                asset_cell(Some(provider.provider_status.clone())),
            ),
            ("Device".to_string(), asset_cell(provider.device_id.clone())),
            (
                "Signal".to_string(),
                asset_cell(Some(provider.signal_health.clone())),
            ),
            (
                "Last sync".to_string(),
                asset_cell(provider.last_sync_at.clone()),
            ),
        ]);
    } else {
        rows.push(("Provider".to_string(), "Not configured".to_string()));
    }

    if let Some(telematics) = detail.telematics.as_ref() {
        let telematics = &telematics.telematics;
        rows.extend([
            (
                "Ping freshness".to_string(),
                asset_cell(Some(telematics.ping_freshness.clone())),
            ),
            (
                "Last ping".to_string(),
                asset_cell(telematics.last_ping_at.clone()),
            ),
            (
                "Location".to_string(),
                asset_cell(telematics.location_label.clone()),
            ),
            (
                "Precise location".to_string(),
                if telematics.precise_location_restricted {
                    "Restricted".to_string()
                } else {
                    asset_lat_lon_cell(telematics.latitude, telematics.longitude)
                },
            ),
            (
                "Odometer".to_string(),
                asset_i64_cell(telematics.odometer_miles),
            ),
            (
                "Engine hours".to_string(),
                asset_i64_cell(telematics.engine_hours),
            ),
            (
                "Reefer temp".to_string(),
                asset_f64_cell(telematics.reefer_temperature_f),
            ),
            (
                "Fuel".to_string(),
                asset_f64_cell(telematics.fuel_level_percent),
            ),
            (
                "Updated".to_string(),
                asset_cell(telematics.updated_at.clone()),
            ),
        ]);
    }

    rows
}

fn asset_utilization_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(utilization) = detail
        .utilization
        .as_ref()
        .map(|payload| &payload.utilization)
    else {
        return vec![("State".to_string(), "No utilization summary".to_string())];
    };

    vec![
        (
            "Loads completed".to_string(),
            utilization.loads_completed.to_string(),
        ),
        (
            "Total miles".to_string(),
            utilization.total_miles.to_string(),
        ),
        (
            "Loaded miles".to_string(),
            utilization.loaded_miles.to_string(),
        ),
        (
            "Empty miles".to_string(),
            utilization.empty_miles.to_string(),
        ),
        (
            "Dwell minutes".to_string(),
            utilization.dwell_minutes.to_string(),
        ),
        (
            "Maintenance downtime".to_string(),
            utilization.maintenance_downtime_minutes.to_string(),
        ),
        (
            "Utilization".to_string(),
            format!("{:.1}%", utilization.utilization_percentage),
        ),
        (
            "Last active".to_string(),
            asset_cell(utilization.last_active_at.clone()),
        ),
        (
            "Financials".to_string(),
            if utilization.financials_restricted {
                "Restricted".to_string()
            } else {
                format!(
                    "Revenue {} / Margin {} / Cost {}",
                    asset_money_cell(utilization.revenue_amount),
                    asset_money_cell(utilization.margin_amount),
                    asset_money_cell(utilization.operating_cost_amount)
                )
            },
        ),
        (
            "Updated".to_string(),
            asset_cell(utilization.updated_at.clone()),
        ),
    ]
}

fn asset_load_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let mut rows = vec![(
        "Loads shown".to_string(),
        format!(
            "{} of {}",
            detail.load_history.loads.len(),
            detail.section_limits.load_history
        ),
    )];

    if detail.load_history.loads.is_empty() {
        rows.push(("Latest".to_string(), "None".to_string()));
    } else {
        rows.extend(detail.load_history.loads.iter().take(5).map(|load| {
            (
                asset_cell(
                    load.load_number
                        .clone()
                        .or_else(|| Some(load.load_id.clone())),
                ),
                format!(
                    "{} / {} / {}",
                    asset_cell(load.lane.clone()),
                    asset_cell(load.status.clone()),
                    asset_cell(load.assigned_at.clone())
                ),
            )
        }));
    }

    rows
}

fn asset_activity_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let mut rows = vec![(
        "Location events shown".to_string(),
        format!(
            "{} of {}",
            detail.location_history.locations.len(),
            detail.section_limits.location_history
        ),
    )];

    if detail.location_history.locations.is_empty() {
        rows.push(("Latest".to_string(), "None".to_string()));
    } else {
        rows.extend(
            detail
                .location_history
                .locations
                .iter()
                .take(5)
                .map(|event| {
                    (
                        asset_cell(Some(event.location_timestamp.clone())),
                        format!(
                            "{} / {} / {}",
                            asset_cell(Some(event.location_label.clone())),
                            asset_cell(Some(event.confidence.clone())),
                            if event.precise_location_restricted {
                                "Restricted".to_string()
                            } else {
                                asset_lat_lon_cell(event.latitude, event.longitude)
                            }
                        ),
                    )
                }),
        );
    }

    if let Some(risk) = detail.risk_summary.as_ref() {
        rows.push(("Risk score".to_string(), risk.risk_score.to_string()));
        rows.push((
            "Risk flags".to_string(),
            if risk.risk_flags.is_empty() {
                "None".to_string()
            } else {
                risk.risk_flags
                    .iter()
                    .take(5)
                    .map(|flag| format!("{}: {}", flag.severity, flag.label))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        ));
    }

    rows
}

fn asset_audit_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    vec![
        (
            "Recent events".to_string(),
            detail.audit_summary.recent_event_count.to_string(),
        ),
        (
            "Last event".to_string(),
            asset_cell(detail.audit_summary.last_event_at.clone()),
        ),
        (
            "Operations".to_string(),
            if detail.audit_summary.operations.is_empty() {
                "None".to_string()
            } else {
                detail.audit_summary.operations.join(", ")
            },
        ),
        (
            "Bounded by".to_string(),
            detail.audit_summary.bounded_by.to_string(),
        ),
        (
            "Audit route".to_string(),
            asset_cell(Some(detail.audit_summary.audit_route.clone())),
        ),
    ]
}

fn asset_inspector_section_titles() -> &'static [&'static str] {
    ASSET_INSPECTOR_SECTIONS
}

fn asset_profile_rows(asset: &AssetRow, permissions: &[String]) -> Vec<(String, String)> {
    let can_view_sensitive = asset_has_permission(permissions, "assets.sensitive")
        || asset_has_permission(permissions, "assets.admin")
        || asset_has_permission(permissions, "search.admin");
    let sensitive = |value: Option<String>| {
        if can_view_sensitive {
            asset_cell(value)
        } else {
            "Restricted".to_string()
        }
    };

    vec![
        ("Unit".to_string(), asset.unit_number.clone()),
        (
            "VIN / Serial".to_string(),
            asset_cell(asset.vin_or_serial.clone()),
        ),
        ("Plate".to_string(), asset_cell(asset.plate.clone())),
        (
            "Plate state".to_string(),
            asset_cell(asset.plate_state.clone()),
        ),
        ("Make".to_string(), asset_cell(asset.make.clone())),
        ("Model".to_string(), asset_cell(asset.model.clone())),
        ("Year".to_string(), asset_cell(asset.year.clone())),
        ("Type".to_string(), asset_cell(asset.asset_type.clone())),
        (
            "Equipment class".to_string(),
            asset_cell(asset.equipment_class.clone()),
        ),
        (
            "Dimensions".to_string(),
            asset_cell(asset.dimensions.clone()),
        ),
        (
            "Weight capacity".to_string(),
            asset_cell(asset.weight_capacity.clone()),
        ),
        (
            "Capabilities".to_string(),
            asset_cell(asset.capabilities.clone()),
        ),
        (
            "Ownership type".to_string(),
            asset_cell(asset.ownership_type.clone()),
        ),
        ("Owner".to_string(), asset_cell(asset.owner.clone())),
        ("Lessor".to_string(), sensitive(asset.lessor.clone())),
        (
            "Lease start".to_string(),
            asset_cell(asset.lease_start.clone()),
        ),
        ("Lease end".to_string(), asset_cell(asset.lease_end.clone())),
        ("Terminal".to_string(), asset_cell(asset.terminal.clone())),
        ("Home base".to_string(), asset_cell(asset.home_base.clone())),
        ("Yard".to_string(), asset_cell(asset.yard.clone())),
        (
            "Operating region".to_string(),
            asset_cell(asset.operating_region.clone()),
        ),
        (
            "Available now".to_string(),
            asset_bool_cell(asset.available_now, "Yes", "No"),
        ),
        (
            "Available after".to_string(),
            asset_cell(asset.available_after.clone()),
        ),
        ("Status".to_string(), asset_cell(asset.status.clone())),
        (
            "Current load".to_string(),
            asset_cell(asset.current_load.clone()),
        ),
        (
            "Next planned load".to_string(),
            asset_cell(asset.next_planned_load.clone()),
        ),
        ("Availability holds".to_string(), asset_hold_cell(asset)),
        (
            "Out-of-service reason".to_string(),
            asset_cell(asset.out_of_service_reason.clone()),
        ),
        (
            "Location confidence".to_string(),
            asset_cell(asset.location_confidence.clone()),
        ),
        (
            "Last known location".to_string(),
            asset_cell(asset.last_known_location.clone()),
        ),
        (
            "Current location".to_string(),
            asset_cell(asset.current_location.clone()),
        ),
        (
            "Ownership notes".to_string(),
            asset_cell(asset.ownership_notes.clone()),
        ),
        (
            "Ownership cost".to_string(),
            sensitive(asset.ownership_cost.clone()),
        ),
        (
            "Setup blockers".to_string(),
            asset_cell(asset.setup_blockers.clone()),
        ),
    ]
}

fn asset_profile_links(asset: &AssetRow, permissions: &[String]) -> Vec<(String, String)> {
    let id = urlencoding::encode(asset.id.as_str()).to_string();
    let mut links = vec![
        ("Loads".to_string(), format!("/loads?asset={id}")),
        (
            "Setup".to_string(),
            format!("/assets/{id}/setup-completeness"),
        ),
    ];
    if asset_can_document(permissions) {
        links.push(("Documents".to_string(), format!("/documents?asset={id}")));
    }
    if asset_can_maintenance(permissions) {
        links.push((
            "Maintenance".to_string(),
            format!("/assets/{id}/maintenance"),
        ));
    }
    if asset_can_compliance(permissions) {
        links.push(("Compliance".to_string(), format!("/assets/{id}/compliance")));
    }
    if asset_can_telematics(permissions) {
        links.push(("Tracking".to_string(), format!("/tracking?asset={id}")));
    }
    if asset_can_assign(permissions) {
        links.push((
            "Assignments".to_string(),
            format!("/assets/{id}/assignments"),
        ));
    }
    if asset_can_admin(permissions) {
        links.push(("Audit".to_string(), format!("/assets/{id}/audit")));
    }
    links
}

fn asset_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions
        .iter()
        .any(|candidate| candidate.trim().eq_ignore_ascii_case(permission))
}

fn asset_has_any_permission(permissions: &[String], permission: &str, aliases: &[&str]) -> bool {
    asset_can_admin(permissions)
        || asset_has_permission(permissions, permission)
        || aliases
            .iter()
            .any(|alias| asset_has_permission(permissions, alias))
}

fn asset_can_admin(permissions: &[String]) -> bool {
    asset_has_permission(permissions, "assets.admin")
        || asset_has_permission(permissions, "search.admin")
}

fn asset_can_create(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.create", &["search.network"])
}

fn asset_can_export(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.export", &["search.network"])
}

fn asset_can_read(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.read", &["search.network"])
}

fn asset_can_assign(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.assign", &["search.network"])
}

fn asset_can_maintenance(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.maintenance", &["search.network"])
}

fn asset_can_compliance(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.compliance", &["search.network"])
}

fn asset_can_document(permissions: &[String]) -> bool {
    asset_has_any_permission(
        permissions,
        "assets.document",
        &["search.documents", "search.network"],
    )
}

fn asset_can_telematics(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.telematics", &["search.network"])
}

fn asset_list_route() -> &'static str {
    ASSET_LIST_ROUTE
}

fn asset_create_route() -> &'static str {
    "/api/assets"
}

fn asset_idempotency_key(action: &str) -> String {
    let timestamp = js_sys::Date::now() as u64;
    let nonce = (js_sys::Math::random() * 1_000_000_000.0) as u64;
    format!("assets:{action}:{timestamp}:{nonce}")
}

fn asset_detail_route(asset_id: &str) -> String {
    format!("/api/assets/{}", urlencoding::encode(asset_id.trim()))
}

fn asset_create_mode_url() -> &'static str {
    "/assets?mode=create"
}

fn asset_create_success_url(asset_id: &str) -> String {
    let asset_id = asset_id.trim();
    if asset_id.is_empty() {
        "/assets".to_string()
    } else {
        format!("/assets?selected_id={}", urlencoding::encode(asset_id))
    }
}

fn asset_export_route(filters: &AssetFilters) -> String {
    let mut export_filters = filters.clone();
    if export_filters.limit == 0 {
        export_filters.limit = 25;
    }
    asset_filtered_list_route(&export_filters).replacen("/api/assets?", "/api/assets/export?", 1)
}

fn asset_create_validation_error(draft: &AssetCreateDraft) -> Option<String> {
    if draft.unit_number.trim().is_empty() {
        return Some("Unit number is required.".to_string());
    }
    if draft.asset_type.trim().is_empty() {
        return Some("Asset type is required.".to_string());
    }
    if draft.status.trim().is_empty() {
        return Some("Status is required.".to_string());
    }
    if draft.ownership_type.trim().is_empty() {
        return Some("Ownership type is required.".to_string());
    }
    if draft.equipment_class.trim().is_empty() {
        return Some("Equipment class is required.".to_string());
    }
    if draft.terminal.trim().is_empty() && draft.owner.trim().is_empty() {
        return Some("Terminal or owner is required.".to_string());
    }

    None
}

fn asset_create_flag(draft: &AssetCreateDraft, key: &str) -> bool {
    match key {
        "available_now" => draft.available_now,
        "maintenance_hold" => draft.maintenance_hold,
        "compliance_hold" => draft.compliance_hold,
        "dispatch_hold" => draft.dispatch_hold,
        _ => false,
    }
}

fn asset_set_create_flag(draft: &mut AssetCreateDraft, key: &str, value: bool) {
    match key {
        "available_now" => draft.available_now = value,
        "maintenance_hold" => draft.maintenance_hold = value,
        "compliance_hold" => draft.compliance_hold = value,
        "dispatch_hold" => draft.dispatch_hold = value,
        _ => {}
    }
}

fn asset_filtered_list_route(filters: &AssetFilters) -> String {
    let mut params = Vec::new();
    asset_push_param(&mut params, "limit", &filters.limit.to_string());
    if filters.cursor > 0 {
        asset_push_param(&mut params, "cursor", &filters.cursor.to_string());
    }
    if filters.sort != "unit_number_asc" {
        asset_push_param(&mut params, "sort", &filters.sort);
    }
    asset_push_param(&mut params, "asset_type", &filters.asset_type);
    asset_push_param(&mut params, "status", &filters.status);
    asset_push_param(&mut params, "equipment_type", &filters.equipment_type);
    asset_push_param(&mut params, "terminal", &filters.terminal);
    asset_push_param(&mut params, "operating_region", &filters.operating_region);
    asset_push_param(&mut params, "assigned_state", &filters.assigned_state);
    asset_push_param(&mut params, "maintenance_due", &filters.maintenance_due);
    asset_push_bool_param(
        &mut params,
        "expired_compliance",
        filters.expired_compliance,
    );
    asset_push_bool_param(&mut params, "reefer_capable", filters.reefer_capable);
    asset_push_bool_param(&mut params, "hazmat_capable", filters.hazmat_capable);
    asset_push_bool_param(&mut params, "available_now", filters.available_now);
    asset_push_bool_param(&mut params, "maintenance_hold", filters.maintenance_hold);
    asset_push_bool_param(&mut params, "compliance_hold", filters.compliance_hold);
    asset_push_bool_param(&mut params, "dispatch_hold", filters.dispatch_hold);
    asset_push_param(
        &mut params,
        "location_confidence",
        &filters.location_confidence,
    );
    asset_push_bool_param(&mut params, "out_of_service", filters.out_of_service);
    asset_push_bool_param(&mut params, "retired", filters.retired);
    format!("/api/assets?{}", params.join("&"))
}

fn asset_filters_from_query(query: &str) -> AssetFilters {
    let value = |key: &str| asset_query_value(query, key);
    AssetFilters {
        q: value("q"),
        asset_type: value("asset_type"),
        status: value("status"),
        equipment_type: value("equipment_type"),
        terminal: value("terminal"),
        operating_region: value("operating_region"),
        assigned_state: value("assigned_state"),
        maintenance_due: value("maintenance_due"),
        expired_compliance: asset_query_bool(query, "expired_compliance"),
        reefer_capable: asset_query_bool(query, "reefer_capable"),
        hazmat_capable: asset_query_bool(query, "hazmat_capable"),
        available_now: asset_query_bool(query, "available_now"),
        maintenance_hold: asset_query_bool(query, "maintenance_hold"),
        compliance_hold: asset_query_bool(query, "compliance_hold"),
        dispatch_hold: asset_query_bool(query, "dispatch_hold"),
        location_confidence: value("location_confidence"),
        out_of_service: asset_query_bool(query, "out_of_service"),
        retired: asset_query_bool(query, "retired"),
        risk: value("risk"),
        selected_id: value("selected_id"),
        sort: asset_sort_key(&value("sort")),
        limit: asset_bounded_limit(&value("limit")),
        cursor: asset_bounded_cursor(&value("cursor")),
    }
}

fn asset_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut filters = asset_filters_from_query(query);
    match key {
        "q" => filters.q = value.trim().to_string(),
        "asset_type" => filters.asset_type = value.trim().to_string(),
        "status" => filters.status = value.trim().to_string(),
        "equipment_type" => filters.equipment_type = value.trim().to_string(),
        "terminal" => filters.terminal = value.trim().to_string(),
        "operating_region" => filters.operating_region = value.trim().to_string(),
        "assigned_state" => filters.assigned_state = value.trim().to_string(),
        "maintenance_due" => filters.maintenance_due = value.trim().to_string(),
        "expired_compliance" => filters.expired_compliance = asset_bool_value(value),
        "reefer_capable" => filters.reefer_capable = asset_bool_value(value),
        "hazmat_capable" => filters.hazmat_capable = asset_bool_value(value),
        "available_now" => filters.available_now = asset_bool_value(value),
        "maintenance_hold" => filters.maintenance_hold = asset_bool_value(value),
        "compliance_hold" => filters.compliance_hold = asset_bool_value(value),
        "dispatch_hold" => filters.dispatch_hold = asset_bool_value(value),
        "location_confidence" => filters.location_confidence = value.trim().to_string(),
        "out_of_service" => filters.out_of_service = asset_bool_value(value),
        "retired" => filters.retired = asset_bool_value(value),
        "risk" => filters.risk = value.trim().to_string(),
        "selected_id" => filters.selected_id = value.trim().to_string(),
        "sort" => {
            filters.sort = asset_sort_key(value);
            filters.cursor = 0;
        }
        "limit" => {
            filters.limit = asset_bounded_limit(value);
            filters.cursor = 0;
        }
        "cursor" => filters.cursor = asset_bounded_cursor(value),
        _ => {}
    }
    if key != "cursor" && key != "selected_id" {
        filters.cursor = 0;
    }
    asset_browser_url(&filters)
}

fn asset_pagination_url(query: &str, cursor: usize) -> String {
    let mut filters = asset_filters_from_query(query);
    filters.cursor = asset_bounded_cursor(&cursor.to_string());
    asset_browser_url(&filters)
}

fn asset_filters_clear_url(query: &str) -> String {
    let selected_id = asset_filters_from_query(query).selected_id;
    let filters = AssetFilters {
        selected_id,
        ..AssetFilters::default()
    };
    asset_browser_url(&filters)
}

fn asset_browser_url(filters: &AssetFilters) -> String {
    let mut params = Vec::new();
    asset_push_param(&mut params, "q", &filters.q);
    asset_push_param(&mut params, "asset_type", &filters.asset_type);
    asset_push_param(&mut params, "status", &filters.status);
    asset_push_param(&mut params, "equipment_type", &filters.equipment_type);
    asset_push_param(&mut params, "terminal", &filters.terminal);
    asset_push_param(&mut params, "operating_region", &filters.operating_region);
    asset_push_param(&mut params, "assigned_state", &filters.assigned_state);
    asset_push_param(&mut params, "maintenance_due", &filters.maintenance_due);
    asset_push_bool_param(
        &mut params,
        "expired_compliance",
        filters.expired_compliance,
    );
    asset_push_bool_param(&mut params, "reefer_capable", filters.reefer_capable);
    asset_push_bool_param(&mut params, "hazmat_capable", filters.hazmat_capable);
    asset_push_bool_param(&mut params, "available_now", filters.available_now);
    asset_push_bool_param(&mut params, "maintenance_hold", filters.maintenance_hold);
    asset_push_bool_param(&mut params, "compliance_hold", filters.compliance_hold);
    asset_push_bool_param(&mut params, "dispatch_hold", filters.dispatch_hold);
    asset_push_param(
        &mut params,
        "location_confidence",
        &filters.location_confidence,
    );
    asset_push_bool_param(&mut params, "out_of_service", filters.out_of_service);
    asset_push_bool_param(&mut params, "retired", filters.retired);
    asset_push_param(&mut params, "risk", &filters.risk);
    if !filters.sort.is_empty() && filters.sort != "unit_number_asc" {
        asset_push_param(&mut params, "sort", &filters.sort);
    }
    if filters.limit != 0 && filters.limit != 25 {
        asset_push_param(&mut params, "limit", &filters.limit.to_string());
    }
    if filters.cursor != 0 {
        asset_push_param(&mut params, "cursor", &filters.cursor.to_string());
    }
    asset_push_param(&mut params, "selected_id", &filters.selected_id);
    if params.is_empty() {
        "/assets".to_string()
    } else {
        format!("/assets?{}", params.join("&"))
    }
}

fn asset_filter_flag(filters: &AssetFilters, key: &str) -> bool {
    match key {
        "expired_compliance" => filters.expired_compliance,
        "reefer_capable" => filters.reefer_capable,
        "hazmat_capable" => filters.hazmat_capable,
        "available_now" => filters.available_now,
        "maintenance_hold" => filters.maintenance_hold,
        "compliance_hold" => filters.compliance_hold,
        "dispatch_hold" => filters.dispatch_hold,
        "out_of_service" => filters.out_of_service,
        "retired" => filters.retired,
        _ => false,
    }
}

fn asset_push_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push(format!("{key}={}", urlencoding::encode(value)));
    }
}

fn asset_push_bool_param(params: &mut Vec<String>, key: &str, value: bool) {
    if value {
        params.push(format!("{key}=true"));
    }
}

fn asset_query_value(query: &str, key: &str) -> String {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(pair_key, pair_value)| {
            (pair_key == key).then(|| {
                urlencoding::decode(pair_value)
                    .map(|value| value.trim().to_string())
                    .unwrap_or_default()
            })
        })
        .unwrap_or_default()
}

fn asset_query_bool(query: &str, key: &str) -> bool {
    asset_bool_value(&asset_query_value(query, key))
}

fn asset_bool_value(value: &str) -> bool {
    matches!(value.trim(), "true" | "1" | "yes" | "on")
}

fn asset_bounded_limit(value: &str) -> usize {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .map(|limit| limit.clamp(1, 100))
        .unwrap_or(25)
}

fn asset_bounded_cursor(value: &str) -> usize {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .map(|cursor| cursor.min(10_000))
        .unwrap_or_default()
}

fn asset_sort_key(value: &str) -> String {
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

fn asset_visible_rows(rows: &[AssetRow], filters: &AssetFilters) -> Vec<AssetRow> {
    let mut rows = rows
        .iter()
        .filter(|asset| asset_matches_command_bar(asset, filters))
        .cloned()
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        let ordering = match filters.sort.as_str() {
            "unit_number_asc" | "unit_number_desc" => left.unit_number.cmp(&right.unit_number),
            "status_asc" | "status_desc" => {
                asset_sort_value(&left.status).cmp(&asset_sort_value(&right.status))
            }
            "asset_type_asc" | "asset_type_desc" => {
                asset_sort_value(&left.asset_type).cmp(&asset_sort_value(&right.asset_type))
            }
            "terminal_asc" | "terminal_desc" => {
                asset_sort_value(&left.terminal).cmp(&asset_sort_value(&right.terminal))
            }
            "maintenance_due_asc" | "maintenance_due_desc" => {
                asset_sort_value(&left.maintenance_due)
                    .cmp(&asset_sort_value(&right.maintenance_due))
            }
            "inspection_date_asc" | "inspection_date_desc" => {
                asset_sort_value(&left.last_inspection)
                    .cmp(&asset_sort_value(&right.last_inspection))
            }
            "last_movement_asc" | "last_movement_desc" => {
                asset_sort_value(&left.last_movement).cmp(&asset_sort_value(&right.last_movement))
            }
            "owner_asc" | "owner_desc" => {
                asset_sort_value(&left.owner).cmp(&asset_sort_value(&right.owner))
            }
            "updated_asc" | "updated_desc" => {
                asset_sort_value(&left.updated_at).cmp(&asset_sort_value(&right.updated_at))
            }
            _ => left.unit_number.cmp(&right.unit_number),
        };
        let ordering = if filters.sort.ends_with("_desc") {
            ordering.reverse()
        } else {
            ordering
        };
        ordering.then_with(|| left.id.cmp(&right.id))
    });

    rows.into_iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .collect()
}

fn asset_matches_command_bar(asset: &AssetRow, filters: &AssetFilters) -> bool {
    let query = filters.q.trim().to_ascii_lowercase();
    let risk = filters.risk.trim().to_ascii_lowercase();
    (query.is_empty() || asset_search_blob(asset).contains(&query))
        && (risk.is_empty()
            || asset
                .risk_flags
                .as_deref()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .contains(&risk))
}

fn asset_search_blob(asset: &AssetRow) -> String {
    [
        Some(asset.id.as_str()),
        Some(asset.unit_number.as_str()),
        asset.asset_type.as_deref(),
        asset.status.as_deref(),
        asset.current_location.as_deref(),
        asset.assigned_driver.as_deref(),
        asset.assigned_carrier.as_deref(),
        asset.terminal.as_deref(),
        asset.home_base.as_deref(),
        asset.yard.as_deref(),
        asset.operating_region.as_deref(),
        asset.current_load.as_deref(),
        asset.next_planned_load.as_deref(),
        asset.location_confidence.as_deref(),
        asset.last_known_location.as_deref(),
        asset.equipment_type.as_deref(),
        asset.vin_or_serial.as_deref(),
        asset.plate.as_deref(),
        asset.compliance_flags.as_deref(),
        asset.maintenance_due.as_deref(),
        asset.last_inspection.as_deref(),
        asset.last_movement.as_deref(),
        asset.owner.as_deref(),
        asset.risk_flags.as_deref(),
        asset.setup_blockers.as_deref(),
        asset.plate_state.as_deref(),
        asset.make.as_deref(),
        asset.model.as_deref(),
        asset.year.as_deref(),
        asset.equipment_class.as_deref(),
        asset.dimensions.as_deref(),
        asset.weight_capacity.as_deref(),
        asset.capabilities.as_deref(),
        asset.ownership_type.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .to_ascii_lowercase()
}

fn asset_sort_value(value: &Option<String>) -> String {
    value
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn event_target_checked(event: &ev::Event) -> bool {
    event_target::<web_sys::HtmlInputElement>(event).checked()
}

fn asset_shell_state_label(state: &AssetShellState) -> String {
    match state {
        AssetShellState::Loading => "Loading assets".to_string(),
        AssetShellState::Empty => "No assets returned.".to_string(),
        AssetShellState::Ready => "Assets ready".to_string(),
        AssetShellState::Error(message) => message.clone(),
        AssetShellState::PermissionDenied => "Permission denied".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assets_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("assets.rs");
        let implementation = source
            .split("#[cfg(test)]")
            .next()
            .unwrap_or(source)
            .to_lowercase();

        assert_eq!(asset_list_route(), "/api/assets?limit=25");
        assert!(source.contains("No assets returned."));
        assert!(!implementation.contains("demo asset"));
        assert!(!implementation.contains("placeholder asset"));
    }

    #[test]
    fn assets_shell_covers_required_states() {
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Loading),
            "Loading assets"
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Empty),
            "No assets returned."
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::PermissionDenied),
            "Permission denied"
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Error("Assets unavailable".to_string())),
            "Assets unavailable"
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Ready),
            "Assets ready"
        );
    }

    #[test]
    fn asset_frontend_api_types_deserialize_backend_envelopes_with_default_arrays() {
        let list: AssetListResponse = serde_json::from_value(serde_json::json!({
            "assets": null
        }))
        .expect("asset list response should default null assets to empty");
        assert!(list.assets.is_empty());

        let detail: AssetDetailResponse = serde_json::from_value(serde_json::json!({
            "profile": {
                "id": "asset-100",
                "unit_number": "TRK-100",
                "asset_type": "tractor",
                "status": "available",
                "ownership_cost": null,
                "dispatch_blocked": false,
                "length_inches": 636,
                "reefer_capable": true
            },
            "availability": {
                "status": "available",
                "available_now": true,
                "current_load": null
            },
            "assignments": null,
            "maintenance": null,
            "compliance": {
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "compliance_status": "clear",
                "insurance_expires_at": null,
                "expired_items": 0
            },
            "documents": null,
            "documents_restricted": true,
            "tracking_provider": null,
            "telematics": {
                "telematics": {
                    "asset_id": "asset-100",
                    "unit_number": "TRK-100",
                    "ping_freshness": "current",
                    "latitude": null,
                    "longitude": null,
                    "precise_location_restricted": true,
                    "provider_state": "healthy",
                    "tracking_route": "/tracking?asset=TRK-100",
                    "loads_route": "/loads?asset=TRK-100"
                }
            },
            "telematics_restricted": false,
            "location_history": { "locations": null },
            "utilization": {
                "utilization": {
                    "asset_id": "asset-100",
                    "unit_number": "TRK-100",
                    "loads_completed": 12,
                    "total_miles": 1200,
                    "loaded_miles": 900,
                    "empty_miles": 300,
                    "dwell_minutes": 45,
                    "maintenance_downtime_minutes": 0,
                    "utilization_percentage": 82.5,
                    "revenue_amount": null,
                    "margin_amount": null,
                    "operating_cost_amount": null,
                    "financials_restricted": true,
                    "loads_route": "/loads?asset=TRK-100",
                    "maintenance_route": "/assets/asset-100/maintenance"
                }
            },
            "load_history": {
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "loads": null
            },
            "risk_summary": {
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "risk_flags": null,
                "risk_score": 0,
                "table_route": "/assets",
                "inspector_route": "/assets?selected_id=asset-100"
            },
            "audit_summary": {
                "recent_event_count": 0,
                "last_event_at": null,
                "operations": null,
                "audit_route": "/assets/asset-100/audit",
                "bounded_by": 10
            },
            "section_limits": {
                "assignments": 25,
                "documents": 25,
                "location_history": 25,
                "load_history": 25,
                "audit_events": 10
            }
        }))
        .expect("asset detail response should deserialize");

        assert_eq!(detail.profile.id, "asset-100");
        assert_eq!(detail.profile.ownership_cost, None);
        assert!(detail.assignments.is_empty());
        assert!(detail.documents.is_empty());
        assert!(detail.location_history.locations.is_empty());
        assert!(detail.load_history.loads.is_empty());
        assert_eq!(detail.compliance.unwrap().insurance_expires_at, None);
        assert_eq!(
            detail
                .telematics
                .unwrap()
                .telematics
                .precise_location_restricted,
            true
        );
        assert!(detail.risk_summary.unwrap().risk_flags.is_empty());
        assert!(detail.audit_summary.operations.is_empty());
        assert_eq!(detail.section_limits.audit_events, 10);
    }

    #[test]
    fn asset_inspector_sections_cover_required_detail_panels() {
        assert_eq!(
            asset_inspector_section_titles(),
            &[
                "Profile",
                "Availability",
                "Assignments",
                "Maintenance",
                "Compliance",
                "Documents",
                "Telematics",
                "Utilization",
                "Loads",
                "Activity",
                "Audit",
            ]
        );
        assert_eq!(asset_detail_route(" asset 100 "), "/api/assets/asset%20100");

        let mut detail = AssetDetailResponse {
            profile: AssetProfileRecord {
                id: "asset-100".to_string(),
                unit_number: "TRK-100".to_string(),
                asset_type: Some("tractor".to_string()),
                terminal: Some("DFW".to_string()),
                ownership_cost: Some("$1,250/mo".to_string()),
                ..Default::default()
            },
            availability: AssetDetailAvailability {
                status: Some("available".to_string()),
                available_now: Some(true),
                dispatch_blocked: Some(false),
                current_location: Some("Dallas, TX".to_string()),
                ..Default::default()
            },
            section_limits: AssetDetailSectionLimits {
                assignments: 25,
                documents: 25,
                location_history: 25,
                load_history: 25,
                audit_events: 10,
            },
            audit_summary: AssetDetailAuditSummary {
                recent_event_count: 2,
                operations: vec!["asset_updated".to_string()],
                audit_route: "/assets/asset-100/audit".to_string(),
                bounded_by: 10,
                ..Default::default()
            },
            ..Default::default()
        };
        detail.assignments.push(AssetAssignmentRow {
            assignment_type: "load".to_string(),
            load_id: Some("LD-77".to_string()),
            status: Some("active".to_string()),
            assigned_at: Some("2026-06-06T12:00:00Z".to_string()),
            ..Default::default()
        });
        detail.documents.push(AssetDocumentRecord {
            document_label: "Registration".to_string(),
            status: "ready".to_string(),
            virus_scan_status: "clean".to_string(),
            uploaded_at: "2026-06-06T12:00:00Z".to_string(),
            ..Default::default()
        });

        let sections = asset_inspector_sections(
            &asset_profile_test_row(),
            Some(&detail),
            &["assets.sensitive".to_string()],
            &AssetShellState::Ready,
        );

        assert_eq!(sections.len(), ASSET_INSPECTOR_SECTIONS.len());
        assert!(sections.iter().all(|(_, rows)| !rows.is_empty()));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Profile")
            .unwrap()
            .1
            .contains(&("Ownership cost".to_string(), "$1,250/mo".to_string())));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Assignments")
            .unwrap()
            .1
            .iter()
            .any(|(_, value)| value.contains("LD-77 / active")));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Documents")
            .unwrap()
            .1
            .iter()
            .any(|(label, value)| label == "Registration" && value.contains("ready / clean")));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Audit")
            .unwrap()
            .1
            .contains(&("Recent events".to_string(), "2".to_string())));
    }

    #[test]
    fn asset_section_api_types_deserialize_null_arrays_and_nullable_fields() {
        let assignments: AssetAssignmentListResponse = serde_json::from_value(serde_json::json!({
            "assignments": null
        }))
        .expect("asset assignment response should default null assignments to empty");
        assert!(assignments.assignments.is_empty());

        let documents: AssetDocumentsResponse = serde_json::from_value(serde_json::json!({
            "asset_id": "asset-100",
            "documents": [{
                "id": null,
                "asset_id": "asset-100",
                "file_name": null,
                "document_type": "registration",
                "document_label": "Registration",
                "status": "uploaded",
                "virus_scan_status": "clean",
                "uploaded_at": "2026-06-06T12:00:00Z",
                "updated_at": "2026-06-06T12:00:00Z",
                "document_url": null,
                "link_source": "direct",
                "sensitive": true,
                "restricted": true
            }]
        }))
        .expect("asset document response should deserialize nullable document fields");
        assert_eq!(documents.documents[0].id, None);
        assert_eq!(documents.documents[0].file_name, None);

        let maintenance_hold: AssetMaintenanceHoldResponse =
            serde_json::from_value(serde_json::json!({
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "active_holds": null,
                "banner": null,
                "asset": { "id": "asset-100", "unit_number": "TRK-100" }
            }))
            .expect("asset maintenance hold response should default active holds");
        assert!(maintenance_hold.active_holds.is_empty());
        assert_eq!(maintenance_hold.banner, None);

        let inspections: AssetInspectionsResponse = serde_json::from_value(serde_json::json!({
            "asset_id": "asset-100",
            "unit_number": "TRK-100",
            "inspections": [{
                "id": "inspection-1",
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "inspection_date": "2026-06-06",
                "inspector": "Fleet",
                "result": "passed",
                "defects": null,
                "next_due_date": null,
                "document_ids": null,
                "document_routes": null,
                "asset_hold_applied": false
            }]
        }))
        .expect("asset inspection response should deserialize nullable arrays");
        assert_eq!(inspections.inspections[0].defects, None);
        assert!(inspections.inspections[0].document_ids.is_empty());
        assert!(inspections.inspections[0].document_routes.is_empty());
    }

    #[test]
    fn asset_api_error_deserializes_stable_machine_fields() {
        let error: AssetApiError = serde_json::from_value(serde_json::json!({
            "error": "asset_detail_query_failed",
            "code": "asset_detail_query_failed",
            "message": "Asset detail unavailable",
            "correlation_id": "corr-1"
        }))
        .expect("asset api error should deserialize");

        assert_eq!(error.error, "asset_detail_query_failed");
        assert_eq!(error.code.as_deref(), Some("asset_detail_query_failed"));
        assert_eq!(error.correlation_id.as_deref(), Some("corr-1"));
        assert_eq!(error.request_id, None);
        assert_eq!(
            asset_api_error_copy(&error, "Asset detail unavailable."),
            "Asset detail unavailable"
        );

        let forbidden = AssetApiError {
            error: "forbidden".to_string(),
            code: Some("forbidden".to_string()),
            message: Some("stack trace with token should not render".to_string()),
            correlation_id: Some("corr-2".to_string()),
            request_id: None,
        };
        assert_eq!(
            asset_api_error_copy(&forbidden, "Fallback."),
            "Permission denied."
        );

        let unsafe_message = AssetApiError {
            error: "asset_update_failed".to_string(),
            code: Some("asset_update_failed".to_string()),
            message: Some("SQL stack contains secret".to_string()),
            correlation_id: Some("corr-3".to_string()),
            request_id: None,
        };
        assert_eq!(
            asset_api_error_copy(&unsafe_message, "Fallback."),
            "Fallback."
        );

        for (code, copy) in [
            ("asset_unit_number_required", "Unit number is required."),
            ("asset_unit_number_duplicate", "Unit number already exists."),
            ("invalid_asset_type", "Choose a valid asset type."),
            ("invalid_asset_status", "Choose a valid status."),
            ("invalid_asset_vin", "VIN or serial is invalid."),
            ("invalid_asset_plate", "Plate is invalid."),
            (
                "invalid_asset_assignment_type",
                "Choose a valid assignment type.",
            ),
            (
                "asset_assignment_maintenance_hold",
                "Maintenance hold blocks assignment.",
            ),
            (
                "asset_assignment_compliance_hold",
                "Compliance hold blocks assignment.",
            ),
            (
                "asset_assignment_dispatch_hold",
                "Dispatch hold blocks assignment.",
            ),
            ("asset_retired", "Retired assets cannot be assigned."),
        ] {
            let error = AssetApiError {
                error: code.to_string(),
                code: Some(code.to_string()),
                message: Some("unsafe SQL token stack".to_string()),
                correlation_id: Some("corr-validation".to_string()),
                request_id: None,
            };
            assert_eq!(asset_api_error_copy(&error, "Fallback."), copy);
        }
    }

    #[test]
    fn asset_cell_uses_blank_dash_for_missing_production_data() {
        assert_eq!(asset_cell(None), "-");
        assert_eq!(asset_cell(Some(" ".to_string())), "-");
        assert_eq!(asset_cell(Some("available".to_string())), "available");
    }

    #[test]
    fn asset_directory_row_maps_required_table_fields() {
        let row = AssetRow {
            id: "asset 1".to_string(),
            unit_number: "TRK-100".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            current_location: Some("Dallas, TX".to_string()),
            assigned_driver: Some("R. Driver".to_string()),
            assigned_carrier: Some("Blue Line".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            current_load: Some("LD-42".to_string()),
            next_planned_load: Some("LD-84".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            compliance_hold: Some(false),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            vin_or_serial: Some("1FUJGLDR1CLBU0001".to_string()),
            plate: Some("TX-12345".to_string()),
            compliance_flags: Some("IFTA due".to_string()),
            maintenance_due: Some("2026-06-15".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-05-28".to_string()),
            owner: Some("Saber Fleet".to_string()),
            risk_flags: Some("maintenance due".to_string()),
            setup_blockers: Some("Registration document missing".to_string()),
            updated_at: None,
            plate_state: None,
            make: None,
            model: None,
            year: None,
            equipment_class: None,
            dimensions: None,
            weight_capacity: None,
            capabilities: None,
            ownership_type: None,
            lease_start: None,
            lease_end: None,
            lessor: None,
            ownership_notes: None,
            ownership_cost: None,
        };

        assert_eq!(
            asset_directory_cells(&row),
            vec![
                "TRK-100",
                "tractor",
                "available",
                "Dallas, TX",
                "R. Driver",
                "Blue Line",
                "DFW",
                "Dallas North",
                "Yard A",
                "South",
                "No",
                "2026-06-06T08:00:00Z",
                "LD-42",
                "LD-84",
                "Maintenance, Dispatch",
                "gps",
                "53 dry van",
                "1FUJGLDR1CLBU0001",
                "TX-12345",
                "IFTA due",
                "2026-06-15",
                "2026-05-01",
                "2026-05-28",
                "Saber Fleet",
                "maintenance due",
                "Registration document missing",
            ]
        );
        assert_eq!(asset_selected_href(&row), "/assets?selected_id=asset%201");
    }

    #[test]
    fn asset_filters_persist_in_url_and_clear_individually() {
        let query = "asset_type=tractor&status=available&equipment_type=53%20dry%20van&terminal=DFW&operating_region=South&assigned_state=assigned&maintenance_due=due&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&maintenance_hold=true&compliance_hold=true&dispatch_hold=true&location_confidence=gps&out_of_service=true&retired=true&selected_id=asset-1";
        let filters = asset_filters_from_query(query);

        assert_eq!(filters.asset_type, "tractor");
        assert_eq!(filters.status, "available");
        assert_eq!(filters.equipment_type, "53 dry van");
        assert_eq!(filters.terminal, "DFW");
        assert_eq!(filters.operating_region, "South");
        assert_eq!(filters.assigned_state, "assigned");
        assert_eq!(filters.maintenance_due, "due");
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.maintenance_hold);
        assert!(filters.compliance_hold);
        assert!(filters.dispatch_hold);
        assert_eq!(filters.location_confidence, "gps");
        assert!(filters.out_of_service);
        assert!(filters.retired);
        assert_eq!(filters.selected_id, "asset-1");

        assert_eq!(
            asset_filter_url_with(query, "status", ""),
            "/assets?asset_type=tractor&equipment_type=53%20dry%20van&terminal=DFW&operating_region=South&assigned_state=assigned&maintenance_due=due&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&maintenance_hold=true&compliance_hold=true&dispatch_hold=true&location_confidence=gps&out_of_service=true&retired=true&selected_id=asset-1"
        );
        assert_eq!(
            asset_filter_url_with(query, "reefer_capable", ""),
            "/assets?asset_type=tractor&status=available&equipment_type=53%20dry%20van&terminal=DFW&operating_region=South&assigned_state=assigned&maintenance_due=due&expired_compliance=true&hazmat_capable=true&available_now=true&maintenance_hold=true&compliance_hold=true&dispatch_hold=true&location_confidence=gps&out_of_service=true&retired=true&selected_id=asset-1"
        );
        assert_eq!(
            asset_filters_clear_url(query),
            "/assets?selected_id=asset-1"
        );
    }

    #[test]
    fn asset_filtered_list_route_forwards_supported_filters() {
        let filters = asset_filters_from_query(
            "q=trk&asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&operating_region=West&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true&maintenance_hold=true&location_confidence=manual&risk=overdue",
        );

        assert_eq!(
            asset_filtered_list_route(&filters),
            "/api/assets?limit=25&asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&operating_region=West&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true&maintenance_hold=true&location_confidence=manual"
        );
        assert_eq!(
            asset_filter_url_with("selected_id=asset-1", "q", "TRK 100"),
            "/assets?q=TRK%20100&selected_id=asset-1"
        );
        assert_eq!(
            asset_filter_url_with("q=TRK%20100&selected_id=asset-1", "risk", "maintenance"),
            "/assets?q=TRK%20100&risk=maintenance&selected_id=asset-1"
        );
        assert_eq!(
            asset_export_route(&filters),
            "/api/assets/export?limit=25&asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&operating_region=West&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true&maintenance_hold=true&location_confidence=manual"
        );
    }

    #[test]
    fn asset_sort_and_pagination_state_is_bounded_and_preserves_selection() {
        let filters = asset_filters_from_query(
            "sort=maintenance_due_desc&limit=999&cursor=12050&selected_id=asset-9",
        );

        assert_eq!(filters.sort, "maintenance_due_desc");
        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 10_000);
        assert_eq!(filters.selected_id, "asset-9");
        assert_eq!(
            asset_pagination_url(
                "sort=owner_asc&limit=50&cursor=100&selected_id=asset-9",
                150
            ),
            "/assets?sort=owner_asc&limit=50&cursor=150&selected_id=asset-9"
        );
        assert_eq!(
            asset_filter_url_with(
                "sort=owner_asc&limit=50&cursor=100&selected_id=asset-9",
                "sort",
                "updated_desc"
            ),
            "/assets?sort=updated_desc&limit=50&selected_id=asset-9"
        );
    }

    #[test]
    fn asset_visible_rows_sort_and_page_stably() {
        let rows = vec![
            AssetRow {
                id: "asset-a".to_string(),
                unit_number: "A-100".to_string(),
                asset_type: Some("trailer".to_string()),
                status: Some("available".to_string()),
                current_location: None,
                assigned_driver: None,
                assigned_carrier: None,
                terminal: Some("DFW".to_string()),
                home_base: None,
                yard: None,
                operating_region: None,
                current_load: None,
                next_planned_load: None,
                available_now: Some(true),
                available_after: None,
                out_of_service_reason: None,
                maintenance_hold: Some(false),
                compliance_hold: Some(false),
                dispatch_hold: Some(false),
                location_confidence: None,
                last_known_location: None,
                equipment_type: None,
                vin_or_serial: None,
                plate: None,
                compliance_flags: None,
                maintenance_due: Some("2026-06-15".to_string()),
                last_inspection: Some("2026-05-01".to_string()),
                last_movement: Some("2026-05-28".to_string()),
                owner: Some("Zeta".to_string()),
                risk_flags: None,
                setup_blockers: None,
                updated_at: Some("2026-05-27T12:00:00Z".to_string()),
                plate_state: None,
                make: None,
                model: None,
                year: None,
                equipment_class: None,
                dimensions: None,
                weight_capacity: None,
                capabilities: None,
                ownership_type: None,
                lease_start: None,
                lease_end: None,
                lessor: None,
                ownership_notes: None,
                ownership_cost: None,
            },
            AssetRow {
                id: "asset-b".to_string(),
                unit_number: "B-200".to_string(),
                asset_type: Some("tractor".to_string()),
                status: Some("maintenance".to_string()),
                current_location: None,
                assigned_driver: None,
                assigned_carrier: None,
                terminal: Some("LAX".to_string()),
                home_base: None,
                yard: None,
                operating_region: None,
                current_load: None,
                next_planned_load: None,
                available_now: Some(false),
                available_after: Some("2026-06-08T09:00:00Z".to_string()),
                out_of_service_reason: Some("Inspection".to_string()),
                maintenance_hold: Some(true),
                compliance_hold: Some(false),
                dispatch_hold: Some(false),
                location_confidence: Some("manual".to_string()),
                last_known_location: Some("Los Angeles, CA".to_string()),
                equipment_type: None,
                vin_or_serial: None,
                plate: None,
                compliance_flags: None,
                maintenance_due: Some("2026-05-30".to_string()),
                last_inspection: Some("2026-05-20".to_string()),
                last_movement: Some("2026-05-29".to_string()),
                owner: Some("Alpha".to_string()),
                risk_flags: None,
                setup_blockers: None,
                updated_at: Some("2026-05-28T12:00:00Z".to_string()),
                plate_state: None,
                make: None,
                model: None,
                year: None,
                equipment_class: None,
                dimensions: None,
                weight_capacity: None,
                capabilities: None,
                ownership_type: None,
                lease_start: None,
                lease_end: None,
                lessor: None,
                ownership_notes: None,
                ownership_cost: None,
            },
        ];
        let filters = asset_filters_from_query("sort=maintenance_due_asc&limit=1&cursor=0");

        let visible = asset_visible_rows(&rows, &filters);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "asset-b");

        let filters = asset_filters_from_query("sort=owner_desc&limit=1&cursor=1");
        let visible = asset_visible_rows(&rows, &filters);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "asset-b");
    }

    #[test]
    fn asset_command_bar_search_and_risk_filter_visible_rows() {
        let rows = vec![
            AssetRow {
                id: "asset-a".to_string(),
                unit_number: "TRK-100".to_string(),
                asset_type: Some("tractor".to_string()),
                status: Some("available".to_string()),
                terminal: Some("DFW".to_string()),
                owner: Some("Fleet Ops".to_string()),
                risk_flags: Some("maintenance due".to_string()),
                ..asset_profile_test_row()
            },
            AssetRow {
                id: "asset-b".to_string(),
                unit_number: "TRL-200".to_string(),
                asset_type: Some("trailer".to_string()),
                status: Some("available".to_string()),
                terminal: Some("LAX".to_string()),
                owner: Some("Compliance".to_string()),
                risk_flags: Some("registration expired".to_string()),
                ..asset_profile_test_row()
            },
        ];

        let filters = asset_filters_from_query("q=fleet&risk=maintenance&limit=25");
        let visible = asset_visible_rows(&rows, &filters);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "asset-a");

        let filters = asset_filters_from_query("q=registration&risk=expired&limit=25");
        let visible = asset_visible_rows(&rows, &filters);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "asset-b");
    }

    #[test]
    fn asset_profile_rows_gate_sensitive_ownership_and_cost_fields() {
        let asset = asset_profile_test_row();
        let readonly = Vec::<String>::new();
        let sensitive = vec!["assets.sensitive".to_string()];

        let readonly_rows = asset_profile_rows(&asset, &readonly);
        assert!(readonly_rows.contains(&("Unit".to_string(), "TRK-100".to_string())));
        assert!(
            readonly_rows.contains(&("VIN / Serial".to_string(), "1FUJGLDR1CLBU0001".to_string()))
        );
        assert!(readonly_rows.contains(&("Plate state".to_string(), "TX".to_string())));
        assert!(readonly_rows.contains(&("Dimensions".to_string(), "53 x 102 x 110".to_string())));
        assert!(readonly_rows.contains(&("Weight capacity".to_string(), "45000 lb".to_string())));
        assert!(readonly_rows.contains(&("Ownership cost".to_string(), "Restricted".to_string())));
        assert!(readonly_rows.contains(&("Lessor".to_string(), "Restricted".to_string())));
        assert!(readonly_rows.contains(&("Home base".to_string(), "Dallas North".to_string())));
        assert!(readonly_rows.contains(&("Yard".to_string(), "Yard A".to_string())));
        assert!(readonly_rows.contains(&("Operating region".to_string(), "South".to_string())));
        assert!(readonly_rows.contains(&("Available now".to_string(), "No".to_string())));
        assert!(readonly_rows.contains(&("Next planned load".to_string(), "LD-84".to_string())));
        assert!(readonly_rows.contains(&(
            "Availability holds".to_string(),
            "Maintenance, Dispatch".to_string()
        )));
        assert!(readonly_rows.contains(&("Location confidence".to_string(), "gps".to_string())));
        assert!(
            readonly_rows.contains(&("Last known location".to_string(), "Dallas, TX".to_string()))
        );
        assert!(readonly_rows.contains(&(
            "Setup blockers".to_string(),
            "Registration document missing".to_string()
        )));

        let sensitive_rows = asset_profile_rows(&asset, &sensitive);
        assert!(sensitive_rows.contains(&("Ownership cost".to_string(), "$1,250/mo".to_string())));
        assert!(sensitive_rows.contains(&("Lessor".to_string(), "LeaseCo".to_string())));
    }

    #[test]
    fn asset_profile_links_cover_related_workflows() {
        let asset = asset_profile_test_row();
        let admin = vec!["assets.admin".to_string()];
        let read_only = vec!["assets.read".to_string()];

        assert_eq!(
            asset_profile_links(&asset, &admin),
            vec![
                ("Loads".to_string(), "/loads?asset=asset-100".to_string()),
                (
                    "Setup".to_string(),
                    "/assets/asset-100/setup-completeness".to_string()
                ),
                (
                    "Documents".to_string(),
                    "/documents?asset=asset-100".to_string()
                ),
                (
                    "Maintenance".to_string(),
                    "/assets/asset-100/maintenance".to_string()
                ),
                (
                    "Compliance".to_string(),
                    "/assets/asset-100/compliance".to_string()
                ),
                (
                    "Tracking".to_string(),
                    "/tracking?asset=asset-100".to_string()
                ),
                (
                    "Assignments".to_string(),
                    "/assets/asset-100/assignments".to_string()
                ),
                ("Audit".to_string(), "/assets/asset-100/audit".to_string()),
            ]
        );
        assert_eq!(
            asset_profile_links(&asset, &read_only),
            vec![
                ("Loads".to_string(), "/loads?asset=asset-100".to_string()),
                (
                    "Setup".to_string(),
                    "/assets/asset-100/setup-completeness".to_string()
                ),
            ]
        );
    }

    #[test]
    fn asset_frontend_controls_follow_session_permissions() {
        let create = vec!["assets.create".to_string()];
        let export = vec!["assets.export".to_string()];
        let legacy = vec!["search.network".to_string()];
        let none = Vec::<String>::new();
        let filters = AssetFilters {
            status: "available".to_string(),
            terminal: "DFW".to_string(),
            ..AssetFilters::default()
        };

        assert!(asset_can_create(&create));
        assert!(!asset_can_create(&export));
        assert!(asset_can_export(&export));
        assert!(!asset_can_export(&none));
        assert!(asset_can_read(&legacy));
        assert!(!asset_can_read(&none));
        assert!(asset_can_create(&legacy));
        assert!(asset_can_export(&legacy));
        assert_eq!(
            asset_export_route(&filters),
            "/api/assets/export?limit=25&status=available&terminal=DFW"
        );
    }

    #[test]
    fn asset_assignment_history_routes_targets_and_links_are_stable() {
        let load_assignment = AssetAssignmentRow {
            id: "assign-1".to_string(),
            asset_id: "asset-100".to_string(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-77".to_string()),
            status: Some("ended".to_string()),
            reason: Some("Delivered".to_string()),
            assigned_at: Some("2026-06-05T10:00:00Z".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            created_by: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        let driver_assignment = AssetAssignmentRow {
            assignment_type: "driver".to_string(),
            driver: Some("R. Driver".to_string()),
            ..load_assignment.clone()
        };
        let api_link_assignment = AssetAssignmentRow {
            load_href: Some("/loads?selected_id=LD-API".to_string()),
            tracking_href: Some("/tracking?load=LD-API".to_string()),
            ..load_assignment.clone()
        };

        assert_eq!(
            asset_assignments_route(" asset 100 "),
            "/api/assets/asset%20100/assignments"
        );
        assert_eq!(asset_assignment_target(&load_assignment), "LD-77");
        assert_eq!(asset_assignment_target(&driver_assignment), "R. Driver");
        assert_eq!(
            asset_assignment_load_href(&load_assignment).as_deref(),
            Some("/loads?selected_id=LD-77")
        );
        assert_eq!(
            asset_assignment_tracking_href(&load_assignment).as_deref(),
            Some("/tracking?load=LD-77")
        );
        assert_eq!(
            asset_assignment_load_href(&api_link_assignment).as_deref(),
            Some("/loads?selected_id=LD-API")
        );
        assert_eq!(
            asset_assignment_tracking_href(&api_link_assignment).as_deref(),
            Some("/tracking?load=LD-API")
        );
    }

    #[test]
    fn asset_maintenance_summary_route_and_rows_cover_required_fields() {
        let summary = AssetMaintenanceSummaryRow {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            maintenance_status: Some("due".to_string()),
            pm_schedule: Some("Every 90 days".to_string()),
            next_service_due: Some("2026-06-15".to_string()),
            last_service_date: Some("2026-03-15".to_string()),
            mileage: Some(125_000),
            engine_hours: Some(4_200),
            open_issues: Some(2),
            repair_orders: Some("RO-77".to_string()),
            shop_vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return_to_service: Some("2026-06-17T12:00:00Z".to_string()),
            notes: Some("PM scheduled".to_string()),
            documents: Some("doc-1".to_string()),
            maintenance_due: Some(true),
            maintenance_overdue: Some(false),
            availability_status: Some("maintenance_hold".to_string()),
            available_now: Some(false),
            maintenance_hold: Some(true),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            current_load: Some("LD-77".to_string()),
            updated_at: Some("2026-06-05T10:00:00Z".to_string()),
        };
        let rows = asset_maintenance_rows(&summary);

        assert_eq!(
            asset_maintenance_route(" asset 100 "),
            "/api/assets/asset%20100/maintenance"
        );
        for row in [
            ("Maintenance status".to_string(), "due".to_string()),
            ("PM schedule".to_string(), "Every 90 days".to_string()),
            ("Next service due".to_string(), "2026-06-15".to_string()),
            ("Last service date".to_string(), "2026-03-15".to_string()),
            ("Mileage".to_string(), "125000".to_string()),
            ("Engine hours".to_string(), "4200".to_string()),
            ("Open issues".to_string(), "2".to_string()),
            ("Shop / vendor".to_string(), "Dallas Fleet Shop".to_string()),
            ("Maintenance due".to_string(), "Yes".to_string()),
            ("Maintenance overdue".to_string(), "No".to_string()),
            ("Availability".to_string(), "maintenance_hold".to_string()),
            ("Current load".to_string(), "LD-77".to_string()),
            ("Documents".to_string(), "doc-1".to_string()),
        ] {
            assert!(rows.contains(&row), "missing maintenance row {row:?}");
        }
    }

    #[test]
    fn asset_create_workflow_uses_post_route_and_required_payload_contract() {
        let source = include_str!("assets.rs");
        let mut draft = AssetCreateDraft::default();

        assert_eq!(asset_create_route(), "/api/assets");
        assert!(source.contains(".header(\"x-sabertms-csrf\", \"assets.v1\")"));
        assert!(source.contains(".header("));
        assert!(source.contains("\"idempotency-key\""));
        assert!(source.contains("&asset_idempotency_key(\"asset-create\")"));
        assert!(source.contains("fn asset_idempotency_key(action: &str) -> String"));
        assert_eq!(
            asset_create_validation_error(&draft),
            Some("Unit number is required.".to_string())
        );

        draft.unit_number = "TRK-200".to_string();
        draft.asset_type = "tractor".to_string();
        draft.status = "available".to_string();
        draft.ownership_type = "owned".to_string();
        draft.equipment_class = "Class 8".to_string();

        assert_eq!(
            asset_create_validation_error(&draft),
            Some("Terminal or owner is required.".to_string())
        );

        draft.terminal = "DFW".to_string();
        assert_eq!(asset_create_validation_error(&draft), None);
        assert!(asset_create_flag(&draft, "available_now"));
        asset_set_create_flag(&mut draft, "maintenance_hold", true);
        assert!(asset_create_flag(&draft, "maintenance_hold"));
        assert_eq!(asset_create_mode_url(), "/assets?mode=create");
    }

    #[test]
    fn asset_create_success_url_selects_created_asset_and_clears_create_mode() {
        assert_eq!(
            asset_create_success_url(" asset-200 "),
            "/assets?selected_id=asset-200"
        );
    }

    fn asset_profile_test_row() -> AssetRow {
        AssetRow {
            id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            current_location: Some("Dallas, TX".to_string()),
            assigned_driver: Some("R. Driver".to_string()),
            assigned_carrier: Some("Blue Line".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            current_load: Some("LD-42".to_string()),
            next_planned_load: Some("LD-84".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            compliance_hold: Some(false),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            vin_or_serial: Some("1FUJGLDR1CLBU0001".to_string()),
            plate: Some("TX-12345".to_string()),
            compliance_flags: Some("IFTA due".to_string()),
            maintenance_due: Some("2026-06-15".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-05-28".to_string()),
            owner: Some("Saber Fleet".to_string()),
            risk_flags: Some("maintenance due".to_string()),
            setup_blockers: Some("Registration document missing".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            plate_state: Some("TX".to_string()),
            make: Some("Freightliner".to_string()),
            model: Some("Cascadia".to_string()),
            year: Some("2024".to_string()),
            equipment_class: Some("Class 8".to_string()),
            dimensions: Some("53 x 102 x 110".to_string()),
            weight_capacity: Some("45000 lb".to_string()),
            capabilities: Some("reefer hazmat".to_string()),
            ownership_type: Some("leased".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            lessor: Some("LeaseCo".to_string()),
            ownership_notes: Some("Ready for dispatch".to_string()),
            ownership_cost: Some("$1,250/mo".to_string()),
        }
    }
}
