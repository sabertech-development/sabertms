use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{de::Deserializer, Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const ASSET_LIST_ROUTE: &str = "/api/assets?limit=25";
const ASSET_API_CONTRACT_VERSION: &str = "assets.v1";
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
const ASSET_ACTIVITY_FEED_LIMIT: usize = 10;
const ASSIGNMENT_HISTORY_COLUMNS: &[&str] = &[
    "Type", "Target", "Status", "Start", "End", "Actor", "Reason", "Loads", "Tracking",
];
const ASSET_INSPECTOR_SECTIONS: &[&str] = &[
    "Profile",
    "Sandbox",
    "Availability",
    "Hierarchy",
    "Yard",
    "Reservations",
    "Compatibility",
    "Damage",
    "Incidents",
    "Fuel/Energy",
    "Reefer Controls",
    "Reefer Temperature",
    "Reefer Alarms",
    "Reefer Calibration",
    "Tire Components",
    "Brake Components",
    "Parts Inventory",
    "Vendor Shops",
    "Shop Appointments",
    "Warranties",
    "Lease Lifecycle",
    "Lease Buyout Return",
    "Accounting Linkage",
    "Depreciation",
    "Replacement Planning",
    "Security/Theft",
    "Insurance Claims",
    "Jurisdiction Rules",
    "Permit Routing",
    "Environmental Compliance",
    "Stale Review",
    "Ownership Labels",
    "Legal Hold",
    "Record Lock",
    "Lifecycle State",
    "Approvals",
    "Command/Event Boundary",
    "Downtime Reason",
    "Inspection Templates",
    "DVIR",
    "Pre-trip",
    "Post-trip",
    "Driver Defects",
    "Mobile Inspection",
    "Geofence Events",
    "Assignments",
    "Maintenance",
    "Compliance",
    "Documents",
    "Telematics",
    "Utilization",
    "Utilization Forecast",
    "Loads",
    "Event Stream",
    "Activity",
    "Notifications",
    "Audit",
];

fn empty_vec_on_null<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}

