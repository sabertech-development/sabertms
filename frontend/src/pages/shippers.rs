use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Deserializer};
use wasm_bindgen_futures::spawn_local;

const SHIPPER_LIST_ROUTE: &str = "/api/shippers?limit=25";
const SHIPPER_SESSION_ROUTE: &str = "/api/auth/session";
const TABS: &[&str] = &["Directory", "Onboarding", "Review"];
const STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("active", "Active"),
    ("blocked", "Blocked"),
    ("onboarding", "Onboarding"),
    ("needs_review", "Needs review"),
    ("inactive", "Inactive"),
];
const APPOINTMENT_FILTERS: &[(&str, &str)] = &[
    ("", "Any appointment"),
    ("required", "Required"),
    ("not_required", "Not required"),
];
const FLAG_FILTERS: &[(&str, &str)] = &[
    ("", "All flags"),
    ("missing_hours", "Missing hours"),
    ("missing_documents", "Missing documents"),
    ("dock_restrictions", "Dock restrictions"),
    ("blocked", "Blocked"),
    ("onboarding", "Onboarding"),
    ("needs_review", "Needs review"),
];
const SORT_OPTIONS: &[(&str, &str)] = &[
    ("name_asc", "Name A-Z"),
    ("name_desc", "Name Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("customer_asc", "Customer A-Z"),
    ("customer_desc", "Customer Z-A"),
    ("open_pickups_desc", "Open pickups high-low"),
    ("open_pickups_asc", "Open pickups low-high"),
    ("appointment_desc", "Appointment first"),
    ("appointment_asc", "Appointment last"),
    ("last_pickup_desc", "Last pickup newest"),
    ("last_pickup_asc", "Last pickup oldest"),
    ("missed_pickup_desc", "Missed pickup high-low"),
    ("missed_pickup_asc", "Missed pickup low-high"),
    ("detention_desc", "Detention high-low"),
    ("detention_asc", "Detention low-high"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("updated_desc", "Updated newest"),
    ("updated_asc", "Updated oldest"),
];
const PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const COLUMNS: &[&str] = &[
    "Shipper",
    "Status",
    "Pickup location",
    "Contact",
    "Customer",
    "Open pickups",
    "Appointment",
    "Pickup hours",
    "Dock",
    "Commodity",
    "Documents",
    "Last pickup",
    "Missed pickup",
    "Detention",
    "Risk",
    "Owner",
    "Updated",
];

fn empty_vec_on_null<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperListResponse {
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    shippers: Vec<ShipperRow>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct ShipperRow {
    id: String,
    name: String,
    status: String,
    #[serde(default)]
    primary_pickup_location: Option<String>,
    #[serde(default)]
    primary_contact: Option<String>,
    #[serde(default)]
    linked_customer: Option<String>,
    #[serde(default)]
    linked_customer_rule_profiles: Option<String>,
    #[serde(default)]
    open_pickup_loads: Option<i64>,
    #[serde(default)]
    open_task_count: Option<i64>,
    #[serde(default)]
    tasks_route: Option<String>,
    #[serde(default)]
    appointment_required: Option<bool>,
    #[serde(default)]
    pickup_hours_status: Option<String>,
    #[serde(default)]
    dock_restrictions: Option<String>,
    #[serde(default)]
    commodity_profile: Option<String>,
    #[serde(default)]
    document_requirements: Option<String>,
    #[serde(default)]
    last_pickup: Option<String>,
    #[serde(default)]
    missed_pickup_rate: Option<String>,
    #[serde(default)]
    detention_risk: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    dba_name: Option<String>,
    #[serde(default)]
    shipper_type: Option<String>,
    #[serde(default)]
    linked_customers: Option<String>,
    #[serde(default)]
    default_pickup_locations: Option<String>,
    #[serde(default)]
    after_hours_contact: Option<String>,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    driver_facing_instructions: Option<String>,
    #[serde(default)]
    internal_notes: Option<String>,
    #[serde(default)]
    audit_summary: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperDetailResponse {
    shipper: ShipperRow,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    contacts: Vec<ShipperContactRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    locations: Vec<ShipperPickupLocationRecord>,
    #[serde(default)]
    pickup_rules: Option<ShipperPickupRulesRecord>,
    #[serde(default)]
    access_rules: Option<ShipperAccessRulesRecord>,
    #[serde(default)]
    commodity_rules: Option<ShipperCommodityRulesRecord>,
    #[serde(default)]
    document_requirements: Option<ShipperDocumentRequirementsRecord>,
    #[serde(default)]
    load_defaults: Option<ShipperLoadDefaultsRecord>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    pickup_history: Vec<ShipperPickupHistoryRecord>,
    #[serde(default)]
    performance: Option<ShipperPerformanceSummary>,
    #[serde(default)]
    risk_summary: ShipperRiskFlagsResponse,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    audit_summary: Vec<ShipperAuditSummaryRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperContactRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    role: String,
    #[serde(default)]
    preferred_communication_method: Option<String>,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    do_not_contact: bool,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperPickupLocationRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    location_id: Option<String>,
    #[serde(default)]
    facility_name: String,
    #[serde(default)]
    location_role: String,
    #[serde(default)]
    default_pickup: bool,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    yard_spot_instructions: Option<String>,
    #[serde(default)]
    appointment_required: bool,
    #[serde(default)]
    appointment_state: String,
    #[serde(default)]
    geofence_state: String,
    #[serde(default)]
    data_quality_state: String,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperPickupRulesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    appointment_required: bool,
    #[serde(default)]
    fcfs_allowed: bool,
    #[serde(default)]
    pickup_window_start: Option<String>,
    #[serde(default)]
    pickup_window_end: Option<String>,
    #[serde(default)]
    early_pickup_allowed: bool,
    #[serde(default)]
    late_pickup_handling: Option<String>,
    #[serde(default)]
    reschedule_rule: Option<String>,
    #[serde(default)]
    cutoff_time: Option<String>,
    #[serde(default)]
    check_in_requirements: Option<String>,
    #[serde(default)]
    pickup_number_required: bool,
    #[serde(default)]
    po_reference_required: bool,
    #[serde(default)]
    driver_id_required: bool,
    #[serde(default)]
    seal_required: bool,
    #[serde(default)]
    seal_requirements: Option<String>,
    #[serde(default)]
    scale_required: bool,
    #[serde(default)]
    scale_requirements: Option<String>,
    #[serde(default)]
    lumper_required: bool,
    #[serde(default)]
    lumper_rules: Option<String>,
    #[serde(default)]
    pallet_exchange_required: bool,
    #[serde(default)]
    pallet_rules: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperAccessRulesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    dock_count: Option<i64>,
    #[serde(default)]
    dock_hours: Option<String>,
    #[serde(default)]
    trailer_drop_allowed: bool,
    #[serde(default)]
    overnight_parking_allowed: bool,
    #[serde(default)]
    ppe_required: bool,
    #[serde(default)]
    ppe_requirements: Option<String>,
    #[serde(default)]
    gate_security_instructions: Option<String>,
    #[serde(default)]
    truck_entrance: Option<String>,
    #[serde(default)]
    no_idling_rules: Option<String>,
    #[serde(default)]
    hazmat_restrictions: Option<String>,
    #[serde(default)]
    reefer_plugin_available: bool,
    #[serde(default)]
    reefer_plugin_instructions: Option<String>,
    #[serde(default)]
    load_securement_requirements: Option<String>,
    #[serde(default)]
    driver_amenities: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperCommodityRulesRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    common_commodities: Option<String>,
    #[serde(default)]
    restricted_commodities: Option<String>,
    #[serde(default)]
    hazmat_state: Option<String>,
    #[serde(default)]
    temperature_control_required: bool,
    #[serde(default)]
    temperature_min_f: Option<i64>,
    #[serde(default)]
    temperature_max_f: Option<i64>,
    #[serde(default)]
    packaging_type: Option<String>,
    #[serde(default)]
    equipment_requirements: Option<String>,
    #[serde(default)]
    document_requirements: Option<String>,
    #[serde(default)]
    new_load_conflict_rules: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperDocumentRequirementsRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    pickup_bol_required: bool,
    #[serde(default)]
    packing_list_required: bool,
    #[serde(default)]
    po_required: bool,
    #[serde(default)]
    pickup_confirmation_required: bool,
    #[serde(default)]
    scale_ticket_required: bool,
    #[serde(default)]
    temperature_log_required: bool,
    #[serde(default)]
    seal_record_required: bool,
    #[serde(default)]
    hazmat_papers_required: bool,
    #[serde(default)]
    custom_shipper_documents: Option<String>,
    #[serde(default)]
    load_link_rules: Option<String>,
    #[serde(default)]
    document_link_rules: Option<String>,
    #[serde(default)]
    closeout_blocking: bool,
    #[serde(default)]
    billing_blocking: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperLoadDefaultsRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    default_origin: Option<String>,
    #[serde(default)]
    default_customer: Option<String>,
    #[serde(default)]
    default_customer_id: Option<String>,
    #[serde(default)]
    default_commodity: Option<String>,
    #[serde(default)]
    default_equipment: Option<String>,
    #[serde(default)]
    default_mode: Option<String>,
    #[serde(default)]
    pickup_contact: Option<String>,
    #[serde(default)]
    pickup_contact_id: Option<String>,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    required_references: Option<String>,
    #[serde(default)]
    required_documents: Option<String>,
    #[serde(default)]
    service_rules: Option<String>,
    #[serde(default)]
    customer_update_rules: Option<String>,
    #[serde(default)]
    apply_to_new_load: bool,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperPerformanceSummary {
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    shipper_name: String,
    #[serde(default)]
    pickups_completed: i64,
    #[serde(default)]
    on_time_pickup_rate: Option<f64>,
    #[serde(default)]
    missed_pickup_rate: Option<f64>,
    #[serde(default)]
    average_dwell_minutes: Option<f64>,
    #[serde(default)]
    detention_frequency_rate: Option<f64>,
    #[serde(default)]
    reschedule_frequency_rate: Option<f64>,
    #[serde(default)]
    document_readiness_rate: Option<f64>,
    #[serde(default)]
    appointment_reliability_rate: Option<f64>,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    load_count_trend: Vec<ShipperLoadCountTrendPoint>,
    #[serde(default)]
    issue_count: i64,
    #[serde(default)]
    financial_restricted: bool,
    #[serde(default)]
    detention_cost_cents: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperLoadCountTrendPoint {
    #[serde(default)]
    period: String,
    #[serde(default)]
    load_count: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperPickupHistoryRecord {
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    load_route: String,
    #[serde(default)]
    customer_id: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    carrier_id: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    pickup_location_id: Option<String>,
    #[serde(default)]
    pickup_location_name: Option<String>,
    #[serde(default)]
    appointment_id: Option<String>,
    #[serde(default)]
    appointment_state: Option<String>,
    #[serde(default)]
    pickup_appointment_start_at: Option<String>,
    #[serde(default)]
    pickup_appointment_end_at: Option<String>,
    #[serde(default)]
    arrival_at: Option<String>,
    #[serde(default)]
    departure_at: Option<String>,
    #[serde(default)]
    dwell_minutes: Option<i64>,
    #[serde(default)]
    detention_state: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperRiskFlagsResponse {
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    shipper_name: String,
    #[serde(default, deserialize_with = "empty_vec_on_null")]
    risk_flags: Vec<ShipperRiskFlagRecord>,
    #[serde(default)]
    risk_score: i64,
    #[serde(default)]
    detention_risk: Option<String>,
    #[serde(default)]
    table_route: String,
    #[serde(default)]
    inspector_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperRiskFlagRecord {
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperAuditSummaryRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    operation: String,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    actor_email: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    changed_fields: serde_json::Value,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[allow(dead_code)]
struct ShipperActivityRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    shipper_id: String,
    #[serde(default)]
    activity_type: String,
    #[serde(default)]
    actor_email: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    metadata: serde_json::Value,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
struct ShipperApiError {
    #[serde(default)]
    error: String,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    request_id: Option<String>,
}

const SHIPPER_VALIDATION_ERROR_CODES: &[&str] = &[
    "missing_shipper_name",
    "invalid_shipper_type",
    "invalid_shipper_status",
    "duplicate_shipper_name",
    "invalid_linked_customer",
    "linked_customer_not_found",
    "missing_shipper_pickup_location",
    "invalid_shipper_location_role",
    "linked_location_not_found",
    "invalid_shipper_contact_email",
    "invalid_shipper_contact_phone",
    "invalid_shipper_contact_method",
    "shipper_contact_channel_required",
    "invalid_shipper_pickup_rule_time",
    "invalid_shipper_pickup_rule_window",
    "invalid_shipper_access_dock_count",
    "invalid_shipper_geofence_state",
    "invalid_shipper_commodity_hazmat_state",
    "invalid_shipper_commodity_packaging_type",
    "invalid_shipper_commodity_temperature_range",
    "invalid_shipper_document_id",
    "invalid_shipper_document_type",
    "invalid_shipper_load_default_mode",
    "invalid_shipper_load_default_customer_id",
    "invalid_shipper_load_default_pickup_contact_id",
    "shipper_block_active",
    "forbidden",
    "shipper_cross_company_forbidden",
];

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
        "shipper_block_active" => "Shipper is blocked.",
        "forbidden" => "Not permitted.",
        "shipper_cross_company_forbidden" => "Shipper belongs to another company.",
        _ => "Shipper request could not be processed.",
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ShipperSessionResponse {
    user: Option<ShipperSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ShipperSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ShipperShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ShipperFilters {
    q: String,
    status: String,
    linked_customer: String,
    pickup_location: String,
    appointment_required: String,
    flag: String,
    commodity_profile: String,
    detention_risk: String,
    owner: String,
    risk: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ShipperInspectorSection {
    title: String,
    rows: Vec<(String, String)>,
}

#[component]
pub fn ShippersPage() -> impl IntoView {
    let shippers = create_rw_signal(Vec::<ShipperRow>::new());
    let shipper_detail = create_rw_signal(None::<ShipperDetailResponse>);
    let state = create_rw_signal(ShipperShellState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());
    let shipper_refresh_tick = create_rw_signal(0_u64);
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| shipper_filters_from_query(&query.get().to_query_string()));

    create_effect(move |_| {
        let _refresh = shipper_refresh_tick.get();
        let route = shipper_list_route(&filters.get());
        state.set(ShipperShellState::Loading);
        shippers.set(Vec::new());

        spawn_local(async move {
            let response = Request::get(&route).send().await;

            match response {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(ShipperShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => match response.json::<ShipperListResponse>().await
                {
                    Ok(payload) if payload.shippers.is_empty() => {
                        shippers.try_set(payload.shippers);
                        state.try_set(ShipperShellState::Empty);
                    }
                    Ok(payload) => {
                        shippers.try_set(payload.shippers);
                        state.try_set(ShipperShellState::Ready);
                    }
                    Err(_) => {
                        state.try_set(ShipperShellState::Error(
                            "Shippers unavailable.".to_string(),
                        ));
                    }
                },
                Ok(_) | Err(_) => {
                    state.try_set(ShipperShellState::Error(
                        "Shippers unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(SHIPPER_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<ShipperSessionResponse>().await {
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

    let selected = move || {
        let rows = shippers.get();
        let selected_id = query.with(|query| query.get("selected_id").cloned());

        selected_id
            .and_then(|id| rows.iter().find(|shipper| shipper.id == id).cloned())
            .or_else(|| rows.first().cloned())
    };

    create_effect(move |_| {
        let _refresh = shipper_refresh_tick.get();
        let selected_id = selected().map(|shipper| shipper.id);
        shipper_detail.set(None);

        let Some(selected_id) = selected_id else {
            return;
        };

        spawn_local(async move {
            let route = format!("/api/shippers/{selected_id}");
            if let Ok(response) = Request::get(&route).send().await {
                if response.ok() {
                    if let Ok(detail) = response.json::<ShipperDetailResponse>().await {
                        shipper_detail.try_set(Some(detail));
                    }
                }
            }
        });
    });

    view! {
        <section class="feature-page shippers-page" aria-labelledby="shippers-page-title">
            <p class="shipper-browser-support-notice" role="status">
                "Unsupported browser: use current Chrome, Edge, Firefox, or Safari for Shippers."
            </p>
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1 id="shippers-page-title">"Shippers"</h1>
                </div>
                <div class="header-actions">
                    <button
                        aria-label="Refresh Shippers"
                        class="secondary-action"
                        type="button"
                        disabled=move || !shipper_can_read(&permissions.get())
                        aria-disabled=move || (!shipper_can_read(&permissions.get())).to_string()
                        on:click=move |_| {
                            shipper_refresh_tick.update(|tick| *tick += 1);
                        }
                    >
                        "Refresh"
                    </button>
                    <button
                        aria-label="Export Shippers"
                        aria-disabled=move || (!shipper_can_export(&permissions.get())).to_string()
                        class="secondary-action"
                        disabled=move || !shipper_can_export(&permissions.get())
                        type="button"
                        on:click=move |_| {
                            if shipper_can_export(&permissions.get_untracked()) {
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().assign(&shipper_export_route(&filters.get_untracked()));
                                }
                            }
                        }
                    >
                        "Export"
                    </button>
                    <button
                        aria-label="Create Shipper"
                        class="primary-action"
                        type="button"
                        disabled=move || !shipper_can_create(&permissions.get())
                        aria-disabled=move || (!shipper_can_create(&permissions.get())).to_string()
                        on:click={
                            let navigate = navigate.clone();
                            let query = query.clone();
                            move |_| {
                                if shipper_can_create(&permissions.get_untracked()) {
                                    let url = shipper_new_shipper_url(&query.get_untracked().to_query_string());
                                    navigate(&url, Default::default());
                                }
                            }
                        }
                    >
                        "New Shipper"
                    </button>
                </div>
            </div>

            <div class="feature-layout shippers-layout">
                <main class="work-area shippers-work-area" id="shippers-directory-panel">
                    <div class="tab-strip" role="tablist" aria-label="Shipper views">
                        {TABS.iter().map(|tab| {
                            view! {
                                <button
                                    class="tab-button"
                                    class:active=*tab == "Directory"
                                    type="button"
                                    role="tab"
                                    aria-selected=(*tab == "Directory").to_string()
                                    aria-controls="shippers-directory-panel"
                                    disabled=move || !shipper_tab_allowed(*tab, &permissions.get())
                                    aria-disabled=move || (!shipper_tab_allowed(*tab, &permissions.get())).to_string()
                                >
                                    {*tab}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <div class="data-panel shippers-data-panel">
                        <div class="panel-toolbar">
                            <h2>"Directory"</h2>
                        </div>
                        <div class="filter-bar shipper-filter-bar" aria-label="Shipper command bar">
                            <label>
                                <span>"Search"</span>
                                <input
                                    type="search"
                                    placeholder="Search shippers"
                                    prop:value=move || filters.get().q
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "q", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Status"</span>
                                <select
                                    prop:value=move || filters.get().status
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "status", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Customer"</span>
                                <input
                                    type="search"
                                    placeholder="Customer"
                                    prop:value=move || filters.get().linked_customer
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "linked_customer", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Pickup"</span>
                                <input
                                    type="search"
                                    placeholder="Pickup location"
                                    prop:value=move || filters.get().pickup_location
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "pickup_location", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Appointment"</span>
                                <select
                                    prop:value=move || filters.get().appointment_required
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "appointment_required", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {APPOINTMENT_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Flag"</span>
                                <select
                                    prop:value=move || filters.get().flag
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "flag", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {FLAG_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Commodity"</span>
                                <input
                                    type="search"
                                    placeholder="Commodity"
                                    prop:value=move || filters.get().commodity_profile
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "commodity_profile", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Detention"</span>
                                <input
                                    type="search"
                                    placeholder="Detention risk"
                                    prop:value=move || filters.get().detention_risk
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "detention_risk", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Owner"</span>
                                <input
                                    type="search"
                                    placeholder="Owner"
                                    prop:value=move || filters.get().owner
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "owner", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Risk"</span>
                                <input
                                    type="search"
                                    placeholder="Risk"
                                    prop:value=move || filters.get().risk
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "risk", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                />
                            </label>
                            <button
                                type="button"
                                on:click={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |_| {
                                        let url = shipper_filters_clear_url(&query.get_untracked().to_query_string());
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                "Clear"
                            </button>
                        </div>
                        <div class="filter-bar shipper-filter-bar shipper-pagination-bar" aria-label="Shipper sorting and pagination">
                            <label>
                                <span>"Sort"</span>
                                <select
                                    prop:value=move || filters.get().sort
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {SORT_OPTIONS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Rows"</span>
                                <select
                                    prop:value=move || filters.get().limit.to_string()
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            let url = shipper_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    {PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                                </select>
                            </label>
                            <div class="carrier-page-actions">
                                <button
                                    type="button"
                                    disabled=move || filters.get().cursor == 0
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = shipper_previous_cursor(&current);
                                            let url = shipper_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    "Previous"
                                </button>
                                <span>{move || format!("{}-{}", filters.get().cursor + 1, filters.get().cursor + filters.get().limit)}</span>
                                <button
                                    type="button"
                                    disabled=move || {
                                        let current = filters.get();
                                        shipper_filtered_sorted_rows(&shippers.get(), &current).len() <= current.cursor + current.limit
                                    }
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = shipper_next_cursor(&current);
                                            let url = shipper_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                            navigate(&url, Default::default());
                                        }
                                    }
                                >
                                    "Next"
                                </button>
                            </div>
                        </div>
                        <div class="table-scroll shipper-table-scroll" tabindex="0" aria-label="Shipper directory scroll area">
                            <table class="data-table shipper-data-table" role="grid" aria-label="Shipper directory">
                                <thead>
                                    <tr>
                                        {COLUMNS.iter().map(|column| {
                                            view! { <th scope="col">{*column}</th> }
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {move || {
                                        let visible = shipper_visible_rows(&shippers.get(), &filters.get());
                                        shipper_table_body(shipper_visible_state(state.get(), visible.len()), visible)
                                    }}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </main>

                <aside class="inspector-panel shipper-inspector-panel" aria-label="Shipper inspector">
                    <p class="eyebrow">"Inspector"</p>
                    {move || match selected() {
                        Some(shipper) => view! {
                            <div class="shipper-profile-inspector" data-preserve-scroll="shipper-inspector">
                                <h2>{shipper.name.clone()}</h2>
                                {shipper_inspector_sections(shipper_detail.get().as_ref(), &shipper, &permissions.get())
                                    .into_iter()
                                    .map(shipper_inspector_section_view)
                                    .collect_view()}
                                <nav class="carrier-profile-links" aria-label="Shipper profile links">
                                    {shipper_profile_links(&shipper).into_iter().map(|(label, href)| view! {
                                        <a href=href>{label}</a>
                                    }).collect_view()}
                                </nav>
                            </div>
                        }.into_view(),
                        None => view! {
                            <div>
                                <h2>"No selection"</h2>
                                <p>"Select a shipper record."</p>
                            </div>
                        }.into_view(),
                    }}
                </aside>
            </div>
        </section>
    }
}

fn shipper_table_body(state: ShipperShellState, shippers: Vec<ShipperRow>) -> View {
    match state {
        ShipperShellState::Ready => shippers
            .into_iter()
            .map(|shipper| {
                let cells = shipper_directory_cells(&shipper);
                let href = shipper_selected_url(&shipper.id);
                let row_id = shipper.id.clone();
                let row_label = shipper_row_accessible_label(&shipper);
                view! {
                    <tr data-shipper-id=row_id tabindex="0" aria-selected="false" aria-label=row_label>
                        <td><a class="table-link" href=href>{cells[0].clone()}</a></td>
                        {cells.into_iter().skip(1).map(|cell| {
                            view! { <td>{cell}</td> }
                        }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
        other => table_message(other),
    }
}

fn table_message(state: ShipperShellState) -> View {
    let message = table_message_text(&state);
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-cell" role=table_message_role(&state) aria-live="polite">{message}</td>
        </tr>
    }
    .into_view()
}

fn table_message_text(state: &ShipperShellState) -> String {
    match state {
        ShipperShellState::Loading => "Loading".to_string(),
        ShipperShellState::Empty => "No shippers returned.".to_string(),
        ShipperShellState::PermissionDenied => "Access denied.".to_string(),
        ShipperShellState::Error(message) => message.clone(),
        ShipperShellState::Ready => String::new(),
    }
}

fn table_message_role(state: &ShipperShellState) -> &'static str {
    match state {
        ShipperShellState::Error(_) | ShipperShellState::PermissionDenied => "alert",
        _ => "status",
    }
}

fn shipper_row_accessible_label(shipper: &ShipperRow) -> String {
    format!(
        "{} shipper, status {}, customer {}, pickup {}, owner {}",
        shipper.name,
        shipper.status,
        optional_value(shipper.linked_customer.clone()),
        optional_value(shipper.primary_pickup_location.clone()),
        optional_value(shipper.owner.clone())
    )
}

fn shipper_visible_state(state: ShipperShellState, visible_count: usize) -> ShipperShellState {
    match state {
        ShipperShellState::Ready if visible_count == 0 => ShipperShellState::Empty,
        other => other,
    }
}

fn shipper_visible_rows(shippers: &[ShipperRow], filters: &ShipperFilters) -> Vec<ShipperRow> {
    shipper_filtered_sorted_rows(shippers, filters)
        .into_iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .collect()
}

fn shipper_filtered_sorted_rows(
    shippers: &[ShipperRow],
    filters: &ShipperFilters,
) -> Vec<ShipperRow> {
    let mut rows: Vec<ShipperRow> = shippers
        .iter()
        .filter(|shipper| shipper_matches_filters(shipper, filters))
        .cloned()
        .collect();
    shipper_sort_rows(&mut rows, &filters.sort);
    rows
}

fn shipper_sort_rows(rows: &mut [ShipperRow], sort: &str) {
    rows.sort_by(|left, right| {
        let ordering = match sort {
            "name_desc" => shipper_sort_text(&right.name).cmp(&shipper_sort_text(&left.name)),
            "status_asc" => shipper_sort_text(&left.status).cmp(&shipper_sort_text(&right.status)),
            "status_desc" => shipper_sort_text(&right.status).cmp(&shipper_sort_text(&left.status)),
            "customer_asc" => shipper_sort_optional(&left.linked_customer)
                .cmp(&shipper_sort_optional(&right.linked_customer)),
            "customer_desc" => shipper_sort_optional(&right.linked_customer)
                .cmp(&shipper_sort_optional(&left.linked_customer)),
            "open_pickups_asc" => left
                .open_pickup_loads
                .unwrap_or_default()
                .cmp(&right.open_pickup_loads.unwrap_or_default()),
            "open_pickups_desc" => right
                .open_pickup_loads
                .unwrap_or_default()
                .cmp(&left.open_pickup_loads.unwrap_or_default()),
            "appointment_asc" => (left.appointment_required == Some(true))
                .cmp(&(right.appointment_required == Some(true))),
            "appointment_desc" => (right.appointment_required == Some(true))
                .cmp(&(left.appointment_required == Some(true))),
            "last_pickup_asc" => shipper_sort_optional(&left.last_pickup)
                .cmp(&shipper_sort_optional(&right.last_pickup)),
            "last_pickup_desc" => shipper_sort_optional(&right.last_pickup)
                .cmp(&shipper_sort_optional(&left.last_pickup)),
            "missed_pickup_asc" => shipper_sort_optional(&left.missed_pickup_rate)
                .cmp(&shipper_sort_optional(&right.missed_pickup_rate)),
            "missed_pickup_desc" => shipper_sort_optional(&right.missed_pickup_rate)
                .cmp(&shipper_sort_optional(&left.missed_pickup_rate)),
            "detention_asc" => shipper_sort_optional(&left.detention_risk)
                .cmp(&shipper_sort_optional(&right.detention_risk)),
            "detention_desc" => shipper_sort_optional(&right.detention_risk)
                .cmp(&shipper_sort_optional(&left.detention_risk)),
            "owner_asc" => {
                shipper_sort_optional(&left.owner).cmp(&shipper_sort_optional(&right.owner))
            }
            "owner_desc" => {
                shipper_sort_optional(&right.owner).cmp(&shipper_sort_optional(&left.owner))
            }
            "updated_asc" => shipper_sort_optional(&left.updated_at)
                .cmp(&shipper_sort_optional(&right.updated_at)),
            "updated_desc" => shipper_sort_optional(&right.updated_at)
                .cmp(&shipper_sort_optional(&left.updated_at)),
            _ => shipper_sort_text(&left.name).cmp(&shipper_sort_text(&right.name)),
        };

        ordering.then_with(|| left.id.cmp(&right.id))
    });
}

fn shipper_sort_text(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn shipper_sort_optional(value: &Option<String>) -> String {
    value.as_deref().map(shipper_sort_text).unwrap_or_default()
}

fn shipper_matches_filters(shipper: &ShipperRow, filters: &ShipperFilters) -> bool {
    shipper_matches_search(shipper, &filters.q)
        && shipper_contains(Some(&shipper.status), &filters.status)
        && shipper_contains(shipper.linked_customer.as_deref(), &filters.linked_customer)
        && shipper_contains(
            shipper.primary_pickup_location.as_deref(),
            &filters.pickup_location,
        )
        && shipper_matches_appointment(shipper.appointment_required, &filters.appointment_required)
        && shipper_matches_flag(shipper, &filters.flag)
        && shipper_contains(
            shipper.commodity_profile.as_deref(),
            &filters.commodity_profile,
        )
        && shipper_contains(shipper.detention_risk.as_deref(), &filters.detention_risk)
        && shipper_contains(shipper.owner.as_deref(), &filters.owner)
        && shipper_matches_risk(shipper, &filters.risk)
}

fn shipper_matches_search(shipper: &ShipperRow, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }

    [
        Some(shipper.name.as_str()),
        Some(shipper.status.as_str()),
        shipper.primary_pickup_location.as_deref(),
        shipper.primary_contact.as_deref(),
        shipper.linked_customer.as_deref(),
        shipper.linked_customers.as_deref(),
        shipper.legal_name.as_deref(),
        shipper.dba_name.as_deref(),
        shipper.shipper_type.as_deref(),
        shipper.commodity_profile.as_deref(),
        shipper.risk_flags.as_deref(),
        shipper.owner.as_deref(),
    ]
    .into_iter()
    .any(|value| shipper_contains(value, query))
}

fn shipper_matches_risk(shipper: &ShipperRow, risk: &str) -> bool {
    let risk = risk.trim();
    if risk.is_empty() {
        return true;
    }

    shipper_contains(shipper.risk_flags.as_deref(), risk)
        || shipper_contains(shipper.detention_risk.as_deref(), risk)
}

fn shipper_matches_appointment(value: Option<bool>, filter: &str) -> bool {
    match filter {
        "" => true,
        "required" => value == Some(true),
        "not_required" => value == Some(false),
        _ => true,
    }
}

fn shipper_matches_flag(shipper: &ShipperRow, flag: &str) -> bool {
    match flag {
        "" => true,
        "missing_hours" => shipper
            .pickup_hours_status
            .as_deref()
            .map(|value| shipper_contains(Some(value), "missing"))
            .unwrap_or(true),
        "missing_documents" => shipper
            .document_requirements
            .as_deref()
            .map(|value| shipper_contains(Some(value), "missing"))
            .unwrap_or(true),
        "dock_restrictions" => shipper
            .dock_restrictions
            .as_deref()
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false),
        "blocked" => {
            shipper_contains(Some(&shipper.status), "blocked")
                || shipper_contains(shipper.risk_flags.as_deref(), "blocked")
        }
        "onboarding" => shipper_contains(Some(&shipper.status), "onboarding"),
        "needs_review" => {
            shipper_contains(Some(&shipper.status), "needs_review")
                || shipper_contains(shipper.risk_flags.as_deref(), "review")
        }
        _ => shipper_contains(shipper.risk_flags.as_deref(), flag),
    }
}

fn shipper_contains(value: Option<&str>, filter: &str) -> bool {
    let filter = filter.trim().to_ascii_lowercase();
    if filter.is_empty() {
        return true;
    }

    value
        .map(|value| value.to_ascii_lowercase().contains(&filter))
        .unwrap_or(false)
}

fn shipper_filters_from_query(query: &str) -> ShipperFilters {
    ShipperFilters {
        q: shipper_query_value(query, "q"),
        status: shipper_query_value(query, "status"),
        linked_customer: shipper_query_value(query, "linked_customer"),
        pickup_location: shipper_query_value(query, "pickup_location"),
        appointment_required: shipper_query_value(query, "appointment_required"),
        flag: shipper_query_value(query, "flag"),
        commodity_profile: shipper_query_value(query, "commodity_profile"),
        detention_risk: shipper_query_value(query, "detention_risk"),
        owner: shipper_query_value(query, "owner"),
        risk: shipper_query_value(query, "risk"),
        sort: shipper_sort_token(&shipper_query_value(query, "sort")),
        limit: shipper_page_limit(&shipper_query_value(query, "limit")),
        cursor: shipper_cursor(&shipper_query_value(query, "cursor")),
    }
}

fn shipper_sort_token(value: &str) -> String {
    if SORT_OPTIONS.iter().any(|(token, _)| *token == value.trim()) {
        value.trim().to_string()
    } else {
        "name_asc".to_string()
    }
}

fn shipper_page_limit(value: &str) -> usize {
    value
        .parse::<usize>()
        .ok()
        .filter(|limit| PAGE_LIMITS.contains(limit))
        .unwrap_or(25)
}

fn shipper_cursor(value: &str) -> usize {
    value.parse::<usize>().ok().unwrap_or_default().min(10_000)
}

fn shipper_query_value(query: &str, key: &str) -> String {
    query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find_map(|(name, value)| (name == key).then(|| shipper_url_decode(value)))
        .unwrap_or_default()
}

fn shipper_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut pairs: Vec<(String, String)> = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .filter(|(name, _)| *name != key)
        .filter(|(name, _)| *name != "cursor")
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();

    let value = value.trim();
    if !value.is_empty() {
        pairs.push((key.to_string(), shipper_url_component(value)));
    }

    shipper_query_url(pairs)
}

fn shipper_filters_clear_url(query: &str) -> String {
    let filter_keys = [
        "q",
        "status",
        "linked_customer",
        "pickup_location",
        "appointment_required",
        "flag",
        "commodity_profile",
        "detention_risk",
        "owner",
        "risk",
        "sort",
        "limit",
        "cursor",
    ];
    let pairs = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .filter(|(name, _)| !filter_keys.contains(name))
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();

    shipper_query_url(pairs)
}

fn shipper_query_url(pairs: Vec<(String, String)>) -> String {
    if pairs.is_empty() {
        "/shippers".to_string()
    } else {
        format!(
            "/shippers?{}",
            pairs
                .into_iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("&")
        )
    }
}

fn shipper_list_route(filters: &ShipperFilters) -> String {
    let mut pairs = vec![
        ("limit".to_string(), filters.limit.to_string()),
        ("cursor".to_string(), filters.cursor.to_string()),
        ("sort".to_string(), filters.sort.clone()),
    ];

    for (key, value) in [
        ("status", filters.status.as_str()),
        ("linked_customer", filters.linked_customer.as_str()),
        ("pickup_location", filters.pickup_location.as_str()),
        (
            "appointment_required",
            filters.appointment_required.as_str(),
        ),
        ("flag", filters.flag.as_str()),
        ("commodity_profile", filters.commodity_profile.as_str()),
        ("detention_risk", filters.detention_risk.as_str()),
        ("owner", filters.owner.as_str()),
    ] {
        if !value.trim().is_empty() {
            pairs.push((key.to_string(), shipper_url_component(value)));
        }
    }

    format!(
        "/api/shippers?{}",
        pairs
            .into_iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("&")
    )
}

fn shipper_export_route(filters: &ShipperFilters) -> String {
    let mut pairs = vec![("limit".to_string(), filters.limit.to_string())];
    if filters.cursor > 0 {
        pairs.push(("cursor".to_string(), filters.cursor.to_string()));
    }
    if filters.sort != "name_asc" {
        pairs.push(("sort".to_string(), filters.sort.clone()));
    }

    for (key, value) in [
        ("status", filters.status.as_str()),
        ("linked_customer", filters.linked_customer.as_str()),
        ("pickup_location", filters.pickup_location.as_str()),
        (
            "appointment_required",
            filters.appointment_required.as_str(),
        ),
        ("flag", filters.flag.as_str()),
        ("commodity_profile", filters.commodity_profile.as_str()),
        ("detention_risk", filters.detention_risk.as_str()),
        ("owner", filters.owner.as_str()),
    ] {
        if !value.trim().is_empty() {
            pairs.push((key.to_string(), shipper_url_component(value)));
        }
    }

    format!(
        "/api/shippers/export?{}",
        pairs
            .into_iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("&")
    )
}

fn shipper_next_cursor(filters: &ShipperFilters) -> usize {
    (filters.cursor + filters.limit).min(10_000)
}

fn shipper_previous_cursor(filters: &ShipperFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn shipper_pagination_url(query: &str, cursor: usize) -> String {
    shipper_filter_url_with(query, "cursor", &cursor.to_string())
}

fn shipper_new_shipper_url(query: &str) -> String {
    shipper_filter_url_with(query, "tab", "onboarding")
}

fn shipper_profile_rows(shipper: &ShipperRow, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        (
            "Legal name".to_string(),
            optional_or(shipper.legal_name.clone(), &shipper.name),
        ),
        ("DBA".to_string(), optional_value(shipper.dba_name.clone())),
        (
            "Shipper type".to_string(),
            optional_value(shipper.shipper_type.clone()),
        ),
        ("Status".to_string(), shipper.status.clone()),
        (
            "Linked customers".to_string(),
            optional_value(
                shipper
                    .linked_customers
                    .clone()
                    .or(shipper.linked_customer.clone()),
            ),
        ),
        (
            "Pickup locations".to_string(),
            optional_value(
                shipper
                    .default_pickup_locations
                    .clone()
                    .or(shipper.primary_pickup_location.clone()),
            ),
        ),
        (
            "Primary contact".to_string(),
            optional_value(shipper.primary_contact.clone()),
        ),
        (
            "After hours".to_string(),
            optional_value(shipper.after_hours_contact.clone()),
        ),
        ("Owner".to_string(), optional_value(shipper.owner.clone())),
        (
            "Pickup instructions".to_string(),
            shipper_instruction_value(shipper.pickup_instructions.clone(), permissions),
        ),
        (
            "Driver instructions".to_string(),
            shipper_instruction_value(shipper.driver_facing_instructions.clone(), permissions),
        ),
        (
            "Internal notes".to_string(),
            shipper_sensitive_note_value(shipper.internal_notes.clone(), permissions),
        ),
        (
            "Audit".to_string(),
            optional_or(
                shipper.audit_summary.clone(),
                &format!("Updated {}", optional_value(shipper.updated_at.clone())),
            ),
        ),
    ]
}

fn shipper_inspector_sections(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
    permissions: &[String],
) -> Vec<ShipperInspectorSection> {
    vec![
        ShipperInspectorSection {
            title: "Profile".to_string(),
            rows: shipper_profile_rows(
                detail.map(|detail| &detail.shipper).unwrap_or(shipper),
                permissions,
            ),
        },
        ShipperInspectorSection {
            title: "Customers".to_string(),
            rows: vec![
                (
                    "Linked customers".to_string(),
                    optional_value(
                        shipper
                            .linked_customers
                            .clone()
                            .or(shipper.linked_customer.clone()),
                    ),
                ),
                (
                    "Rule profiles".to_string(),
                    optional_value(shipper.linked_customer_rule_profiles.clone()),
                ),
            ],
        },
        ShipperInspectorSection {
            title: "Pickup Locations".to_string(),
            rows: shipper_location_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Contacts".to_string(),
            rows: shipper_contact_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Pickup Rules".to_string(),
            rows: shipper_pickup_rule_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Appointments".to_string(),
            rows: shipper_appointment_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Access".to_string(),
            rows: shipper_access_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Commodities".to_string(),
            rows: shipper_commodity_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Documents".to_string(),
            rows: shipper_document_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Load Defaults".to_string(),
            rows: shipper_load_defaults_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Pickup History".to_string(),
            rows: shipper_pickup_history_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Performance".to_string(),
            rows: shipper_performance_section_rows(detail, shipper),
        },
        ShipperInspectorSection {
            title: "Tasks".to_string(),
            rows: vec![
                (
                    "Open tasks".to_string(),
                    shipper
                        .open_task_count
                        .map(|count| count.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                ),
                (
                    "Task route".to_string(),
                    optional_value(shipper.tasks_route.clone()),
                ),
            ],
        },
        ShipperInspectorSection {
            title: "Activity".to_string(),
            rows: shipper_activity_section_rows(detail),
        },
        ShipperInspectorSection {
            title: "Audit".to_string(),
            rows: shipper_audit_section_rows(detail, shipper),
        },
    ]
}

fn shipper_inspector_section_view(section: ShipperInspectorSection) -> View {
    view! {
        <section class="inspector-section shipper-inspector-section" tabindex="0" aria-label=section.title.clone()>
            <h3>{section.title}</h3>
            <dl class="detail-list">
                {section.rows.into_iter().map(|(label, value)| view! {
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

fn shipper_location_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(location) = detail.and_then(|detail| detail.locations.first()) {
        vec![
            ("Default".to_string(), location.facility_name.clone()),
            (
                "Role".to_string(),
                optional_value(Some(location.location_role.clone())),
            ),
            (
                "Appointment".to_string(),
                if location.appointment_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
            (
                "Data quality".to_string(),
                optional_value(Some(location.data_quality_state.clone())),
            ),
        ]
    } else {
        vec![
            (
                "Default".to_string(),
                optional_value(
                    shipper
                        .default_pickup_locations
                        .clone()
                        .or(shipper.primary_pickup_location.clone()),
                ),
            ),
            ("Configured".to_string(), "Pending detail".to_string()),
        ]
    }
}

fn shipper_contact_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(contact) = detail.and_then(|detail| detail.contacts.first()) {
        vec![
            ("Primary".to_string(), contact.name.clone()),
            (
                "Role".to_string(),
                optional_value(Some(contact.role.clone())),
            ),
            ("Email".to_string(), optional_value(contact.email.clone())),
            ("Phone".to_string(), optional_value(contact.phone.clone())),
        ]
    } else {
        vec![(
            "Primary".to_string(),
            optional_value(shipper.primary_contact.clone()),
        )]
    }
}

fn shipper_pickup_rule_section_rows(
    detail: Option<&ShipperDetailResponse>,
) -> Vec<(String, String)> {
    if let Some(rules) = detail.and_then(|detail| detail.pickup_rules.as_ref()) {
        vec![
            (
                "Appointment".to_string(),
                if rules.appointment_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
            (
                "FCFS".to_string(),
                if rules.fcfs_allowed { "Allowed" } else { "No" }.to_string(),
            ),
            (
                "Window start".to_string(),
                optional_value(rules.pickup_window_start.clone()),
            ),
            (
                "Window end".to_string(),
                optional_value(rules.pickup_window_end.clone()),
            ),
        ]
    } else {
        vec![("Setup".to_string(), "Pending detail".to_string())]
    }
}

fn shipper_appointment_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    let required = detail
        .and_then(|detail| detail.pickup_rules.as_ref())
        .map(|rules| rules.appointment_required)
        .or(shipper.appointment_required);
    vec![
        (
            "Required".to_string(),
            match required {
                Some(true) => "Yes",
                Some(false) => "No",
                None => "-",
            }
            .to_string(),
        ),
        (
            "Status".to_string(),
            optional_value(shipper.pickup_hours_status.clone()),
        ),
    ]
}

fn shipper_access_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(access) = detail.and_then(|detail| detail.access_rules.as_ref()) {
        vec![
            (
                "Dock count".to_string(),
                access
                    .dock_count
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "-".to_string()),
            ),
            (
                "Dock hours".to_string(),
                optional_value(access.dock_hours.clone()),
            ),
            (
                "PPE".to_string(),
                if access.ppe_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
            (
                "Restrictions".to_string(),
                optional_value(
                    access
                        .hazmat_restrictions
                        .clone()
                        .or(shipper.dock_restrictions.clone()),
                ),
            ),
        ]
    } else {
        vec![(
            "Restrictions".to_string(),
            optional_value(shipper.dock_restrictions.clone()),
        )]
    }
}

fn shipper_commodity_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(rules) = detail.and_then(|detail| detail.commodity_rules.as_ref()) {
        vec![
            (
                "Common".to_string(),
                optional_value(rules.common_commodities.clone()),
            ),
            (
                "Restricted".to_string(),
                optional_value(rules.restricted_commodities.clone()),
            ),
            (
                "Hazmat".to_string(),
                optional_value(rules.hazmat_state.clone()),
            ),
            (
                "Temperature".to_string(),
                if rules.temperature_control_required {
                    "Required"
                } else {
                    "Not required"
                }
                .to_string(),
            ),
        ]
    } else {
        vec![(
            "Profile".to_string(),
            optional_value(shipper.commodity_profile.clone()),
        )]
    }
}

fn shipper_document_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(requirements) = detail.and_then(|detail| detail.document_requirements.as_ref()) {
        vec![
            (
                "Pickup BOL".to_string(),
                yes_no(requirements.pickup_bol_required),
            ),
            (
                "Packing list".to_string(),
                yes_no(requirements.packing_list_required),
            ),
            ("PO".to_string(), yes_no(requirements.po_required)),
            (
                "Custom".to_string(),
                optional_value(requirements.custom_shipper_documents.clone()),
            ),
        ]
    } else {
        vec![(
            "Requirements".to_string(),
            optional_value(shipper.document_requirements.clone()),
        )]
    }
}

fn shipper_load_defaults_section_rows(
    detail: Option<&ShipperDetailResponse>,
) -> Vec<(String, String)> {
    if let Some(defaults) = detail.and_then(|detail| detail.load_defaults.as_ref()) {
        vec![
            (
                "Origin".to_string(),
                optional_value(defaults.default_origin.clone()),
            ),
            (
                "Customer".to_string(),
                optional_value(defaults.default_customer.clone()),
            ),
            (
                "Mode".to_string(),
                optional_value(defaults.default_mode.clone()),
            ),
            ("Apply".to_string(), yes_no(defaults.apply_to_new_load)),
        ]
    } else {
        vec![("Defaults".to_string(), "Not configured".to_string())]
    }
}

fn shipper_pickup_history_section_rows(
    detail: Option<&ShipperDetailResponse>,
) -> Vec<(String, String)> {
    if let Some(load) = detail.and_then(|detail| detail.pickup_history.first()) {
        vec![
            ("Last load".to_string(), load.load_number.clone()),
            ("Status".to_string(), load.status.clone()),
            (
                "Customer".to_string(),
                optional_value(load.customer.clone()),
            ),
            (
                "Dwell".to_string(),
                load.dwell_minutes
                    .map(|minutes| format!("{minutes} min"))
                    .unwrap_or_else(|| "-".to_string()),
            ),
        ]
    } else {
        vec![("History".to_string(), "No recent pickups".to_string())]
    }
}

fn shipper_performance_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(performance) = detail.and_then(|detail| detail.performance.as_ref()) {
        vec![
            (
                "Completed pickups".to_string(),
                performance.pickups_completed.to_string(),
            ),
            (
                "On-time".to_string(),
                optional_percent(performance.on_time_pickup_rate),
            ),
            (
                "Missed".to_string(),
                optional_percent(performance.missed_pickup_rate),
            ),
            (
                "Dwell".to_string(),
                performance
                    .average_dwell_minutes
                    .map(|minutes| format!("{minutes:.1} min"))
                    .unwrap_or_else(|| "-".to_string()),
            ),
        ]
    } else {
        vec![
            (
                "Missed".to_string(),
                optional_value(shipper.missed_pickup_rate.clone()),
            ),
            (
                "Detention".to_string(),
                optional_value(shipper.detention_risk.clone()),
            ),
        ]
    }
}

fn shipper_activity_section_rows(detail: Option<&ShipperDetailResponse>) -> Vec<(String, String)> {
    detail
        .map(|detail| {
            detail
                .audit_summary
                .first()
                .map(|audit| {
                    vec![
                        ("Latest".to_string(), audit.operation.clone()),
                        (
                            "Actor".to_string(),
                            optional_value(audit.actor_email.clone()),
                        ),
                    ]
                })
                .unwrap_or_else(|| vec![("Activity".to_string(), "No recent activity".to_string())])
        })
        .unwrap_or_else(|| vec![("Activity".to_string(), "Pending detail".to_string())])
}

fn shipper_audit_section_rows(
    detail: Option<&ShipperDetailResponse>,
    shipper: &ShipperRow,
) -> Vec<(String, String)> {
    if let Some(audit) = detail.and_then(|detail| detail.audit_summary.first()) {
        vec![
            ("Operation".to_string(), audit.operation.clone()),
            ("Route".to_string(), optional_value(audit.route.clone())),
            (
                "Actor".to_string(),
                optional_value(audit.actor_email.clone()),
            ),
            ("Created".to_string(), audit.created_at.clone()),
        ]
    } else {
        vec![(
            "Summary".to_string(),
            optional_value(shipper.audit_summary.clone()),
        )]
    }
}

fn yes_no(value: bool) -> String {
    if value { "Yes" } else { "No" }.to_string()
}

fn optional_percent(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.1}%"))
        .unwrap_or_else(|| "-".to_string())
}

fn shipper_profile_links(shipper: &ShipperRow) -> Vec<(String, String)> {
    vec![
        (
            "Pickup loads".to_string(),
            format!("/loads?shipper={}", shipper_url_component(&shipper.name)),
        ),
        (
            "Customers".to_string(),
            format!(
                "/customers?shipper={}",
                shipper_url_component(&shipper.name)
            ),
        ),
        (
            "Locations".to_string(),
            format!(
                "/locations?shipper={}",
                shipper_url_component(&shipper.name)
            ),
        ),
        (
            "Documents".to_string(),
            format!(
                "/documents?shipper={}",
                shipper_url_component(&shipper.name)
            ),
        ),
        (
            "Tasks".to_string(),
            format!("/tasks?related_type=shipper&related={}", shipper.id),
        ),
        (
            "Performance".to_string(),
            format!("/shippers/{}/performance", shipper.id),
        ),
        (
            "Audit".to_string(),
            format!("/shippers/{}/audit", shipper.id),
        ),
    ]
}

fn shipper_instruction_value(value: Option<String>, permissions: &[String]) -> String {
    if shipper_can_view_restricted_instructions(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn shipper_sensitive_note_value(value: Option<String>, permissions: &[String]) -> String {
    if shipper_can_view_sensitive_notes(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn shipper_can_view_restricted_instructions(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.instructions" | "shippers.restricted" | "shippers.admin" | "search.admin"
        )
    })
}

fn shipper_can_view_sensitive_notes(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "shippers.sensitive" | "shippers.admin" | "search.admin"
        )
    })
}

fn shipper_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| {
        candidate == permission || candidate == "shippers.admin" || candidate == "search.admin"
    })
}

fn shipper_can_read(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.read")
        || permissions
            .iter()
            .any(|permission| permission == "search.network")
}

fn shipper_can_create(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.create")
}

fn shipper_can_update(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.update")
}

fn shipper_can_contact(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.contact")
}

fn shipper_can_export(permissions: &[String]) -> bool {
    shipper_has_permission(permissions, "shippers.export")
}

fn shipper_tab_allowed(tab: &str, permissions: &[String]) -> bool {
    match tab {
        "Directory" => shipper_can_read(permissions),
        "Onboarding" => shipper_can_create(permissions),
        "Review" => shipper_can_update(permissions),
        _ => false,
    }
}

fn shipper_directory_cells(shipper: &ShipperRow) -> Vec<String> {
    vec![
        shipper.name.clone(),
        shipper.status.clone(),
        optional_value(shipper.primary_pickup_location.clone()),
        optional_value(shipper.primary_contact.clone()),
        optional_value(shipper.linked_customer.clone()),
        shipper
            .open_pickup_loads
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        match shipper.appointment_required {
            Some(true) => "Required".to_string(),
            Some(false) => "Not required".to_string(),
            None => "-".to_string(),
        },
        optional_value(shipper.pickup_hours_status.clone()),
        optional_value(shipper.dock_restrictions.clone()),
        optional_value(shipper.commodity_profile.clone()),
        optional_value(shipper.document_requirements.clone()),
        optional_value(shipper.last_pickup.clone()),
        optional_value(shipper.missed_pickup_rate.clone()),
        optional_value(shipper.detention_risk.clone()),
        optional_value(shipper.risk_flags.clone()),
        optional_value(shipper.owner.clone()),
        optional_value(shipper.updated_at.clone()),
    ]
}

fn optional_value(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_or(value: Option<String>, fallback: &str) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn shipper_selected_url(id: &str) -> String {
    format!("/shippers?selected_id={}", shipper_url_component(id))
}

fn shipper_url_component(value: &str) -> String {
    value
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![byte as char]
            }
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}

fn shipper_url_decode(value: &str) -> String {
    value.replace('+', " ").replace("%20", " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shippers_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("shippers.rs");

        assert_eq!(SHIPPER_LIST_ROUTE, "/api/shippers?limit=25");
        assert!(source.contains("No shippers returned."));
        assert!(!source.contains(&["De", "mo"].concat()));
        assert!(!source.contains(&["Sam", "ple"].concat()));
    }

    #[test]
    fn shippers_shell_covers_required_states() {
        let source = include_str!("shippers.rs");

        assert!(source.contains("ShipperShellState::Loading"));
        assert!(source.contains("ShipperShellState::Empty"));
        assert!(source.contains("ShipperShellState::Error"));
        assert!(source.contains("ShipperShellState::PermissionDenied"));
    }

    #[test]
    fn shipper_directory_cells_map_all_required_columns() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: None,
            open_pickup_loads: Some(3),
            open_task_count: None,
            tasks_route: None,
            appointment_required: Some(true),
            pickup_hours_status: Some("Current".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("BOL, seal record".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("Low".to_string()),
            risk_flags: Some("After-hours guard".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: None,
            default_pickup_locations: None,
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: None,
        };

        let cells = shipper_directory_cells(&shipper);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[0], "Acme Foods");
        assert_eq!(cells[5], "3");
        assert_eq!(cells[6], "Required");
        assert_eq!(cells[13], "Low");
        assert_eq!(cells[15], "ops@saber.test");
    }

    #[test]
    fn shipper_selected_url_preserves_selected_state() {
        assert_eq!(
            shipper_selected_url("shipper 1"),
            "/shippers?selected_id=shipper%201"
        );
    }

    #[test]
    fn shipper_filter_url_updates_one_filter_without_resetting_others() {
        assert_eq!(
            shipper_filter_url_with("status=active&owner=Ops&selected_id=s1", "owner", "Risk"),
            "/shippers?status=active&selected_id=s1&owner=Risk"
        );
        assert_eq!(
            shipper_filter_url_with("status=active&owner=Ops&selected_id=s1", "status", ""),
            "/shippers?owner=Ops&selected_id=s1"
        );
    }

    #[test]
    fn shipper_filters_match_required_status_customer_location_flags_and_owner() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "blocked".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: None,
            open_pickup_loads: Some(3),
            open_task_count: None,
            tasks_route: None,
            appointment_required: Some(true),
            pickup_hours_status: Some("Missing".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("Missing POD".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("High".to_string()),
            risk_flags: Some("needs review".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: None,
            default_pickup_locations: None,
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: None,
        };

        let filters = shipper_filters_from_query(
            "q=acme&status=blocked&linked_customer=Acme&pickup_location=Dallas&appointment_required=required&flag=missing_documents&commodity_profile=Frozen&detention_risk=High&owner=ops&risk=review",
        );

        assert!(shipper_matches_filters(&shipper, &filters));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("owner=risk")
        ));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("q=bravo")
        ));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("risk=blocked")
        ));
    }

    #[test]
    fn shipper_list_route_forwards_filter_contract() {
        let route = shipper_list_route(&shipper_filters_from_query(
            "status=active&linked_customer=Acme&pickup_location=Dallas&appointment_required=required&flag=missing_hours&commodity_profile=Frozen&detention_risk=Low&owner=ops&sort=updated_desc&limit=50&cursor=100",
        ));

        assert!(route.contains("limit=50"));
        assert!(route.contains("cursor=100"));
        assert!(route.contains("sort=updated_desc"));
        assert!(route.contains("status=active"));
        assert!(route.contains("linked_customer=Acme"));
        assert!(route.contains("pickup_location=Dallas"));
        assert!(route.contains("appointment_required=required"));
        assert!(route.contains("flag=missing_hours"));
        assert!(route.contains("commodity_profile=Frozen"));
        assert!(route.contains("detention_risk=Low"));
        assert!(route.contains("owner=ops"));
        assert!(!route.contains("q="));
        assert!(!route.contains("?risk="));
        assert!(!route.contains("&risk="));
    }

    #[test]
    fn shipper_command_bar_exposes_required_controls_and_url_state() {
        let source = include_str!("shippers.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "aria-label=\"Shipper command bar\"",
            "placeholder=\"Search shippers\"",
            "\"q\"",
            "placeholder=\"Risk\"",
            "\"risk\"",
            "shipper_refresh_tick",
            "shipper_export_route",
            "shipper_new_shipper_url",
            "shipper_can_read",
            "shipper_can_export",
            "shipper_can_create",
            "disabled=move || !shipper_can_read(&permissions.get())",
            "disabled=move || !shipper_can_export(&permissions.get())",
            "disabled=move || !shipper_can_create(&permissions.get())",
        ] {
            assert!(
                source.contains(required),
                "missing shipper command bar source contract {required}"
            );
        }

        for required in [
            "Shipper command bar uses",
            "/shippers?q={query}",
            "GET /api/shippers",
            "GET /api/shippers/export",
            "q",
            "risk",
            "Refresh",
            "Export",
            "New Shipper",
        ] {
            assert!(
                docs.contains(required),
                "missing shipper command bar route doc {required}"
            );
        }

        let filters = shipper_filters_from_query("q=acme&risk=review&limit=50");
        assert_eq!(filters.q, "acme");
        assert_eq!(filters.risk, "review");
        assert_eq!(
            shipper_filter_url_with("q=acme&risk=review&cursor=50", "q", "bravo"),
            "/shippers?risk=review&q=bravo"
        );
        assert_eq!(
            shipper_filters_clear_url("q=acme&risk=review&selected_id=s1"),
            "/shippers?selected_id=s1"
        );
        assert_eq!(
            shipper_export_route(&filters),
            "/api/shippers/export?limit=50"
        );
        assert_eq!(
            shipper_new_shipper_url("q=acme&selected_id=s1"),
            "/shippers?q=acme&selected_id=s1&tab=onboarding"
        );
    }

    #[test]
    fn shipper_sort_rows_supports_stable_required_keys() {
        let mut rows = vec![
            ShipperRow {
                id: "2".to_string(),
                name: "Beta Foods".to_string(),
                status: "active".to_string(),
                primary_pickup_location: None,
                primary_contact: None,
                linked_customer: Some("Beta".to_string()),
                linked_customer_rule_profiles: None,
                open_pickup_loads: Some(1),
                open_task_count: None,
                tasks_route: None,
                appointment_required: Some(false),
                pickup_hours_status: None,
                dock_restrictions: None,
                commodity_profile: None,
                document_requirements: None,
                last_pickup: Some("2026-05-25".to_string()),
                missed_pickup_rate: Some("2.5%".to_string()),
                detention_risk: Some("Low".to_string()),
                risk_flags: None,
                owner: Some("z@saber.test".to_string()),
                updated_at: Some("2026-05-25T10:00:00Z".to_string()),
                legal_name: None,
                dba_name: None,
                shipper_type: None,
                linked_customers: None,
                default_pickup_locations: None,
                after_hours_contact: None,
                pickup_instructions: None,
                driver_facing_instructions: None,
                internal_notes: None,
                audit_summary: None,
            },
            ShipperRow {
                id: "1".to_string(),
                name: "Acme Foods".to_string(),
                status: "blocked".to_string(),
                primary_pickup_location: None,
                primary_contact: None,
                linked_customer: Some("Acme".to_string()),
                linked_customer_rule_profiles: None,
                open_pickup_loads: Some(9),
                open_task_count: None,
                tasks_route: None,
                appointment_required: Some(true),
                pickup_hours_status: None,
                dock_restrictions: None,
                commodity_profile: None,
                document_requirements: None,
                last_pickup: Some("2026-05-27".to_string()),
                missed_pickup_rate: Some("4.5%".to_string()),
                detention_risk: Some("High".to_string()),
                risk_flags: None,
                owner: Some("a@saber.test".to_string()),
                updated_at: Some("2026-05-27T10:00:00Z".to_string()),
                legal_name: None,
                dba_name: None,
                shipper_type: None,
                linked_customers: None,
                default_pickup_locations: None,
                after_hours_contact: None,
                pickup_instructions: None,
                driver_facing_instructions: None,
                internal_notes: None,
                audit_summary: None,
            },
        ];

        shipper_sort_rows(&mut rows, "open_pickups_desc");
        assert_eq!(rows[0].id, "1");
        shipper_sort_rows(&mut rows, "owner_desc");
        assert_eq!(rows[0].id, "2");
        shipper_sort_rows(&mut rows, "updated_desc");
        assert_eq!(rows[0].id, "1");
    }

    #[test]
    fn shipper_pagination_bounds_cursor_and_preserves_selection() {
        let filters = shipper_filters_from_query("limit=50&cursor=75&selected_id=s1");

        assert_eq!(filters.limit, 50);
        assert_eq!(filters.cursor, 75);
        assert_eq!(shipper_previous_cursor(&filters), 25);
        assert_eq!(shipper_next_cursor(&filters), 125);
        assert_eq!(
            shipper_pagination_url("status=active&selected_id=s1&cursor=75", 125),
            "/shippers?status=active&selected_id=s1&cursor=125"
        );
    }

    #[test]
    fn shipper_browser_support_checks_cover_scroll_mobile_forms_exports_and_unsupported_browsers() {
        let source = include_str!("shippers.rs");
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "class=\"feature-page shippers-page\"",
            "class=\"feature-layout shippers-layout\"",
            "class=\"work-area shippers-work-area\"",
            "class=\"data-panel shippers-data-panel\"",
            "class=\"filter-bar shipper-filter-bar\"",
            "class=\"filter-bar shipper-filter-bar shipper-pagination-bar\"",
            "class=\"table-scroll shipper-table-scroll\"",
            "class=\"data-table shipper-data-table\"",
            "class=\"inspector-panel shipper-inspector-panel\"",
            "class=\"shipper-profile-inspector\"",
            "class=\"shipper-browser-support-notice\"",
            "role=\"status\"",
            "Unsupported browser",
            "shipper_export_route",
            "shipper_new_shipper_url",
        ] {
            assert!(
                source.contains(required),
                "missing Shipper browser source contract {required}"
            );
        }

        for required in [
            ".shippers-page",
            ".shippers-layout",
            ".shippers-work-area",
            ".shippers-data-panel",
            ".shipper-filter-bar",
            ".shipper-pagination-bar",
            ".shipper-table-scroll",
            "overflow-x: auto",
            "scrollbar-gutter: stable",
            ".shipper-data-table",
            "min-width: 1520px",
            ".shipper-data-table th,\n.shipper-data-table td",
            "text-overflow: ellipsis",
            ".shipper-inspector-panel",
            ".shipper-profile-inspector",
            "overflow-y: auto",
            ".shipper-browser-support-notice",
            "@supports not (display: grid)",
            "@media (max-width: 1120px)",
            "@media (max-width: 760px)",
            "grid-template-columns: minmax(0, 1fr)",
            ".shipper-table-scroll {\n    max-width: 100%;",
            ".shipper-filter-bar label",
            "flex: 1 1 150px",
            "word-break: break-word",
        ] {
            assert!(
                styles.contains(required),
                "missing Shipper browser style contract {required}"
            );
        }

        for required in [
            "Shipper browser support checks",
            "/shippers",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "GET /api/shippers/export",
            "POST /api/shippers",
            "POST /api/shippers/import/validate",
            "table scrolling",
            "inspector scrolling",
            "forms",
            "modals",
            "filters",
            "exports",
            "mobile",
            "overlapping text",
            "unsupported browser",
            "Chrome",
            "Edge",
            "Firefox",
            "Safari",
        ] {
            assert!(
                docs.contains(required),
                "missing Shipper browser route documentation {required}"
            );
        }
    }

    #[test]
    fn shipper_accessibility_checks_cover_wcag_keyboard_focus_labels_and_errors() {
        let source = include_str!("shippers.rs");
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "aria-labelledby=\"shippers-page-title\"",
            "id=\"shippers-page-title\"",
            "aria-label=\"Refresh Shippers\"",
            "aria-label=\"Export Shippers\"",
            "aria-label=\"Create Shipper\"",
            "aria-controls=\"shippers-directory-panel\"",
            "id=\"shippers-directory-panel\"",
            "aria-label=\"Shipper command bar\"",
            "aria-label=\"Shipper sorting and pagination\"",
            "role=\"grid\"",
            "aria-label=\"Shipper directory\"",
            "scope=\"col\"",
            "tabindex=\"0\"",
            "let row_label = shipper_row_accessible_label(&shipper);",
            "aria-label=row_label",
            "role=table_message_role(&state)",
            "aria-live=\"polite\"",
            "aria-label=\"Shipper inspector\"",
            "aria-label=section.title.clone()",
            "class=\"inspector-section shipper-inspector-section\"",
            "carrier-profile-links",
            "Shipper profile links",
            "shipper_validation_error_message",
        ] {
            assert!(
                source.contains(required),
                "missing Shipper accessibility source contract {required}"
            );
        }

        for required in [
            ".shippers-page :is(button, a, input, select, [tabindex]):focus-visible",
            "outline: 2px solid #8ed7ff",
            ".shipper-table-scroll:focus-visible",
            ".shipper-data-table tbody tr:focus-visible td",
            ".shipper-data-table tbody tr[aria-selected=\"true\"] td",
            ".shipper-inspector-section:focus-visible",
            ".shipper-filter-bar label span",
            "color: #d8e4ec",
            "background: #152734",
        ] {
            assert!(
                styles.contains(required),
                "missing Shipper accessibility style contract {required}"
            );
        }

        for required in [
            "Shipper accessibility checks",
            "WCAG AA",
            "/shippers",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "GET /api/shippers/export",
            "POST /api/shippers",
            "POST /api/shippers/import/validate",
            "keyboard navigation",
            "table",
            "filters",
            "inspector sections",
            "forms",
            "modals",
            "visible focus states",
            "screen-reader",
            "labels and errors",
            "role=grid",
            "aria-live",
        ] {
            assert!(
                docs.contains(required),
                "missing Shipper accessibility route documentation {required}"
            );
        }
    }

    #[test]
    fn shipper_post_deploy_smoke_test_covers_core_routes_permissions_and_evidence() {
        let route_docs = include_str!("../../../apiroutes.md");
        let smoke_docs = include_str!("../../../docs/shippers-post-deploy-smoke.md");
        let smoke_script = include_str!("../../../scripts/shippers-post-deploy-smoke.ps1");

        for required in [
            "Shippers Post-Deploy Smoke",
            "authenticated session",
            "shipper list",
            "shipper detail",
            "contacts",
            "pickup locations",
            "pickup rules",
            "access rules",
            "commodity rules",
            "document requirements",
            "load defaults",
            "pickup history",
            "performance sections",
            "permission-gated restricted instructions",
            "credential references",
            "environment-provided credentials",
            "no demo records",
            "no placeholder records",
            "release is blocked",
        ] {
            assert!(
                smoke_docs.contains(required),
                "missing Shipper post-deploy smoke docs {required}"
            );
        }

        for required in [
            "Shipper post-deploy smoke is documented in `docs/shippers-post-deploy-smoke.md`",
            "scripts/shippers-post-deploy-smoke.ps1",
            "authenticated session, shipper list, shipper detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, performance sections, permission-gated restricted instructions, and credential references",
            "GET /api/auth/session",
            "/shippers",
            "release is blocked",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Shipper post-deploy smoke route docs {required}"
            );
        }

        for required in [
            "SHIPPERS_PUBLIC_BASE_URL",
            "SHIPPERS_SMOKE_EMAIL",
            "SHIPPERS_SMOKE_SHIPPER_ID",
            "SHIPPERS_SMOKE_REDACTED_ROLE",
            "docs/shippers-post-deploy-smoke.md",
            "apiroutes.md",
            "Shippers post-deploy smoke contract passed.",
        ] {
            assert!(
                smoke_script.contains(required),
                "missing Shipper post-deploy smoke script {required}"
            );
        }

        for route in [
            "GET /api/auth/session",
            "GET /api/shippers",
            "GET /api/shippers/:id",
            "GET /api/shippers/:id/contacts",
            "GET /api/shippers/:id/locations",
            "GET /api/shippers/:id/pickup-rules",
            "GET /api/shippers/:id/access-rules",
            "GET /api/shippers/:id/commodity-rules",
            "GET /api/shippers/:id/document-requirements",
            "GET /api/shippers/:id/load-defaults",
            "GET /api/shippers/:id/load-history",
            "GET /api/shippers/:id/performance",
            "GET /api/shippers/:id/restricted-instructions",
        ] {
            assert!(
                smoke_docs.contains(route)
                    && route_docs.contains(route)
                    && smoke_script.contains(route),
                "missing Shipper post-deploy smoke route {route}"
            );
        }

        for forbidden in [
            "password=",
            "secret=",
            "token=",
            "authorization:",
            "postgres://actual",
        ] {
            assert!(
                !smoke_docs.to_lowercase().contains(forbidden),
                "forbidden Shipper smoke evidence term {forbidden}"
            );
        }
    }

    #[test]
    fn shipper_profile_rows_gate_restricted_fields_and_include_profile() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: None,
            open_pickup_loads: Some(3),
            open_task_count: None,
            tasks_route: None,
            appointment_required: Some(true),
            pickup_hours_status: Some("Current".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("BOL".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("Low".to_string()),
            risk_flags: Some("After-hours guard".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme Cold".to_string()),
            shipper_type: Some("Warehouse".to_string()),
            linked_customers: Some("Acme, Bravo".to_string()),
            default_pickup_locations: Some("Dallas Dock, Fort Worth".to_string()),
            after_hours_contact: Some("Guard desk".to_string()),
            pickup_instructions: Some("Use east gate".to_string()),
            driver_facing_instructions: Some("Check in at guard shack".to_string()),
            internal_notes: Some("Sensitive contract note".to_string()),
            audit_summary: Some("Updated by ops".to_string()),
        };

        let restricted = shipper_profile_rows(&shipper, &[]);
        assert!(restricted.contains(&("Legal name".to_string(), "Acme Foods LLC".to_string())));
        assert!(restricted.contains(&("Pickup instructions".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Driver instructions".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Internal notes".to_string(), "Restricted".to_string())));

        let allowed = shipper_profile_rows(
            &shipper,
            &[
                "shippers.instructions".to_string(),
                "shippers.sensitive".to_string(),
            ],
        );
        assert!(allowed.contains(&(
            "Pickup instructions".to_string(),
            "Use east gate".to_string()
        )));
        assert!(allowed.contains(&(
            "Internal notes".to_string(),
            "Sensitive contract note".to_string()
        )));
    }

    #[test]
    fn shipper_inspector_sections_cover_required_detail_workflows() {
        let source = include_str!("shippers.rs");
        let docs = include_str!("../../../apiroutes.md");
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_rule_profiles: Some("standard".to_string()),
            open_pickup_loads: Some(3),
            open_task_count: Some(2),
            tasks_route: Some("/shippers/shipper-1/tasks".to_string()),
            appointment_required: Some(true),
            pickup_hours_status: Some("Configured".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            document_requirements: Some("BOL".to_string()),
            last_pickup: Some("2026-05-27".to_string()),
            missed_pickup_rate: Some("1.2%".to_string()),
            detention_risk: Some("Low".to_string()),
            risk_flags: Some("needs review".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: Some("Acme".to_string()),
            default_pickup_locations: Some("Dallas Dock".to_string()),
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: Some("Updated".to_string()),
        };

        let sections = shipper_inspector_sections(None, &shipper, &[]);
        let titles = sections
            .iter()
            .map(|section| section.title.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            titles,
            vec![
                "Profile",
                "Customers",
                "Pickup Locations",
                "Contacts",
                "Pickup Rules",
                "Appointments",
                "Access",
                "Commodities",
                "Documents",
                "Load Defaults",
                "Pickup History",
                "Performance",
                "Tasks",
                "Activity",
                "Audit",
            ]
        );
        assert!(sections.iter().all(|section| !section.rows.is_empty()));

        for required in [
            "Request::get(&route)",
            "/api/shippers/{selected_id}",
            "shipper_inspector_sections",
            "shipper_inspector_section_view",
            "data-preserve-scroll=\"shipper-inspector\"",
            "class=\"inspector-section shipper-inspector-section\"",
        ] {
            assert!(
                source.contains(required),
                "missing shipper inspector source contract {required}"
            );
        }
        assert!(source.contains("<section class=\"inspector-section shipper-inspector-section\""));

        for required in [
            "Shipper inspector sections use",
            "GET /api/shippers/:id",
            "Profile, Customers, Pickup Locations, Contacts, Pickup Rules, Appointments, Access, Commodities, Documents, Load Defaults, Pickup History, Performance, Tasks, Activity, and Audit",
            "preserves selected_id",
        ] {
            assert!(
                docs.contains(required),
                "missing shipper inspector route doc {required}"
            );
        }
    }

    #[test]
    fn shipper_profile_links_cover_related_workflows() {
        let shipper = ShipperRow {
            id: "shipper-123".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: None,
            primary_contact: None,
            linked_customer: None,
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
            owner: None,
            updated_at: None,
            legal_name: None,
            dba_name: None,
            shipper_type: None,
            linked_customers: None,
            default_pickup_locations: None,
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            audit_summary: None,
        };
        let links = shipper_profile_links(&shipper);

        assert!(links.contains(&(
            "Pickup loads".to_string(),
            "/loads?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Customers".to_string(),
            "/customers?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Locations".to_string(),
            "/locations?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Documents".to_string(),
            "/documents?shipper=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Tasks".to_string(),
            "/tasks?related_type=shipper&related=shipper-123".to_string()
        )));
        assert!(links.contains(&(
            "Performance".to_string(),
            "/shippers/shipper-123/performance".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/shippers/shipper-123/audit".to_string()
        )));
    }

    #[test]
    fn shipper_frontend_api_types_deserialize_backend_envelopes_with_default_arrays() {
        let list: ShipperListResponse = serde_json::from_value(serde_json::json!({
            "shippers": [{
                "id": "shipper-1",
                "name": "Acme Foods",
                "status": "active",
                "primary_pickup_location": null,
                "primary_contact": null
            }]
        }))
        .unwrap();
        assert_eq!(list.shippers.len(), 1);
        assert_eq!(list.shippers[0].primary_pickup_location, None);

        let detail: ShipperDetailResponse = serde_json::from_value(serde_json::json!({
            "shipper": {
                "id": "shipper-1",
                "name": "Acme Foods",
                "status": "active",
                "primary_pickup_location": null,
                "primary_contact": null,
                "internal_notes": null
            },
            "pickup_rules": {
                "shipper_id": "shipper-1",
                "appointment_required": true,
                "pickup_window_start": null
            },
            "access_rules": null,
            "commodity_rules": null,
            "document_requirements": null,
            "load_defaults": null,
            "performance": {
                "shipper_id": "shipper-1",
                "shipper_name": "Acme Foods",
                "pickups_completed": 4,
                "load_count_trend": null,
                "detention_cost_cents": null
            },
            "risk_summary": {
                "shipper_id": "shipper-1",
                "shipper_name": "Acme Foods",
                "risk_flags": null,
                "risk_score": 0,
                "detention_risk": null,
                "table_route": "/shippers",
                "inspector_route": "/shippers/shipper-1"
            }
        }))
        .unwrap();
        assert_eq!(detail.shipper.id, "shipper-1");
        assert!(detail.contacts.is_empty());
        assert!(detail.locations.is_empty());
        assert!(detail.pickup_history.is_empty());
        assert!(detail.audit_summary.is_empty());
        assert!(detail.performance.unwrap().load_count_trend.is_empty());
        assert!(detail.risk_summary.risk_flags.is_empty());
        assert_eq!(detail.pickup_rules.unwrap().pickup_window_start, None);
        assert_eq!(detail.access_rules, None);

        let error: ShipperApiError = serde_json::from_value(serde_json::json!({
            "error": "shipper_detail_query_failed",
            "message": null,
            "correlation_id": "corr-1"
        }))
        .unwrap();
        assert_eq!(error.error, "shipper_detail_query_failed");
        assert_eq!(error.message, None);
        assert_eq!(error.correlation_id.as_deref(), Some("corr-1"));

        let activity: ShipperActivityRecord = serde_json::from_value(serde_json::json!({
            "id": "activity-1",
            "shipper_id": "shipper-1",
            "activity_type": "comment",
            "created_at": "2026-06-06T12:00:00Z",
            "metadata": {"source": "test"}
        }))
        .unwrap();
        assert_eq!(activity.actor_email, None);
        assert_eq!(activity.metadata["source"], "test");
    }

    #[test]
    fn shipper_validation_errors_are_shared_with_backend_contract() {
        for expected in [
            "missing_shipper_name",
            "invalid_shipper_type",
            "invalid_shipper_status",
            "duplicate_shipper_name",
            "invalid_linked_customer",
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
                SHIPPER_VALIDATION_ERROR_CODES.contains(&expected),
                "missing frontend Shipper validation code {expected}"
            );
        }

        assert_eq!(
            shipper_validation_error_message("missing_shipper_name"),
            "Shipper name is required."
        );
        assert_eq!(
            shipper_validation_error_message("shipper_cross_company_forbidden"),
            "Shipper belongs to another company."
        );
    }

    #[test]
    fn shipper_permissions_gate_frontend_controls_by_action() {
        let read_only = vec!["search.network".to_string()];
        assert!(shipper_can_read(&read_only));
        assert!(!shipper_can_create(&read_only));
        assert!(!shipper_can_update(&read_only));
        assert!(!shipper_can_export(&read_only));
        assert!(shipper_tab_allowed("Directory", &read_only));
        assert!(!shipper_tab_allowed("Onboarding", &read_only));
        assert!(!shipper_tab_allowed("Review", &read_only));

        let creator = vec!["shippers.create".to_string()];
        assert!(shipper_can_create(&creator));
        assert!(shipper_tab_allowed("Onboarding", &creator));

        let updater = vec!["shippers.update".to_string()];
        assert!(shipper_can_update(&updater));
        assert!(shipper_tab_allowed("Review", &updater));

        let exporter = vec!["shippers.export".to_string()];
        assert!(shipper_can_export(&exporter));

        let admin = vec!["shippers.admin".to_string()];
        assert!(shipper_can_read(&admin));
        assert!(shipper_can_create(&admin));
        assert!(shipper_can_update(&admin));
        assert!(shipper_can_contact(&admin));
        assert!(shipper_can_export(&admin));
        assert!(shipper_can_view_restricted_instructions(&admin));
        assert!(shipper_tab_allowed("Directory", &admin));
        assert!(shipper_tab_allowed("Onboarding", &admin));
        assert!(shipper_tab_allowed("Review", &admin));
    }
}