fn asset_default_contract_version() -> String {
    ASSET_API_CONTRACT_VERSION.to_string()
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct AssetListResponse {
    #[serde(default = "asset_default_contract_version")]
    contract_version: String,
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
    sla_policy_key: Option<String>,
    #[serde(default)]
    sla_due_at: Option<String>,
    #[serde(default)]
    sla_state: Option<String>,
    #[serde(default)]
    sla_due_soon: Option<bool>,
    #[serde(default)]
    sla_overdue: Option<bool>,
    #[serde(default)]
    sla_breached: Option<bool>,
    #[serde(default)]
    sla_task_route: Option<String>,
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
struct AssetShopAppointmentListResponse {
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    appointments: Vec<AssetShopAppointmentRow>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct AssetShopAppointmentRow {
    id: String,
    asset_id: String,
    unit_number: String,
    appointment_at: String,
    vendor: String,
    location: String,
    status: String,
    owner: String,
    required_work: String,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    maintenance_issue_route: Option<String>,
    availability_status: String,
    #[serde(default)]
    availability_blocked: bool,
    availability_route: String,
    #[serde(default)]
    conflict: bool,
    #[serde(default)]
    conflict_reason: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetSandboxSummary {
    #[serde(default)]
    sandbox_record: bool,
    #[serde(default)]
    test_record: bool,
    #[serde(default)]
    sandbox_reason: Option<String>,
    #[serde(default)]
    sandbox_owner: Option<String>,
    #[serde(default)]
    sandbox_created_at: Option<String>,
    #[serde(default)]
    sandbox_created_by: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    production_blocked_actions: Vec<String>,
    #[serde(default)]
    audit_state: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDetailResponse {
    #[serde(default = "asset_default_contract_version")]
    contract_version: String,
    profile: AssetProfileRecord,
    availability: AssetDetailAvailability,
    #[serde(default)]
    sandbox: Option<AssetSandboxSummary>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    hierarchy: Vec<AssetHierarchyRelationshipRecord>,
    #[serde(default)]
    yard_state: Option<AssetYardStateRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    reservations: Vec<AssetReservationRecord>,
    #[serde(default)]
    compatibility_rules: Option<AssetCompatibilityRuleRecord>,
    #[serde(default)]
    compatibility_decision: AssetCompatibilityDecision,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    damage_reports: Vec<AssetDamageReportRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    incidents: Vec<AssetIncidentRecord>,
    #[serde(default)]
    incidents_sensitive_restricted: bool,
    #[serde(default)]
    fuel_energy: AssetFuelEnergyResponse,
    #[serde(default)]
    reefer_controls: Option<AssetReeferControlView>,
    #[serde(default)]
    reefer_temperature_history: AssetReeferTemperatureHistoryResponse,
    #[serde(default)]
    reefer_alarm_history: AssetReeferAlarmHistoryResponse,
    #[serde(default)]
    reefer_calibration: Option<AssetReeferCalibrationView>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    tire_components: Vec<AssetTireComponentView>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    brake_components: Vec<AssetBrakeComponentView>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    parts_inventory: Vec<AssetPartsInventoryLinkView>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    vendor_shops: Vec<AssetVendorShopLinkView>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    shop_appointments: Vec<AssetShopAppointmentRow>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    warranties: Vec<AssetWarrantyView>,
    #[serde(default)]
    lease_lifecycle: Option<AssetLeaseLifecycleView>,
    #[serde(default)]
    lease_buyout_return: Option<AssetLeaseBuyoutReturnView>,
    #[serde(default)]
    accounting_linkage: Option<AssetAccountingLinkageView>,
    #[serde(default)]
    depreciation: Option<AssetDepreciationProfileView>,
    #[serde(default)]
    replacement_plan: Option<AssetReplacementPlanView>,
    #[serde(default)]
    security_theft: Option<AssetSecurityTheftCaseView>,
    #[serde(default)]
    insurance_claim: Option<AssetInsuranceClaimView>,
    #[serde(default)]
    jurisdiction_rule: Option<AssetRegulatoryJurisdictionRuleView>,
    #[serde(default)]
    permit_routing: Option<AssetPermitRoutingRuleView>,
    #[serde(default)]
    environmental_compliance: Option<AssetEnvironmentalComplianceView>,
    #[serde(default)]
    stale_data_review: Option<AssetStaleDataReviewView>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    ownership_labels: Vec<AssetDataOwnershipLabelView>,
    #[serde(default)]
    legal_hold: Option<AssetLegalHoldView>,
    #[serde(default)]
    record_lock: Option<AssetRecordLockView>,
    #[serde(default)]
    lifecycle_state: Option<AssetLifecycleStateView>,
    #[serde(default)]
    approval_workflow: Option<AssetApprovalWorkflowView>,
    #[serde(default)]
    command_event_boundary: Option<AssetCommandEventBoundaryView>,
    #[serde(default)]
    downtime_reason: Option<AssetDowntimeReasonView>,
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
    utilization_forecast: Option<AssetUtilizationForecastResponse>,
    #[serde(default)]
    load_history: AssetLoadHistoryResponse,
    #[serde(default)]
    risk_summary: Option<AssetRiskFlagsResponse>,
    #[serde(default)]
    event_stream: AssetEventStreamResponse,
    #[serde(default)]
    notifications: AssetNotificationRulesResponse,
    #[serde(default)]
    audit_summary: AssetDetailAuditSummary,
    #[serde(default)]
    section_limits: AssetDetailSectionLimits,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetCompatibilityRuleRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    customer_requirements: Option<String>,
    #[serde(default)]
    commodity_requirements: Option<String>,
    #[serde(default)]
    lane_requirements: Option<String>,
    #[serde(default)]
    equipment_requirements: Option<String>,
    #[serde(default)]
    carrier_requirements: Option<String>,
    #[serde(default)]
    compliance_requirements: Option<String>,
    #[serde(default)]
    capability_requirements: Option<String>,
    #[serde(default)]
    temperature_min_f: Option<i32>,
    #[serde(default)]
    temperature_max_f: Option<i32>,
    #[serde(default)]
    override_allowed: bool,
    #[serde(default)]
    override_requires_reason: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetCompatibilityDecision {
    #[serde(default)]
    compatible: bool,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    blockers: Vec<String>,
    #[serde(default)]
    override_allowed: bool,
    #[serde(default)]
    override_requires_reason: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDamageReportRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    damage_location: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    photo_refs: Option<String>,
    #[serde(default)]
    reporter: String,
    #[serde(default)]
    reported_at: String,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    repair_required: bool,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    claim_id: Option<String>,
    #[serde(default)]
    document_ids: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    dispatch_blocking: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetIncidentRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    incident_type: String,
    #[serde(default)]
    accident_date: String,
    #[serde(default)]
    location: String,
    #[serde(default)]
    driver: Option<String>,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    police_report_number: Option<String>,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    injuries: Option<String>,
    #[serde(default)]
    tow_state: String,
    #[serde(default)]
    claim_id: Option<String>,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    document_ids: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    sensitive_restricted: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    updated_at: Option<String>,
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
    #[serde(default)]
    active_reservation_count: Option<i32>,
    #[serde(default)]
    next_reservation_start: Option<String>,
    #[serde(default)]
    reservation_state: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetHierarchyRelationshipRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    related_asset_id: String,
    #[serde(default)]
    related_unit_number: String,
    #[serde(default)]
    related_asset_type: Option<String>,
    #[serde(default)]
    related_status: Option<String>,
    #[serde(default)]
    relationship_type: String,
    #[serde(default)]
    relationship_label: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetYardStateRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    yard: String,
    #[serde(default)]
    parking_spot: Option<String>,
    #[serde(default)]
    checked_in_at: Option<String>,
    #[serde(default)]
    checked_out_at: Option<String>,
    #[serde(default)]
    move_status: String,
    #[serde(default)]
    yard_notes: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReservationRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    reserved_for_type: String,
    #[serde(default)]
    reserved_for_id: Option<String>,
    #[serde(default)]
    reserved_for_label: Option<String>,
    #[serde(default)]
    starts_at: String,
    #[serde(default)]
    ends_at: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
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
struct AssetUtilizationForecastResponse {
    forecast: AssetUtilizationForecastView,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetUtilizationForecastView {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    current_load_id: Option<String>,
    #[serde(default)]
    current_load_completion_at: Option<String>,
    #[serde(default)]
    planned_load_id: Option<String>,
    #[serde(default)]
    planned_load_start_at: Option<String>,
    #[serde(default)]
    maintenance_due_at: Option<String>,
    #[serde(default)]
    reservation_until: Option<String>,
    #[serde(default)]
    compliance_expires_at: Option<String>,
    #[serde(default)]
    forecasted_available_at: Option<String>,
    #[serde(default)]
    forecast_status: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    forecast_blockers: Vec<String>,
    #[serde(default)]
    forecast_calculation: String,
    #[serde(default)]
    current_load_route: Option<String>,
    #[serde(default)]
    planned_load_route: Option<String>,
    #[serde(default)]
    maintenance_route: String,
    #[serde(default)]
    reservations_route: String,
    #[serde(default)]
    compliance_route: String,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetFuelEnergyResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    summary: AssetFuelEnergySummary,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    events: Vec<AssetFuelEnergyEvent>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetFuelEnergySummary {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    latest_fuel_level_percent: Option<f64>,
    #[serde(default)]
    latest_fuel_level_at: Option<String>,
    #[serde(default)]
    event_count: i64,
    #[serde(default)]
    fuel_purchase_count: i64,
    #[serde(default)]
    energy_charge_count: i64,
    #[serde(default)]
    total_gallons: f64,
    #[serde(default)]
    total_kwh: f64,
    #[serde(default)]
    total_cost_amount: Option<f64>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    costs_restricted: bool,
    #[serde(default)]
    fuel_efficiency_mpg: Option<f64>,
    #[serde(default)]
    energy_efficiency_miles_per_kwh: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetFuelEnergyEvent {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    event_type: String,
    #[serde(default)]
    occurred_at: String,
    #[serde(default)]
    fuel_level_percent: Option<f64>,
    #[serde(default)]
    gallons: Option<f64>,
    #[serde(default)]
    kwh: Option<f64>,
    #[serde(default)]
    odometer_miles: Option<i64>,
    #[serde(default)]
    driver_id: Option<String>,
    #[serde(default)]
    driver_name: Option<String>,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    invoice_id: Option<String>,
    #[serde(default)]
    fuel_card_reference: Option<String>,
    #[serde(default)]
    vendor: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    cost_amount: Option<f64>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    source: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    costs_restricted: bool,
    #[serde(default)]
    load_route: Option<String>,
    #[serde(default)]
    invoice_route: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReeferControlView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    setpoint_f: Option<f64>,
    #[serde(default)]
    operating_mode: String,
    #[serde(default)]
    fuel_state: String,
    #[serde(default)]
    alarm_state: String,
    #[serde(default)]
    temperature_min_f: Option<f64>,
    #[serde(default)]
    temperature_max_f: Option<f64>,
    #[serde(default)]
    command_available: bool,
    #[serde(default)]
    remote_commands_enabled: bool,
    #[serde(default)]
    remote_commands_restricted: bool,
    #[serde(default)]
    provider_key: Option<String>,
    #[serde(default)]
    last_command: Option<String>,
    #[serde(default)]
    last_command_status: Option<String>,
    #[serde(default)]
    last_command_error_code: Option<String>,
    #[serde(default)]
    last_command_at: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReeferTemperatureHistoryResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    readings: Vec<AssetReeferTemperatureReadingView>,
    #[serde(default)]
    exception_count: i64,
    #[serde(default)]
    latest_state_label: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReeferTemperatureReadingView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    temperature_f: f64,
    #[serde(default)]
    setpoint_f: Option<f64>,
    #[serde(default)]
    source: String,
    #[serde(default)]
    recorded_at: String,
    #[serde(default)]
    probe: String,
    #[serde(default)]
    alarm_state: String,
    #[serde(default)]
    state_label: String,
    #[serde(default)]
    tracking_event_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    tracking_route: Option<String>,
    #[serde(default)]
    tasks_route: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReeferAlarmHistoryResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    alarms: Vec<AssetReeferAlarmView>,
    #[serde(default)]
    unresolved_critical_count: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReeferAlarmView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    alarm_code: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    severity_label: String,
    #[serde(default)]
    occurred_at: String,
    #[serde(default)]
    cleared: bool,
    #[serde(default)]
    cleared_by: Option<String>,
    #[serde(default)]
    cleared_at: Option<String>,
    #[serde(default)]
    provider: String,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    tasks_route: Option<String>,
    #[serde(default)]
    maintenance_route: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReeferCalibrationView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    calibration_date: String,
    #[serde(default)]
    expires_at: String,
    #[serde(default)]
    certificate_document_id: String,
    #[serde(default)]
    certificate_document_route: String,
    #[serde(default)]
    provider: String,
    #[serde(default)]
    result: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    compliance_hold_required: bool,
    #[serde(default)]
    compliance_hold_applied: bool,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetTireComponentView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    tire_position: String,
    #[serde(default)]
    serial_number: String,
    #[serde(default)]
    installed_at: String,
    #[serde(default)]
    tread_depth_32nds: f64,
    #[serde(default)]
    pressure_psi: Option<f64>,
    #[serde(default)]
    inspected_at: String,
    #[serde(default)]
    replacement_state: String,
    #[serde(default)]
    defect_state: String,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    maintenance_issue_route: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetBrakeComponentView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    brake_position: String,
    #[serde(default)]
    inspected_at: String,
    #[serde(default)]
    component_state: String,
    #[serde(default)]
    defect_state: String,
    #[serde(default)]
    repaired_at: Option<String>,
    #[serde(default)]
    next_due_at: String,
    #[serde(default)]
    inspection_document_id: String,
    #[serde(default)]
    inspection_document_route: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    maintenance_hold_required: bool,
    #[serde(default)]
    maintenance_hold_applied: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetPartsInventoryLinkView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    maintenance_issue_id: String,
    #[serde(default)]
    maintenance_issue_route: String,
    #[serde(default)]
    repair_order_id: String,
    #[serde(default)]
    repair_order_route: String,
    #[serde(default)]
    inventory_part_id: String,
    #[serde(default)]
    inventory_part_route: String,
    #[serde(default)]
    part_number: String,
    #[serde(default)]
    part_description: String,
    #[serde(default)]
    requested_quantity: i32,
    #[serde(default)]
    allocated_quantity: i32,
    #[serde(default)]
    used_quantity: i32,
    #[serde(default)]
    returned_quantity: i32,
    #[serde(default)]
    unavailable_quantity: i32,
    #[serde(default)]
    status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    parts_blocker: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetVendorShopLinkView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    maintenance_issue_id: String,
    #[serde(default)]
    maintenance_issue_route: String,
    #[serde(default)]
    repair_order_id: String,
    #[serde(default)]
    repair_order_route: String,
    #[serde(default)]
    vendor_id: String,
    #[serde(default)]
    vendor_route: String,
    #[serde(default)]
    vendor_name: String,
    #[serde(default)]
    shop_location_id: Option<String>,
    #[serde(default)]
    shop_location_route: Option<String>,
    #[serde(default)]
    shop_location_name: String,
    #[serde(default)]
    contact_name: String,
    #[serde(default)]
    contact_phone: Option<String>,
    #[serde(default)]
    contact_email: Option<String>,
    #[serde(default)]
    terminal: Option<String>,
    #[serde(default)]
    asset_type: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    estimate_amount: Option<f64>,
    #[serde(default)]
    invoice_number: Option<String>,
    #[serde(default)]
    performance_score: f64,
    #[serde(default)]
    repair_turnaround_days: Option<f64>,
    #[serde(default)]
    estimate_accuracy_percent: Option<f64>,
    #[serde(default)]
    repeat_repair_count: i32,
    #[serde(default)]
    invoice_dispute_count: Option<i32>,
    #[serde(default)]
    compliance_document_quality_score: Option<f64>,
    #[serde(default)]
    service_availability_percent: Option<f64>,
    #[serde(default)]
    vendor_review_task_route: Option<String>,
    #[serde(default)]
    vendor_review_required: bool,
    #[serde(default)]
    poor_performance: bool,
    #[serde(default)]
    financial_metrics_restricted: bool,
    #[serde(default)]
    preferred: bool,
    #[serde(default)]
    preference_label: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetWarrantyView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    maintenance_issue_route: Option<String>,
    #[serde(default)]
    warranty_provider: String,
    #[serde(default)]
    coverage_type: String,
    #[serde(default)]
    start_date: String,
    #[serde(default)]
    expiration_date: String,
    #[serde(default)]
    mileage_limit: Option<i32>,
    #[serde(default)]
    hour_limit: Option<i32>,
    #[serde(default)]
    claim_number: Option<String>,
    #[serde(default)]
    claim_status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    warranty_document_id: String,
    #[serde(default)]
    warranty_document_route: String,
    #[serde(default)]
    eligibility_status: String,
    #[serde(default)]
    eligibility_label: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLeaseLifecycleView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    lease_start: String,
    #[serde(default)]
    lease_end: String,
    #[serde(default)]
    lessor: String,
    #[serde(default)]
    return_requirements: String,
    #[serde(default)]
    mileage_limit: Option<i32>,
    #[serde(default)]
    hour_limit: Option<i32>,
    #[serde(default)]
    buyout_option: bool,
    #[serde(default)]
    buyout_amount: Option<f64>,
    #[serde(default)]
    renewal_state: String,
    #[serde(default)]
    return_state: String,
    #[serde(default)]
    renewal_task_id: Option<String>,
    #[serde(default)]
    renewal_task_route: Option<String>,
    #[serde(default)]
    return_task_id: Option<String>,
    #[serde(default)]
    return_task_route: Option<String>,
    #[serde(default)]
    lifecycle_status: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    expiring_lease: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLeaseBuyoutReturnView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    workflow_state: String,
    #[serde(default)]
    status_label: String,
    #[serde(default)]
    buyout_review: bool,
    #[serde(default)]
    return_inspection_completed: bool,
    #[serde(default)]
    return_document_id: String,
    #[serde(default)]
    return_document_route: String,
    #[serde(default)]
    decision_document_id: String,
    #[serde(default)]
    decision_document_route: String,
    #[serde(default)]
    final_mileage: i32,
    #[serde(default)]
    damage_review: String,
    #[serde(default)]
    approval_state: String,
    #[serde(default)]
    approved_by: Option<String>,
    #[serde(default)]
    approved_at: Option<String>,
    #[serde(default)]
    dispatch_blocked: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetAccountingLinkageView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    accounting_asset_id: Option<String>,
    #[serde(default)]
    depreciation_group: Option<String>,
    #[serde(default)]
    cost_center: Option<String>,
    #[serde(default)]
    acquisition_date: Option<String>,
    #[serde(default)]
    disposal_date: Option<String>,
    #[serde(default)]
    financial_owner: Option<String>,
    #[serde(default)]
    accounting_export_state: String,
    #[serde(default)]
    accounting_export_route: String,
    #[serde(default)]
    accounting_fields_restricted: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDepreciationProfileView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    depreciation_method: String,
    #[serde(default)]
    useful_life_months: i32,
    #[serde(default)]
    salvage_value_amount: Option<f64>,
    #[serde(default)]
    book_value_amount: Option<f64>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    depreciation_status: String,
    #[serde(default)]
    retirement_linked: bool,
    #[serde(default)]
    retirement_route: String,
    #[serde(default)]
    disposal_linked: bool,
    #[serde(default)]
    disposal_route: String,
    #[serde(default)]
    depreciation_fields_restricted: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetReplacementPlanView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    age_months: i32,
    #[serde(default)]
    mileage: i32,
    #[serde(default)]
    maintenance_cost_amount: Option<f64>,
    #[serde(default)]
    downtime_days: i32,
    #[serde(default)]
    utilization_percentage: Option<f64>,
    #[serde(default)]
    lease_expires_at: Option<String>,
    #[serde(default)]
    replacement_recommendation: String,
    #[serde(default)]
    replacement_budget_amount: Option<f64>,
    #[serde(default)]
    recommended_replacement_date: Option<String>,
    #[serde(default)]
    planning_task_id: Option<String>,
    #[serde(default)]
    planning_task_route: Option<String>,
    #[serde(default)]
    recommendation_reason: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    financial_recommendation_values_restricted: bool,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetSecurityTheftCaseView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    theft_status: String,
    #[serde(default)]
    stolen: bool,
    #[serde(default)]
    suspected_theft: bool,
    #[serde(default)]
    recovered: bool,
    #[serde(default)]
    reported_at: Option<String>,
    #[serde(default)]
    recovered_at: Option<String>,
    #[serde(default)]
    police_report_number: Option<String>,
    #[serde(default)]
    police_report_restricted: bool,
    #[serde(default)]
    last_known_location: Option<String>,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    sensitive_security_details: Option<String>,
    #[serde(default)]
    sensitive_security_details_restricted: bool,
    #[serde(default)]
    dispatch_blocked: bool,
    #[serde(default)]
    dispatch_prevention_reason: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetInsuranceClaimView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    accident_reference: Option<String>,
    #[serde(default)]
    accident_route: Option<String>,
    #[serde(default)]
    damage_report_id: Option<String>,
    #[serde(default)]
    damage_route: Option<String>,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    maintenance_route: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    document_ids: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    document_routes: Vec<String>,
    #[serde(default)]
    accounting_reference: Option<String>,
    #[serde(default)]
    accounting_route: Option<String>,
    #[serde(default)]
    claim_number: String,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    claim_amount: Option<f64>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    claim_financial_fields_restricted: bool,
    #[serde(default)]
    claim_status: String,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetRegulatoryJurisdictionRuleView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    asset_type: String,
    #[serde(default)]
    operating_region: String,
    #[serde(default)]
    permit_type: String,
    #[serde(default)]
    inspection_rule: String,
    #[serde(default)]
    compliance_document_id: Option<String>,
    #[serde(default)]
    compliance_document_route: Option<String>,
    #[serde(default)]
    requirement_status: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    jurisdiction_blockers: Vec<String>,
    #[serde(default)]
    missing_permit_blocker: bool,
    #[serde(default)]
    expired_requirement_blocker: bool,
    #[serde(default)]
    assignment_blocked: bool,
    #[serde(default)]
    jurisdiction_matching: bool,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    resolution: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetPermitRoutingRuleView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    asset_type: String,
    #[serde(default)]
    lane: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    jurisdiction: String,
    #[serde(default)]
    commodity: Option<String>,
    #[serde(default)]
    size_class: Option<String>,
    #[serde(default)]
    weight_lbs: Option<i32>,
    #[serde(default)]
    required_permit_type: String,
    #[serde(default)]
    permit_document_id: Option<String>,
    #[serde(default)]
    permit_document_route: Option<String>,
    #[serde(default)]
    missing_permit_blocker: bool,
    #[serde(default)]
    assignment_blocked: bool,
    #[serde(default)]
    permit_matching: bool,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetEnvironmentalComplianceView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    emissions_class: String,
    #[serde(default)]
    fuel_type: String,
    #[serde(default)]
    clean_air_restrictions: Option<String>,
    #[serde(default)]
    carb_required: bool,
    #[serde(default)]
    jurisdictional_requirements: Option<String>,
    #[serde(default)]
    reporting_eligible: bool,
    #[serde(default)]
    reporting_region: Option<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    environmental_compliance_blockers: Vec<String>,
    #[serde(default)]
    environmental_blocker: bool,
    #[serde(default)]
    regulatory_report_export_route: Option<String>,
    #[serde(default)]
    regulatory_report_export_restricted: bool,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetStaleDataReviewView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    reviewed_sections: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    stale_sections: Vec<String>,
    #[serde(default)]
    policy_days: i32,
    #[serde(default)]
    last_reviewed_at: Option<String>,
    #[serde(default)]
    review_completed_at: Option<String>,
    #[serde(default)]
    next_review_due_at: String,
    #[serde(default)]
    review_status: String,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    owner_task_route: String,
    #[serde(default)]
    review_outcome: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    review_due: bool,
    #[serde(default)]
    stale_data_flag: bool,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDataOwnershipLabelView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    section_key: String,
    #[serde(default)]
    accountable_owner_group: String,
    #[serde(default)]
    task_owner_group: String,
    #[serde(default)]
    approval_owner_group: String,
    #[serde(default)]
    data_quality_owner_group: String,
    #[serde(default)]
    audit_owner_group: String,
    #[serde(default)]
    task_route: String,
    #[serde(default)]
    approval_route: String,
    #[serde(default)]
    data_quality_route: String,
    #[serde(default)]
    audit_scope: String,
    #[serde(default)]
    inspector_visible: bool,
    #[serde(default)]
    owner_routing_complete: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLegalHoldView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    hold_state: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    hold_reason: String,
    #[serde(default)]
    hold_owner: String,
    #[serde(default)]
    effective_at: String,
    #[serde(default)]
    release_approval: String,
    #[serde(default)]
    release_approved_by: Option<String>,
    #[serde(default)]
    release_approved_at: Option<String>,
    #[serde(default)]
    release_reason: Option<String>,
    #[serde(default)]
    destructive_actions_blocked: bool,
    #[serde(default)]
    purge_blocked: bool,
    #[serde(default)]
    release_approval_required: bool,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetRecordLockView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    locked_section: String,
    #[serde(default)]
    lock_version: i64,
    #[serde(default)]
    locked_by: String,
    #[serde(default)]
    lock_reason: String,
    #[serde(default)]
    conflict_detected: bool,
    #[serde(default)]
    newer_data_preserved: bool,
    #[serde(default)]
    preserved_version: serde_json::Value,
    #[serde(default)]
    warning_message: Option<String>,
    #[serde(default)]
    overwrite_warning: bool,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetLifecycleStateView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    lifecycle_state: String,
    #[serde(default)]
    previous_state: Option<String>,
    #[serde(default)]
    transition_reason: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    side_effects: Vec<String>,
    #[serde(default)]
    assignment_allowed: bool,
    #[serde(default)]
    dispatch_hold_applied: bool,
    #[serde(default)]
    maintenance_release_required: bool,
    #[serde(default)]
    approval_required: bool,
    #[serde(default)]
    transition_allowed: bool,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetApprovalWorkflowView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    approval_action: String,
    #[serde(default)]
    approval_status: String,
    #[serde(default)]
    approver: Option<String>,
    #[serde(default)]
    approval_timestamp: Option<String>,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    rejection_note: Option<String>,
    #[serde(default)]
    applies_to_route: String,
    #[serde(default)]
    approved_effective: bool,
    #[serde(default)]
    operational_effect_allowed: bool,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetCommandEventBoundaryView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    command_route: String,
    #[serde(default)]
    event_name: String,
    #[serde(default)]
    boundary_type: String,
    #[serde(default)]
    append_only_required: bool,
    #[serde(default)]
    read_model_only_state: bool,
    #[serde(default)]
    command_owns_event: bool,
    #[serde(default)]
    violation_blocked: bool,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDowntimeReasonView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    downtime_reason: String,
    #[serde(default)]
    unavailable_state: bool,
    #[serde(default)]
    reason_required: bool,
    #[serde(default)]
    reportable: bool,
    #[serde(default)]
    report_route: Option<String>,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_by: Option<String>,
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
struct AssetNotificationRulesResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    rules: Vec<AssetNotificationRule>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    active_notifications: Vec<AssetNotificationCandidate>,
    #[serde(default)]
    suppressed_duplicate_count: i64,
    #[serde(default)]
    bounded_by: i64,
    #[serde(default)]
    notification_route: String,
    #[serde(default)]
    audit: AssetNotificationAuditSummary,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetNotificationRule {
    #[serde(default)]
    rule_key: String,
    #[serde(default)]
    event_type: String,
    #[serde(default)]
    owner_group: String,
    #[serde(default)]
    terminal: String,
    #[serde(default)]
    asset_type: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    route_target: String,
    #[serde(default)]
    source_route: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    audit_operation: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetNotificationCandidate {
    #[serde(default)]
    notification_key: String,
    #[serde(default)]
    event_type: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    owner_group: String,
    #[serde(default)]
    terminal: String,
    #[serde(default)]
    asset_type: String,
    #[serde(default)]
    route_target: String,
    #[serde(default)]
    source_route: String,
    #[serde(default)]
    source_record: Option<String>,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    dedupe_key: String,
    #[serde(default)]
    audit_operation: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct AssetNotificationAuditSummary {
    #[serde(default)]
    operation: String,
    #[serde(default)]
    route: String,
    #[serde(default)]
    active_notification_count: i64,
    #[serde(default)]
    suppressed_duplicate_count: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetEventStreamResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    events: Vec<AssetEventStreamRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    categories: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    requested_categories: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    redacted_fields: Vec<String>,
    #[serde(default)]
    bounded_by: i64,
    #[serde(default)]
    event_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetEventStreamRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    operation: String,
    #[serde(default)]
    route: String,
    #[serde(default)]
    actor_email: Option<String>,
    #[serde(default)]
    occurred_at: String,
    #[serde(default)]
    linked_record_type: Option<String>,
    #[serde(default)]
    linked_record_id: Option<String>,
    #[serde(default)]
    payload: serde_json::Value,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    redacted_fields: Vec<String>,
    #[serde(default)]
    correlation_id: Option<String>,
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
    event_stream: i64,
    #[serde(default)]
    notifications: i64,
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetInspectionChecklistTemplatesResponse {
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    templates: Vec<AssetInspectionChecklistTemplateView>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetInspectionChecklistTemplateView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    template_name: String,
    #[serde(default)]
    template_version: i32,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    asset_type_scope: Option<String>,
    #[serde(default)]
    terminal_scope: Option<String>,
    #[serde(default)]
    jurisdiction_scope: Option<String>,
    #[serde(default)]
    customer_requirement_scope: Option<String>,
    #[serde(default)]
    item_count: usize,
    #[serde(default)]
    requires_photos: bool,
    #[serde(default)]
    requires_notes: bool,
    #[serde(default)]
    pass_fail_fields: bool,
    #[serde(default)]
    supersedes_template_id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDvirReportsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    dvir_reports: Vec<AssetDvirReportView>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDvirReportView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    dvir_type: String,
    #[serde(default)]
    driver_name: String,
    #[serde(default)]
    inspection_at: String,
    #[serde(default)]
    odometer_miles: Option<i64>,
    #[serde(default)]
    defect_count: usize,
    #[serde(default)]
    critical_defect_count: i32,
    #[serde(default)]
    unresolved_critical_defects: bool,
    #[serde(default)]
    driver_signature: String,
    #[serde(default)]
    mechanic_review_status: String,
    #[serde(default)]
    repair_certification: Option<String>,
    #[serde(default)]
    release_status: String,
    #[serde(default)]
    asset_hold_applied: bool,
    #[serde(default)]
    hold_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetPreTripInspectionsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    pre_trip_inspections: Vec<AssetPreTripInspectionView>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetPreTripInspectionView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    load_assignment_id: Option<String>,
    #[serde(default)]
    load_assignment_route: Option<String>,
    #[serde(default)]
    driver_name: String,
    #[serde(default)]
    inspection_at: String,
    #[serde(default)]
    odometer_miles: Option<i64>,
    #[serde(default)]
    checklist_item_count: usize,
    #[serde(default)]
    defect_count: i32,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    photo_document_ids: Vec<String>,
    #[serde(default)]
    signature: String,
    #[serde(default)]
    result: String,
    #[serde(default)]
    dispatch_blocked: bool,
    #[serde(default)]
    maintenance_hold_applied: bool,
    #[serde(default)]
    hold_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetPostTripInspectionsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    post_trip_inspections: Vec<AssetPostTripInspectionView>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetPostTripInspectionView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    completed_load_assignment_id: Option<String>,
    #[serde(default)]
    completed_load_assignment_route: Option<String>,
    #[serde(default)]
    driver_name: String,
    #[serde(default)]
    inspection_at: String,
    #[serde(default)]
    odometer_miles: Option<i64>,
    #[serde(default)]
    checklist_item_count: usize,
    #[serde(default)]
    defect_count: i32,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    photo_document_ids: Vec<String>,
    #[serde(default)]
    signature: String,
    #[serde(default)]
    result: String,
    #[serde(default)]
    maintenance_required: bool,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    maintenance_issue_route: Option<String>,
    #[serde(default)]
    maintenance_routed: bool,
    #[serde(default)]
    asset_hold_applied: bool,
    #[serde(default)]
    hold_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDriverReportedDefectsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    driver_reported_defects: Vec<AssetDriverReportedDefectView>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetDriverReportedDefectView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    driver_name: String,
    #[serde(default)]
    reported_at: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    notes: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    photo_document_ids: Vec<String>,
    #[serde(default)]
    asset_hold_recommended: bool,
    #[serde(default)]
    asset_hold_applied: bool,
    #[serde(default)]
    hold_route: String,
    #[serde(default)]
    maintenance_work_order_id: Option<String>,
    #[serde(default)]
    maintenance_work_order_route: Option<String>,
    #[serde(default)]
    maintenance_issue_id: Option<String>,
    #[serde(default)]
    maintenance_issue_route: Option<String>,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetMobileInspectionDraftsResponse {
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    mobile_inspection_drafts: Vec<AssetMobileInspectionDraftView>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct AssetMobileInspectionDraftView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    inspection_type: String,
    #[serde(default)]
    driver_name: String,
    #[serde(default)]
    device_id: String,
    #[serde(default)]
    client_draft_id: String,
    #[serde(default)]
    offline_created_at: Option<String>,
    #[serde(default)]
    last_synced_at: String,
    #[serde(default)]
    checklist_item_count: usize,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    required_photo_keys: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    photo_document_ids: Vec<String>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    missing_required_photos: Vec<String>,
    #[serde(default)]
    signature_present: bool,
    #[serde(default)]
    status: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    validation_errors: Vec<String>,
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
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
    #[serde(default)]
    active_reservation_count: Option<i32>,
    #[serde(default)]
    next_reservation_start: Option<String>,
    #[serde(default)]
    reservation_state: Option<String>,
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
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-network-route">
            <p class="asset-browser-support-notice" role="status">
                "Use a current supported browser for Assets. This browser cannot safely run the Assets workspace."
            </p>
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
                        <div class="table-scroll" tabindex="0" aria-label="Assets table scroll area">
                            <table class="data-table" role="grid" aria-label="Assets directory">
                                <thead>
                                    <tr>
                                        {COLUMNS.iter().map(|column| view! { <th scope="col">{*column}</th> }).collect_view()}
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
                                        aria-describedby="asset-create-feedback"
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
                                                    aria-describedby="asset-create-feedback"
                                                    aria-invalid=move || asset_create_validation_error(&create_draft.get()).is_some().to_string()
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
                                                aria-describedby="asset-create-feedback"
                                                aria-invalid=move || asset_create_validation_error(&create_draft.get()).is_some().to_string()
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
                                                aria-describedby="asset-create-feedback"
                                                aria-invalid=move || asset_create_validation_error(&create_draft.get()).is_some().to_string()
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
                                        {move || create_feedback.get().map(|message| view! { <p id="asset-create-feedback" class="form-feedback" role="status" aria-live="polite">{message}</p> })}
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

#[component]
pub fn AssetShopAppointmentsPage() -> impl IntoView {
    let params = use_params_map();
    let appointments = create_rw_signal(Vec::<AssetShopAppointmentRow>::new());
    let state = create_rw_signal(AssetShellState::Loading);
    let asset_id = create_memo(move |_| {
        params.with(|params| params.get("asset_id").cloned().unwrap_or_default())
    });

    create_effect(move |_| {
        let asset_id = asset_id.get();
        if asset_id.trim().is_empty() {
            state.set(AssetShellState::Error(
                "Asset shop appointments unavailable.".to_string(),
            ));
            appointments.set(Vec::new());
            return;
        }

        let route = asset_shop_appointments_route(&asset_id);
        state.set(AssetShellState::Loading);
        appointments.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<AssetShopAppointmentListResponse>().await {
                        Ok(payload) => {
                            if payload.appointments.is_empty() {
                                state.try_set(AssetShellState::Empty);
                            } else {
                                state.try_set(AssetShellState::Ready);
                            }
                            appointments.try_set(payload.appointments);
                        }
                        Err(_) => {
                            state.try_set(AssetShellState::Error(
                                "Asset shop appointments unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(AssetShellState::Error(
                        "Asset shop appointments unavailable.".to_string(),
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
                    <h1>"Shop Appointments"</h1>
                </div>
                <div class="header-actions">
                    <a class="secondary-action" href="/assets">"Assets"</a>
                    <a class="secondary-action" href=move || format!("/assets/{}/maintenance", urlencoding::encode(asset_id.get().trim()))>"Maintenance"</a>
                </div>
            </div>
            <main class="work-area">
                <div class="data-panel">
                    <div class="panel-toolbar">
                        <h2>{move || asset_id.get()}</h2>
                    </div>
                    {move || {
                        let rows = appointments.get();
                        if rows.is_empty() {
                            view! {
                                <p class="empty-state">{asset_shell_state_label(&state.get())}</p>
                            }.into_view()
                        } else {
                            view! {
                                <div class="inspector-stack">
                                    {rows.into_iter().map(|appointment| {
                                        let title = format!("{} / {}", appointment.vendor, appointment.appointment_at);
                                        view! {
                                            <section class="asset-inspector-section" data-appointment-id=appointment.id.clone()>
                                                <h3>{title}</h3>
                                                <dl class="detail-list">
                                                    {asset_shop_appointment_rows(&appointment).into_iter().map(|(label, value)| view! {
                                                        <>
                                                            <dt>{label}</dt>
                                                            <dd>{value}</dd>
                                                        </>
                                                    }).collect_view()}
                                                </dl>
                                            </section>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_view()
                        }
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
                let row_label = format!("Asset {}", cells[0]);
                view! {
                    <tr
                        class:selected=is_selected
                        tabindex="0"
                        aria-selected=is_selected.to_string()
                        aria-label=row_label
                    >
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

fn asset_shop_appointments_route(asset_id: &str) -> String {
    format!(
        "/api/assets/{}/shop-appointments",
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
            "SLA policy".to_string(),
            asset_cell(summary.sla_policy_key.clone()),
        ),
        (
            "SLA due".to_string(),
            asset_cell(summary.sla_due_at.clone()),
        ),
        (
            "SLA state".to_string(),
            asset_cell(summary.sla_state.clone()),
        ),
        (
            "SLA due soon".to_string(),
            asset_bool_cell(summary.sla_due_soon, "Yes", "No"),
        ),
        (
            "SLA overdue".to_string(),
            asset_bool_cell(summary.sla_overdue, "Yes", "No"),
        ),
        (
            "SLA breached".to_string(),
            asset_bool_cell(summary.sla_breached, "Yes", "No"),
        ),
        (
            "SLA task".to_string(),
            asset_cell(summary.sla_task_route.clone()),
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
        .map(|value| format!("${value:.2}"))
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

fn asset_joined_cell(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(", ")
    }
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
                "Sandbox" => detail
                    .map(|detail| asset_sandbox_rows(detail.sandbox.as_ref()))
                    .unwrap_or_else(|| asset_sandbox_rows(None)),
                "Availability" => detail
                    .map(|detail| asset_availability_rows(&detail.availability))
                    .unwrap_or_else(|| asset_availability_rows_from_asset(asset)),
                "Hierarchy" => detail
                    .map(asset_hierarchy_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Yard" => detail
                    .map(asset_yard_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Reservations" => detail
                    .map(asset_reservation_detail_rows)
                    .unwrap_or_else(|| asset_reservation_rows_from_asset(asset, detail_state)),
                "Compatibility" => detail
                    .map(asset_compatibility_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Damage" => detail
                    .map(asset_damage_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Incidents" => detail
                    .map(asset_incident_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Fuel/Energy" => detail
                    .map(asset_fuel_energy_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Reefer Controls" => detail
                    .map(asset_reefer_controls_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Reefer Temperature" => detail
                    .map(asset_reefer_temperature_history_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Reefer Alarms" => detail
                    .map(asset_reefer_alarm_history_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Reefer Calibration" => detail
                    .map(asset_reefer_calibration_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Tire Components" => detail
                    .map(asset_tire_component_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Brake Components" => detail
                    .map(asset_brake_component_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Parts Inventory" => detail
                    .map(asset_parts_inventory_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Vendor Shops" => detail
                    .map(asset_vendor_shop_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Shop Appointments" => detail
                    .map(asset_shop_appointment_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Warranties" => detail
                    .map(asset_warranty_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Lease Lifecycle" => detail
                    .map(asset_lease_lifecycle_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Lease Buyout Return" => detail
                    .map(asset_lease_buyout_return_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Accounting Linkage" => detail
                    .map(asset_accounting_linkage_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Depreciation" => detail
                    .map(asset_depreciation_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Replacement Planning" => detail
                    .map(asset_replacement_planning_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Security/Theft" => detail
                    .map(asset_security_theft_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Insurance Claims" => detail
                    .map(asset_insurance_claim_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Jurisdiction Rules" => detail
                    .map(asset_regulatory_jurisdiction_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Permit Routing" => detail
                    .map(asset_permit_routing_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Environmental Compliance" => detail
                    .map(asset_environmental_compliance_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Stale Review" => detail
                    .map(asset_stale_data_review_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Ownership Labels" => detail
                    .map(asset_data_ownership_label_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Legal Hold" => detail
                    .map(asset_legal_hold_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Record Lock" => detail
                    .map(asset_record_lock_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Lifecycle State" => detail
                    .map(asset_lifecycle_state_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Approvals" => detail
                    .map(asset_approval_workflow_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Command/Event Boundary" => detail
                    .map(asset_command_event_boundary_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Downtime Reason" => detail
                    .map(asset_downtime_reason_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Inspection Templates" => detail
                    .map(asset_inspection_template_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "DVIR" => detail
                    .map(asset_dvir_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Pre-trip" => detail
                    .map(asset_pre_trip_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Post-trip" => detail
                    .map(asset_post_trip_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Driver Defects" => detail
                    .map(asset_driver_defect_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Mobile Inspection" => detail
                    .map(asset_mobile_inspection_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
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
                "Geofence Events" => detail
                    .map(asset_geofence_event_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Utilization" => detail
                    .map(asset_utilization_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Utilization Forecast" => detail
                    .map(asset_utilization_forecast_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Loads" => detail
                    .map(asset_load_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Event Stream" => detail
                    .map(asset_event_stream_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Activity" => detail
                    .map(asset_activity_detail_rows)
                    .unwrap_or_else(|| asset_pending_detail_rows(detail_state)),
                "Notifications" => detail
                    .map(asset_notification_detail_rows)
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

fn asset_is_sandbox_record(sandbox_record: bool, test_record: bool) -> bool {
    sandbox_record || test_record
}

fn asset_default_production_view_allows_record(sandbox_record: bool, test_record: bool) -> bool {
    !asset_is_sandbox_record(sandbox_record, test_record)
}

fn asset_sandbox_rows(summary: Option<&AssetSandboxSummary>) -> Vec<(String, String)> {
    let Some(summary) = summary else {
        return vec![("Sandbox".to_string(), "Production record".to_string())];
    };

    if !asset_is_sandbox_record(summary.sandbox_record, summary.test_record) {
        return vec![("Sandbox".to_string(), "Production record".to_string())];
    }

    vec![
        (
            "Record type".to_string(),
            if summary.test_record {
                "Test record".to_string()
            } else {
                "Sandbox record".to_string()
            },
        ),
        (
            "Reason".to_string(),
            summary
                .sandbox_reason
                .clone()
                .unwrap_or_else(|| "Reason required before production use".to_string()),
        ),
        (
            "Owner".to_string(),
            summary
                .sandbox_owner
                .clone()
                .unwrap_or_else(|| "Unassigned".to_string()),
        ),
        (
            "Created".to_string(),
            summary
                .sandbox_created_at
                .clone()
                .unwrap_or_else(|| "Unknown".to_string()),
        ),
        (
            "Created by".to_string(),
            summary
                .sandbox_created_by
                .clone()
                .unwrap_or_else(|| "Unknown".to_string()),
        ),
        (
            "Blocked actions".to_string(),
            if summary.production_blocked_actions.is_empty() {
                "production loads, exports, assignments, maintenance, compliance, and telematics automations".to_string()
            } else {
                summary.production_blocked_actions.join(", ")
            },
        ),
        (
            "Audit".to_string(),
            summary
                .audit_state
                .clone()
                .unwrap_or_else(|| "asset_sandbox_record_policy_update".to_string()),
        ),
    ]
}

fn asset_hierarchy_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.hierarchy.is_empty() {
        return vec![("Linked assets".to_string(), "No linked assets".to_string())];
    }

    let mut rows = vec![(
        "Linked assets".to_string(),
        detail.hierarchy.len().to_string(),
    )];
    rows.extend(detail.hierarchy.iter().map(|relationship| {
        let label = asset_hierarchy_relationship_label(&relationship.relationship_type);
        let value = [
            relationship.related_unit_number.clone(),
            asset_cell(relationship.related_asset_type.clone()),
            asset_cell(relationship.related_status.clone()),
            asset_cell(relationship.relationship_label.clone()),
        ]
        .into_iter()
        .filter(|part| part != "-")
        .collect::<Vec<_>>()
        .join(" / ");
        (label, value)
    }));
    rows
}

fn asset_hierarchy_relationship_label(relationship_type: &str) -> String {
    match relationship_type {
        "tractor_trailer" => "Tractor-trailer".to_string(),
        "container_chassis" => "Container-chassis".to_string(),
        "dolly" => "Dolly".to_string(),
        "parent_child" => "Parent-child".to_string(),
        other => other
            .replace('_', " ")
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn asset_yard_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    match detail.yard_state.as_ref() {
        Some(yard) => vec![
            ("Yard".to_string(), asset_cell(Some(yard.yard.clone()))),
            (
                "Parking spot".to_string(),
                asset_cell(yard.parking_spot.clone()),
            ),
            (
                "Move status".to_string(),
                asset_yard_move_status_label(&yard.move_status),
            ),
            (
                "Checked in".to_string(),
                asset_cell(yard.checked_in_at.clone()),
            ),
            (
                "Checked out".to_string(),
                asset_cell(yard.checked_out_at.clone()),
            ),
            ("Notes".to_string(), asset_cell(yard.yard_notes.clone())),
            (
                "Availability".to_string(),
                asset_cell(detail.availability.status.clone()),
            ),
        ],
        None => vec![("Yard state".to_string(), "No yard state".to_string())],
    }
}

fn asset_yard_move_status_label(move_status: &str) -> String {
    match move_status {
        "checked_in" => "Checked in".to_string(),
        "moving" => "Moving".to_string(),
        "spotted" => "Spotted".to_string(),
        "checked_out" => "Checked out".to_string(),
        "departed" => "Departed".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_reservation_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.reservations.is_empty() {
        return vec![("Reservations".to_string(), "No reservations".to_string())];
    }
    let mut rows = vec![(
        "Active reservations".to_string(),
        detail
            .reservations
            .iter()
            .filter(|reservation| matches!(reservation.status.as_str(), "active" | "held"))
            .count()
            .to_string(),
    )];
    rows.extend(detail.reservations.iter().take(5).map(|reservation| {
        let label = asset_reservation_target_label(&reservation.reserved_for_type);
        let target = reservation
            .reserved_for_label
            .clone()
            .or_else(|| reservation.reserved_for_id.clone())
            .unwrap_or_else(|| "Unspecified target".to_string());
        (
            label,
            format!(
                "{} / {} to {} / {}",
                target, reservation.starts_at, reservation.ends_at, reservation.status
            ),
        )
    }));
    rows
}

fn asset_reservation_rows_from_asset(
    asset: &AssetRow,
    state: &AssetShellState,
) -> Vec<(String, String)> {
    if asset.active_reservation_count.unwrap_or_default() > 0 {
        vec![
            (
                "Active reservations".to_string(),
                asset
                    .active_reservation_count
                    .unwrap_or_default()
                    .to_string(),
            ),
            (
                "Next reservation".to_string(),
                asset_cell(asset.next_reservation_start.clone()),
            ),
            (
                "Reservation state".to_string(),
                asset_cell(asset.reservation_state.clone()),
            ),
        ]
    } else {
        asset_pending_detail_rows(state)
    }
}

fn asset_reservation_target_label(target_type: &str) -> String {
    match target_type {
        "load" => "Load reservation".to_string(),
        "customer" => "Customer reservation".to_string(),
        "driver" => "Driver reservation".to_string(),
        "carrier" => "Carrier reservation".to_string(),
        "maintenance" => "Maintenance reservation".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_compatibility_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(rules) = detail.compatibility_rules.as_ref() else {
        return vec![(
            "Compatibility".to_string(),
            "No compatibility rules".to_string(),
        )];
    };

    let mut rows = vec![
        (
            "Decision".to_string(),
            if detail.compatibility_decision.compatible {
                "Compatible".to_string()
            } else {
                format!(
                    "Blocked: {}",
                    detail.compatibility_decision.blockers.join(", ")
                )
            },
        ),
        (
            "Customer".to_string(),
            asset_cell(rules.customer_requirements.clone()),
        ),
        (
            "Commodity".to_string(),
            asset_cell(rules.commodity_requirements.clone()),
        ),
        (
            "Lane".to_string(),
            asset_cell(rules.lane_requirements.clone()),
        ),
        (
            "Equipment".to_string(),
            asset_cell(rules.equipment_requirements.clone()),
        ),
        (
            "Carrier".to_string(),
            asset_cell(rules.carrier_requirements.clone()),
        ),
        (
            "Compliance".to_string(),
            asset_cell(rules.compliance_requirements.clone()),
        ),
        (
            "Capability".to_string(),
            asset_cell(rules.capability_requirements.clone()),
        ),
        (
            "Override policy".to_string(),
            asset_compatibility_override_policy(rules),
        ),
    ];
    if rules.temperature_min_f.is_some() || rules.temperature_max_f.is_some() {
        rows.push((
            "Temperature".to_string(),
            match (rules.temperature_min_f, rules.temperature_max_f) {
                (Some(min), Some(max)) => format!("{min}F to {max}F"),
                (Some(min), None) => format!("{min}F minimum"),
                (None, Some(max)) => format!("{max}F maximum"),
                (None, None) => "-".to_string(),
            },
        ));
    }
    rows
}

fn asset_compatibility_override_policy(rules: &AssetCompatibilityRuleRecord) -> String {
    match (rules.override_allowed, rules.override_requires_reason) {
        (true, true) => "Allowed with reason".to_string(),
        (true, false) => "Allowed".to_string(),
        (false, _) => "Not allowed".to_string(),
    }
}

fn asset_damage_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.damage_reports.is_empty() {
        return vec![("Damage".to_string(), "No damage reports".to_string())];
    }

    let mut rows = vec![
        (
            "Open reports".to_string(),
            detail
                .damage_reports
                .iter()
                .filter(|damage| {
                    matches!(
                        damage.status.as_str(),
                        "open" | "in_repair" | "claim_pending"
                    )
                })
                .count()
                .to_string(),
        ),
        (
            "Dispatch blockers".to_string(),
            detail
                .damage_reports
                .iter()
                .filter(|damage| damage.dispatch_blocking)
                .count()
                .to_string(),
        ),
    ];
    rows.extend(detail.damage_reports.iter().take(5).map(|damage| {
        let mut value = vec![
            asset_damage_severity_label(&damage.severity),
            asset_cell(Some(damage.damage_location.clone())),
            asset_damage_status_label(&damage.status),
            asset_cell(Some(damage.reporter.clone())),
            asset_cell(Some(damage.reported_at.clone())),
        ];
        if damage.repair_required {
            value.push("Repair required".to_string());
        }
        if damage.dispatch_blocking {
            value.push("Dispatch hold".to_string());
        }
        if let Some(claim_id) = damage.claim_id.clone() {
            value.push(format!("Claim {claim_id}"));
        }
        if let Some(document_ids) = damage.document_ids.clone() {
            value.push(format!("Documents {document_ids}"));
        }
        (asset_damage_location_label(damage), value.join(" / "))
    }));
    rows
}

fn asset_damage_location_label(damage: &AssetDamageReportRecord) -> String {
    format!(
        "Damage {}",
        asset_cell(Some(damage.damage_location.clone()))
    )
}

fn asset_damage_severity_label(severity: &str) -> String {
    match severity {
        "minor" => "Minor".to_string(),
        "moderate" => "Moderate".to_string(),
        "major" => "Major".to_string(),
        "critical" => "Critical".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_damage_status_label(status: &str) -> String {
    match status {
        "open" => "Open".to_string(),
        "in_repair" => "In repair".to_string(),
        "claim_pending" => "Claim pending".to_string(),
        "repaired" => "Repaired".to_string(),
        "closed" => "Closed".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_incident_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.incidents.is_empty() {
        return vec![("Incidents".to_string(), "No incidents".to_string())];
    }

    let mut rows = vec![
        (
            "Open incidents".to_string(),
            detail
                .incidents
                .iter()
                .filter(|incident| {
                    matches!(
                        incident.status.as_str(),
                        "open" | "investigating" | "claim_pending"
                    )
                })
                .count()
                .to_string(),
        ),
        (
            "Sensitive details".to_string(),
            if detail.incidents_sensitive_restricted {
                "Restricted".to_string()
            } else {
                "Visible".to_string()
            },
        ),
    ];
    rows.extend(detail.incidents.iter().take(5).map(|incident| {
        let mut value = vec![
            asset_incident_severity_label(&incident.severity),
            asset_cell(Some(incident.accident_date.clone())),
            asset_incident_status_label(&incident.status),
            asset_incident_tow_state_label(&incident.tow_state),
        ];
        if let Some(driver) = incident.driver.clone() {
            value.push(format!("Driver {driver}"));
        }
        if let Some(load_id) = incident.load_id.clone() {
            value.push(format!("Load {load_id}"));
        }
        if let Some(claim_id) = incident.claim_id.clone() {
            value.push(format!("Claim {claim_id}"));
        }
        if let Some(document_ids) = incident.document_ids.clone() {
            value.push(format!("Documents {document_ids}"));
        }
        if incident.sensitive_restricted {
            value.push("Sensitive restricted".to_string());
        } else if incident.police_report_number.is_some() || incident.injuries.is_some() {
            value.push("Sensitive details present".to_string());
        }
        if let Some(resolution) = incident.resolution.clone() {
            value.push(format!("Resolution {resolution}"));
        }
        (asset_incident_location_label(incident), value.join(" / "))
    }));
    rows
}

fn asset_incident_location_label(incident: &AssetIncidentRecord) -> String {
    format!("Incident {}", asset_cell(Some(incident.location.clone())))
}

fn asset_incident_severity_label(severity: &str) -> String {
    match severity {
        "minor" => "Minor".to_string(),
        "moderate" => "Moderate".to_string(),
        "major" => "Major".to_string(),
        "critical" => "Critical".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_incident_status_label(status: &str) -> String {
    match status {
        "open" => "Open".to_string(),
        "investigating" => "Investigating".to_string(),
        "claim_pending" => "Claim pending".to_string(),
        "resolved" => "Resolved".to_string(),
        "closed" => "Closed".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_incident_tow_state_label(tow_state: &str) -> String {
    match tow_state {
        "not_towed" => "Not towed".to_string(),
        "tow_required" => "Tow required".to_string(),
        "towed" => "Towed".to_string(),
        "released" => "Released".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_fuel_energy_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let fuel = &detail.fuel_energy;
    if fuel.events.is_empty() && fuel.summary.event_count == 0 {
        return vec![(
            "Fuel/Energy".to_string(),
            "No fuel or energy events".to_string(),
        )];
    }

    let summary = &fuel.summary;
    let mut rows = vec![
        (
            "Latest fuel".to_string(),
            match (
                summary.latest_fuel_level_percent,
                summary.latest_fuel_level_at.clone(),
            ) {
                (Some(level), Some(at)) => format!("{level:.1}% / {at}"),
                (Some(level), None) => format!("{level:.1}%"),
                _ => "-".to_string(),
            },
        ),
        (
            "Events".to_string(),
            format!(
                "{} total / {} fuel / {} energy",
                summary.event_count, summary.fuel_purchase_count, summary.energy_charge_count
            ),
        ),
        (
            "Volume".to_string(),
            format!(
                "{:.2} gallons / {:.2} kWh",
                summary.total_gallons, summary.total_kwh
            ),
        ),
        (
            "Cost".to_string(),
            if summary.costs_restricted {
                "Restricted".to_string()
            } else {
                summary
                    .total_cost_amount
                    .map(|value| format!("${value:.2}"))
                    .unwrap_or_else(|| "-".to_string())
            },
        ),
        (
            "Efficiency".to_string(),
            format!(
                "MPG {} / mi/kWh {}",
                asset_f64_cell(summary.fuel_efficiency_mpg),
                asset_f64_cell(summary.energy_efficiency_miles_per_kwh)
            ),
        ),
    ];
    rows.extend(fuel.events.iter().take(5).map(|event| {
        let mut value = vec![
            asset_cell(Some(event.occurred_at.clone())),
            asset_f64_cell(event.fuel_level_percent)
                .chars()
                .chain("%".chars())
                .collect::<String>(),
            format!("{:.2} gal", event.gallons.unwrap_or_default()),
            format!("{:.2} kWh", event.kwh.unwrap_or_default()),
            asset_cell(
                event
                    .driver_name
                    .clone()
                    .or_else(|| event.driver_id.clone()),
            ),
            event
                .load_id
                .clone()
                .map(|load_id| format!("Load {load_id}"))
                .unwrap_or_else(|| "-".to_string()),
        ];
        if let Some(card) = event.fuel_card_reference.clone() {
            value.push(format!("Card {card}"));
        }
        if let Some(invoice_id) = event.invoice_id.clone() {
            value.push(format!("Invoice {invoice_id}"));
        }
        if event.costs_restricted {
            value.push("Cost restricted".to_string());
        } else if let Some(cost) = event.cost_amount {
            value.push(asset_money_cell(Some(cost)));
        }
        (asset_fuel_energy_event_label(event), value.join(" / "))
    }));
    rows
}

fn asset_fuel_energy_event_label(event: &AssetFuelEnergyEvent) -> String {
    match event.event_type.as_str() {
        "fuel_purchase" => "Fuel purchase".to_string(),
        "energy_charge" => "Energy charge".to_string(),
        "fuel_level" => "Fuel level".to_string(),
        "efficiency_reading" => "Efficiency reading".to_string(),
        other => other.replace('_', " "),
    }
}

fn asset_reefer_controls_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(controls) = detail.reefer_controls.as_ref() else {
        return vec![("Reefer controls".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Setpoint".to_string(),
            controls
                .setpoint_f
                .map(|value| format!("{value:.2}"))
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Mode".to_string(),
            asset_reefer_mode_label(&controls.operating_mode),
        ),
        (
            "Fuel state".to_string(),
            asset_reefer_state_label(&controls.fuel_state),
        ),
        (
            "Alarm state".to_string(),
            asset_reefer_state_label(&controls.alarm_state),
        ),
        (
            "Temperature range".to_string(),
            match (controls.temperature_min_f, controls.temperature_max_f) {
                (Some(min), Some(max)) => format!("{min:.1}F to {max:.1}F"),
                (Some(min), None) => format!("{min:.1}F minimum"),
                (None, Some(max)) => format!("{max:.1}F maximum"),
                _ => "-".to_string(),
            },
        ),
        (
            "Commands".to_string(),
            if controls.remote_commands_restricted {
                "Restricted".to_string()
            } else if controls.command_available {
                "Available".to_string()
            } else {
                "Unavailable".to_string()
            },
        ),
        ("Last command".to_string(), {
            let value = [
                asset_cell(controls.last_command.clone()),
                asset_cell(controls.last_command_status.clone()),
                asset_cell(controls.last_command_error_code.clone()),
                asset_cell(controls.last_command_at.clone()),
            ]
            .into_iter()
            .filter(|part| part != "-")
            .collect::<Vec<_>>()
            .join(" / ");
            if value.is_empty() {
                "-".to_string()
            } else {
                value
            }
        }),
        (
            "Provider".to_string(),
            asset_cell(controls.provider_key.clone()),
        ),
        (
            "Updated".to_string(),
            asset_cell(controls.updated_at.clone()),
        ),
    ]
}

fn asset_reefer_mode_label(value: &str) -> String {
    match value {
        "cycle_sentry" => "Cycle sentry".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_reefer_state_label(value: &str) -> String {
    value
        .replace('_', " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn asset_reefer_temperature_history_detail_rows(
    detail: &AssetDetailResponse,
) -> Vec<(String, String)> {
    let history = &detail.reefer_temperature_history;
    if history.readings.is_empty() {
        return vec![(
            "Reefer Temperature".to_string(),
            "No temperature readings".to_string(),
        )];
    }
    let mut rows = vec![
        (
            "Latest state".to_string(),
            asset_cell(history.latest_state_label.clone()),
        ),
        (
            "Exceptions".to_string(),
            history.exception_count.to_string(),
        ),
    ];
    rows.extend(history.readings.iter().take(5).map(|reading| {
        let mut value = vec![
            format!("{:.1}F", reading.temperature_f),
            format!("setpoint {}", asset_f64_cell(reading.setpoint_f)),
            asset_cell(Some(reading.recorded_at.clone())),
            asset_cell(Some(reading.source.clone())),
            asset_cell(Some(reading.probe.clone())),
            asset_reefer_temperature_state_label(&reading.alarm_state),
        ];
        if let Some(route) = reading.tracking_route.clone() {
            value.push(format!("Tracking route {route}"));
        }
        if let Some(route) = reading.tasks_route.clone() {
            value.push(format!("Tasks route {route}"));
        }
        (reading.state_label.clone(), value.join(" / "))
    }));
    rows
}

fn asset_reefer_temperature_state_label(alarm_state: &str) -> String {
    match alarm_state {
        "none" => "In range".to_string(),
        "warning" => "Warning".to_string(),
        "critical" => "Critical".to_string(),
        "cleared" => "Cleared".to_string(),
        "unknown" => "Unknown".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_reefer_alarm_history_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let history = &detail.reefer_alarm_history;
    if history.alarms.is_empty() {
        return vec![("Reefer Alarms".to_string(), "No reefer alarms".to_string())];
    }
    let mut rows = vec![(
        "Unresolved critical".to_string(),
        history.unresolved_critical_count.to_string(),
    )];
    rows.extend(history.alarms.iter().take(5).map(|alarm| {
        let mut value = vec![
            asset_reefer_alarm_severity_label(&alarm.severity),
            asset_cell(Some(alarm.occurred_at.clone())),
            asset_cell(Some(alarm.provider.clone())),
            if alarm.cleared {
                format!(
                    "Cleared by {}",
                    asset_cell(alarm.cleared_by.clone()).replace('-', "unknown")
                )
            } else {
                "Unresolved".to_string()
            },
        ];
        if let Some(route) = alarm.tasks_route.clone() {
            value.push(format!("Tasks route {route}"));
        }
        if let Some(issue_id) = alarm.maintenance_issue_id.clone() {
            value.push(format!("Maintenance issue {issue_id}"));
        }
        if let Some(route) = alarm.maintenance_route.clone() {
            value.push(format!("Maintenance route {route}"));
        }
        (alarm.alarm_code.clone(), value.join(" / "))
    }));
    rows
}

fn asset_reefer_alarm_severity_label(severity: &str) -> String {
    match severity {
        "info" => "Info".to_string(),
        "warning" => "Warning".to_string(),
        "critical" => "Critical".to_string(),
        "cleared" => "Cleared".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_reefer_calibration_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(calibration) = detail.reefer_calibration.as_ref() else {
        return vec![(
            "Reefer Calibration".to_string(),
            "Not configured".to_string(),
        )];
    };
    vec![
        (
            "Status".to_string(),
            asset_reefer_calibration_status_label(&calibration.status),
        ),
        (
            "Calibration date".to_string(),
            asset_cell(Some(calibration.calibration_date.clone())),
        ),
        (
            "Expiration".to_string(),
            asset_cell(Some(calibration.expires_at.clone())),
        ),
        (
            "Certificate document".to_string(),
            format!(
                "{} / {}",
                calibration.certificate_document_id, calibration.certificate_document_route
            ),
        ),
        (
            "Provider".to_string(),
            asset_cell(Some(calibration.provider.clone())),
        ),
        (
            "Result".to_string(),
            asset_reefer_state_label(&calibration.result),
        ),
        (
            "Compliance hold".to_string(),
            if calibration.compliance_hold_applied {
                "Applied".to_string()
            } else if calibration.compliance_hold_required {
                "Required".to_string()
            } else {
                "Not required".to_string()
            },
        ),
    ]
}

fn asset_reefer_calibration_status_label(status: &str) -> String {
    match status {
        "active" => "Active".to_string(),
        "expiring" => "Expiring".to_string(),
        "expired" => "Expired".to_string(),
        "hold" => "Compliance hold".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_tire_component_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.tire_components.is_empty() {
        return vec![("Tire Components".to_string(), "Not configured".to_string())];
    }
    let defect_count = detail
        .tire_components
        .iter()
        .filter(|tire| matches!(tire.status.as_str(), "defect" | "replace"))
        .count();
    let overdue_count = detail
        .tire_components
        .iter()
        .filter(|tire| tire.status == "overdue")
        .count();
    let mut rows = vec![
        (
            "Tire Components".to_string(),
            format!("{} tracked", detail.tire_components.len()),
        ),
        ("Defects".to_string(), defect_count.to_string()),
        ("Overdue inspections".to_string(), overdue_count.to_string()),
    ];
    rows.extend(detail.tire_components.iter().map(|tire| {
        let mut value = vec![
            format!("Serial {}", tire.serial_number),
            format!("Tread depth {:.1}/32", tire.tread_depth_32nds),
            format!("Pressure {}", asset_tire_pressure_label(tire.pressure_psi)),
            format!("Inspected {}", asset_cell(Some(tire.inspected_at.clone()))),
            format!(
                "Replacement {}",
                asset_reefer_state_label(&tire.replacement_state)
            ),
            asset_tire_component_status_label(&tire.status),
        ];
        if let Some(issue_id) = tire.maintenance_issue_id.clone() {
            value.push(format!("Maintenance issue {issue_id}"));
        }
        if let Some(route) = tire.maintenance_issue_route.clone() {
            value.push(format!("Maintenance route {route}"));
        }
        (
            format!("{} Tread depth", tire.tire_position),
            value.join(" / "),
        )
    }));
    rows
}

fn asset_tire_pressure_label(pressure_psi: Option<f64>) -> String {
    pressure_psi
        .map(|value| format!("{value:.1} PSI"))
        .unwrap_or_else(|| "Not recorded".to_string())
}

fn asset_tire_component_status_label(status: &str) -> String {
    match status {
        "active" => "Active".to_string(),
        "defect" => "Defect".to_string(),
        "overdue" => "Inspection overdue".to_string(),
        "replace" => "Replace".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_brake_component_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.brake_components.is_empty() {
        return vec![("Brake Components".to_string(), "Not configured".to_string())];
    }
    let hold_count = detail
        .brake_components
        .iter()
        .filter(|brake| brake.maintenance_hold_applied)
        .count();
    let overdue_count = detail
        .brake_components
        .iter()
        .filter(|brake| brake.status == "overdue")
        .count();
    let mut rows = vec![
        (
            "Brake Components".to_string(),
            format!("{} tracked", detail.brake_components.len()),
        ),
        ("Maintenance hold".to_string(), hold_count.to_string()),
        ("Overdue inspections".to_string(), overdue_count.to_string()),
    ];
    rows.extend(detail.brake_components.iter().map(|brake| {
        let mut value = vec![
            format!("Inspected {}", asset_cell(Some(brake.inspected_at.clone()))),
            format!(
                "Component {}",
                asset_reefer_state_label(&brake.component_state)
            ),
            format!("Defect {}", asset_reefer_state_label(&brake.defect_state)),
            format!("Next due {}", asset_cell(Some(brake.next_due_at.clone()))),
            format!(
                "Inspection document {} / {}",
                brake.inspection_document_id, brake.inspection_document_route
            ),
            asset_brake_component_status_label(&brake.status),
        ];
        if let Some(repaired_at) = brake.repaired_at.clone() {
            value.push(format!("Repair date {repaired_at}"));
        }
        if brake.maintenance_hold_applied {
            value.push("Maintenance hold applied".to_string());
        } else if brake.maintenance_hold_required {
            value.push("Maintenance hold required".to_string());
        }
        (brake.brake_position.clone(), value.join(" / "))
    }));
    rows
}

fn asset_brake_component_status_label(status: &str) -> String {
    match status {
        "active" => "Active".to_string(),
        "defect" => "Defect".to_string(),
        "overdue" => "Inspection overdue".to_string(),
        "critical" => "Maintenance hold".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_parts_inventory_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.parts_inventory.is_empty() {
        return vec![("Parts Inventory".to_string(), "Not configured".to_string())];
    }
    let blocker_count = detail
        .parts_inventory
        .iter()
        .filter(|part| part.parts_blocker)
        .count();
    let mut rows = vec![
        (
            "Parts Inventory".to_string(),
            format!("{} linked", detail.parts_inventory.len()),
        ),
        ("Parts blocker".to_string(), blocker_count.to_string()),
    ];
    rows.extend(detail.parts_inventory.iter().map(|part| {
        let mut value = vec![
            format!("Repair order {}", part.repair_order_id),
            format!("Requested {}", part.requested_quantity),
            format!("Allocated {}", part.allocated_quantity),
            format!("Used {}", part.used_quantity),
            format!("Returned {}", part.returned_quantity),
            format!("Unavailable {}", part.unavailable_quantity),
            asset_parts_inventory_status_label(&part.status),
            format!("Maintenance issue {}", part.maintenance_issue_route),
            format!("Inventory {}", part.inventory_part_route),
        ];
        if part.parts_blocker {
            value.push("Parts blocker".to_string());
        }
        (part.part_number.clone(), value.join(" / "))
    }));
    rows
}

fn asset_parts_inventory_status_label(status: &str) -> String {
    match status {
        "requested" => "Requested".to_string(),
        "allocated" => "Allocated".to_string(),
        "used" => "Used".to_string(),
        "returned" => "Returned".to_string(),
        "unavailable" => "Parts blocker".to_string(),
        "cancelled" => "Cancelled".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_vendor_shop_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.vendor_shops.is_empty() {
        return vec![("Vendor Shops".to_string(), "Not configured".to_string())];
    }
    let preferred_count = detail
        .vendor_shops
        .iter()
        .filter(|vendor| vendor.preferred)
        .count();
    let mut rows = vec![
        (
            "Vendor Shops".to_string(),
            format!("{} linked", detail.vendor_shops.len()),
        ),
        ("Preferred vendor".to_string(), preferred_count.to_string()),
    ];
    rows.extend(detail.vendor_shops.iter().map(|vendor| {
        let mut value = vec![
            format!("Repair order {}", vendor.repair_order_id),
            format!("Shop {}", vendor.shop_location_name),
            format!("Contact {}", vendor.contact_name),
            asset_vendor_shop_status_label(&vendor.status),
            format!("Performance {:.1}", vendor.performance_score),
            format!("Repeat repairs {}", vendor.repeat_repair_count),
            format!("Maintenance issue {}", vendor.maintenance_issue_route),
            format!("Repair vendor {}", vendor.vendor_route),
        ];
        if let Some(turnaround) = vendor.repair_turnaround_days {
            value.push(format!("Repair turnaround {:.1} days", turnaround));
        }
        if vendor.financial_metrics_restricted {
            value.push("Financial metrics restricted".to_string());
        } else {
            if let Some(estimate_accuracy) = vendor.estimate_accuracy_percent {
                value.push(format!("Estimate accuracy {:.1}%", estimate_accuracy));
            }
            if let Some(invoice_disputes) = vendor.invoice_dispute_count {
                value.push(format!("Invoice disputes {invoice_disputes}"));
            }
        }
        if let Some(quality) = vendor.compliance_document_quality_score {
            value.push(format!("Compliance document quality {:.1}%", quality));
        }
        if let Some(availability) = vendor.service_availability_percent {
            value.push(format!("Service availability {:.1}%", availability));
        }
        if vendor.poor_performance {
            value.push("Poor performance".to_string());
        }
        if vendor.vendor_review_required {
            value.push("Vendor review required".to_string());
        }
        if let Some(task_route) = vendor.vendor_review_task_route.clone() {
            value.push(format!("Vendor review task {task_route}"));
        }
        if let Some(terminal) = vendor.terminal.clone() {
            value.push(format!("Terminal {terminal}"));
        }
        if let Some(asset_type) = vendor.asset_type.clone() {
            value.push(format!("Asset type {asset_type}"));
        }
        if !vendor.financial_metrics_restricted {
            if let Some(estimate) = vendor.estimate_amount {
                value.push(format!("Estimate {:.2}", estimate));
            }
            if let Some(invoice) = vendor.invoice_number.clone() {
                value.push(format!("Invoice {invoice}"));
            }
        }
        if vendor.preferred {
            value.push(asset_vendor_shop_preference_label(
                true,
                vendor.terminal.as_deref(),
                vendor.asset_type.as_deref(),
            ));
        }
        (vendor.vendor_name.clone(), value.join(" / "))
    }));
    rows
}

fn asset_vendor_shop_status_label(status: &str) -> String {
    match status {
        "preferred" => "Preferred vendor".to_string(),
        "active" => "Active".to_string(),
        "estimating" => "Estimating".to_string(),
        "assigned" => "Assigned".to_string(),
        "invoiced" => "Invoiced".to_string(),
        "inactive" => "Inactive".to_string(),
        "blocked" => "Blocked".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_vendor_shop_preference_label(
    preferred: bool,
    terminal: Option<&str>,
    asset_type: Option<&str>,
) -> String {
    if !preferred {
        return "Standard vendor".to_string();
    }
    match (terminal, asset_type) {
        (Some(terminal), Some(asset_type)) => {
            format!("Preferred vendor for {terminal} {asset_type}")
        }
        (Some(terminal), None) => format!("Preferred vendor for {terminal}"),
        (None, Some(asset_type)) => format!("Preferred vendor for {asset_type}"),
        (None, None) => "Preferred vendor".to_string(),
    }
}

fn asset_shop_appointment_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.shop_appointments.is_empty() {
        return vec![("Shop Appointments".to_string(), "Not scheduled".to_string())];
    }
    let conflict_count = detail
        .shop_appointments
        .iter()
        .filter(|appointment| appointment.conflict)
        .count();
    let mut rows = vec![
        (
            "Shop Appointments".to_string(),
            format!("{} scheduled", detail.shop_appointments.len()),
        ),
        (
            "Appointment conflicts".to_string(),
            conflict_count.to_string(),
        ),
    ];
    rows.extend(detail.shop_appointments.iter().map(|appointment| {
        let mut value = vec![
            format!("Date {}", appointment.appointment_at),
            format!("Location {}", appointment.location),
            asset_shop_appointment_status_label(&appointment.status),
            format!("Owner {}", appointment.owner),
            format!("Required work {}", appointment.required_work),
            format!("Availability {}", appointment.availability_status),
            format!("Availability route {}", appointment.availability_route),
        ];
        if appointment.availability_blocked {
            value.push("Availability blocked".to_string());
        }
        if let Some(route) = appointment.maintenance_issue_route.clone() {
            value.push(format!("Maintenance issue {route}"));
        }
        if appointment.conflict {
            value.push(format!(
                "Conflict {}",
                appointment
                    .conflict_reason
                    .clone()
                    .unwrap_or_else(|| "detected".to_string())
            ));
        }
        if let Some(notes) = appointment.notes.clone() {
            value.push(format!("Notes {notes}"));
        }
        (appointment.vendor.clone(), value.join(" / "))
    }));
    rows
}

fn asset_shop_appointment_rows(appointment: &AssetShopAppointmentRow) -> Vec<(String, String)> {
    let mut rows = vec![
        (
            "Unit".to_string(),
            asset_cell(Some(appointment.unit_number.clone())),
        ),
        ("Date".to_string(), appointment.appointment_at.clone()),
        ("Vendor".to_string(), appointment.vendor.clone()),
        ("Location".to_string(), appointment.location.clone()),
        (
            "Status".to_string(),
            asset_shop_appointment_status_label(&appointment.status),
        ),
        ("Owner".to_string(), appointment.owner.clone()),
        (
            "Required work".to_string(),
            appointment.required_work.clone(),
        ),
        (
            "Availability".to_string(),
            format!(
                "{} / {}",
                appointment.availability_status,
                if appointment.availability_blocked {
                    "blocked"
                } else {
                    "available"
                }
            ),
        ),
        (
            "Availability route".to_string(),
            appointment.availability_route.clone(),
        ),
    ];
    if let Some(route) = appointment.maintenance_issue_route.clone() {
        rows.push(("Maintenance issue".to_string(), route));
    }
    if appointment.conflict {
        rows.push((
            "Conflict".to_string(),
            appointment
                .conflict_reason
                .clone()
                .unwrap_or_else(|| "Detected".to_string()),
        ));
    }
    if let Some(notes) = appointment.notes.clone() {
        rows.push(("Notes".to_string(), notes));
    }
    if let Some(updated_at) = appointment.updated_at.clone() {
        rows.push(("Updated".to_string(), updated_at));
    }
    rows
}

fn asset_shop_appointment_status_label(status: &str) -> String {
    match status {
        "scheduled" => "Scheduled".to_string(),
        "confirmed" => "Confirmed".to_string(),
        "in_shop" => "In shop".to_string(),
        "completed" => "Completed".to_string(),
        "cancelled" => "Cancelled".to_string(),
        "missed" => "Missed".to_string(),
        "rescheduled" => "Rescheduled".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_warranty_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.warranties.is_empty() {
        return vec![("Warranties".to_string(), "Not configured".to_string())];
    }
    let eligible_count = detail
        .warranties
        .iter()
        .filter(|warranty| warranty.eligibility_status == "eligible")
        .count();
    let mut rows = vec![
        (
            "Warranties".to_string(),
            format!("{} tracked", detail.warranties.len()),
        ),
        (
            "Warranty eligibility".to_string(),
            eligible_count.to_string(),
        ),
    ];
    rows.extend(detail.warranties.iter().map(|warranty| {
        let mut value = vec![
            format!("Coverage {}", warranty.coverage_type),
            format!("Start {}", warranty.start_date),
            format!("Expiration {}", warranty.expiration_date),
            asset_warranty_status_label(&warranty.claim_status),
            asset_warranty_eligibility_label(&warranty.eligibility_status),
            format!(
                "Warranty document {} / {}",
                warranty.warranty_document_id, warranty.warranty_document_route
            ),
        ];
        if let Some(mileage_limit) = warranty.mileage_limit {
            value.push(format!("Mileage limit {mileage_limit}"));
        }
        if let Some(hour_limit) = warranty.hour_limit {
            value.push(format!("Hour limit {hour_limit}"));
        }
        if let Some(claim_number) = warranty.claim_number.clone() {
            value.push(format!("Claim {claim_number}"));
        }
        if let Some(route) = warranty.maintenance_issue_route.clone() {
            value.push(format!("Maintenance issue {route}"));
        }
        (warranty.warranty_provider.clone(), value.join(" / "))
    }));
    rows
}

fn asset_warranty_status_label(status: &str) -> String {
    match status {
        "not_filed" => "Not filed".to_string(),
        "draft" => "Draft".to_string(),
        "submitted" => "Submitted".to_string(),
        "approved" => "Approved".to_string(),
        "denied" => "Denied".to_string(),
        "paid" => "Paid".to_string(),
        "closed" => "Closed".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_warranty_eligibility_label(status: &str) -> String {
    match status {
        "eligible" => "Warranty eligibility".to_string(),
        "review_required" => "Review required".to_string(),
        "expired" => "Expired".to_string(),
        "limit_exceeded" => "Limit exceeded".to_string(),
        "not_covered" => "Not covered".to_string(),
        "unknown" => "Unknown".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_lease_lifecycle_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(lease) = detail.lease_lifecycle.as_ref() else {
        return vec![("Lease Lifecycle".to_string(), "Not configured".to_string())];
    };
    let mut rows = vec![
        (
            "Lease Lifecycle".to_string(),
            asset_lease_lifecycle_status_label(&lease.lifecycle_status),
        ),
        ("Lessor".to_string(), lease.lessor.clone()),
        ("Lease start".to_string(), lease.lease_start.clone()),
        ("Lease end".to_string(), lease.lease_end.clone()),
        (
            "Return requirements".to_string(),
            lease.return_requirements.clone(),
        ),
        (
            "Renewal state".to_string(),
            asset_reefer_state_label(&lease.renewal_state),
        ),
        (
            "Return state".to_string(),
            asset_reefer_state_label(&lease.return_state),
        ),
    ];
    if lease.expiring_lease {
        rows.push(("Expiring lease".to_string(), "Yes".to_string()));
    }
    if let Some(mileage_limit) = lease.mileage_limit {
        rows.push(("Mileage limit".to_string(), mileage_limit.to_string()));
    }
    if let Some(hour_limit) = lease.hour_limit {
        rows.push(("Hour limit".to_string(), hour_limit.to_string()));
    }
    if lease.buyout_option {
        rows.push((
            "Buyout option".to_string(),
            lease
                .buyout_amount
                .map(|amount| format!("Available {:.2}", amount))
                .unwrap_or_else(|| "Available".to_string()),
        ));
    }
    if let Some(route) = lease.renewal_task_route.clone() {
        rows.push(("Renewal task".to_string(), route));
    }
    if let Some(route) = lease.return_task_route.clone() {
        rows.push(("Return task".to_string(), route));
    }
    rows
}

fn asset_lease_lifecycle_status_label(status: &str) -> String {
    match status {
        "active" => "Active".to_string(),
        "expiring" => "Expiring lease".to_string(),
        "expired" => "Expired".to_string(),
        "renewed" => "Renewed".to_string(),
        "returned" => "Returned".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_lease_buyout_return_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(workflow) = detail.lease_buyout_return.as_ref() else {
        return vec![(
            "Lease Buyout Return".to_string(),
            "Not configured".to_string(),
        )];
    };
    let mut rows = vec![
        (
            "Lease Buyout Return".to_string(),
            asset_lease_buyout_return_status_label(&workflow.workflow_state),
        ),
        (
            "Buyout review".to_string(),
            asset_bool_cell(Some(workflow.buyout_review), "Yes", "No"),
        ),
        (
            "Return inspection".to_string(),
            if workflow.return_inspection_completed {
                "Completed".to_string()
            } else {
                "Pending".to_string()
            },
        ),
        (
            "Dispatch blocked".to_string(),
            asset_bool_cell(Some(workflow.dispatch_blocked), "Yes", "No"),
        ),
        (
            "Final mileage".to_string(),
            workflow.final_mileage.to_string(),
        ),
        (
            "Damage review".to_string(),
            asset_reefer_state_label(&workflow.damage_review),
        ),
        (
            "Approval".to_string(),
            asset_reefer_state_label(&workflow.approval_state),
        ),
        (
            "Return document".to_string(),
            format!(
                "{} / {}",
                workflow.return_document_id, workflow.return_document_route
            ),
        ),
        (
            "Decision document".to_string(),
            format!(
                "{} / {}",
                workflow.decision_document_id, workflow.decision_document_route
            ),
        ),
    ];
    if let Some(approved_by) = workflow.approved_by.clone() {
        rows.push(("Approved by".to_string(), approved_by));
    }
    if let Some(approved_at) = workflow.approved_at.clone() {
        rows.push(("Approved at".to_string(), approved_at));
    }
    rows
}

fn asset_lease_buyout_return_status_label(status: &str) -> String {
    match status {
        "draft" => "Draft".to_string(),
        "buyout_review" => "Buyout review".to_string(),
        "return_inspection" => "Return inspection".to_string(),
        "pending_approval" => "Pending approval".to_string(),
        "buyout_completed" => "Buyout completed".to_string(),
        "return_completed" => "Return completed".to_string(),
        "cancelled" => "Cancelled".to_string(),
        other => asset_reefer_state_label(other),
    }
}

fn asset_accounting_linkage_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(linkage) = detail.accounting_linkage.as_ref() else {
        return vec![(
            "Accounting Linkage".to_string(),
            "Not configured".to_string(),
        )];
    };
    if linkage.accounting_fields_restricted {
        return vec![
            (
                "Accounting Linkage".to_string(),
                asset_reefer_state_label(&linkage.accounting_export_state),
            ),
            (
                "Accounting fields restricted".to_string(),
                "Restricted".to_string(),
            ),
            (
                "Accounting export".to_string(),
                linkage.accounting_export_route.clone(),
            ),
        ];
    }
    let mut rows = vec![
        (
            "Accounting Linkage".to_string(),
            asset_reefer_state_label(&linkage.accounting_export_state),
        ),
        (
            "Accounting asset id".to_string(),
            asset_cell(linkage.accounting_asset_id.clone()),
        ),
        (
            "Depreciation group".to_string(),
            asset_cell(linkage.depreciation_group.clone()),
        ),
        (
            "Cost center".to_string(),
            asset_cell(linkage.cost_center.clone()),
        ),
        (
            "Acquisition date".to_string(),
            asset_cell(linkage.acquisition_date.clone()),
        ),
        (
            "Financial owner".to_string(),
            asset_cell(linkage.financial_owner.clone()),
        ),
        (
            "Accounting export".to_string(),
            linkage.accounting_export_route.clone(),
        ),
    ];
    if let Some(disposal_date) = linkage.disposal_date.clone() {
        rows.push(("Disposal date".to_string(), disposal_date));
    }
    rows
}

fn asset_depreciation_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(profile) = detail.depreciation.as_ref() else {
        return vec![("Depreciation".to_string(), "Not configured".to_string())];
    };
    let mut rows = vec![
        (
            "Depreciation".to_string(),
            asset_reefer_state_label(&profile.depreciation_status),
        ),
        (
            "Depreciation method".to_string(),
            asset_reefer_state_label(&profile.depreciation_method),
        ),
        (
            "Useful life".to_string(),
            format!("{} months", profile.useful_life_months),
        ),
        (
            "Retirement link".to_string(),
            format!(
                "{} / {}",
                asset_bool_cell(Some(profile.retirement_linked), "Linked", "Not linked"),
                profile.retirement_route
            ),
        ),
        (
            "Disposal link".to_string(),
            format!(
                "{} / {}",
                asset_bool_cell(Some(profile.disposal_linked), "Linked", "Not linked"),
                profile.disposal_route
            ),
        ),
    ];
    if profile.depreciation_fields_restricted {
        rows.push((
            "Depreciation fields restricted".to_string(),
            "Restricted".to_string(),
        ));
        return rows;
    }
    if let Some(value) = profile.salvage_value_amount {
        rows.push(("Salvage value".to_string(), asset_money_cell(Some(value))));
    }
    if let Some(value) = profile.book_value_amount {
        rows.push(("Book value".to_string(), asset_money_cell(Some(value))));
    }
    if let Some(currency) = profile.currency.clone() {
        rows.push(("Currency".to_string(), currency));
    }
    rows
}

fn asset_replacement_planning_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(plan) = detail.replacement_plan.as_ref() else {
        return vec![(
            "Replacement Planning".to_string(),
            "Not configured".to_string(),
        )];
    };
    let mut rows = vec![
        (
            "Replacement Planning".to_string(),
            asset_reefer_state_label(&plan.replacement_recommendation),
        ),
        ("Age".to_string(), format!("{} months", plan.age_months)),
        ("Mileage".to_string(), plan.mileage.to_string()),
        (
            "Downtime".to_string(),
            format!("{} days", plan.downtime_days),
        ),
        (
            "Utilization".to_string(),
            plan.utilization_percentage
                .map(|value| format!("{value:.1}%"))
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Lease expiration".to_string(),
            asset_cell(plan.lease_expires_at.clone()),
        ),
        (
            "Replacement recommendation".to_string(),
            asset_reefer_state_label(&plan.replacement_recommendation),
        ),
        (
            "Recommended replacement date".to_string(),
            asset_cell(plan.recommended_replacement_date.clone()),
        ),
        (
            "Tasks".to_string(),
            asset_cell(plan.planning_task_route.clone()),
        ),
        (
            "Recommendation reason".to_string(),
            asset_cell(Some(plan.recommendation_reason.clone())),
        ),
    ];
    if plan.financial_recommendation_values_restricted {
        rows.push((
            "Financial recommendation values".to_string(),
            "Restricted".to_string(),
        ));
    } else {
        rows.push((
            "Maintenance cost".to_string(),
            asset_money_cell(plan.maintenance_cost_amount),
        ));
        rows.push((
            "Replacement budget".to_string(),
            asset_money_cell(plan.replacement_budget_amount),
        ));
        rows.push(("Currency".to_string(), asset_cell(plan.currency.clone())));
    }
    rows.push(("Updated".to_string(), asset_cell(plan.updated_at.clone())));
    rows
}

fn asset_security_theft_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(case) = detail.security_theft.as_ref() else {
        return vec![("Security/Theft".to_string(), "Not configured".to_string())];
    };
    let mut rows = vec![
        (
            "Security/Theft".to_string(),
            asset_reefer_state_label(&case.theft_status),
        ),
        (
            "Stolen".to_string(),
            asset_bool_cell(Some(case.stolen), "Yes", "No"),
        ),
        (
            "Suspected theft".to_string(),
            asset_bool_cell(Some(case.suspected_theft), "Yes", "No"),
        ),
        (
            "Recovered".to_string(),
            asset_bool_cell(Some(case.recovered), "Yes", "No"),
        ),
        ("Reported".to_string(), asset_cell(case.reported_at.clone())),
        (
            "Recovered at".to_string(),
            asset_cell(case.recovered_at.clone()),
        ),
        (
            "Police report".to_string(),
            if case.police_report_restricted {
                "Restricted".to_string()
            } else {
                asset_cell(case.police_report_number.clone())
            },
        ),
        (
            "Last known location".to_string(),
            asset_cell(case.last_known_location.clone()),
        ),
        ("Owner".to_string(), asset_cell(Some(case.owner.clone()))),
        (
            "Resolution".to_string(),
            asset_cell(case.resolution.clone()),
        ),
        (
            "Sensitive security details".to_string(),
            if case.sensitive_security_details_restricted {
                "Restricted".to_string()
            } else {
                asset_cell(case.sensitive_security_details.clone())
            },
        ),
        (
            "Prevent dispatch while theft state is active".to_string(),
            asset_bool_cell(Some(case.dispatch_blocked), "Blocked", "Clear"),
        ),
    ];
    if let Some(reason) = case.dispatch_prevention_reason.clone() {
        rows.push(("Dispatch prevention".to_string(), reason));
    }
    rows.push(("Updated".to_string(), asset_cell(case.updated_at.clone())));
    rows
}

fn asset_insurance_claim_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(claim) = detail.insurance_claim.as_ref() else {
        return vec![("Insurance Claims".to_string(), "Not configured".to_string())];
    };
    let mut rows = vec![
        (
            "Insurance Claims".to_string(),
            asset_reefer_state_label(&claim.claim_status),
        ),
        (
            "Claim number".to_string(),
            asset_cell(Some(claim.claim_number.clone())),
        ),
        (
            "Carrier".to_string(),
            asset_cell(Some(claim.carrier.clone())),
        ),
        (
            "Status".to_string(),
            asset_reefer_state_label(&claim.claim_status),
        ),
        ("Owner".to_string(), asset_cell(Some(claim.owner.clone()))),
        (
            "Resolution".to_string(),
            asset_cell(claim.resolution.clone()),
        ),
        (
            "Accidents".to_string(),
            asset_cell(
                claim
                    .accident_route
                    .clone()
                    .or_else(|| claim.accident_reference.clone()),
            ),
        ),
        (
            "Damage".to_string(),
            asset_cell(
                claim
                    .damage_route
                    .clone()
                    .or_else(|| claim.damage_report_id.clone()),
            ),
        ),
        (
            "Maintenance".to_string(),
            asset_cell(
                claim
                    .maintenance_route
                    .clone()
                    .or_else(|| claim.maintenance_issue_id.clone()),
            ),
        ),
        (
            "Documents".to_string(),
            if claim.document_routes.is_empty() {
                match claim.document_ids.len() {
                    0 => "-".to_string(),
                    1 => "1 document".to_string(),
                    count => format!("{count} documents"),
                }
            } else {
                claim.document_routes.join(", ")
            },
        ),
        (
            "Accounting references".to_string(),
            asset_cell(
                claim
                    .accounting_route
                    .clone()
                    .or_else(|| claim.accounting_reference.clone()),
            ),
        ),
    ];
    if claim.claim_financial_fields_restricted {
        rows.push((
            "Claim financial fields".to_string(),
            "Restricted".to_string(),
        ));
    } else {
        rows.push(("Amount".to_string(), asset_money_cell(claim.claim_amount)));
        rows.push(("Currency".to_string(), asset_cell(claim.currency.clone())));
    }
    rows.push(("Updated".to_string(), asset_cell(claim.updated_at.clone())));
    rows
}

fn asset_regulatory_jurisdiction_detail_rows(
    detail: &AssetDetailResponse,
) -> Vec<(String, String)> {
    let Some(rule) = detail.jurisdiction_rule.as_ref() else {
        return vec![(
            "Jurisdiction Rules".to_string(),
            "Not configured".to_string(),
        )];
    };
    vec![
        (
            "Jurisdiction Rules".to_string(),
            asset_reefer_state_label(&rule.requirement_status),
        ),
        (
            "Asset type".to_string(),
            asset_cell(Some(rule.asset_type.clone())),
        ),
        (
            "Operating region".to_string(),
            asset_cell(Some(rule.operating_region.clone())),
        ),
        (
            "Permit type".to_string(),
            asset_cell(Some(rule.permit_type.clone())),
        ),
        (
            "Inspection rule".to_string(),
            asset_cell(Some(rule.inspection_rule.clone())),
        ),
        (
            "Compliance document".to_string(),
            asset_cell(
                rule.compliance_document_route
                    .clone()
                    .or_else(|| rule.compliance_document_id.clone()),
            ),
        ),
        (
            "Jurisdiction blockers".to_string(),
            if rule.jurisdiction_blockers.is_empty() {
                "Clear".to_string()
            } else {
                rule.jurisdiction_blockers.join(", ")
            },
        ),
        (
            "Assignment".to_string(),
            asset_bool_cell(Some(rule.assignment_blocked), "Blocked", "Clear"),
        ),
        (
            "Missing permits".to_string(),
            asset_bool_cell(Some(rule.missing_permit_blocker), "Missing", "Clear"),
        ),
        (
            "Expired requirements".to_string(),
            asset_bool_cell(Some(rule.expired_requirement_blocker), "Expired", "Clear"),
        ),
        (
            "Jurisdiction matching".to_string(),
            asset_bool_cell(Some(rule.jurisdiction_matching), "Matched", "Incomplete"),
        ),
        ("Owner".to_string(), asset_cell(Some(rule.owner.clone()))),
        (
            "Resolution".to_string(),
            asset_cell(rule.resolution.clone()),
        ),
        ("Updated".to_string(), asset_cell(rule.updated_at.clone())),
    ]
}

fn asset_permit_routing_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(rule) = detail.permit_routing.as_ref() else {
        return vec![("Permit Routing".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Permit Routing".to_string(),
            asset_cell(Some(rule.required_permit_type.clone())),
        ),
        (
            "Asset type".to_string(),
            asset_cell(Some(rule.asset_type.clone())),
        ),
        ("Lane".to_string(), asset_cell(Some(rule.lane.clone()))),
        ("State".to_string(), asset_cell(Some(rule.state.clone()))),
        (
            "Jurisdiction".to_string(),
            asset_cell(Some(rule.jurisdiction.clone())),
        ),
        ("Commodity".to_string(), asset_cell(rule.commodity.clone())),
        ("Size".to_string(), asset_cell(rule.size_class.clone())),
        (
            "Weight".to_string(),
            rule.weight_lbs
                .map(|weight| format!("{weight} lbs"))
                .unwrap_or_else(|| "-".to_string()),
        ),
        (
            "Missing permit blockers".to_string(),
            asset_bool_cell(Some(rule.missing_permit_blocker), "Blocked", "Clear"),
        ),
        (
            "Permit documents".to_string(),
            asset_cell(
                rule.permit_document_route
                    .clone()
                    .or_else(|| rule.permit_document_id.clone()),
            ),
        ),
        (
            "Permit matching".to_string(),
            asset_bool_cell(Some(rule.permit_matching), "Matched", "Incomplete"),
        ),
        (
            "Assignment".to_string(),
            asset_bool_cell(Some(rule.assignment_blocked), "Blocked", "Clear"),
        ),
        ("Owner".to_string(), asset_cell(Some(rule.owner.clone()))),
        ("Updated".to_string(), asset_cell(rule.updated_at.clone())),
    ]
}

fn asset_environmental_compliance_detail_rows(
    detail: &AssetDetailResponse,
) -> Vec<(String, String)> {
    let Some(profile) = detail.environmental_compliance.as_ref() else {
        return vec![(
            "Environmental Compliance".to_string(),
            "Not configured".to_string(),
        )];
    };
    vec![
        (
            "Environmental Compliance".to_string(),
            asset_bool_cell(Some(profile.environmental_blocker), "Blocked", "Clear"),
        ),
        (
            "Emissions class".to_string(),
            asset_cell(Some(profile.emissions_class.clone())),
        ),
        (
            "Fuel type".to_string(),
            asset_cell(Some(profile.fuel_type.clone())),
        ),
        (
            "Clean-air restrictions".to_string(),
            asset_cell(profile.clean_air_restrictions.clone()),
        ),
        (
            "CARB".to_string(),
            asset_bool_cell(Some(profile.carb_required), "Required", "Not required"),
        ),
        (
            "Jurisdictional requirements".to_string(),
            asset_cell(profile.jurisdictional_requirements.clone()),
        ),
        (
            "Reporting eligibility".to_string(),
            asset_bool_cell(Some(profile.reporting_eligible), "Eligible", "Not eligible"),
        ),
        (
            "Environmental compliance blockers".to_string(),
            if profile.environmental_compliance_blockers.is_empty() {
                "Clear".to_string()
            } else {
                profile.environmental_compliance_blockers.join(", ")
            },
        ),
        (
            "Regulatory report exports".to_string(),
            if profile.regulatory_report_export_restricted {
                "Restricted".to_string()
            } else {
                asset_cell(profile.regulatory_report_export_route.clone())
            },
        ),
        ("Owner".to_string(), asset_cell(Some(profile.owner.clone()))),
        (
            "Updated".to_string(),
            asset_cell(profile.updated_at.clone()),
        ),
    ]
}

fn asset_stale_data_review_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(review) = detail.stale_data_review.as_ref() else {
        return vec![("Stale Review".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Stale Review".to_string(),
            asset_bool_cell(Some(review.stale_data_flag), "Stale", "Current"),
        ),
        (
            "Reviewed sections".to_string(),
            if review.reviewed_sections.is_empty() {
                "-".to_string()
            } else {
                review.reviewed_sections.join(", ")
            },
        ),
        (
            "Stale sections".to_string(),
            if review.stale_sections.is_empty() {
                "None".to_string()
            } else {
                review.stale_sections.join(", ")
            },
        ),
        ("Policy days".to_string(), review.policy_days.to_string()),
        (
            "Last reviewed".to_string(),
            asset_cell(review.last_reviewed_at.clone()),
        ),
        (
            "Review completion".to_string(),
            asset_cell(review.review_completed_at.clone()),
        ),
        (
            "Next review date".to_string(),
            asset_cell(Some(review.next_review_due_at.clone())),
        ),
        (
            "Review status".to_string(),
            asset_cell(Some(review.review_status.clone())),
        ),
        (
            "Review due".to_string(),
            asset_bool_cell(Some(review.review_due), "Due", "Clear"),
        ),
        ("Owner".to_string(), asset_cell(Some(review.owner.clone()))),
        (
            "Owner task".to_string(),
            asset_cell(Some(review.owner_task_route.clone())),
        ),
        (
            "Review outcome".to_string(),
            asset_cell(review.review_outcome.clone()),
        ),
        ("Updated".to_string(), asset_cell(review.updated_at.clone())),
    ]
}

fn asset_data_ownership_label_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    if detail.ownership_labels.is_empty() {
        return vec![("Ownership Labels".to_string(), "Not configured".to_string())];
    }
    let mut rows = vec![(
        "Ownership Labels".to_string(),
        format!("{} sections", detail.ownership_labels.len()),
    )];
    for label in detail
        .ownership_labels
        .iter()
        .filter(|label| label.inspector_visible)
    {
        rows.push((
            asset_reefer_state_label(&label.section_key),
            format!(
                "{} | tasks {} | approvals {} | data quality {} | audit {}",
                asset_cell(Some(label.accountable_owner_group.clone())),
                asset_cell(Some(label.task_route.clone())),
                asset_cell(Some(label.approval_route.clone())),
                asset_cell(Some(label.data_quality_route.clone())),
                asset_cell(Some(label.audit_scope.clone()))
            ),
        ));
    }
    rows.push((
        "Owner routing".to_string(),
        asset_bool_cell(
            Some(
                detail
                    .ownership_labels
                    .iter()
                    .all(|label| label.owner_routing_complete),
            ),
            "Complete",
            "Incomplete",
        ),
    ));
    rows
}

fn asset_legal_hold_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(legal_hold) = detail.legal_hold.as_ref() else {
        return vec![("Legal Hold".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Legal Hold".to_string(),
            if legal_hold.active {
                "Active".to_string()
            } else {
                asset_reefer_state_label(&legal_hold.hold_state)
            },
        ),
        (
            "Reason".to_string(),
            asset_cell(Some(legal_hold.hold_reason.clone())),
        ),
        (
            "Owner".to_string(),
            asset_cell(Some(legal_hold.hold_owner.clone())),
        ),
        (
            "Effective".to_string(),
            asset_cell(Some(legal_hold.effective_at.clone())),
        ),
        (
            "Release approval".to_string(),
            asset_reefer_state_label(&legal_hold.release_approval),
        ),
        (
            "Release approver".to_string(),
            asset_cell(legal_hold.release_approved_by.clone()),
        ),
        (
            "Release approved".to_string(),
            asset_cell(legal_hold.release_approved_at.clone()),
        ),
        (
            "Release reason".to_string(),
            asset_cell(legal_hold.release_reason.clone()),
        ),
        (
            "Destructive edits".to_string(),
            asset_bool_cell(
                Some(legal_hold.destructive_actions_blocked),
                "Blocked",
                "Clear",
            ),
        ),
        (
            "Purge".to_string(),
            asset_bool_cell(Some(legal_hold.purge_blocked), "Blocked", "Clear"),
        ),
        (
            "Release required".to_string(),
            asset_bool_cell(
                Some(legal_hold.release_approval_required),
                "Required",
                "Not required",
            ),
        ),
        (
            "Updated".to_string(),
            asset_cell(legal_hold.updated_at.clone()),
        ),
    ]
}

fn asset_record_lock_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(record_lock) = detail.record_lock.as_ref() else {
        return vec![("Record Lock".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Record Lock".to_string(),
            asset_cell(Some(record_lock.locked_section.clone())),
        ),
        ("Version".to_string(), record_lock.lock_version.to_string()),
        (
            "Locked by".to_string(),
            asset_cell(Some(record_lock.locked_by.clone())),
        ),
        (
            "Concurrent edits".to_string(),
            asset_bool_cell(Some(record_lock.conflict_detected), "Detected", "Clear"),
        ),
        (
            "Overwrite warning".to_string(),
            asset_bool_cell(Some(record_lock.overwrite_warning), "Warn", "Clear"),
        ),
        (
            "Versions preserved".to_string(),
            asset_bool_cell(
                Some(record_lock.newer_data_preserved),
                "Preserved",
                "Missing",
            ),
        ),
        (
            "Warning".to_string(),
            asset_cell(record_lock.warning_message.clone()),
        ),
        (
            "Updated".to_string(),
            asset_cell(record_lock.updated_at.clone()),
        ),
    ]
}

fn asset_lifecycle_state_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(lifecycle) = detail.lifecycle_state.as_ref() else {
        return vec![("Lifecycle State".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Lifecycle State".to_string(),
            asset_reefer_state_label(&lifecycle.lifecycle_state),
        ),
        (
            "Previous state".to_string(),
            asset_cell(lifecycle.previous_state.clone()),
        ),
        (
            "Transition".to_string(),
            asset_bool_cell(Some(lifecycle.transition_allowed), "Allowed", "Blocked"),
        ),
        (
            "Side effects".to_string(),
            if lifecycle.side_effects.is_empty() {
                "-".to_string()
            } else {
                lifecycle.side_effects.join(", ")
            },
        ),
        (
            "Assignment".to_string(),
            asset_bool_cell(Some(lifecycle.assignment_allowed), "Allowed", "Blocked"),
        ),
        (
            "Dispatch hold".to_string(),
            asset_bool_cell(Some(lifecycle.dispatch_hold_applied), "Applied", "Clear"),
        ),
        (
            "Approval".to_string(),
            asset_bool_cell(
                Some(lifecycle.approval_required),
                "Required",
                "Not required",
            ),
        ),
        (
            "Owner".to_string(),
            asset_cell(Some(lifecycle.owner.clone())),
        ),
        (
            "Updated".to_string(),
            asset_cell(lifecycle.updated_at.clone()),
        ),
    ]
}

fn asset_approval_workflow_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(approval) = detail.approval_workflow.as_ref() else {
        return vec![("Approvals".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Approvals".to_string(),
            asset_reefer_state_label(&approval.approval_status),
        ),
        (
            "Action".to_string(),
            asset_cell(Some(approval.approval_action.clone())),
        ),
        (
            "Approver".to_string(),
            asset_cell(approval.approver.clone()),
        ),
        (
            "Timestamp".to_string(),
            asset_cell(approval.approval_timestamp.clone()),
        ),
        (
            "Effective".to_string(),
            asset_bool_cell(Some(approval.approved_effective), "Approved", "Blocked"),
        ),
        (
            "Operational effect".to_string(),
            asset_bool_cell(
                Some(approval.operational_effect_allowed),
                "Allowed",
                "Blocked",
            ),
        ),
        (
            "Route".to_string(),
            asset_cell(Some(approval.applies_to_route.clone())),
        ),
        (
            "Rejection".to_string(),
            asset_cell(approval.rejection_note.clone()),
        ),
        (
            "Updated".to_string(),
            asset_cell(approval.updated_at.clone()),
        ),
    ]
}

fn asset_command_event_boundary_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(boundary) = detail.command_event_boundary.as_ref() else {
        return vec![(
            "Command/Event Boundary".to_string(),
            "Not configured".to_string(),
        )];
    };
    vec![
        (
            "Command/Event Boundary".to_string(),
            asset_cell(Some(boundary.boundary_type.clone())),
        ),
        (
            "Command route".to_string(),
            asset_cell(Some(boundary.command_route.clone())),
        ),
        (
            "Event".to_string(),
            asset_cell(Some(boundary.event_name.clone())),
        ),
        (
            "Append-only".to_string(),
            asset_bool_cell(Some(boundary.append_only_required), "Required", "Optional"),
        ),
        (
            "Read model state".to_string(),
            asset_bool_cell(
                Some(boundary.read_model_only_state),
                "Read-only",
                "Writable",
            ),
        ),
        (
            "Command owns event".to_string(),
            asset_bool_cell(Some(boundary.command_owns_event), "Owned", "Unowned"),
        ),
        (
            "Violation".to_string(),
            asset_bool_cell(Some(boundary.violation_blocked), "Blocked", "Clear"),
        ),
        (
            "Owner".to_string(),
            asset_cell(Some(boundary.owner.clone())),
        ),
        (
            "Updated".to_string(),
            asset_cell(boundary.updated_at.clone()),
        ),
    ]
}

fn asset_downtime_reason_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(downtime) = detail.downtime_reason.as_ref() else {
        return vec![("Downtime Reason".to_string(), "Not configured".to_string())];
    };
    vec![
        (
            "Downtime Reason".to_string(),
            asset_cell(Some(downtime.downtime_reason.clone())),
        ),
        (
            "Unavailable".to_string(),
            asset_bool_cell(Some(downtime.unavailable_state), "Yes", "No"),
        ),
        (
            "Reason required".to_string(),
            asset_bool_cell(Some(downtime.reason_required), "Required", "Optional"),
        ),
        (
            "Reportable".to_string(),
            asset_bool_cell(Some(downtime.reportable), "Reportable", "Internal"),
        ),
        (
            "Report route".to_string(),
            asset_cell(downtime.report_route.clone()),
        ),
        (
            "Owner".to_string(),
            asset_cell(Some(downtime.owner.clone())),
        ),
        (
            "Updated".to_string(),
            asset_cell(downtime.updated_at.clone()),
        ),
    ]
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
            "Reservations".to_string(),
            profile
                .active_reservation_count
                .map(|count| count.to_string())
                .unwrap_or_else(|| "0".to_string()),
        ),
        (
            "Next reservation".to_string(),
            asset_cell(profile.next_reservation_start.clone()),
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

fn asset_inspection_template_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let asset_type = detail.profile.asset_type.clone();
    let terminal = detail.profile.terminal.clone();
    vec![
        (
            "Inspection Templates".to_string(),
            "/api/assets/inspection-templates".to_string(),
        ),
        ("Asset type scope".to_string(), asset_cell(asset_type)),
        ("Terminal scope".to_string(), asset_cell(terminal)),
        (
            "Jurisdiction scope".to_string(),
            "Filter-supported".to_string(),
        ),
        (
            "Customer requirement scope".to_string(),
            "Filter-supported".to_string(),
        ),
        (
            "Required checklist items".to_string(),
            "Required".to_string(),
        ),
        ("Pass/fail fields".to_string(), "Required".to_string()),
        ("Photo required".to_string(), "Per item".to_string()),
        ("Notes required".to_string(), "Per item".to_string()),
        ("Template version".to_string(), "Versioned".to_string()),
        (
            "Audit".to_string(),
            "asset_inspection_checklist_template_updated".to_string(),
        ),
    ]
}

fn asset_dvir_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    vec![
        (
            "DVIR".to_string(),
            format!("/api/assets/{}/dvir", detail.profile.id),
        ),
        ("Pre-trip".to_string(), "Supported".to_string()),
        ("Post-trip".to_string(), "Supported".to_string()),
        ("Driver signature".to_string(), "Required".to_string()),
        ("Defects".to_string(), "Tracked".to_string()),
        (
            "Unresolved critical defects".to_string(),
            "Asset hold applied".to_string(),
        ),
        (
            "Mechanic review".to_string(),
            "Required for release".to_string(),
        ),
        (
            "Repair certification".to_string(),
            "Required for release".to_string(),
        ),
        ("Release status".to_string(), "Tracked".to_string()),
        ("Audit".to_string(), "asset_dvir_report_updated".to_string()),
    ]
}

fn asset_pre_trip_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    vec![
        (
            "Pre-trip".to_string(),
            format!("/api/assets/{}/pre-trip-inspections", detail.profile.id),
        ),
        ("Pre-trip checklist".to_string(), "Required".to_string()),
        ("Driver".to_string(), "Required".to_string()),
        ("Timestamp".to_string(), "Required".to_string()),
        ("Odometer".to_string(), "Tracked".to_string()),
        ("Defects".to_string(), "Tracked".to_string()),
        ("Photos".to_string(), "Supported".to_string()),
        ("Signature".to_string(), "Required".to_string()),
        (
            "Dispatch blocked".to_string(),
            "Failed or missing".to_string(),
        ),
        ("Load assignment".to_string(), "Linked".to_string()),
        (
            "Audit".to_string(),
            "asset_pre_trip_inspection_updated".to_string(),
        ),
    ]
}

fn asset_post_trip_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    vec![
        (
            "Post-trip".to_string(),
            format!("/api/assets/{}/post-trip-inspections", detail.profile.id),
        ),
        ("Post-trip checklist".to_string(), "Required".to_string()),
        ("Driver".to_string(), "Required".to_string()),
        ("Timestamp".to_string(), "Required".to_string()),
        ("Odometer".to_string(), "Required".to_string()),
        ("Defects".to_string(), "Routed".to_string()),
        ("Photos".to_string(), "Supported".to_string()),
        ("Signature".to_string(), "Required".to_string()),
        (
            "Maintenance".to_string(),
            "Routed when defects reported".to_string(),
        ),
        (
            "Completed load assignment".to_string(),
            "Linked".to_string(),
        ),
        (
            "Audit".to_string(),
            "asset_post_trip_inspection_updated".to_string(),
        ),
    ]
}

fn asset_driver_defect_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    vec![
        (
            "Driver Defects".to_string(),
            format!("/api/assets/{}/driver-defects", detail.profile.id),
        ),
        ("Severity".to_string(), "Tracked".to_string()),
        ("Category".to_string(), "Tracked".to_string()),
        ("Notes".to_string(), "Required".to_string()),
        ("Photos".to_string(), "Supported".to_string()),
        (
            "Asset hold recommendation".to_string(),
            "Supported".to_string(),
        ),
        ("Maintenance work order".to_string(), "Linked".to_string()),
        (
            "Audit".to_string(),
            "asset_driver_reported_defect_updated".to_string(),
        ),
    ]
}

fn asset_mobile_inspection_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    vec![
        (
            "Mobile Inspection".to_string(),
            format!("/api/assets/{}/mobile-inspection-drafts", detail.profile.id),
        ),
        (
            "Mobile-friendly inspection forms".to_string(),
            "Supported".to_string(),
        ),
        (
            "Offline-safe draft".to_string(),
            "Device synced".to_string(),
        ),
        ("Required photos".to_string(), "Validated".to_string()),
        ("Required signatures".to_string(), "Validated".to_string()),
        ("Mobile viewport".to_string(), "Covered".to_string()),
        (
            "Submit".to_string(),
            format!(
                "/api/assets/{}/mobile-inspection-drafts/{{draft_id}}/submit",
                detail.profile.id
            ),
        ),
        (
            "Audit".to_string(),
            "asset_mobile_inspection_draft_submitted".to_string(),
        ),
    ]
}

fn asset_geofence_event_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let asset_id = detail.profile.id.as_str();
    vec![
        (
            "Geofence Events".to_string(),
            format!("/api/assets/{asset_id}/geofence-events"),
        ),
        ("yard entry".to_string(), "Tracked".to_string()),
        ("yard exit".to_string(), "Tracked".to_string()),
        (
            "customer facility arrival".to_string(),
            "Tracked".to_string(),
        ),
        (
            "customer facility departure".to_string(),
            "Tracked".to_string(),
        ),
        ("shop arrival".to_string(), "Tracked".to_string()),
        ("shop departure".to_string(), "Tracked".to_string()),
        ("availability".to_string(), "Linked".to_string()),
        (
            "assignments".to_string(),
            format!("/api/assets/{asset_id}/assignments"),
        ),
        (
            "tracking".to_string(),
            format!("/tracking?asset={}", detail.profile.unit_number),
        ),
        (
            "Suppress duplicate geofence events".to_string(),
            "Enabled".to_string(),
        ),
        (
            "geofence event classification".to_string(),
            "Covered".to_string(),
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
                "Webhook intake".to_string(),
                "POST /api/assets/telematics/webhooks/:provider".to_string(),
            ),
            (
                "Webhook events".to_string(),
                "provider pings / location events / odometer events / reefer readings / alarms / device health".to_string(),
            ),
            (
                "Webhook validation".to_string(),
                "provider signature or shared secret".to_string(),
            ),
            (
                "Webhook dedupe".to_string(),
                "deduplicate repeated events".to_string(),
            ),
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

fn asset_utilization_forecast_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let Some(forecast) = detail
        .utilization_forecast
        .as_ref()
        .map(|payload| &payload.forecast)
    else {
        return vec![("State".to_string(), "No utilization forecast".to_string())];
    };

    vec![
        (
            "Route".to_string(),
            "/api/assets/{id}/utilization-forecast".to_string(),
        ),
        (
            "Status".to_string(),
            asset_cell(Some(forecast.forecast_status.clone())),
        ),
        (
            "Forecasted availability date".to_string(),
            asset_cell(forecast.forecasted_available_at.clone()),
        ),
        (
            "Forecast blockers".to_string(),
            asset_joined_cell(&forecast.forecast_blockers),
        ),
        (
            "Current load".to_string(),
            asset_cell(forecast.current_load_id.clone()),
        ),
        (
            "Current load completion".to_string(),
            asset_cell(forecast.current_load_completion_at.clone()),
        ),
        (
            "Planned load".to_string(),
            asset_cell(forecast.planned_load_id.clone()),
        ),
        (
            "Planned load start".to_string(),
            asset_cell(forecast.planned_load_start_at.clone()),
        ),
        (
            "Maintenance schedule".to_string(),
            asset_cell(forecast.maintenance_due_at.clone()),
        ),
        (
            "Reservations".to_string(),
            asset_cell(forecast.reservation_until.clone()),
        ),
        (
            "Compliance expirations".to_string(),
            asset_cell(forecast.compliance_expires_at.clone()),
        ),
        (
            "Forecast calculation".to_string(),
            asset_cell(Some(forecast.forecast_calculation.clone())),
        ),
        (
            "Updated".to_string(),
            asset_cell(forecast.updated_at.clone()),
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
    let limit = asset_activity_feed_limit(detail);
    let activity_events = asset_activity_ordered_events(detail);
    let mut rows = vec![
        (
            "Activity shown".to_string(),
            format!("{} of {}", activity_events.len(), limit),
        ),
        (
            "Activity source".to_string(),
            "asset_audit_events via GET /api/assets/:id and GET /api/assets/:id/events".to_string(),
        ),
    ];

    if activity_events.is_empty() {
        rows.push(("Latest".to_string(), "No activity".to_string()));
    } else {
        rows.extend(activity_events.into_iter().map(|event| {
            (
                format!(
                    "{} / {}",
                    asset_cell(Some(event.occurred_at.clone())),
                    asset_activity_action_label(&event.operation)
                ),
                format!(
                    "actor: {} / source route: {} / linked record: {}",
                    asset_activity_actor(event),
                    asset_cell(Some(event.route.clone())),
                    asset_activity_linked_record(event)
                ),
            )
        }));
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

fn asset_activity_feed_limit(detail: &AssetDetailResponse) -> usize {
    if detail.event_stream.bounded_by > 0 {
        (detail.event_stream.bounded_by as usize).min(ASSET_ACTIVITY_FEED_LIMIT)
    } else {
        ASSET_ACTIVITY_FEED_LIMIT
    }
}

fn asset_activity_ordered_events(detail: &AssetDetailResponse) -> Vec<&AssetEventStreamRecord> {
    let mut events = detail.event_stream.events.iter().collect::<Vec<_>>();
    events.sort_by(|left, right| {
        right
            .occurred_at
            .cmp(&left.occurred_at)
            .then_with(|| right.id.cmp(&left.id))
    });
    events.truncate(asset_activity_feed_limit(detail));
    events
}

fn asset_activity_action_label(operation: &str) -> String {
    let action = operation.trim();
    if action.is_empty() {
        "activity recorded".to_string()
    } else {
        action.replace(['_', '-'], " ")
    }
}

fn asset_activity_actor(event: &AssetEventStreamRecord) -> String {
    event
        .actor_email
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("system")
        .to_string()
}

fn asset_activity_linked_record(event: &AssetEventStreamRecord) -> String {
    match (&event.linked_record_type, &event.linked_record_id) {
        (Some(record_type), Some(record_id)) => format!("{record_type}:{record_id}"),
        (Some(record_type), None) => record_type.clone(),
        (None, Some(record_id)) => record_id.clone(),
        (None, None) => "None".to_string(),
    }
}

fn asset_event_stream_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let stream = &detail.event_stream;
    let mut rows = vec![
        (
            "Events shown".to_string(),
            format!("{} of {}", stream.events.len(), stream.bounded_by),
        ),
        (
            "Categories".to_string(),
            if stream.categories.is_empty() {
                "None".to_string()
            } else {
                stream.categories.join(", ")
            },
        ),
        (
            "Filters".to_string(),
            if stream.requested_categories.is_empty() {
                "All".to_string()
            } else {
                stream.requested_categories.join(", ")
            },
        ),
        (
            "Redacted fields".to_string(),
            if stream.redacted_fields.is_empty() {
                "None".to_string()
            } else {
                stream.redacted_fields.join(", ")
            },
        ),
        (
            "Event route".to_string(),
            asset_cell(Some(stream.event_route.clone())),
        ),
    ];

    if stream.events.is_empty() {
        rows.push(("Latest".to_string(), "No events".to_string()));
    } else {
        rows.extend(stream.events.iter().take(5).map(|event| {
            let actor = event
                .actor_email
                .clone()
                .unwrap_or_else(|| "system".to_string());
            let linked_record = match (&event.linked_record_type, &event.linked_record_id) {
                (Some(record_type), Some(record_id)) => format!(" / {record_type}:{record_id}"),
                (Some(record_type), None) => format!(" / {record_type}"),
                (None, Some(record_id)) => format!(" / {record_id}"),
                (None, None) => String::new(),
            };
            (
                format!("{} {}", event.category, event.occurred_at),
                format!(
                    "{} / {} / {}{}",
                    event.operation, event.route, actor, linked_record
                ),
            )
        }));
    }

    rows
}

fn asset_notification_detail_rows(detail: &AssetDetailResponse) -> Vec<(String, String)> {
    let notifications = &detail.notifications;
    let mut rows = vec![
        (
            "Active notifications".to_string(),
            format!(
                "{} of {}",
                notifications.active_notifications.len(),
                notifications.bounded_by
            ),
        ),
        (
            "Rules".to_string(),
            if notifications.rules.is_empty() {
                "None".to_string()
            } else {
                notifications
                    .rules
                    .iter()
                    .map(|rule| rule.event_type.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        ),
        (
            "Duplicate suppression".to_string(),
            notifications.suppressed_duplicate_count.to_string(),
        ),
        (
            "Notification route".to_string(),
            asset_cell(Some(notifications.notification_route.clone())),
        ),
        (
            "Audit".to_string(),
            if notifications.audit.operation.is_empty() {
                "None".to_string()
            } else {
                format!(
                    "{} / {}",
                    notifications.audit.operation, notifications.audit.route
                )
            },
        ),
    ];

    if notifications.active_notifications.is_empty() {
        rows.push(("Latest".to_string(), "No active notifications".to_string()));
    } else {
        rows.extend(
            notifications
                .active_notifications
                .iter()
                .take(5)
                .map(|notification| {
                    (
                        format!(
                            "{} / {}",
                            notification.event_type, notification.severity
                        ),
                        format!(
                            "owner: {} / terminal: {} / asset type: {} / route: {} / source: {} / reason: {}",
                            asset_cell(Some(notification.owner_group.clone())),
                            asset_cell(Some(notification.terminal.clone())),
                            asset_cell(Some(notification.asset_type.clone())),
                            asset_cell(Some(notification.route_target.clone())),
                            asset_cell(Some(notification.source_route.clone())),
                            asset_cell(Some(notification.reason.clone()))
                        ),
                    )
                }),
        );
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
        (
            "Reservations".to_string(),
            asset
                .active_reservation_count
                .map(|count| count.to_string())
                .unwrap_or_else(|| "0".to_string()),
        ),
        (
            "Next reservation".to_string(),
            asset_cell(asset.next_reservation_start.clone()),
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
        links.push((
            "Shop Appointments".to_string(),
            format!("/assets/{id}/shop-appointments"),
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
        assert_eq!(list.contract_version, ASSET_API_CONTRACT_VERSION);

        let explicit_list: AssetListResponse = serde_json::from_value(serde_json::json!({
            "contract_version": "assets.v1",
            "assets": []
        }))
        .expect("asset list response should accept explicit v1 contract");
        assert_eq!(explicit_list.contract_version, ASSET_API_CONTRACT_VERSION);
        assert_eq!(asset_default_contract_version(), ASSET_API_CONTRACT_VERSION);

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
            "damage_reports": null,
            "incidents": null,
            "incidents_sensitive_restricted": true,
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
            "event_stream": {
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "events": null,
                "categories": null,
                "requested_categories": null,
                "redacted_fields": null,
                "bounded_by": 10,
                "event_route": "/api/assets/asset-100/events"
            },
            "notifications": {
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "rules": null,
                "active_notifications": null,
                "suppressed_duplicate_count": 0,
                "bounded_by": 10,
                "notification_route": "/assets?selected_id=asset-100#notifications",
                "audit": {
                    "operation": "asset_notification_generation_evaluated",
                    "route": "GET /api/assets/:id",
                    "active_notification_count": 0,
                    "suppressed_duplicate_count": 0
                }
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
                "event_stream": 10,
                "notifications": 10,
                "audit_events": 10
            }
        }))
        .expect("asset detail response should deserialize");

        assert_eq!(detail.contract_version, ASSET_API_CONTRACT_VERSION);
        assert_eq!(detail.profile.id, "asset-100");
        assert_eq!(detail.profile.ownership_cost, None);
        assert!(detail.assignments.is_empty());
        assert!(detail.damage_reports.is_empty());
        assert!(detail.incidents.is_empty());
        assert!(detail.incidents_sensitive_restricted);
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
        assert!(detail.event_stream.events.is_empty());
        assert_eq!(
            detail.event_stream.event_route,
            "/api/assets/asset-100/events"
        );
        assert_eq!(detail.section_limits.event_stream, 10);
        assert!(detail.notifications.rules.is_empty());
        assert_eq!(detail.notifications.bounded_by, 10);
        assert_eq!(detail.section_limits.notifications, 10);
        assert!(detail.audit_summary.operations.is_empty());
        assert_eq!(detail.section_limits.audit_events, 10);
    }

    #[test]
    fn asset_inspector_sections_cover_required_detail_panels() {
        assert_eq!(
            asset_inspector_section_titles(),
            &[
                "Profile",
                "Sandbox",
                "Availability",
                "Hierarchy",
                "Yard",
                "Reservations",
                "Compatibility",
                "Damage",
                "Incidents",
                "Fuel/Energy",
                "Reefer Controls",
                "Reefer Temperature",
                "Reefer Alarms",
                "Reefer Calibration",
                "Tire Components",
                "Brake Components",
                "Parts Inventory",
                "Vendor Shops",
                "Shop Appointments",
                "Warranties",
                "Lease Lifecycle",
                "Lease Buyout Return",
                "Accounting Linkage",
                "Depreciation",
                "Replacement Planning",
                "Security/Theft",
                "Insurance Claims",
                "Jurisdiction Rules",
                "Permit Routing",
                "Environmental Compliance",
                "Stale Review",
                "Ownership Labels",
                "Legal Hold",
                "Record Lock",
                "Lifecycle State",
                "Approvals",
                "Command/Event Boundary",
                "Downtime Reason",
                "Inspection Templates",
                "DVIR",
                "Pre-trip",
                "Post-trip",
                "Driver Defects",
                "Mobile Inspection",
                "Geofence Events",
                "Assignments",
                "Maintenance",
                "Compliance",
                "Documents",
                "Telematics",
                "Utilization",
                "Utilization Forecast",
                "Loads",
                "Event Stream",
                "Activity",
                "Notifications",
                "Audit",
            ]
        );
        assert_eq!(asset_detail_route(" asset 100 "), "/api/assets/asset%20100");
        assert_eq!(
            asset_shop_appointments_route(" asset 100 "),
            "/api/assets/asset%20100/shop-appointments"
        );
        assert!(asset_default_production_view_allows_record(false, false));
        assert!(!asset_default_production_view_allows_record(true, false));
        assert!(!asset_default_production_view_allows_record(false, true));

        let sandbox_summary = AssetSandboxSummary {
            sandbox_record: true,
            sandbox_reason: Some("training fleet".to_string()),
            sandbox_owner: Some("QA".to_string()),
            sandbox_created_at: Some("2026-06-12T12:00:00Z".to_string()),
            sandbox_created_by: Some("qa@saber.test".to_string()),
            production_blocked_actions: vec![
                "production loads".to_string(),
                "exports".to_string(),
                "assignments".to_string(),
                "maintenance".to_string(),
                "compliance".to_string(),
                "telematics automations".to_string(),
            ],
            audit_state: Some("asset_sandbox_record_policy_update".to_string()),
            ..Default::default()
        };
        let sandbox_rows = asset_sandbox_rows(Some(&sandbox_summary));
        assert!(sandbox_rows
            .iter()
            .any(|(label, value)| label == "Record type" && value == "Sandbox record"));
        assert!(sandbox_rows
            .iter()
            .any(|(label, value)| label == "Blocked actions"
                && value.contains("production loads")
                && value.contains("telematics automations")));
        assert_eq!(
            asset_sandbox_rows(None)[0],
            ("Sandbox".to_string(), "Production record".to_string())
        );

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
                event_stream: 10,
                notifications: 10,
                audit_events: 10,
            },
            event_stream: AssetEventStreamResponse {
                asset_id: "asset-100".to_string(),
                unit_number: "TRK-100".to_string(),
                categories: vec![
                    "assignment".to_string(),
                    "status".to_string(),
                    "maintenance".to_string(),
                    "compliance".to_string(),
                    "inspection".to_string(),
                    "telematics".to_string(),
                    "document".to_string(),
                    "hold".to_string(),
                    "reservation".to_string(),
                    "damage".to_string(),
                    "accident".to_string(),
                    "audit".to_string(),
                ],
                requested_categories: vec!["assignment".to_string(), "audit".to_string()],
                redacted_fields: vec!["provider_token".to_string()],
                bounded_by: 10,
                event_route: "/api/assets/asset-100/events".to_string(),
                events: vec![AssetEventStreamRecord {
                    id: "event-1".to_string(),
                    asset_id: "asset-100".to_string(),
                    category: "assignment".to_string(),
                    operation: "asset_assigned".to_string(),
                    route: "POST /api/assets/:id/assignments".to_string(),
                    actor_email: Some("dispatcher@example.com".to_string()),
                    occurred_at: "2026-06-09T12:00:00Z".to_string(),
                    linked_record_type: Some("asset_assignment".to_string()),
                    linked_record_id: Some("assign-1".to_string()),
                    payload: serde_json::json!({
                        "metadata": {
                            "sensitive_values_redacted": true
                        }
                    }),
                    redacted_fields: vec!["provider_token".to_string()],
                    correlation_id: Some("corr-event-1".to_string()),
                }],
            },
            notifications: AssetNotificationRulesResponse {
                asset_id: "asset-100".to_string(),
                unit_number: "TRK-100".to_string(),
                rules: vec![AssetNotificationRule {
                    rule_key: "asset_notification_rule_maintenance_due".to_string(),
                    event_type: "maintenance_due".to_string(),
                    owner_group: "Maintenance".to_string(),
                    terminal: "DFW".to_string(),
                    asset_type: "tractor".to_string(),
                    severity: "high".to_string(),
                    route_target:
                        "/tasks?source=assets&asset_id=asset-100&event_type=maintenance-due&owner=maintenance&terminal=dfw&asset_type=tractor&severity=high"
                            .to_string(),
                    source_route: "GET /api/assets/:id/maintenance".to_string(),
                    active: true,
                    audit_operation: "asset_notification_generation_evaluated".to_string(),
                }],
                active_notifications: vec![AssetNotificationCandidate {
                    notification_key: "asset_notification_maintenance_due_maintenance-summary"
                        .to_string(),
                    event_type: "maintenance_due".to_string(),
                    severity: "high".to_string(),
                    owner_group: "Maintenance".to_string(),
                    terminal: "DFW".to_string(),
                    asset_type: "tractor".to_string(),
                    route_target:
                        "/tasks?source=assets&asset_id=asset-100&event_type=maintenance-due&owner=maintenance&terminal=dfw&asset_type=tractor&severity=high"
                            .to_string(),
                    source_route: "GET /api/assets/:id/maintenance".to_string(),
                    source_record: Some("maintenance-summary".to_string()),
                    reason: "Maintenance due by 2026-06-10".to_string(),
                    active: true,
                    dedupe_key: "asset-100|maintenance_due|maintenance-summary|maintenance|dfw|high"
                        .to_string(),
                    audit_operation: "asset_notification_generation_evaluated".to_string(),
                }],
                suppressed_duplicate_count: 1,
                bounded_by: 10,
                notification_route: "/assets?selected_id=asset-100#notifications".to_string(),
                audit: AssetNotificationAuditSummary {
                    operation: "asset_notification_generation_evaluated".to_string(),
                    route: "GET /api/assets/:id".to_string(),
                    active_notification_count: 1,
                    suppressed_duplicate_count: 1,
                },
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
        detail.hierarchy.push(AssetHierarchyRelationshipRecord {
            related_asset_id: "asset-200".to_string(),
            related_unit_number: "TRL-200".to_string(),
            related_asset_type: Some("trailer".to_string()),
            related_status: Some("available".to_string()),
            relationship_type: "tractor_trailer".to_string(),
            relationship_label: Some("Primary trailer".to_string()),
            active: true,
            ..Default::default()
        });
        detail.yard_state = Some(AssetYardStateRecord {
            yard: "Dallas Yard".to_string(),
            parking_spot: Some("B-12".to_string()),
            checked_in_at: Some("2026-06-06T12:00:00Z".to_string()),
            move_status: "spotted".to_string(),
            yard_notes: Some("Ready by west gate".to_string()),
            active: true,
            ..Default::default()
        });
        detail.reservations.push(AssetReservationRecord {
            reserved_for_type: "load".to_string(),
            reserved_for_id: Some("LD-88".to_string()),
            reserved_for_label: Some("Load LD-88".to_string()),
            starts_at: "2026-06-10T12:00:00Z".to_string(),
            ends_at: "2026-06-11T12:00:00Z".to_string(),
            status: "active".to_string(),
            reason: Some("Future load".to_string()),
            ..Default::default()
        });
        detail.compatibility_rules = Some(AssetCompatibilityRuleRecord {
            customer_requirements: Some("CUST-100".to_string()),
            commodity_requirements: Some("frozen".to_string()),
            lane_requirements: Some("DFW-LAX".to_string()),
            equipment_requirements: Some("reefer".to_string()),
            carrier_requirements: Some("preferred carrier".to_string()),
            compliance_requirements: Some("food-grade".to_string()),
            capability_requirements: Some("temperature_controlled".to_string()),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(40),
            override_allowed: true,
            override_requires_reason: true,
            active: true,
            ..Default::default()
        });
        detail.compatibility_decision = AssetCompatibilityDecision {
            compatible: false,
            blockers: vec!["asset_customer_requirement_review_required".to_string()],
            override_allowed: true,
            override_requires_reason: true,
        };
        detail.damage_reports.push(AssetDamageReportRecord {
            severity: "major".to_string(),
            damage_location: "left side panel".to_string(),
            description: Some("Forklift scrape".to_string()),
            photo_refs: Some("photo-1,photo-2".to_string()),
            reporter: "Dock lead".to_string(),
            reported_at: "2026-06-07T12:00:00Z".to_string(),
            owner: Some("Maintenance".to_string()),
            repair_required: true,
            maintenance_issue_id: Some("maint-77".to_string()),
            claim_id: Some("CLM-44".to_string()),
            document_ids: Some("doc-1,doc-2".to_string()),
            status: "open".to_string(),
            dispatch_blocking: true,
            active: true,
            ..Default::default()
        });
        detail.incidents_sensitive_restricted = false;
        detail.incidents.push(AssetIncidentRecord {
            incident_type: "accident".to_string(),
            accident_date: "2026-06-08T12:00:00Z".to_string(),
            location: "I-35 Dallas".to_string(),
            driver: Some("Driver A".to_string()),
            load_id: Some("LD-99".to_string()),
            police_report_number: Some("PR-100".to_string()),
            severity: "critical".to_string(),
            injuries: Some("reported".to_string()),
            tow_state: "towed".to_string(),
            claim_id: Some("CLM-55".to_string()),
            resolution: Some("Under review".to_string()),
            document_ids: Some("doc-incident-1".to_string()),
            status: "claim_pending".to_string(),
            sensitive_restricted: false,
            active: true,
            ..Default::default()
        });
        detail.fuel_energy = AssetFuelEnergyResponse {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            summary: AssetFuelEnergySummary {
                latest_fuel_level_percent: Some(68.5),
                latest_fuel_level_at: Some("2026-06-08T13:00:00Z".to_string()),
                event_count: 2,
                fuel_purchase_count: 1,
                energy_charge_count: 1,
                total_gallons: 50.0,
                total_kwh: 120.0,
                total_cost_amount: Some(225.75),
                currency: Some("USD".to_string()),
                costs_restricted: false,
                fuel_efficiency_mpg: Some(6.4),
                energy_efficiency_miles_per_kwh: Some(2.67),
                ..Default::default()
            },
            events: vec![AssetFuelEnergyEvent {
                event_type: "fuel_purchase".to_string(),
                occurred_at: "2026-06-08T13:00:00Z".to_string(),
                fuel_level_percent: Some(68.5),
                gallons: Some(50.0),
                odometer_miles: Some(120050),
                driver_name: Some("Driver A".to_string()),
                load_id: Some("LD-99".to_string()),
                invoice_id: Some("INV-9".to_string()),
                fuel_card_reference: Some("CARD-1234".to_string()),
                cost_amount: Some(225.75),
                currency: Some("USD".to_string()),
                source: "fuel_card".to_string(),
                ..Default::default()
            }],
        };
        detail.reefer_controls = Some(AssetReeferControlView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            setpoint_f: Some(34.0),
            operating_mode: "cycle_sentry".to_string(),
            fuel_state: "normal".to_string(),
            alarm_state: "warning".to_string(),
            temperature_min_f: Some(32.0),
            temperature_max_f: Some(38.0),
            command_available: true,
            remote_commands_enabled: true,
            remote_commands_restricted: false,
            provider_key: Some("thermo-king".to_string()),
            last_command: Some("setpoint_update".to_string()),
            last_command_status: Some("failed".to_string()),
            last_command_error_code: Some("provider_timeout".to_string()),
            last_command_at: Some("2026-06-08T14:00:00Z".to_string()),
            updated_by: Some("ops@example.com".to_string()),
            updated_at: Some("2026-06-08T14:00:00Z".to_string()),
            ..Default::default()
        });
        detail.reefer_temperature_history = AssetReeferTemperatureHistoryResponse {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            exception_count: 1,
            latest_state_label: Some("Warning".to_string()),
            readings: vec![AssetReeferTemperatureReadingView {
                temperature_f: 42.4,
                setpoint_f: Some(34.0),
                source: "telematics".to_string(),
                recorded_at: "2026-06-08T14:05:00Z".to_string(),
                probe: "return_air".to_string(),
                alarm_state: "warning".to_string(),
                state_label: "Warning".to_string(),
                tracking_event_id: Some("track-77".to_string()),
                task_id: Some("task-88".to_string()),
                tracking_route: Some("/tracking?event_id=track-77".to_string()),
                tasks_route: Some("/tasks?task_id=task-88".to_string()),
                ..Default::default()
            }],
        };
        detail.reefer_alarm_history = AssetReeferAlarmHistoryResponse {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            unresolved_critical_count: 1,
            alarms: vec![AssetReeferAlarmView {
                alarm_code: "A-101".to_string(),
                severity: "critical".to_string(),
                severity_label: "Critical".to_string(),
                occurred_at: "2026-06-08T14:10:00Z".to_string(),
                cleared: false,
                provider: "thermo-king".to_string(),
                task_id: Some("task-99".to_string()),
                maintenance_issue_id: Some("maint-88".to_string()),
                tasks_route: Some("/tasks?task_id=task-99".to_string()),
                maintenance_route: Some(
                    "/assets/asset-100/maintenance?issue_id=maint-88".to_string(),
                ),
                ..Default::default()
            }],
        };
        detail.reefer_calibration = Some(AssetReeferCalibrationView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            calibration_date: "2026-05-01".to_string(),
            expires_at: "2026-06-15".to_string(),
            certificate_document_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            certificate_document_route: "/assets/asset-100/documents".to_string(),
            provider: "Thermo King".to_string(),
            result: "conditional".to_string(),
            status: "expiring".to_string(),
            status_label: "Expiring".to_string(),
            compliance_hold_required: false,
            compliance_hold_applied: false,
            ..Default::default()
        });
        detail.tire_components = vec![AssetTireComponentView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            tire_position: "LF".to_string(),
            serial_number: "TIRE-001".to_string(),
            installed_at: "2026-04-01".to_string(),
            tread_depth_32nds: 3.5,
            pressure_psi: Some(101.0),
            inspected_at: "2026-05-01".to_string(),
            replacement_state: "replace".to_string(),
            defect_state: "critical".to_string(),
            maintenance_issue_id: Some("maint-99".to_string()),
            maintenance_issue_route: Some(
                "/assets/asset-100/maintenance?issue_id=maint-99".to_string(),
            ),
            status: "replace".to_string(),
            status_label: "Replace".to_string(),
            ..Default::default()
        }];
        detail.brake_components = vec![AssetBrakeComponentView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            brake_position: "Axle 1 left".to_string(),
            inspected_at: "2026-06-01".to_string(),
            component_state: "out_of_service".to_string(),
            defect_state: "critical".to_string(),
            repaired_at: Some("2026-06-02".to_string()),
            next_due_at: "2026-09-01".to_string(),
            inspection_document_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            inspection_document_route: "/assets/asset-100/documents".to_string(),
            status: "critical".to_string(),
            status_label: "Maintenance hold".to_string(),
            maintenance_hold_required: true,
            maintenance_hold_applied: true,
            ..Default::default()
        }];
        detail.parts_inventory = vec![AssetPartsInventoryLinkView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            maintenance_issue_id: "maint-100".to_string(),
            maintenance_issue_route: "/assets/asset-100/maintenance?issue_id=maint-100".to_string(),
            repair_order_id: "RO-100".to_string(),
            repair_order_route: "/assets/asset-100/maintenance?repair_order_id=RO-100".to_string(),
            inventory_part_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            inventory_part_route: "/inventory/parts/550e8400-e29b-41d4-a716-446655440000"
                .to_string(),
            part_number: "BRK-PAD-22".to_string(),
            part_description: "Brake pad kit".to_string(),
            requested_quantity: 2,
            allocated_quantity: 1,
            used_quantity: 1,
            returned_quantity: 0,
            unavailable_quantity: 1,
            status: "unavailable".to_string(),
            status_label: "Parts blocker".to_string(),
            parts_blocker: true,
            ..Default::default()
        }];
        detail.vendor_shops = vec![AssetVendorShopLinkView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            maintenance_issue_id: "maint-101".to_string(),
            maintenance_issue_route: "/assets/asset-100/maintenance?issue_id=maint-101".to_string(),
            repair_order_id: "RO-200".to_string(),
            repair_order_route: "/assets/asset-100/maintenance?repair_order_id=RO-200".to_string(),
            vendor_id: "550e8400-e29b-41d4-a716-446655440002".to_string(),
            vendor_route: "/vendors/550e8400-e29b-41d4-a716-446655440002".to_string(),
            vendor_name: "Dallas Fleet Shop".to_string(),
            shop_location_id: Some("550e8400-e29b-41d4-a716-446655440003".to_string()),
            shop_location_route: Some(
                "/locations/550e8400-e29b-41d4-a716-446655440003".to_string(),
            ),
            shop_location_name: "Dallas Terminal Shop".to_string(),
            contact_name: "Casey Rivera".to_string(),
            contact_phone: Some("214-555-0199".to_string()),
            contact_email: Some("service@example.com".to_string()),
            terminal: Some("Dallas".to_string()),
            asset_type: Some("tractor".to_string()),
            status: "preferred".to_string(),
            status_label: "Preferred vendor".to_string(),
            estimate_amount: Some(1250.0),
            invoice_number: Some("INV-7788".to_string()),
            performance_score: 96.5,
            repair_turnaround_days: Some(2.5),
            estimate_accuracy_percent: Some(98.0),
            repeat_repair_count: 0,
            invoice_dispute_count: Some(0),
            compliance_document_quality_score: Some(100.0),
            service_availability_percent: Some(99.0),
            vendor_review_task_route: None,
            vendor_review_required: false,
            poor_performance: false,
            financial_metrics_restricted: false,
            preferred: true,
            preference_label: "Preferred vendor for Dallas tractor".to_string(),
            ..Default::default()
        }];
        detail.shop_appointments = vec![AssetShopAppointmentRow {
            id: "appointment-100".to_string(),
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            appointment_at: "2026-06-18T09:00:00Z".to_string(),
            vendor: "Dallas Fleet Shop".to_string(),
            location: "Dallas Terminal Bay 3".to_string(),
            status: "scheduled".to_string(),
            owner: "Fleet Maintenance".to_string(),
            required_work: "Replace brake chamber and road test".to_string(),
            maintenance_issue_id: Some("maint-103".to_string()),
            maintenance_issue_route: Some(
                "/assets/asset-100/maintenance?issue_id=maint-103".to_string(),
            ),
            availability_status: "assigned".to_string(),
            availability_blocked: true,
            availability_route: "/assets/asset-100#availability".to_string(),
            conflict: true,
            conflict_reason: Some("Conflicts with Dallas Fleet Shop at Bay 4".to_string()),
            notes: Some("Parts staged".to_string()),
            ..Default::default()
        }];
        detail.warranties = vec![AssetWarrantyView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            maintenance_issue_id: Some("maint-102".to_string()),
            maintenance_issue_route: Some(
                "/assets/asset-100/maintenance?issue_id=maint-102".to_string(),
            ),
            warranty_provider: "Cummins Warranty".to_string(),
            coverage_type: "engine".to_string(),
            start_date: "2026-01-01".to_string(),
            expiration_date: "2027-01-01".to_string(),
            mileage_limit: Some(100000),
            hour_limit: Some(3000),
            claim_number: Some("CLM-900".to_string()),
            claim_status: "submitted".to_string(),
            status_label: "Submitted".to_string(),
            warranty_document_id: "550e8400-e29b-41d4-a716-446655440004".to_string(),
            warranty_document_route: "/assets/asset-100/documents".to_string(),
            eligibility_status: "eligible".to_string(),
            eligibility_label: "Warranty eligibility".to_string(),
            ..Default::default()
        }];
        detail.lease_lifecycle = Some(AssetLeaseLifecycleView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            lease_start: "2026-01-01".to_string(),
            lease_end: "2026-07-15".to_string(),
            lessor: "LeaseCo".to_string(),
            return_requirements: "Return washed with current inspection".to_string(),
            mileage_limit: Some(120000),
            hour_limit: Some(4000),
            buyout_option: true,
            buyout_amount: Some(45000.0),
            renewal_state: "review".to_string(),
            return_state: "scheduled".to_string(),
            renewal_task_id: Some("task-renew".to_string()),
            renewal_task_route: Some("/tasks?task_id=task-renew".to_string()),
            return_task_id: Some("task-return".to_string()),
            return_task_route: Some("/tasks?task_id=task-return".to_string()),
            lifecycle_status: "expiring".to_string(),
            status_label: "Expiring lease".to_string(),
            expiring_lease: true,
            ..Default::default()
        });
        detail.lease_buyout_return = Some(AssetLeaseBuyoutReturnView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            workflow_state: "return_completed".to_string(),
            status_label: "Return completed".to_string(),
            buyout_review: true,
            return_inspection_completed: true,
            return_document_id: "550e8400-e29b-41d4-a716-446655440005".to_string(),
            return_document_route: "/assets/asset-100/documents".to_string(),
            decision_document_id: "550e8400-e29b-41d4-a716-446655440006".to_string(),
            decision_document_route: "/assets/asset-100/documents".to_string(),
            final_mileage: 125000,
            damage_review: "minor".to_string(),
            approval_state: "approved".to_string(),
            approved_by: Some("lease.manager@example.com".to_string()),
            approved_at: Some("2026-06-08T15:30:00Z".to_string()),
            dispatch_blocked: true,
            ..Default::default()
        });
        detail.accounting_linkage = Some(AssetAccountingLinkageView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            accounting_asset_id: Some("FA-TRK-100".to_string()),
            depreciation_group: Some("TRACTOR-5YR".to_string()),
            cost_center: Some("DFW-FLEET".to_string()),
            acquisition_date: Some("2026-01-01".to_string()),
            disposal_date: None,
            financial_owner: Some("fleet.accounting@example.com".to_string()),
            accounting_export_state: "ready".to_string(),
            accounting_export_route: "/api/assets/export?asset_id=asset-100&view=accounting"
                .to_string(),
            accounting_fields_restricted: false,
            ..Default::default()
        });
        detail.depreciation = Some(AssetDepreciationProfileView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            depreciation_method: "straight_line".to_string(),
            useful_life_months: 60,
            salvage_value_amount: Some(12000.0),
            book_value_amount: Some(68000.0),
            currency: Some("USD".to_string()),
            depreciation_status: "active".to_string(),
            retirement_linked: true,
            retirement_route: "/assets/asset-100/retirement".to_string(),
            disposal_linked: true,
            disposal_route: "/assets/asset-100/accounting-linkage".to_string(),
            depreciation_fields_restricted: false,
            ..Default::default()
        });
        detail.stale_data_review = Some(AssetStaleDataReviewView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            reviewed_sections: vec![
                "profile".to_string(),
                "ownership".to_string(),
                "compliance".to_string(),
            ],
            stale_sections: vec![
                "maintenance_schedule".to_string(),
                "telematics_profile".to_string(),
                "terminal".to_string(),
            ],
            policy_days: 90,
            last_reviewed_at: Some("2026-06-16".to_string()),
            review_completed_at: None,
            next_review_due_at: "2026-07-16T00:00:00Z".to_string(),
            review_status: "overdue".to_string(),
            owner: "Asset Owner".to_string(),
            owner_task_route: "/tasks?source=assets&queue=asset-owner&reason=stale-data-review"
                .to_string(),
            review_outcome: None,
            review_due: true,
            stale_data_flag: true,
            ..Default::default()
        });
        detail.ownership_labels.push(AssetDataOwnershipLabelView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            section_key: "profile".to_string(),
            accountable_owner_group: "Asset Operations".to_string(),
            task_owner_group: "Task Owners".to_string(),
            approval_owner_group: "Approval Owners".to_string(),
            data_quality_owner_group: "Data Quality Owners".to_string(),
            audit_owner_group: "Audit Owners".to_string(),
            task_route: "/tasks?source=assets&section=profile&owner=task-owners".to_string(),
            approval_route: "/approvals?source=assets&section=profile&owner=approval-owners"
                .to_string(),
            data_quality_route:
                "/data-quality?source=assets&section=profile&owner=data-quality-owners".to_string(),
            audit_scope: "asset.data_ownership.profile.audit-owners".to_string(),
            inspector_visible: true,
            owner_routing_complete: true,
            ..Default::default()
        });
        detail.legal_hold = Some(AssetLegalHoldView {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            hold_state: "active".to_string(),
            active: true,
            hold_reason: "Litigation preservation".to_string(),
            hold_owner: "Legal".to_string(),
            effective_at: "2026-06-17T12:00:00Z".to_string(),
            release_approval: "pending".to_string(),
            destructive_actions_blocked: true,
            purge_blocked: true,
            release_approval_required: true,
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
            .find(|(section, _)| *section == "Hierarchy")
            .unwrap()
            .1
            .iter()
            .any(|(label, value)| label == "Tractor-trailer" && value.contains("TRL-200")));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Yard")
            .unwrap()
            .1
            .iter()
            .any(|(label, value)| label == "Parking spot" && value == "B-12"));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Reservations")
            .unwrap()
            .1
            .iter()
            .any(|(label, value)| label == "Load reservation" && value.contains("LD-88")));
        let compatibility_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Compatibility")
            .unwrap()
            .1;
        assert!(compatibility_rows
            .iter()
            .any(|(label, value)| label == "Temperature" && value == "-10F to 40F"));
        assert!(compatibility_rows.contains(&(
            "Override policy".to_string(),
            "Allowed with reason".to_string()
        )));
        let damage_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Damage")
            .unwrap()
            .1;
        assert!(damage_rows.contains(&("Dispatch blockers".to_string(), "1".to_string())));
        let stale_review_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Stale Review")
            .unwrap()
            .1;
        assert!(stale_review_rows.contains(&(
            "Owner task".to_string(),
            "/tasks?source=assets&queue=asset-owner&reason=stale-data-review".to_string()
        )));
        let ownership_label_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Ownership Labels")
            .unwrap()
            .1;
        assert!(ownership_label_rows
            .iter()
            .any(|(label, value)| label == "Profile" && value.contains("task-owners")));
        let legal_hold_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Legal Hold")
            .unwrap()
            .1;
        assert!(legal_hold_rows.contains(&("Legal Hold".to_string(), "Active".to_string())));
        assert!(legal_hold_rows.contains(&("Destructive edits".to_string(), "Blocked".to_string())));
        assert!(legal_hold_rows.contains(&("Purge".to_string(), "Blocked".to_string())));
        assert!(damage_rows.iter().any(|(label, value)| {
            label.contains("left side panel")
                && value.contains("Repair required")
                && value.contains("Dispatch hold")
                && value.contains("Claim CLM-44")
                && value.contains("Documents doc-1,doc-2")
        }));
        let incident_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Incidents")
            .unwrap()
            .1;
        assert!(incident_rows.contains(&("Sensitive details".to_string(), "Visible".to_string())));
        assert!(incident_rows.iter().any(|(label, value)| {
            label.contains("I-35 Dallas")
                && value.contains("Towed")
                && value.contains("Claim CLM-55")
                && value.contains("Documents doc-incident-1")
                && value.contains("Sensitive details present")
        }));
        let fuel_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Fuel/Energy")
            .unwrap()
            .1;
        assert!(fuel_rows.contains(&("Cost".to_string(), "$225.75".to_string())));
        assert!(fuel_rows.iter().any(|(label, value)| {
            label == "Fuel purchase"
                && value.contains("50.00 gal")
                && value.contains("Driver A")
                && value.contains("Load LD-99")
                && value.contains("Invoice INV-9")
                && value.contains("Card CARD-1234")
        }));
        let reefer_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Reefer Controls")
            .unwrap()
            .1;
        assert!(reefer_rows.contains(&("Setpoint".to_string(), "34.00".to_string())));
        assert!(reefer_rows.contains(&("Mode".to_string(), "Cycle sentry".to_string())));
        assert!(reefer_rows.contains(&("Commands".to_string(), "Available".to_string())));
        assert!(reefer_rows.iter().any(|(label, value)| {
            label == "Last command"
                && value.contains("setpoint_update")
                && value.contains("failed")
                && value.contains("provider_timeout")
        }));
        let temperature_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Reefer Temperature")
            .unwrap()
            .1;
        assert!(temperature_rows.contains(&("Latest state".to_string(), "Warning".to_string())));
        assert!(temperature_rows.contains(&("Exceptions".to_string(), "1".to_string())));
        assert_eq!(
            asset_reefer_temperature_state_label("none"),
            "In range".to_string()
        );
        assert_eq!(
            asset_reefer_temperature_state_label("critical"),
            "Critical".to_string()
        );
        assert!(temperature_rows.iter().any(|(label, value)| {
            label == "Warning"
                && value.contains("42.4F")
                && value.contains("setpoint 34.0")
                && value.contains("Tracking route /tracking?event_id=track-77")
                && value.contains("Tasks route /tasks?task_id=task-88")
        }));
        let alarm_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Reefer Alarms")
            .unwrap()
            .1;
        assert!(alarm_rows.contains(&("Unresolved critical".to_string(), "1".to_string())));
        assert_eq!(
            asset_reefer_alarm_severity_label("critical"),
            "Critical".to_string()
        );
        assert!(alarm_rows.iter().any(|(label, value)| {
            label == "A-101"
                && value.contains("Critical")
                && value.contains("Unresolved")
                && value.contains("Tasks route /tasks?task_id=task-99")
                && value.contains("Maintenance issue maint-88")
        }));
        let calibration_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Reefer Calibration")
            .unwrap()
            .1;
        assert!(calibration_rows.contains(&("Status".to_string(), "Expiring".to_string())));
        assert_eq!(
            asset_reefer_calibration_status_label("hold"),
            "Compliance hold".to_string()
        );
        assert!(calibration_rows.iter().any(|(label, value)| {
            label == "Certificate document"
                && value.contains("550e8400-e29b-41d4-a716-446655440000")
                && value.contains("/assets/asset-100/documents")
        }));
        assert!(
            calibration_rows.contains(&("Compliance hold".to_string(), "Not required".to_string()))
        );
        let tire_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Tire Components")
            .unwrap()
            .1;
        assert!(tire_rows.contains(&("Tire Components".to_string(), "1 tracked".to_string())));
        assert_eq!(
            asset_tire_component_status_label("overdue"),
            "Inspection overdue".to_string()
        );
        assert!(tire_rows.iter().any(|(label, value)| {
            label == "LF Tread depth"
                && value.contains("Tread depth 3.5/32")
                && value.contains("Maintenance issue maint-99")
                && value.contains("Maintenance route /assets/asset-100/maintenance")
        }));
        let brake_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Brake Components")
            .unwrap()
            .1;
        assert!(brake_rows.contains(&("Brake Components".to_string(), "1 tracked".to_string())));
        assert_eq!(
            asset_brake_component_status_label("critical"),
            "Maintenance hold".to_string()
        );
        assert!(brake_rows.iter().any(|(label, value)| {
            label == "Axle 1 left"
                && value.contains("Inspection document 550e8400-e29b-41d4-a716-446655440000")
                && value.contains("Maintenance hold applied")
                && value.contains("Repair date 2026-06-02")
        }));
        let parts_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Parts Inventory")
            .unwrap()
            .1;
        assert!(parts_rows.contains(&("Parts Inventory".to_string(), "1 linked".to_string())));
        assert_eq!(
            asset_parts_inventory_status_label("unavailable"),
            "Parts blocker".to_string()
        );
        assert!(parts_rows.iter().any(|(label, value)| {
            label == "BRK-PAD-22"
                && value.contains("Repair order RO-100")
                && value.contains("Unavailable 1")
                && value.contains("Parts blocker")
                && value.contains("/assets/asset-100/maintenance?issue_id=maint-100")
        }));
        let vendor_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Vendor Shops")
            .unwrap()
            .1;
        assert!(vendor_rows.contains(&("Vendor Shops".to_string(), "1 linked".to_string())));
        assert_eq!(
            asset_vendor_shop_status_label("preferred"),
            "Preferred vendor".to_string()
        );
        assert_eq!(
            asset_vendor_shop_preference_label(true, Some("Dallas"), Some("tractor")),
            "Preferred vendor for Dallas tractor".to_string()
        );
        assert!(vendor_rows.iter().any(|(label, value)| {
            label == "Dallas Fleet Shop"
                && value.contains("Repair order RO-200")
                && value.contains("Shop Dallas Terminal Shop")
                && value.contains("Estimate 1250.00")
                && value.contains("Invoice INV-7788")
                && value.contains("Performance 96.5")
                && value.contains("Repair turnaround 2.5 days")
                && value.contains("Estimate accuracy 98.0%")
                && value.contains("Repeat repairs 0")
                && value.contains("Invoice disputes 0")
                && value.contains("Compliance document quality 100.0%")
                && value.contains("Service availability 99.0%")
                && value.contains("Repair vendor /vendors/550e8400-e29b-41d4-a716-446655440002")
        }));
        let appointment_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Shop Appointments")
            .unwrap()
            .1;
        assert!(appointment_rows
            .contains(&("Shop Appointments".to_string(), "1 scheduled".to_string())));
        assert!(appointment_rows.contains(&("Appointment conflicts".to_string(), "1".to_string())));
        assert_eq!(
            asset_shop_appointment_status_label("in_shop"),
            "In shop".to_string()
        );
        assert!(appointment_rows.iter().any(|(label, value)| {
            label == "Dallas Fleet Shop"
                && value.contains("Date 2026-06-18T09:00:00Z")
                && value.contains("Availability blocked")
                && value.contains("/assets/asset-100/maintenance?issue_id=maint-103")
                && value.contains("Conflict Conflicts with Dallas Fleet Shop at Bay 4")
        }));
        let warranty_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Warranties")
            .unwrap()
            .1;
        assert!(warranty_rows.contains(&("Warranties".to_string(), "1 tracked".to_string())));
        assert_eq!(
            asset_warranty_status_label("submitted"),
            "Submitted".to_string()
        );
        assert_eq!(
            asset_warranty_eligibility_label("eligible"),
            "Warranty eligibility".to_string()
        );
        assert!(warranty_rows.iter().any(|(label, value)| {
            label == "Cummins Warranty"
                && value.contains("Coverage engine")
                && value.contains("Mileage limit 100000")
                && value.contains("Hour limit 3000")
                && value.contains("Claim CLM-900")
                && value.contains("Warranty document 550e8400-e29b-41d4-a716-446655440004")
                && value.contains("/assets/asset-100/maintenance?issue_id=maint-102")
        }));
        let lease_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Lease Lifecycle")
            .unwrap()
            .1;
        assert!(lease_rows.contains(&("Lease Lifecycle".to_string(), "Expiring lease".to_string())));
        assert_eq!(
            asset_lease_lifecycle_status_label("expiring"),
            "Expiring lease".to_string()
        );
        assert!(lease_rows.contains(&("Expiring lease".to_string(), "Yes".to_string())));
        assert!(lease_rows.contains(&(
            "Renewal task".to_string(),
            "/tasks?task_id=task-renew".to_string()
        )));
        assert!(lease_rows.contains(&(
            "Return task".to_string(),
            "/tasks?task_id=task-return".to_string()
        )));
        let buyout_return_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Lease Buyout Return")
            .unwrap()
            .1;
        assert!(buyout_return_rows.contains(&(
            "Lease Buyout Return".to_string(),
            "Return completed".to_string()
        )));
        assert_eq!(
            asset_lease_buyout_return_status_label("return_completed"),
            "Return completed".to_string()
        );
        assert!(buyout_return_rows.contains(&("Buyout review".to_string(), "Yes".to_string())));
        assert!(buyout_return_rows
            .contains(&("Return inspection".to_string(), "Completed".to_string())));
        assert!(buyout_return_rows.contains(&("Dispatch blocked".to_string(), "Yes".to_string())));
        assert!(buyout_return_rows.contains(&("Final mileage".to_string(), "125000".to_string())));
        let accounting_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Accounting Linkage")
            .unwrap()
            .1;
        assert!(accounting_rows
            .contains(&("Accounting asset id".to_string(), "FA-TRK-100".to_string())));
        assert!(accounting_rows
            .contains(&("Depreciation group".to_string(), "TRACTOR-5YR".to_string())));
        assert!(accounting_rows.contains(&("Cost center".to_string(), "DFW-FLEET".to_string())));
        assert!(accounting_rows.contains(&(
            "Financial owner".to_string(),
            "fleet.accounting@example.com".to_string()
        )));
        assert!(accounting_rows.iter().any(|(label, value)| {
            label == "Accounting export" && value.contains("view=accounting")
        }));
        let depreciation_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Depreciation")
            .unwrap()
            .1;
        assert!(depreciation_rows.contains(&(
            "Depreciation method".to_string(),
            "Straight Line".to_string()
        )));
        assert!(depreciation_rows.contains(&("Useful life".to_string(), "60 months".to_string())));
        assert!(depreciation_rows.contains(&("Salvage value".to_string(), "$12000.00".to_string())));
        assert!(depreciation_rows.contains(&("Book value".to_string(), "$68000.00".to_string())));
        assert!(depreciation_rows.iter().any(|(label, value)| {
            label == "Retirement link" && value.contains("/assets/asset-100/retirement")
        }));
        let template_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Inspection Templates")
            .unwrap()
            .1;
        assert!(template_rows.contains(&(
            "Inspection Templates".to_string(),
            "/api/assets/inspection-templates".to_string()
        )));
        assert!(template_rows.contains(&(
            "Required checklist items".to_string(),
            "Required".to_string()
        )));
        assert!(template_rows.contains(&("Pass/fail fields".to_string(), "Required".to_string())));
        assert!(template_rows.contains(&("Photo required".to_string(), "Per item".to_string())));
        assert!(template_rows.contains(&("Notes required".to_string(), "Per item".to_string())));
        assert!(template_rows.contains(&("Template version".to_string(), "Versioned".to_string())));
        let dvir_rows = &sections
            .iter()
            .find(|(section, _)| *section == "DVIR")
            .unwrap()
            .1;
        assert!(dvir_rows.iter().any(|(label, value)| {
            label == "DVIR" && value.contains("/api/assets/asset-100/dvir")
        }));
        assert!(dvir_rows.contains(&("Driver signature".to_string(), "Required".to_string())));
        assert!(dvir_rows.contains(&(
            "Mechanic review".to_string(),
            "Required for release".to_string()
        )));
        assert!(dvir_rows.contains(&(
            "Repair certification".to_string(),
            "Required for release".to_string()
        )));
        assert!(dvir_rows.contains(&(
            "Unresolved critical defects".to_string(),
            "Asset hold applied".to_string()
        )));
        let pre_trip_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Pre-trip")
            .unwrap()
            .1;
        assert!(pre_trip_rows.iter().any(|(label, value)| {
            label == "Pre-trip" && value.contains("/api/assets/asset-100/pre-trip-inspections")
        }));
        assert!(pre_trip_rows.contains(&("Pre-trip checklist".to_string(), "Required".to_string())));
        assert!(pre_trip_rows.contains(&("Driver".to_string(), "Required".to_string())));
        assert!(pre_trip_rows.contains(&("Timestamp".to_string(), "Required".to_string())));
        assert!(pre_trip_rows.contains(&("Odometer".to_string(), "Tracked".to_string())));
        assert!(pre_trip_rows.contains(&("Defects".to_string(), "Tracked".to_string())));
        assert!(pre_trip_rows.contains(&("Photos".to_string(), "Supported".to_string())));
        assert!(pre_trip_rows.contains(&("Signature".to_string(), "Required".to_string())));
        assert!(pre_trip_rows.contains(&(
            "Dispatch blocked".to_string(),
            "Failed or missing".to_string()
        )));
        assert!(pre_trip_rows.contains(&("Load assignment".to_string(), "Linked".to_string())));
        let post_trip_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Post-trip")
            .unwrap()
            .1;
        assert!(post_trip_rows.iter().any(|(label, value)| {
            label == "Post-trip" && value.contains("/api/assets/asset-100/post-trip-inspections")
        }));
        assert!(
            post_trip_rows.contains(&("Post-trip checklist".to_string(), "Required".to_string()))
        );
        assert!(post_trip_rows.contains(&("Driver".to_string(), "Required".to_string())));
        assert!(post_trip_rows.contains(&("Timestamp".to_string(), "Required".to_string())));
        assert!(post_trip_rows.contains(&("Odometer".to_string(), "Required".to_string())));
        assert!(post_trip_rows.contains(&("Defects".to_string(), "Routed".to_string())));
        assert!(post_trip_rows.contains(&("Photos".to_string(), "Supported".to_string())));
        assert!(post_trip_rows.contains(&("Signature".to_string(), "Required".to_string())));
        assert!(post_trip_rows.contains(&(
            "Maintenance".to_string(),
            "Routed when defects reported".to_string()
        )));
        assert!(post_trip_rows.contains(&(
            "Completed load assignment".to_string(),
            "Linked".to_string()
        )));
        let driver_defect_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Driver Defects")
            .unwrap()
            .1;
        assert!(driver_defect_rows.iter().any(|(label, value)| {
            label == "Driver Defects" && value.contains("/api/assets/asset-100/driver-defects")
        }));
        assert!(driver_defect_rows.contains(&("Severity".to_string(), "Tracked".to_string())));
        assert!(driver_defect_rows.contains(&("Category".to_string(), "Tracked".to_string())));
        assert!(driver_defect_rows.contains(&("Notes".to_string(), "Required".to_string())));
        assert!(driver_defect_rows.contains(&("Photos".to_string(), "Supported".to_string())));
        assert!(driver_defect_rows.contains(&(
            "Asset hold recommendation".to_string(),
            "Supported".to_string()
        )));
        assert!(driver_defect_rows
            .contains(&("Maintenance work order".to_string(), "Linked".to_string())));
        let mobile_inspection_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Mobile Inspection")
            .unwrap()
            .1;
        assert!(mobile_inspection_rows.iter().any(|(label, value)| {
            label == "Mobile Inspection"
                && value.contains("/api/assets/asset-100/mobile-inspection-drafts")
        }));
        assert!(mobile_inspection_rows.contains(&(
            "Mobile-friendly inspection forms".to_string(),
            "Supported".to_string()
        )));
        assert!(mobile_inspection_rows.contains(&(
            "Offline-safe draft".to_string(),
            "Device synced".to_string()
        )));
        assert!(mobile_inspection_rows
            .contains(&("Required photos".to_string(), "Validated".to_string())));
        assert!(mobile_inspection_rows
            .contains(&("Required signatures".to_string(), "Validated".to_string())));
        assert!(mobile_inspection_rows
            .contains(&("Mobile viewport".to_string(), "Covered".to_string())));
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
        let event_stream_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Event Stream")
            .unwrap()
            .1;
        assert!(event_stream_rows.contains(&("Events shown".to_string(), "1 of 10".to_string())));
        assert!(event_stream_rows
            .contains(&("Redacted fields".to_string(), "provider_token".to_string())));
        assert!(event_stream_rows.iter().any(|(label, value)| {
            label.contains("assignment 2026-06-09T12:00:00Z")
                && value.contains("POST /api/assets/:id/assignments")
                && value.contains("dispatcher@example.com")
                && value.contains("asset_assignment:assign-1")
        }));
        let activity_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Activity")
            .unwrap()
            .1;
        assert!(activity_rows.contains(&("Activity shown".to_string(), "1 of 10".to_string())));
        assert!(activity_rows.iter().any(|(label, value)| {
            label == "2026-06-09T12:00:00Z / asset assigned"
                && value.contains("actor: dispatcher@example.com")
                && value.contains("source route: POST /api/assets/:id/assignments")
                && value.contains("linked record: asset_assignment:assign-1")
        }));
        let notification_rows = &sections
            .iter()
            .find(|(section, _)| *section == "Notifications")
            .unwrap()
            .1;
        assert!(notification_rows.contains(&("Duplicate suppression".to_string(), "1".to_string())));
        assert!(notification_rows.iter().any(|(label, value)| {
            label == "maintenance_due / high"
                && value.contains("owner: Maintenance")
                && value.contains("terminal: DFW")
                && value.contains("asset type: tractor")
                && value.contains("route: /tasks?source=assets")
                && value.contains("source: GET /api/assets/:id/maintenance")
        }));
        assert!(notification_rows.iter().any(|(label, value)| {
            label == "Audit" && value.contains("asset_notification_generation_evaluated")
        }));
        assert!(sections
            .iter()
            .find(|(section, _)| *section == "Audit")
            .unwrap()
            .1
            .contains(&("Recent events".to_string(), "2".to_string())));
    }

    #[test]
    fn asset_activity_feed_orders_events_and_shows_route_actor_link() {
        let event = |id: &str,
                     occurred_at: &str,
                     operation: &str,
                     route: &str,
                     actor: Option<&str>,
                     linked_record_type: Option<&str>,
                     linked_record_id: Option<&str>| {
            AssetEventStreamRecord {
                id: id.to_string(),
                occurred_at: occurred_at.to_string(),
                operation: operation.to_string(),
                route: route.to_string(),
                actor_email: actor.map(str::to_string),
                linked_record_type: linked_record_type.map(str::to_string),
                linked_record_id: linked_record_id.map(str::to_string),
                ..Default::default()
            }
        };
        let detail = AssetDetailResponse {
            event_stream: AssetEventStreamResponse {
                bounded_by: 2,
                events: vec![
                    event(
                        "event-a",
                        "2026-06-10T12:00:00Z",
                        "asset_document_uploaded",
                        "POST /api/assets/:id/documents",
                        Some("docs@example.com"),
                        Some("asset_document"),
                        Some("document-1"),
                    ),
                    event(
                        "event-b",
                        "2026-06-11T12:00:00Z",
                        "asset_status_updated",
                        "PATCH /api/assets/:id",
                        None,
                        None,
                        None,
                    ),
                    event(
                        "event-c",
                        "2026-06-11T12:00:00Z",
                        "asset_assigned",
                        "POST /api/assets/:id/assignments",
                        Some("dispatcher@example.com"),
                        Some("asset_assignment"),
                        Some("assign-1"),
                    ),
                ],
                ..Default::default()
            },
            ..Default::default()
        };

        let rows = asset_activity_detail_rows(&detail);
        assert!(rows.contains(&("Activity shown".to_string(), "2 of 2".to_string())));
        assert!(rows.iter().any(|(label, value)| {
            label == "2026-06-11T12:00:00Z / asset assigned"
                && value.contains("actor: dispatcher@example.com")
                && value.contains("source route: POST /api/assets/:id/assignments")
                && value.contains("linked record: asset_assignment:assign-1")
        }));
        assert!(rows.iter().any(|(label, value)| {
            label == "2026-06-11T12:00:00Z / asset status updated"
                && value.contains("actor: system")
                && value.contains("source route: PATCH /api/assets/:id")
                && value.contains("linked record: None")
        }));
        assert!(!rows.iter().any(|(label, value)| {
            label.contains("2026-06-10T12:00:00Z") || value.contains("document-1")
        }));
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

        let templates: AssetInspectionChecklistTemplatesResponse =
            serde_json::from_value(serde_json::json!({
                "templates": [{
                    "id": "template-1",
                    "template_name": "Tractor DOT Annual",
                    "template_version": 2,
                    "active": true,
                    "asset_type_scope": "tractor",
                    "terminal_scope": "Dallas",
                    "jurisdiction_scope": "TX",
                    "customer_requirement_scope": "Retail customer",
                    "item_count": 2,
                    "requires_photos": true,
                    "requires_notes": true,
                    "pass_fail_fields": true,
                    "supersedes_template_id": "template-0"
                }]
            }))
            .expect("asset inspection checklist template response should deserialize");
        assert_eq!(templates.templates[0].template_name, "Tractor DOT Annual");
        assert!(templates.templates[0].pass_fail_fields);

        let dvir: AssetDvirReportsResponse = serde_json::from_value(serde_json::json!({
            "asset_id": "asset-100",
            "unit_number": "TRK-100",
            "dvir_reports": [{
                "id": "dvir-1",
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "dvir_type": "pre_trip",
                "driver_name": "Driver A",
                "inspection_at": "2026-06-10T12:00:00Z",
                "odometer_miles": 123456,
                "defect_count": 1,
                "critical_defect_count": 1,
                "unresolved_critical_defects": true,
                "driver_signature": "Driver A signature",
                "mechanic_review_status": "pending",
                "release_status": "hold",
                "asset_hold_applied": true,
                "hold_route": "/assets/asset-100/maintenance-hold"
            }]
        }))
        .expect("asset DVIR response should deserialize");
        assert_eq!(dvir.dvir_reports[0].dvir_type, "pre_trip");
        assert!(dvir.dvir_reports[0].asset_hold_applied);

        let pre_trip: AssetPreTripInspectionsResponse = serde_json::from_value(serde_json::json!({
            "asset_id": "asset-100",
            "unit_number": "TRK-100",
            "pre_trip_inspections": [{
                "id": "pre-trip-1",
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "load_assignment_id": "assignment-1",
                "load_assignment_route": "/api/assets/asset-100/assignments/assignment-1",
                "driver_name": "Driver A",
                "inspection_at": "2026-06-10T12:00:00Z",
                "odometer_miles": 123456,
                "checklist_item_count": 4,
                "defect_count": 1,
                "photo_document_ids": null,
                "signature": "Driver A signature",
                "result": "blocked",
                "dispatch_blocked": true,
                "maintenance_hold_applied": true,
                "hold_route": "/assets/asset-100/maintenance-hold"
            }]
        }))
        .expect("asset pre-trip response should deserialize");
        assert_eq!(pre_trip.pre_trip_inspections[0].driver_name, "Driver A");
        assert!(pre_trip.pre_trip_inspections[0]
            .photo_document_ids
            .is_empty());
        assert!(pre_trip.pre_trip_inspections[0].dispatch_blocked);

        let post_trip: AssetPostTripInspectionsResponse =
            serde_json::from_value(serde_json::json!({
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "post_trip_inspections": [{
                    "id": "post-trip-1",
                    "asset_id": "asset-100",
                    "unit_number": "TRK-100",
                    "completed_load_assignment_id": "assignment-1",
                    "completed_load_assignment_route": "/api/assets/asset-100/assignments/assignment-1",
                    "driver_name": "Driver A",
                    "inspection_at": "2026-06-10T18:00:00Z",
                    "odometer_miles": 123789,
                    "checklist_item_count": 4,
                    "defect_count": 1,
                    "photo_document_ids": null,
                    "signature": "Driver A signature",
                    "result": "defects_reported",
                    "maintenance_required": true,
                    "maintenance_issue_id": "maint-1",
                    "maintenance_issue_route": "/assets/asset-100/maintenance/maint-1",
                    "maintenance_routed": true,
                    "asset_hold_applied": false,
                    "hold_route": "/assets/asset-100/maintenance-hold"
                }]
            }))
            .expect("asset post-trip response should deserialize");
        assert_eq!(
            post_trip.post_trip_inspections[0].result,
            "defects_reported"
        );
        assert!(post_trip.post_trip_inspections[0].maintenance_routed);
        assert!(post_trip.post_trip_inspections[0]
            .photo_document_ids
            .is_empty());

        let driver_defects: AssetDriverReportedDefectsResponse =
            serde_json::from_value(serde_json::json!({
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "driver_reported_defects": [{
                    "id": "defect-1",
                    "asset_id": "asset-100",
                    "unit_number": "TRK-100",
                    "driver_name": "Driver A",
                    "reported_at": "2026-06-11T08:00:00Z",
                    "severity": "critical",
                    "category": "brake",
                    "notes": "Brake pull reported by driver.",
                    "photo_document_ids": null,
                    "asset_hold_recommended": true,
                    "asset_hold_applied": true,
                    "hold_route": "/assets/asset-100/maintenance-hold",
                    "maintenance_work_order_id": "wo-100",
                    "maintenance_work_order_route": "/assets/asset-100/maintenance?work_order_id=wo-100",
                    "maintenance_issue_id": "maint-100",
                    "maintenance_issue_route": "/assets/asset-100/maintenance/maint-100",
                    "status": "routed"
                }]
            }))
            .expect("asset driver reported defects response should deserialize");
        assert_eq!(
            driver_defects.driver_reported_defects[0].severity,
            "critical"
        );
        assert!(driver_defects.driver_reported_defects[0]
            .photo_document_ids
            .is_empty());
        assert!(driver_defects.driver_reported_defects[0].asset_hold_recommended);

        let mobile_drafts: AssetMobileInspectionDraftsResponse =
            serde_json::from_value(serde_json::json!({
                "asset_id": "asset-100",
                "unit_number": "TRK-100",
                "mobile_inspection_drafts": [{
                    "id": "draft-1",
                    "asset_id": "asset-100",
                    "unit_number": "TRK-100",
                    "inspection_type": "pre_trip",
                    "driver_name": "Driver A",
                    "device_id": "device-100",
                    "client_draft_id": "offline-1",
                    "offline_created_at": "2026-06-11T07:00:00Z",
                    "last_synced_at": "2026-06-11T07:05:00Z",
                    "checklist_item_count": 5,
                    "required_photo_keys": ["front", "signature"],
                    "photo_document_ids": null,
                    "missing_required_photos": ["front", "signature"],
                    "signature_present": false,
                    "status": "draft",
                    "validation_errors": [
                        "required photos missing",
                        "required signatures missing"
                    ]
                }]
            }))
            .expect("asset mobile inspection drafts response should deserialize");
        assert_eq!(
            mobile_drafts.mobile_inspection_drafts[0].client_draft_id,
            "offline-1"
        );
        assert!(mobile_drafts.mobile_inspection_drafts[0]
            .photo_document_ids
            .is_empty());
        assert!(!mobile_drafts.mobile_inspection_drafts[0].signature_present);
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
            ..Default::default()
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
                ..Default::default()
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
                ..Default::default()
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
                    "Shop Appointments".to_string(),
                    "/assets/asset-100/shop-appointments".to_string()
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
            sla_policy_key: Some("maintenance_sla:high:tractor:dallas:preferred".to_string()),
            sla_due_at: Some("2026-06-17T14:00:00Z".to_string()),
            sla_state: Some("due_soon".to_string()),
            sla_due_soon: Some(true),
            sla_overdue: Some(false),
            sla_breached: Some(false),
            sla_task_route: Some(
                "/tasks?source=asset_maintenance_sla&issue_id=issue-1".to_string(),
            ),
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
            (
                "SLA policy".to_string(),
                "maintenance_sla:high:tractor:dallas:preferred".to_string(),
            ),
            ("SLA due".to_string(), "2026-06-17T14:00:00Z".to_string()),
            ("SLA state".to_string(), "due_soon".to_string()),
            ("SLA due soon".to_string(), "Yes".to_string()),
            ("SLA overdue".to_string(), "No".to_string()),
            ("SLA breached".to_string(), "No".to_string()),
            (
                "SLA task".to_string(),
                "/tasks?source=asset_maintenance_sla&issue_id=issue-1".to_string(),
            ),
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
            ..Default::default()
        }
    }
}
