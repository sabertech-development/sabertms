use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

const LOCATION_LIST_ROUTE: &str = "/api/locations?q=&limit=25";
const LOCATION_CSRF_HEADER: &str = "x-sabertms-csrf";
const LOCATION_CSRF_TOKEN: &str = "locations.v1";
const LOCATION_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const LOCATION_VALIDATION_ERROR_MESSAGES: &[(&str, &str)] = &[
    (
        "missing_location_facility_name",
        "Location name is required.",
    ),
    ("invalid_location_type", "Choose a supported location type."),
    (
        "invalid_location_status",
        "Choose a supported location status.",
    ),
    (
        "invalid_location_address",
        "Enter a complete supported address.",
    ),
    (
        "invalid_location_timezone",
        "Choose a supported location timezone.",
    ),
    ("duplicate_location", "A matching location already exists."),
    (
        "invalid_location_contact",
        "Enter a reachable location contact.",
    ),
    (
        "invalid_location_hours_payload",
        "Enter valid location hours.",
    ),
    (
        "invalid_location_appointment_rule_payload",
        "Enter valid appointment rules.",
    ),
    (
        "invalid_location_access_rules_payload",
        "Enter valid access rules.",
    ),
    ("invalid_location_geofence", "Enter a valid geofence."),
    (
        "location_blocked",
        "This location is blocked for operational use.",
    ),
    ("forbidden", "Location access denied."),
    (
        "location_cross_company_forbidden",
        "The requested location is unavailable.",
    ),
];
const TABS: &[&str] = &["Directory", "Facilities", "Import"];
const LOCATION_PERMISSION_READ: &str = "locations.read";
const LOCATION_PERMISSION_CREATE: &str = "locations.create";
const LOCATION_PERMISSION_UPDATE: &str = "locations.update";
const LOCATION_PERMISSION_CONTACT: &str = "locations.contact";
const LOCATION_PERMISSION_HOURS: &str = "locations.hours";
const LOCATION_PERMISSION_APPOINTMENT: &str = "locations.appointment";
const LOCATION_PERMISSION_ACCESS: &str = "locations.access";
const LOCATION_PERMISSION_GEOFENCE: &str = "locations.geofence";
const LOCATION_PERMISSION_RESTRICTED_INSTRUCTIONS: &str = "locations.restricted_instructions";
const LOCATION_PERMISSION_EXPORT: &str = "locations.export";
const LOCATION_PERMISSION_MERGE: &str = "locations.merge";
const LOCATION_PERMISSION_ARCHIVE: &str = "locations.archive";
const LOCATION_PERMISSION_ADMIN: &str = "locations.admin";
const LOCATION_TYPE_FILTERS: &[(&str, &str)] = &[
    ("", "All types"),
    ("shipper", "Shipper"),
    ("receiver", "Receiver"),
    ("yard", "Yard"),
    ("terminal", "Terminal"),
    ("port", "Port"),
    ("rail_ramp", "Rail ramp"),
    ("warehouse", "Warehouse"),
    ("cross_dock", "Cross-dock"),
    ("shop", "Shop"),
    ("customer_facility", "Customer facility"),
    ("carrier_facility", "Carrier facility"),
    ("other", "Other"),
];
const LOCATION_STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("active", "Active"),
    ("inactive", "Inactive"),
    ("blocked", "Blocked"),
    ("needs_review", "Needs review"),
    ("archived", "Archived"),
    ("geocode_review", "Geocode review"),
];
const LOCATION_APPOINTMENT_FILTERS: &[(&str, &str)] = &[
    ("", "Any appointment"),
    ("required", "Required"),
    ("not_required", "Not required"),
];
const LOCATION_FLAG_FILTERS: &[(&str, &str)] = &[
    ("missing_hours", "Missing hours"),
    ("missing_geocode", "Missing geocode"),
    ("geofence_missing", "Geofence missing"),
    ("blocked", "Blocked"),
    ("needs_review", "Needs review"),
];
const LOCATION_SORT_OPTIONS: &[(&str, &str)] = &[
    ("name_asc", "Name A-Z"),
    ("name_desc", "Name Z-A"),
    ("type_asc", "Type A-Z"),
    ("type_desc", "Type Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("city_asc", "City A-Z"),
    ("city_desc", "City Z-A"),
    ("state_asc", "State A-Z"),
    ("state_desc", "State Z-A"),
    ("timezone_asc", "Timezone A-Z"),
    ("timezone_desc", "Timezone Z-A"),
    ("last_load_asc", "Last load A-Z"),
    ("last_load_desc", "Last load Z-A"),
    ("open_loads_asc", "Open loads low-high"),
    ("open_loads_desc", "Open loads high-low"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("risk_asc", "Risk A-Z"),
    ("risk_desc", "Risk Z-A"),
    ("updated_asc", "Updated oldest"),
    ("updated_desc", "Updated newest"),
];
const LOCATION_PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const COLUMNS: &[&str] = &[
    "Location",
    "Type",
    "Status",
    "Address",
    "City",
    "State",
    "ZIP",
    "Timezone",
    "Primary Contact",
    "Customer",
    "Carrier",
    "Appointment",
    "Hours",
    "Dock",
    "Geofence",
    "Last Load",
    "Open Loads",
    "Risk",
    "Owner",
];
const LOCATION_INSPECTOR_SECTION_TITLES: &[&str] = &[
    "Profile",
    "Address",
    "Contacts",
    "Hours",
    "Calendar",
    "Appointments",
    "Access",
    "Geofence",
    "Loads",
    "Customers",
    "Carriers",
    "Documents",
    "Tasks",
    "Activity",
    "Change History",
    "Audit",
];

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocationInspectorSection {
    title: &'static str,
    rows: Vec<(String, String)>,
    links: Vec<(String, String)>,
}

fn location_default_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationDetailResponse {
    location: LocationDetailProfile,
    #[serde(default)]
    geocode: Option<LocationGeocode>,
    #[serde(default, deserialize_with = "location_default_vec")]
    contacts: Vec<LocationContact>,
    #[serde(default, deserialize_with = "location_option_section")]
    hours: Option<LocationHours>,
    #[serde(default, deserialize_with = "location_option_section")]
    calendar: Option<LocationCalendar>,
    #[serde(default, deserialize_with = "location_default_vec")]
    hours_setup_blockers: Vec<String>,
    #[serde(default, deserialize_with = "location_default_vec")]
    calendar_setup_blockers: Vec<String>,
    #[serde(default, deserialize_with = "location_option_section")]
    appointment_rules: Option<LocationAppointmentRules>,
    #[serde(default, deserialize_with = "location_default_vec")]
    appointment_setup_blockers: Vec<String>,
    #[serde(default, deserialize_with = "location_option_section")]
    access_rules: Option<LocationAccessRules>,
    #[serde(default, deserialize_with = "location_default_vec")]
    access_setup_blockers: Vec<String>,
    #[serde(default)]
    geofence: Option<LocationGeofence>,
    #[serde(default, deserialize_with = "location_default_vec")]
    customers: Vec<LocationLinkedCustomer>,
    #[serde(default, deserialize_with = "location_default_vec")]
    carriers: Vec<LocationLinkedCarrier>,
    #[serde(default, deserialize_with = "location_default_vec")]
    load_history: Vec<LocationLoadHistory>,
    #[serde(default, deserialize_with = "location_default_vec")]
    open_loads: Vec<LocationLoadHistory>,
    #[serde(default, deserialize_with = "location_default_vec")]
    documents: Vec<LocationDocument>,
    #[serde(default, deserialize_with = "location_default_vec")]
    risk_summary: Vec<String>,
    #[serde(default, deserialize_with = "location_default_vec")]
    data_quality: Vec<String>,
    #[serde(default, deserialize_with = "location_default_vec")]
    audit_summary: Vec<LocationActivityRecord>,
    #[serde(default, deserialize_with = "location_default_vec")]
    field_change_history: Vec<LocationFieldChangeHistoryRecord>,
    #[serde(default, deserialize_with = "location_default_vec")]
    activity: Vec<LocationActivityRecord>,
    #[serde(default)]
    permissions: LocationDetailPermissions,
    #[serde(default)]
    section_limits: LocationSectionLimits,
}

fn location_option_section<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationDetailProfile {
    id: String,
    name: String,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    location_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    address: Option<String>,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
    country: String,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    dispatch_instructions: Option<String>,
    #[serde(default)]
    restricted_instructions: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationListResponse {
    #[serde(default, deserialize_with = "location_default_vec")]
    locations: Vec<LocationRow>,
    #[serde(default)]
    next_cursor: Option<usize>,
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default)]
    cursor: Option<usize>,
    #[serde(default)]
    sort: Option<String>,
    #[serde(default)]
    filters: Option<Value>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationRow {
    id: String,
    name: String,
    #[serde(default)]
    location_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    city: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    postal_code: Option<String>,
    country: String,
    updated_at: String,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    primary_contact: Option<String>,
    #[serde(default)]
    linked_customer: Option<String>,
    #[serde(default)]
    linked_carrier: Option<String>,
    #[serde(default)]
    appointment_required: Option<bool>,
    #[serde(default)]
    hours_status: Option<String>,
    #[serde(default)]
    dock_restrictions: Option<String>,
    #[serde(default)]
    geofence_status: Option<String>,
    #[serde(default)]
    last_load: Option<String>,
    #[serde(default)]
    open_loads: Option<i64>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    geocode_state: Option<String>,
    #[serde(default)]
    geofence_radius: Option<String>,
    #[serde(default)]
    after_hours_contact: Option<String>,
    #[serde(default)]
    linked_customers: Option<String>,
    #[serde(default)]
    linked_carriers: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    dispatch_instructions: Option<String>,
    #[serde(default)]
    restricted_instructions: Option<String>,
    #[serde(default)]
    precise_coordinates: Option<String>,
    #[serde(default)]
    audit_summary: Option<String>,
    #[serde(default)]
    open_task_count: Option<i64>,
    #[serde(default)]
    tasks_route: Option<String>,
    #[serde(default)]
    can_update: Option<bool>,
    #[serde(default)]
    can_manage_contacts: Option<bool>,
    #[serde(default)]
    can_manage_hours: Option<bool>,
    #[serde(default)]
    can_manage_appointments: Option<bool>,
    #[serde(default)]
    can_manage_access: Option<bool>,
    #[serde(default)]
    can_manage_geofence: Option<bool>,
    #[serde(default)]
    can_export: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationGeocode {
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
    #[serde(default)]
    confidence: Option<f64>,
    #[serde(default)]
    geocode_state: Option<String>,
    #[serde(default)]
    coordinates_restricted: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationContact {
    id: String,
    #[serde(default)]
    location_id: Option<String>,
    name: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    is_primary: Option<bool>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationHours {
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default, deserialize_with = "location_default_vec")]
    weekly_hours: Vec<Value>,
    #[serde(default, deserialize_with = "location_default_vec")]
    exceptions: Vec<Value>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationCalendar {
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default, deserialize_with = "location_default_vec")]
    holidays: Vec<Value>,
    #[serde(default, deserialize_with = "location_default_vec")]
    temporary_closures: Vec<Value>,
    #[serde(default, deserialize_with = "location_default_vec")]
    blackout_dates: Vec<Value>,
    #[serde(default, deserialize_with = "location_default_vec")]
    special_operating_windows: Vec<Value>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationAppointmentRules {
    #[serde(default)]
    appointment_required: Option<bool>,
    #[serde(default)]
    fcfs_allowed: Option<bool>,
    #[serde(default)]
    appointment_method: Option<String>,
    #[serde(default)]
    scheduling_lead_time_hours: Option<i64>,
    #[serde(default)]
    appointment_contact_id: Option<String>,
    #[serde(default)]
    appointment_contact: Option<String>,
    #[serde(default)]
    scheduling_portal_url: Option<String>,
    #[serde(default)]
    credentials_reference: Option<String>,
    #[serde(default)]
    credentials_reference_present: Option<bool>,
    #[serde(default, deserialize_with = "location_default_vec")]
    setup_blockers: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationAccessRules {
    #[serde(default)]
    dock_count: Option<i64>,
    #[serde(default)]
    dock_hours: Option<Value>,
    #[serde(default)]
    trailer_drop_allowed: Option<bool>,
    #[serde(default)]
    overnight_parking_allowed: Option<bool>,
    #[serde(default)]
    driver_restroom_available: Option<bool>,
    #[serde(default)]
    lumper_required: Option<bool>,
    #[serde(default)]
    scale_on_site: Option<bool>,
    #[serde(default)]
    pallet_exchange_required: Option<bool>,
    #[serde(default)]
    load_locks_required: Option<bool>,
    #[serde(default)]
    straps_required: Option<bool>,
    #[serde(default)]
    ppe_required: Option<bool>,
    #[serde(default)]
    ppe_requirements: Option<String>,
    #[serde(default)]
    truck_route_notes: Option<String>,
    #[serde(default)]
    hazmat_restrictions: Option<String>,
    #[serde(default)]
    reefer_plugin_available: Option<bool>,
    #[serde(default)]
    reefer_plugin_instructions: Option<String>,
    #[serde(default, deserialize_with = "location_default_vec")]
    setup_blockers: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationGeofence {
    #[serde(default)]
    location_id: Option<String>,
    #[serde(default)]
    center_latitude: Option<f64>,
    #[serde(default)]
    center_longitude: Option<f64>,
    #[serde(default)]
    radius_meters: Option<i64>,
    #[serde(default)]
    confidence: Option<f64>,
    #[serde(default)]
    enabled: Option<bool>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationLinkedCustomer {
    id: String,
    name: String,
    #[serde(default)]
    status: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationLinkedCarrier {
    id: String,
    name: String,
    #[serde(default)]
    status: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationDocument {
    id: String,
    file_name: String,
    #[serde(default)]
    document_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationLoadHistory {
    id: String,
    #[serde(default)]
    reference: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    pickup_at: Option<String>,
    #[serde(default)]
    delivery_at: Option<String>,
    #[serde(default)]
    completed_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationActivityRecord {
    id: String,
    #[serde(default)]
    event_type: Option<String>,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[allow(dead_code)]
struct LocationFieldChangeHistoryRecord {
    field_name: String,
    #[serde(default)]
    previous_value: Option<String>,
    #[serde(default)]
    new_value: Option<String>,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    value_redacted: bool,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    idempotency_key: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct LocationDetailPermissions {
    #[serde(default)]
    can_update: Option<bool>,
    #[serde(default)]
    can_manage_contacts: Option<bool>,
    #[serde(default)]
    can_manage_hours: Option<bool>,
    #[serde(default)]
    can_manage_appointments: Option<bool>,
    #[serde(default)]
    can_manage_access: Option<bool>,
    #[serde(default)]
    can_manage_geofence: Option<bool>,
    #[serde(default)]
    can_export: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct LocationSectionLimits {
    #[serde(default)]
    contacts: Option<usize>,
    #[serde(default)]
    customers: Option<usize>,
    #[serde(default)]
    carriers: Option<usize>,
    #[serde(default)]
    load_history: Option<usize>,
    #[serde(default)]
    open_loads: Option<usize>,
    #[serde(default)]
    documents: Option<usize>,
    #[serde(default)]
    audit_summary: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
struct LocationApiError {
    error: String,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    retryable: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LocationSessionResponse {
    user: Option<LocationSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LocationSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum LocationShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct LocationFilters {
    q: String,
    location_type: String,
    status: String,
    state: String,
    region: String,
    customer: String,
    carrier: String,
    appointment_required: String,
    missing_hours: bool,
    missing_geocode: bool,
    geofence_missing: bool,
    blocked: bool,
    needs_review: bool,
    owner: String,
    risk: String,
    selected_id: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[component]
pub fn LocationsPage() -> impl IntoView {
    let navigate = use_navigate();
    let locations = create_rw_signal(Vec::<LocationRow>::new());
    let state = create_rw_signal(LocationShellState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());
    let location_refresh_tick = create_rw_signal(0_u64);
    let query = use_query_map();
    let query_for_filters = query.clone();
    let filters = create_memo(move |_| {
        location_filters_from_query(&query_for_filters.get().to_query_string())
    });

    create_effect(move |_| {
        let _ = location_refresh_tick.get();
        state.set(LocationShellState::Loading);
        locations.set(Vec::new());
        let route = location_list_route(&filters.get());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(LocationShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<LocationListResponse>().await {
                        Ok(payload) if payload.locations.is_empty() => {
                            locations.try_set(payload.locations);
                            state.try_set(LocationShellState::Empty);
                        }
                        Ok(payload) => {
                            locations.try_set(payload.locations);
                            state.try_set(LocationShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(LocationShellState::Error(
                                "Locations unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    let api_error = response.json::<LocationApiError>().await.ok();
                    state.try_set(LocationShellState::Error(location_list_error_message(
                        status,
                        api_error.as_ref(),
                    )));
                }
                Err(_) => {
                    state.try_set(LocationShellState::Error(location_list_error_message(
                        0, None,
                    )));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<LocationSessionResponse>().await {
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

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-network-route">
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Locations"</h1>
                </div>
                <div class="header-actions" aria-label="Location command bar">
                    <button
                        class="secondary-action"
                        type="button"
                        disabled=move || !location_can_read(&permissions.get())
                        aria-disabled=move || (!location_can_read(&permissions.get())).to_string()
                        on:click=move |_| {
                            if location_can_read(&permissions.get_untracked()) {
                                location_refresh_tick.update(|tick| *tick += 1);
                            }
                        }
                    >
                        "Refresh"
                    </button>
                    <button
                        class="secondary-action"
                        type="button"
                        disabled=move || !location_can_export(&permissions.get())
                        aria-disabled=move || (!location_can_export(&permissions.get())).to_string()
                        on:click=move |_| {
                            if location_can_export(&permissions.get_untracked()) {
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().assign(&location_export_route(&filters.get_untracked()));
                                }
                            }
                        }
                    >
                        "Export"
                    </button>
                    <button
                        class="primary-action"
                        type="button"
                        disabled=move || !location_can_create(&permissions.get())
                        aria-disabled=move || (!location_can_create(&permissions.get())).to_string()
                        on:click={
                            let navigate = navigate.clone();
                            move |_| {
                                if location_can_create(&permissions.get_untracked()) {
                                    navigate("/locations/new", Default::default());
                                }
                            }
                        }
                    >
                        "New Location"
                    </button>
                </div>
            </header>
            <p class="location-browser-support-notice" role="status">
                "Use a current supported browser for the Locations workspace."
            </p>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Location sections">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button
                                type="button"
                                class:active=move || index == 0
                                disabled=move || !location_tab_allowed(*tab, &permissions.get())
                                aria-disabled=move || (!location_tab_allowed(*tab, &permissions.get())).to_string()
                            >
                                {*tab}
                            </button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>"Location Directory"</h2>
                        <div class="grid-tools">
                            <button
                                type="button"
                                disabled=move || !location_can_read(&permissions.get())
                                aria-disabled=move || (!location_can_read(&permissions.get())).to_string()
                            >
                                "Columns"
                            </button>
                            <button
                                type="button"
                                disabled=move || !location_can_export(&permissions.get())
                                aria-disabled=move || (!location_can_export(&permissions.get())).to_string()
                                on:click=move |_| {
                                    if location_can_export(&permissions.get_untracked()) {
                                        if let Some(window) = web_sys::window() {
                                            let _ = window.location().assign(&location_export_route(&filters.get_untracked()));
                                        }
                                    }
                                }
                            >
                                "Export"
                            </button>
                        </div>
                    </div>
                    <fieldset
                        class="filter-bar"
                        aria-label="Location filters"
                        disabled=move || !location_can_read(&permissions.get())
                    >
                        <label>
                            <span>"Search"</span>
                            <input
                                type="search"
                                placeholder="Search locations"
                                prop:value=move || filters.get().q
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "q", &value), Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Type"</span>
                            <select
                                prop:value=move || filters.get().location_type
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "type", &value), Default::default());
                                    }
                                }
                            >
                                {LOCATION_TYPE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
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
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "status", &value), Default::default());
                                    }
                                }
                            >
                                {LOCATION_STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"State"</span>
                            <input
                                type="search"
                                placeholder="State"
                                prop:value=move || filters.get().state
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "state", &value), Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Region"</span>
                            <input
                                type="search"
                                placeholder="Region"
                                prop:value=move || filters.get().region
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "region", &value), Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Customer"</span>
                            <input
                                type="search"
                                placeholder="Customer"
                                prop:value=move || filters.get().customer
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "customer", &value), Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Carrier"</span>
                            <input
                                type="search"
                                placeholder="Carrier"
                                prop:value=move || filters.get().carrier
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "carrier", &value), Default::default());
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
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "appointment_required", &value), Default::default());
                                    }
                                }
                            >
                                {LOCATION_APPOINTMENT_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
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
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "owner", &value), Default::default());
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
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "risk", &value), Default::default());
                                    }
                                }
                            />
                        </label>
                    </fieldset>
                    <fieldset
                        class="filter-bar"
                        aria-label="Location flag filters"
                        disabled=move || !location_can_read(&permissions.get())
                    >
                        {LOCATION_FLAG_FILTERS.iter().map(|(key, label)| {
                            let query = query.clone();
                            let navigate = navigate.clone();
                            view! {
                                <label class="inline-check">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || location_filter_flag(&filters.get(), key)
                                        on:change=move |event| {
                                            let value = if event_target_checked(&event) { "true" } else { "" };
                                            navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), key, value), Default::default());
                                        }
                                    />
                                    <span>{*label}</span>
                                </label>
                            }
                        }).collect_view()}
                    </fieldset>
                    <fieldset
                        class="filter-bar"
                        aria-label="Location sorting and pagination"
                        disabled=move || !location_can_read(&permissions.get())
                    >
                        <label>
                            <span>"Sort"</span>
                            <select
                                prop:value=move || filters.get().sort
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value), Default::default());
                                    }
                                }
                            >
                                {LOCATION_SORT_OPTIONS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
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
                                        navigate(&location_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value), Default::default());
                                    }
                                }
                            >
                                {LOCATION_PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                            </select>
                        </label>
                        <button
                            type="button"
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let current = location_filters_from_query(&query.get_untracked().to_query_string());
                                    navigate(&location_pagination_url(&query.get_untracked().to_query_string(), location_previous_cursor(&current)), Default::default());
                                }
                            }
                        >
                            "Previous"
                        </button>
                        <button
                            type="button"
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let current = location_filters_from_query(&query.get_untracked().to_query_string());
                                    navigate(&location_pagination_url(&query.get_untracked().to_query_string(), location_next_cursor(&current)), Default::default());
                                }
                            }
                        >
                            "Next"
                        </button>
                    </fieldset>
                    <div class="table-wrap" role="region" aria-label="Locations directory table" tabindex="0">
                        {move || {
                            let selected_id = query
                                .get()
                                .get("selected_id")
                                .cloned()
                                .unwrap_or_default();
                            location_shell_body(
                                state.get(),
                                location_page_rows(&location_visible_rows(&locations.get(), &filters.get()), &filters.get()),
                                selected_id,
                            )
                        }}
                    </div>
                </section>

                <aside class="preview-panel" aria-label="Location inspector">
                    {move || {
                        let selected = selected_location_row(&locations.get(), &filters.get().selected_id);
                        location_inspector_panel(selected.as_ref(), &permissions.get())
                    }}
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn LocationDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let location_id = create_memo(move |_| {
        params
            .get()
            .get("location_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<LocationDetailResponse>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = location_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/locations/{id}")).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<LocationDetailResponse>().await {
                        Ok(record) => detail.set(Some(record)),
                        Err(_) => error.set(Some("Location unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let api_error = response.json::<LocationApiError>().await.ok();
                        error.set(Some(detail_error_message_with_api_error(
                            status,
                            "Location",
                            api_error.as_ref(),
                        )));
                    }
                }
                Err(_) => error.set(Some("Location unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || detail.get().map(|record| record.location.name).unwrap_or_else(|| "Location".to_string())}</h1>
                </div>
                <button class="primary-action" type="button">"Plan Stop"</button>
            </header>
            <nav class="detail-subnav" aria-label="Location sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Loads"</a>
                <a href="#">"Contacts"</a>
                <a href="#">"Hours"</a>
                <a href="#">"Notes"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Location Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("City".to_string(), optional_value(record.location.city)),
                        ("State".to_string(), optional_value(record.location.state)),
                        ("Postal".to_string(), optional_value(record.location.postal_code)),
                        ("Country".to_string(), record.location.country),
                        ("Updated".to_string(), compact_date(&record.location.updated_at)),
                        ("Change History".to_string(), location_field_change_history_summary(&record.field_change_history)),
                        ("ID".to_string(), record.location.id),
                    ]),
                )}
            </section>
        </section>
    }
}

fn detail_error_message(status: u16, label: &str) -> String {
    detail_error_message_with_api_error(status, label, None)
}

fn detail_error_message_with_api_error(
    status: u16,
    label: &str,
    error: Option<&LocationApiError>,
) -> String {
    let message = if let Some(message) =
        error.and_then(|error| location_validation_error_message(&error.error))
    {
        message.to_string()
    } else if status == 404 || error.map(|error| error.error.as_str()) == Some("not_found") {
        format!("{label} not found")
    } else {
        format!("{label} unavailable")
    };

    location_error_with_reference(message, error)
}

fn location_list_error_message(status: u16, error: Option<&LocationApiError>) -> String {
    let message = if let Some(message) =
        error.and_then(|error| location_validation_error_message(&error.error))
    {
        message.to_string()
    } else if status == 404 || error.map(|error| error.error.as_str()) == Some("not_found") {
        "Locations not found.".to_string()
    } else if status == 401 || status == 403 {
        "Location access denied.".to_string()
    } else {
        "Locations unavailable.".to_string()
    };

    location_error_with_reference(message, error)
}

fn location_validation_error_message(code: &str) -> Option<&'static str> {
    LOCATION_VALIDATION_ERROR_MESSAGES
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map(|(_, message)| *message)
}

fn location_error_with_reference(message: String, error: Option<&LocationApiError>) -> String {
    if let Some(correlation_id) = error.and_then(|error| {
        error
            .correlation_id
            .as_deref()
            .map(str::trim)
            .filter(|value| location_safe_error_reference(value))
    }) {
        format!("{message} Ref {correlation_id}")
    } else {
        message
    }
}

fn location_safe_error_reference(value: &str) -> bool {
    let lowered = value.to_ascii_lowercase();
    !value.is_empty()
        && value.chars().count() <= 128
        && !lowered.contains("password")
        && !lowered.contains("secret")
        && !lowered.contains("token")
        && !lowered.contains("authorization")
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_or(value: Option<String>, fallback: &str) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn compact_parts(parts: impl IntoIterator<Item = Option<String>>) -> String {
    let value = parts
        .into_iter()
        .flatten()
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" | ");

    if value.is_empty() {
        "-".to_string()
    } else {
        value
    }
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn location_shell_body(
    state: LocationShellState,
    locations: Vec<LocationRow>,
    selected_id: String,
) -> View {
    match state {
        LocationShellState::Loading => {
            view! { <div class="preview-message">"Loading locations."</div> }.into_view()
        }
        LocationShellState::PermissionDenied => {
            view! { <div class="search-alert">"Location access denied."</div> }.into_view()
        }
        LocationShellState::Error(message) => {
            view! { <div class="search-alert">{message}</div> }.into_view()
        }
        LocationShellState::Empty => {
            view! { <div class="preview-message">"No locations returned."</div> }.into_view()
        }
        LocationShellState::Ready => view! {
            <table class="data-table" role="grid" aria-label="Locations directory">
                <thead>
                    <tr>
                        {COLUMNS.iter().map(|column| view! { <th scope="col">{*column}</th> }).collect_view()}
                    </tr>
                </thead>
                <tbody>
                    {locations.into_iter().map(|location| {
                        let is_selected = location.id == selected_id;
                        let href = location_selected_url(&location.id);
                        let mut cells = location_directory_cells(&location);
                        let name = cells.remove(0);

                        view! {
                            <tr
                                class:active-row=is_selected
                                aria-selected=is_selected.to_string()
                                tabindex="0"
                                aria-label=format!("Location row {}", location.name)
                            >
                                <td><a href=href>{name}</a></td>
                                {cells.into_iter().map(|cell| view! { <td>{cell}</td> }).collect_view()}
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        }
        .into_view(),
    }
}

fn location_directory_cells(location: &LocationRow) -> Vec<String> {
    vec![
        location.name.clone(),
        optional_value(location.location_type.clone()),
        optional_value(location.status.clone()),
        optional_value(location.address.clone()),
        optional_value(location.city.clone()),
        optional_value(location.state.clone()),
        optional_value(location.postal_code.clone()),
        optional_value(location.timezone.clone()),
        optional_value(location.primary_contact.clone()),
        optional_value(location.linked_customer.clone()),
        optional_value(location.linked_carrier.clone()),
        match location.appointment_required {
            Some(true) => "Required".to_string(),
            Some(false) => "Not required".to_string(),
            None => "-".to_string(),
        },
        optional_value(location.hours_status.clone()),
        optional_value(location.dock_restrictions.clone()),
        optional_value(location.geofence_status.clone()),
        optional_value(location.last_load.clone()),
        location
            .open_loads
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        optional_value(location.risk_flags.clone()),
        optional_value(location.owner.clone()),
    ]
}

fn location_selected_url(id: &str) -> String {
    format!("/locations?selected_id={}", location_url_component(id))
}

fn selected_location_row(rows: &[LocationRow], selected_id: &str) -> Option<LocationRow> {
    let selected_id = selected_id.trim();
    if selected_id.is_empty() {
        return rows.first().cloned();
    }

    rows.iter().find(|row| row.id == selected_id).cloned()
}

fn location_inspector_panel(selected: Option<&LocationRow>, permissions: &[String]) -> View {
    if let Some(location) = selected {
        view! {
            <div class="preview-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>{location.name.clone()}</h2>
            </div>
            <div class="inspector-sections" data-scroll-preserve="locations-inspector">
                {location_inspector_sections(location, permissions).into_iter().map(|section| {
                    let section_id = format!("location-inspector-{}", section.title.to_ascii_lowercase().replace(' ', "-"));
                    view! {
                        <section id=section_id class="inspector-section" tabindex="0">
                            <h3>{section.title}</h3>
                            <dl class="inspector-list">
                                {section.rows.into_iter().map(|(label, value)| view! {
                                    <div>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </div>
                                }).collect_view()}
                            </dl>
                            {(!section.links.is_empty()).then(|| view! {
                                <div class="related-links">
                                    {section.links.into_iter().map(|(label, href)| view! {
                                        <a href=href>{label}</a>
                                    }).collect_view()}
                                </div>
                            })}
                        </section>
                    }
                }).collect_view()}
            </div>
        }
        .into_view()
    } else {
        view! {
            <div class="preview-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>"Location profile"</h2>
            </div>
            <div class="preview-message">"No location selected."</div>
        }
        .into_view()
    }
}

fn location_profile_rows(location: &LocationRow, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        ("Facility".to_string(), location.name.clone()),
        (
            "Legal/entity".to_string(),
            optional_value(location.legal_name.clone()),
        ),
        (
            "Type".to_string(),
            optional_value(location.location_type.clone()),
        ),
        (
            "Status".to_string(),
            optional_value(location.status.clone()),
        ),
        ("Address".to_string(), location_profile_address(location)),
        (
            "Timezone".to_string(),
            optional_value(location.timezone.clone()),
        ),
        (
            "Geocode".to_string(),
            optional_value(location.geocode_state.clone()),
        ),
        (
            "Coordinates".to_string(),
            location_precise_coordinates_value(location.precise_coordinates.clone(), permissions),
        ),
        (
            "Geofence radius".to_string(),
            optional_value(location.geofence_radius.clone()),
        ),
        (
            "Primary contact".to_string(),
            optional_value(location.primary_contact.clone()),
        ),
        (
            "After-hours".to_string(),
            optional_value(location.after_hours_contact.clone()),
        ),
        (
            "Customers".to_string(),
            optional_or(
                location.linked_customers.clone(),
                &optional_value(location.linked_customer.clone()),
            ),
        ),
        (
            "Carriers".to_string(),
            optional_or(
                location.linked_carriers.clone(),
                &optional_value(location.linked_carrier.clone()),
            ),
        ),
        ("Owner".to_string(), optional_value(location.owner.clone())),
        (
            "Risk".to_string(),
            optional_value(location.risk_flags.clone()),
        ),
        ("Notes".to_string(), optional_value(location.notes.clone())),
        (
            "Dispatch".to_string(),
            optional_value(location.dispatch_instructions.clone()),
        ),
        (
            "Restricted instructions".to_string(),
            location_restricted_instruction_value(
                location.restricted_instructions.clone(),
                permissions,
            ),
        ),
        (
            "Audit".to_string(),
            optional_or(
                location.audit_summary.clone(),
                &format!("Updated {}", compact_date(&location.updated_at)),
            ),
        ),
    ]
}

fn location_inspector_sections(
    location: &LocationRow,
    permissions: &[String],
) -> Vec<LocationInspectorSection> {
    let links = location_profile_links(location, permissions);
    let link_for = |label: &str| {
        links
            .iter()
            .find(|(candidate, _)| candidate == label)
            .cloned()
            .into_iter()
            .collect::<Vec<_>>()
    };

    vec![
        LocationInspectorSection {
            title: "Profile",
            rows: vec![
                ("Facility".to_string(), location.name.clone()),
                (
                    "Legal/entity".to_string(),
                    optional_value(location.legal_name.clone()),
                ),
                (
                    "Type".to_string(),
                    optional_value(location.location_type.clone()),
                ),
                (
                    "Status".to_string(),
                    optional_value(location.status.clone()),
                ),
                ("Owner".to_string(), optional_value(location.owner.clone())),
                (
                    "Risk".to_string(),
                    optional_value(location.risk_flags.clone()),
                ),
            ],
            links: Vec::new(),
        },
        LocationInspectorSection {
            title: "Address",
            rows: vec![
                ("Address".to_string(), location_profile_address(location)),
                ("City".to_string(), optional_value(location.city.clone())),
                ("State".to_string(), optional_value(location.state.clone())),
                (
                    "Postal".to_string(),
                    optional_value(location.postal_code.clone()),
                ),
                ("Country".to_string(), location.country.clone()),
                (
                    "Timezone".to_string(),
                    optional_value(location.timezone.clone()),
                ),
                (
                    "Geocode".to_string(),
                    optional_value(location.geocode_state.clone()),
                ),
                (
                    "Coordinates".to_string(),
                    location_precise_coordinates_value(
                        location.precise_coordinates.clone(),
                        permissions,
                    ),
                ),
            ],
            links: Vec::new(),
        },
        LocationInspectorSection {
            title: "Contacts",
            rows: vec![
                (
                    "Primary".to_string(),
                    optional_value(location.primary_contact.clone()),
                ),
                (
                    "After-hours".to_string(),
                    optional_value(location.after_hours_contact.clone()),
                ),
            ],
            links: link_for("Contacts"),
        },
        LocationInspectorSection {
            title: "Hours",
            rows: vec![(
                "Status".to_string(),
                optional_value(location.hours_status.clone()),
            )],
            links: link_for("Hours"),
        },
        LocationInspectorSection {
            title: "Calendar",
            rows: vec![(
                "Setup".to_string(),
                optional_or(
                    location.hours_status.clone(),
                    &format!("Updated {}", compact_date(&location.updated_at)),
                ),
            )],
            links: Vec::new(),
        },
        LocationInspectorSection {
            title: "Appointments",
            rows: vec![(
                "Required".to_string(),
                match location.appointment_required {
                    Some(true) => "Required".to_string(),
                    Some(false) => "Not required".to_string(),
                    None => "-".to_string(),
                },
            )],
            links: link_for("Appointments"),
        },
        LocationInspectorSection {
            title: "Access",
            rows: vec![(
                "Dock restrictions".to_string(),
                optional_value(location.dock_restrictions.clone()),
            )],
            links: link_for("Access"),
        },
        LocationInspectorSection {
            title: "Geofence",
            rows: vec![
                (
                    "Status".to_string(),
                    optional_value(location.geofence_status.clone()),
                ),
                (
                    "Radius".to_string(),
                    optional_value(location.geofence_radius.clone()),
                ),
                (
                    "Coordinates".to_string(),
                    location_precise_coordinates_value(
                        location.precise_coordinates.clone(),
                        permissions,
                    ),
                ),
            ],
            links: link_for("Geofence"),
        },
        LocationInspectorSection {
            title: "Loads",
            rows: vec![
                (
                    "Last load".to_string(),
                    optional_value(location.last_load.clone()),
                ),
                (
                    "Open loads".to_string(),
                    location
                        .open_loads
                        .map(|count| count.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                ),
            ],
            links: link_for("Loads"),
        },
        LocationInspectorSection {
            title: "Customers",
            rows: vec![(
                "Linked".to_string(),
                optional_or(
                    location.linked_customers.clone(),
                    &optional_value(location.linked_customer.clone()),
                ),
            )],
            links: link_for("Customers"),
        },
        LocationInspectorSection {
            title: "Carriers",
            rows: vec![(
                "Linked".to_string(),
                optional_or(
                    location.linked_carriers.clone(),
                    &optional_value(location.linked_carrier.clone()),
                ),
            )],
            links: link_for("Carriers"),
        },
        LocationInspectorSection {
            title: "Documents",
            rows: vec![(
                "Route".to_string(),
                format!(
                    "/documents?location={}",
                    location_url_component(&location.name)
                ),
            )],
            links: link_for("Documents"),
        },
        LocationInspectorSection {
            title: "Tasks",
            rows: vec![
                (
                    "Open tasks".to_string(),
                    location
                        .open_task_count
                        .map(|count| count.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                ),
                (
                    "Task route".to_string(),
                    optional_value(location.tasks_route.clone()),
                ),
            ],
            links: link_for("Tasks"),
        },
        LocationInspectorSection {
            title: "Activity",
            rows: vec![
                ("Notes".to_string(), optional_value(location.notes.clone())),
                (
                    "Dispatch".to_string(),
                    optional_value(location.dispatch_instructions.clone()),
                ),
                (
                    "Restricted instructions".to_string(),
                    location_restricted_instruction_value(
                        location.restricted_instructions.clone(),
                        permissions,
                    ),
                ),
            ],
            links: link_for("Restricted"),
        },
        LocationInspectorSection {
            title: "Change History",
            rows: location_field_change_history_rows(&[]),
            links: Vec::new(),
        },
        LocationInspectorSection {
            title: "Audit",
            rows: vec![
                (
                    "Summary".to_string(),
                    optional_or(
                        location.audit_summary.clone(),
                        &format!("Updated {}", compact_date(&location.updated_at)),
                    ),
                ),
                ("Updated".to_string(), compact_date(&location.updated_at)),
            ],
            links: link_for("Audit"),
        },
    ]
}

fn location_field_change_history_rows(
    records: &[LocationFieldChangeHistoryRecord],
) -> Vec<(String, String)> {
    if records.is_empty() {
        return vec![(
            "Change History".to_string(),
            "No field-level location change history".to_string(),
        )];
    }

    records
        .iter()
        .take(8)
        .map(|record| {
            (
                location_field_label(&record.field_name),
                compact_parts([
                    Some(format!(
                        "{} -> {}",
                        location_change_history_value(
                            record.previous_value.as_deref(),
                            record.value_redacted,
                        ),
                        location_change_history_value(
                            record.new_value.as_deref(),
                            record.value_redacted,
                        )
                    )),
                    record.actor.clone(),
                    record.timestamp.clone().map(|value| compact_date(&value)),
                    record.route.clone(),
                    record.reason.clone(),
                ]),
            )
        })
        .collect()
}

fn location_change_history_value(value: Option<&str>, value_redacted: bool) -> String {
    if value_redacted {
        "Restricted".to_string()
    } else {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("Empty")
            .to_string()
    }
}

fn location_field_change_history_summary(records: &[LocationFieldChangeHistoryRecord]) -> String {
    if records.is_empty() {
        "No field-level location change history".to_string()
    } else {
        format!("{} recent field changes", records.len().min(50))
    }
}

fn location_field_label(value: &str) -> String {
    value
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
        .join(" ")
}

fn location_profile_address(location: &LocationRow) -> String {
    let mut parts = Vec::new();
    for value in [
        location.address.as_deref(),
        location.city.as_deref(),
        location.state.as_deref(),
        location.postal_code.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if !value.trim().is_empty() {
            parts.push(value.trim().to_string());
        }
    }

    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(", ")
    }
}

fn location_profile_links(location: &LocationRow, permissions: &[String]) -> Vec<(String, String)> {
    let mut links = vec![
        (
            "Loads".to_string(),
            format!("/loads?location={}", location_url_component(&location.name)),
            location_can_read(permissions),
        ),
        (
            "Documents".to_string(),
            format!(
                "/documents?location={}",
                location_url_component(&location.name)
            ),
            location_can_read(permissions),
        ),
        (
            "Tasks".to_string(),
            format!("/tasks?related_type=location&related={}", location.id),
            location_can_update(permissions),
        ),
        (
            "Customers".to_string(),
            format!(
                "/customers?location={}",
                location_url_component(&location.name)
            ),
            location_can_read(permissions),
        ),
        (
            "Carriers".to_string(),
            format!(
                "/carriers?location={}",
                location_url_component(&location.name)
            ),
            location_can_read(permissions),
        ),
        (
            "Audit".to_string(),
            format!("/locations/{}/audit", location.id),
            location_can_read(permissions),
        ),
        (
            "Contacts".to_string(),
            format!("/locations/{}/contacts", location.id),
            location_can_contact(permissions),
        ),
        (
            "Hours".to_string(),
            format!("/locations/{}/hours", location.id),
            location_can_hours(permissions),
        ),
        (
            "Appointments".to_string(),
            format!("/locations/{}/appointment-rules", location.id),
            location_can_appointment(permissions),
        ),
        (
            "Access".to_string(),
            format!("/locations/{}/access-rules", location.id),
            location_can_access(permissions),
        ),
        (
            "Geofence".to_string(),
            format!("/locations/{}/geofence", location.id),
            location_can_geofence(permissions),
        ),
        (
            "Restricted".to_string(),
            format!("/locations/{}/restricted-instructions", location.id),
            location_can_restricted_instructions(permissions),
        ),
        (
            "Merge".to_string(),
            format!("/locations/{}/duplicate-candidates", location.id),
            location_can_merge(permissions),
        ),
        (
            "Archive".to_string(),
            format!("/locations/{}/archive", location.id),
            location_can_archive(permissions),
        ),
    ];
    links
        .drain(..)
        .filter_map(|(label, href, allowed)| allowed.then_some((label, href)))
        .collect()
}

fn location_precise_coordinates_value(value: Option<String>, permissions: &[String]) -> String {
    if location_can_view_precise_coordinates(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn location_restricted_instruction_value(value: Option<String>, permissions: &[String]) -> String {
    if location_can_view_restricted_instructions(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn location_can_view_precise_coordinates(permissions: &[String]) -> bool {
    location_has_permission(permissions, "locations.coordinates")
        || location_can_geofence(permissions)
}

fn location_can_view_restricted_instructions(permissions: &[String]) -> bool {
    location_has_permission(permissions, "locations.instructions")
        || location_can_restricted_instructions(permissions)
}

fn location_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| {
        let candidate = candidate.trim();
        candidate.eq_ignore_ascii_case(permission)
            || candidate.eq_ignore_ascii_case(LOCATION_PERMISSION_ADMIN)
            || candidate.eq_ignore_ascii_case("search.admin")
    })
}

fn location_can_read(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_READ)
}

fn location_can_create(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_CREATE)
}

fn location_can_update(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_UPDATE)
}

fn location_can_contact(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_CONTACT)
}

fn location_can_hours(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_HOURS)
}

fn location_can_appointment(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_APPOINTMENT)
}

fn location_can_access(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_ACCESS)
}

fn location_can_geofence(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_GEOFENCE)
}

fn location_can_restricted_instructions(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_RESTRICTED_INSTRUCTIONS)
}

fn location_can_export(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_EXPORT)
}

fn location_can_merge(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_MERGE)
}

fn location_can_archive(permissions: &[String]) -> bool {
    location_has_permission(permissions, LOCATION_PERMISSION_ARCHIVE)
}

fn location_tab_allowed(tab: &str, permissions: &[String]) -> bool {
    match tab {
        "Directory" | "Facilities" => location_can_read(permissions),
        "Import" => location_can_create(permissions),
        _ => false,
    }
}

fn location_url_component(value: &str) -> String {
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

fn location_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut pairs = location_query_pairs(query);
    pairs.retain(|(existing, _)| existing != key);
    if !value.trim().is_empty() {
        pairs.push((key.to_string(), value.trim().to_string()));
    }

    if pairs.is_empty() {
        "/locations".to_string()
    } else {
        format!("/locations?{}", location_serialize_query_pairs(&pairs))
    }
}

fn location_filters_from_query(query: &str) -> LocationFilters {
    LocationFilters {
        q: location_query_value(query, "q"),
        location_type: location_query_value(query, "type"),
        status: location_query_value(query, "status"),
        state: location_query_value(query, "state"),
        region: location_query_value(query, "region"),
        customer: location_query_value(query, "customer"),
        carrier: location_query_value(query, "carrier"),
        appointment_required: location_query_value(query, "appointment_required"),
        missing_hours: location_bool_query_value(query, "missing_hours"),
        missing_geocode: location_bool_query_value(query, "missing_geocode"),
        geofence_missing: location_bool_query_value(query, "geofence_missing"),
        blocked: location_bool_query_value(query, "blocked"),
        needs_review: location_bool_query_value(query, "needs_review"),
        owner: location_query_value(query, "owner"),
        risk: location_query_value(query, "risk"),
        selected_id: location_query_value(query, "selected_id"),
        sort: location_sort_token(location_query_value(query, "sort")),
        limit: location_limit_value(query),
        cursor: location_cursor_value(query),
    }
}

fn location_matches_filters(location: &LocationRow, filters: &LocationFilters) -> bool {
    location_search_matches(location, &filters.q)
        && location_filter_matches(location.location_type.as_deref(), &filters.location_type)
        && location_filter_matches(location.status.as_deref(), &filters.status)
        && location_filter_matches(location.state.as_deref(), &filters.state)
        && location_region_matches(location, &filters.region)
        && location_filter_contains(location.linked_customer.as_deref(), &filters.customer)
        && location_filter_contains(location.linked_carrier.as_deref(), &filters.carrier)
        && location_filter_contains(location.owner.as_deref(), &filters.owner)
        && location_filter_contains(location.risk_flags.as_deref(), &filters.risk)
        && location_appointment_matches(
            location.appointment_required,
            &filters.appointment_required,
        )
        && (!filters.missing_hours || location_has_missing_hours(location))
        && (!filters.missing_geocode || location_has_missing_geocode(location))
        && (!filters.geofence_missing || location_has_missing_geofence(location))
        && (!filters.blocked || location_is_blocked(location))
        && (!filters.needs_review || location_needs_review(location))
}

fn location_visible_rows(locations: &[LocationRow], filters: &LocationFilters) -> Vec<LocationRow> {
    let mut rows = locations
        .iter()
        .filter(|location| location_matches_filters(location, filters))
        .cloned()
        .collect::<Vec<_>>();
    location_sort_rows(&mut rows, &filters.sort);
    rows
}

fn location_page_rows(locations: &[LocationRow], filters: &LocationFilters) -> Vec<LocationRow> {
    locations
        .iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .cloned()
        .collect()
}

fn location_filter_flag(filters: &LocationFilters, key: &str) -> bool {
    match key {
        "missing_hours" => filters.missing_hours,
        "missing_geocode" => filters.missing_geocode,
        "geofence_missing" => filters.geofence_missing,
        "blocked" => filters.blocked,
        "needs_review" => filters.needs_review,
        _ => false,
    }
}

fn location_list_route(filters: &LocationFilters) -> String {
    let mut pairs = Vec::new();
    if filters.q.trim().chars().count() >= 2 {
        pairs.push(("q".to_string(), filters.q.trim().to_string()));
    } else {
        pairs.push(("q".to_string(), String::new()));
    }
    for (key, value) in [
        ("type", filters.location_type.as_str()),
        ("status", filters.status.as_str()),
        ("state", filters.state.as_str()),
        ("region", filters.region.as_str()),
        ("customer", filters.customer.as_str()),
        ("carrier", filters.carrier.as_str()),
        (
            "appointment_required",
            filters.appointment_required.as_str(),
        ),
        ("owner", filters.owner.as_str()),
        ("sort", filters.sort.as_str()),
    ] {
        if !value.trim().is_empty() {
            pairs.push((key.to_string(), value.trim().to_string()));
        }
    }
    pairs.push(("limit".to_string(), filters.limit.to_string()));
    if filters.cursor > 0 {
        pairs.push(("cursor".to_string(), filters.cursor.to_string()));
    }
    for (key, value) in [
        ("missing_hours", filters.missing_hours),
        ("missing_geocode", filters.missing_geocode),
        ("geofence_missing", filters.geofence_missing),
        ("blocked", filters.blocked),
        ("needs_review", filters.needs_review),
    ] {
        if value {
            pairs.push((key.to_string(), "true".to_string()));
        }
    }

    format!("/api/locations?{}", location_serialize_query_pairs(&pairs))
}

fn location_export_route(filters: &LocationFilters) -> String {
    let mut pairs = Vec::new();
    if filters.q.trim().chars().count() >= 2 {
        pairs.push(("q".to_string(), filters.q.trim().to_string()));
    }
    for (key, value) in [
        ("location_type", filters.location_type.as_str()),
        ("status", filters.status.as_str()),
        ("state", filters.state.as_str()),
        ("owner", filters.owner.as_str()),
    ] {
        if !value.trim().is_empty() {
            pairs.push((key.to_string(), value.trim().to_string()));
        }
    }
    pairs.push(("limit".to_string(), filters.limit.min(5000).to_string()));

    format!(
        "/api/locations/export?{}",
        location_serialize_query_pairs(&pairs)
    )
}

fn location_sort_rows(rows: &mut [LocationRow], sort: &str) {
    let descending = sort.ends_with("_desc");
    rows.sort_by(|left, right| {
        let ordering = location_sort_value(left, sort).cmp(&location_sort_value(right, sort));
        let ordering = if descending {
            ordering.reverse()
        } else {
            ordering
        };
        ordering.then_with(|| left.id.cmp(&right.id))
    });
}

fn location_sort_value(location: &LocationRow, sort: &str) -> String {
    match sort.trim_end_matches("_asc").trim_end_matches("_desc") {
        "name" => location.name.clone(),
        "type" => location.location_type.clone().unwrap_or_default(),
        "status" => location.status.clone().unwrap_or_default(),
        "city" => location.city.clone().unwrap_or_default(),
        "state" => location.state.clone().unwrap_or_default(),
        "timezone" => location.timezone.clone().unwrap_or_default(),
        "last_load" => location.last_load.clone().unwrap_or_default(),
        "open_loads" => location
            .open_loads
            .map(|count| format!("{count:020}"))
            .unwrap_or_default(),
        "owner" => location.owner.clone().unwrap_or_default(),
        "risk" => location.risk_flags.clone().unwrap_or_default(),
        "updated" => location.updated_at.clone(),
        _ => location.name.clone(),
    }
    .to_ascii_lowercase()
}

fn location_sort_token(value: String) -> String {
    match value.trim() {
        "name_asc" | "name_desc" | "type_asc" | "type_desc" | "status_asc" | "status_desc"
        | "city_asc" | "city_desc" | "state_asc" | "state_desc" | "timezone_asc"
        | "timezone_desc" | "last_load_asc" | "last_load_desc" | "open_loads_asc"
        | "open_loads_desc" | "owner_asc" | "owner_desc" | "risk_asc" | "risk_desc"
        | "updated_asc" | "updated_desc" => value.trim().to_string(),
        _ => "name_asc".to_string(),
    }
}

fn location_limit_value(query: &str) -> usize {
    let parsed = location_query_value(query, "limit")
        .parse::<usize>()
        .unwrap_or(25)
        .clamp(1, 100);
    LOCATION_PAGE_LIMITS
        .iter()
        .copied()
        .find(|limit| *limit == parsed)
        .unwrap_or(if parsed == 100 { 100 } else { 25 })
}

fn location_cursor_value(query: &str) -> usize {
    location_query_value(query, "cursor")
        .parse::<usize>()
        .unwrap_or_default()
        .min(10_000)
}

fn location_previous_cursor(filters: &LocationFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn location_next_cursor(filters: &LocationFilters) -> usize {
    (filters.cursor + filters.limit).min(10_000)
}

fn location_pagination_url(query: &str, cursor: usize) -> String {
    location_filter_url_with(query, "cursor", &cursor.to_string())
}

fn location_filter_matches(value: Option<&str>, filter: &str) -> bool {
    filter.trim().is_empty()
        || value
            .map(|value| value.eq_ignore_ascii_case(filter.trim()))
            .unwrap_or(false)
}

fn location_filter_contains(value: Option<&str>, filter: &str) -> bool {
    let filter = filter.trim();
    filter.is_empty()
        || value
            .map(|value| location_filter_text_contains(value, filter))
            .unwrap_or(false)
}

fn location_search_matches(location: &LocationRow, filter: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() {
        return true;
    }

    [
        Some(location.name.as_str()),
        location.location_type.as_deref(),
        location.status.as_deref(),
        location.address.as_deref(),
        location.city.as_deref(),
        location.state.as_deref(),
        location.postal_code.as_deref(),
        Some(location.country.as_str()),
        location.timezone.as_deref(),
        location.primary_contact.as_deref(),
        location.linked_customer.as_deref(),
        location.linked_carrier.as_deref(),
        location.owner.as_deref(),
        location.risk_flags.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| location_filter_text_contains(value, filter))
}

fn location_appointment_matches(value: Option<bool>, filter: &str) -> bool {
    match filter.trim() {
        "" => true,
        "required" => value == Some(true),
        "not_required" => value == Some(false),
        _ => true,
    }
}

fn location_has_missing_hours(location: &LocationRow) -> bool {
    location
        .hours_status
        .as_deref()
        .map(|value| value.trim().is_empty() || location_filter_text_contains(value, "missing"))
        .unwrap_or(true)
}

fn location_has_missing_geocode(location: &LocationRow) -> bool {
    location
        .risk_flags
        .as_deref()
        .map(|value| location_filter_text_contains(value, "missing geocode"))
        .unwrap_or(false)
}

fn location_has_missing_geofence(location: &LocationRow) -> bool {
    location
        .geofence_status
        .as_deref()
        .map(|value| value.trim().is_empty() || location_filter_text_contains(value, "missing"))
        .unwrap_or(true)
}

fn location_is_blocked(location: &LocationRow) -> bool {
    location_filter_contains(location.status.as_deref(), "blocked")
        || location_filter_contains(location.risk_flags.as_deref(), "blocked")
}

fn location_needs_review(location: &LocationRow) -> bool {
    location_filter_contains(location.status.as_deref(), "needs_review")
        || location_filter_contains(location.status.as_deref(), "needs review")
        || location_filter_contains(location.risk_flags.as_deref(), "needs review")
}

fn location_region_matches(location: &LocationRow, filter: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() {
        return true;
    }

    location_filter_contains(location.city.as_deref(), filter)
        || location_filter_contains(location.state.as_deref(), filter)
        || location_filter_contains(location.address.as_deref(), filter)
        || location_state_region(location.state.as_deref())
            .map(|region| location_filter_text_contains(region, filter))
            .unwrap_or(false)
}

fn location_state_region(state: Option<&str>) -> Option<&'static str> {
    match state?.trim().to_ascii_uppercase().as_str() {
        "AL" | "AR" | "FL" | "GA" | "LA" | "MS" | "NC" | "SC" | "TN" | "TX" => Some("South"),
        "CT" | "DC" | "DE" | "MA" | "MD" | "ME" | "NH" | "NJ" | "NY" | "PA" | "RI" | "VA"
        | "VT" | "WV" => Some("Northeast"),
        "IA" | "IL" | "IN" | "KS" | "MI" | "MN" | "MO" | "ND" | "NE" | "OH" | "SD" | "WI" => {
            Some("Midwest")
        }
        "AK" | "AZ" | "CA" | "CO" | "HI" | "ID" | "MT" | "NM" | "NV" | "OR" | "UT" | "WA"
        | "WY" => Some("West"),
        _ => None,
    }
}

fn location_filter_text_contains(value: &str, filter: &str) -> bool {
    let value = value.to_ascii_lowercase();
    let filter = filter.trim().to_ascii_lowercase();
    value.contains(&filter) || value.replace(' ', "_").contains(&filter)
}

fn location_query_pairs(query: &str) -> Vec<(String, String)> {
    query
        .trim_start_matches('?')
        .split('&')
        .filter(|part| !part.is_empty())
        .filter_map(|part| {
            let mut pieces = part.splitn(2, '=');
            let key = pieces.next()?.trim();
            if key.is_empty() {
                return None;
            }
            Some((
                key.to_string(),
                pieces.next().unwrap_or_default().to_string(),
            ))
        })
        .collect()
}

fn location_query_value(query: &str, key: &str) -> String {
    location_query_pairs(query)
        .into_iter()
        .find(|(existing, _)| existing == key)
        .map(|(_, value)| value.replace('+', " "))
        .unwrap_or_default()
}

fn location_mutation_headers(idempotency_key: &str) -> [(&'static str, String); 2] {
    [
        (LOCATION_CSRF_HEADER, LOCATION_CSRF_TOKEN.to_string()),
        (
            LOCATION_IDEMPOTENCY_HEADER,
            idempotency_key.trim().to_string(),
        ),
    ]
}

fn location_bool_query_value(query: &str, key: &str) -> bool {
    matches!(
        location_query_value(query, key).trim(),
        "true" | "1" | "yes" | "on"
    )
}

fn location_serialize_query_pairs(pairs: &[(String, String)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                location_url_component(key),
                location_url_component(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn detail_panel(
    loading: bool,
    error: Option<String>,
    rows: Option<Vec<(String, String)>>,
) -> impl IntoView {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(rows) = rows {
        view! { <dl class="inspector-list">{rows.into_iter().map(|(label, value)| view! { <div><dt>{label}</dt><dd>{value}</dd></div> }).collect_view()}</dl> }.into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("locations.rs");
        let demo_marker = ["De", "mo"].concat();
        let sample_marker = ["Sam", "ple"].concat();

        assert_eq!(LOCATION_LIST_ROUTE, "/api/locations?q=&limit=25");
        assert!(source.contains("No locations returned."));
        assert!(!source.contains(&demo_marker));
        assert!(!source.contains(&sample_marker));
    }

    #[test]
    fn location_mutation_header_contract_sends_csrf_and_idempotency() {
        let headers = location_mutation_headers(" location-key-123 ");

        assert_eq!(LOCATION_CSRF_HEADER, "x-sabertms-csrf");
        assert_eq!(LOCATION_CSRF_TOKEN, "locations.v1");
        assert_eq!(LOCATION_IDEMPOTENCY_HEADER, "idempotency-key");
        assert_eq!(
            headers,
            [
                ("x-sabertms-csrf", "locations.v1".to_string()),
                ("idempotency-key", "location-key-123".to_string()),
            ]
        );
    }

    #[test]
    fn locations_shell_covers_required_states() {
        let source = include_str!("locations.rs");

        assert!(source.contains("LocationShellState::Loading"));
        assert!(source.contains("LocationShellState::Empty"));
        assert!(source.contains("LocationShellState::Error"));
        assert!(source.contains("LocationShellState::PermissionDenied"));
    }

    #[test]
    fn location_command_bar_exposes_required_controls_and_permission_gates() {
        let source = include_str!("locations.rs");

        for expected in [
            "aria-label=\"Location command bar\"",
            "\"Search\"",
            "\"Type\"",
            "\"Status\"",
            "\"State\"",
            "\"Region\"",
            "\"Customer\"",
            "\"Carrier\"",
            "\"Appointment\"",
            "\"Owner\"",
            "\"Risk\"",
            "\"Sort\"",
            "\"Refresh\"",
            "\"Export\"",
            "\"New Location\"",
            "missing_hours",
            "missing_geocode",
            "geofence_missing",
            "disabled=move || !location_can_read(&permissions.get())",
            "disabled=move || !location_can_export(&permissions.get())",
            "disabled=move || !location_can_create(&permissions.get())",
        ] {
            assert!(
                source.contains(expected),
                "missing location command bar contract {expected}"
            );
        }
    }

    #[test]
    fn location_api_types_deserialize_list_and_detail_contracts() {
        let list: LocationListResponse = serde_json::from_str(
            r#"{
                "locations": [
                    {
                        "id": "location-1",
                        "name": "Dallas Cold Dock",
                        "location_type": "shipper",
                        "status": "active",
                        "address": "100 Cold Way",
                        "city": "Dallas",
                        "state": "TX",
                        "postal_code": "75201",
                        "country": "US",
                        "timezone": "America/Chicago",
                        "primary_contact": null,
                        "linked_customer": "Acme Foods",
                        "linked_carrier": null,
                        "appointment_required": true,
                        "hours_status": "Current",
                        "dock_restrictions": "53 ft only",
                        "geofence_status": "Enabled",
                        "last_load": "SBR-1001",
                        "open_loads": 4,
                        "risk_flags": "Missing after-hours",
                        "owner": "ops@saber.test",
                        "geocode_state": "low confidence",
                        "open_task_count": 2,
                        "tasks_route": "/api/locations/location-1/tasks",
                        "updated_at": "2026-05-28T12:00:00Z",
                        "can_update": true,
                        "can_manage_contacts": true,
                        "can_manage_hours": false,
                        "can_manage_appointments": true,
                        "can_manage_access": false,
                        "can_manage_geofence": true,
                        "can_export": true
                    }
                ],
                "next_cursor": 25,
                "limit": 25,
                "cursor": 0,
                "sort": "updated_desc",
                "filters": { "status": "active" }
            }"#,
        )
        .expect("location list response should deserialize");

        assert_eq!(list.locations.len(), 1);
        assert_eq!(list.next_cursor, Some(25));
        assert_eq!(list.limit, Some(25));
        assert_eq!(list.locations[0].primary_contact, None);
        assert_eq!(list.locations[0].can_update, Some(true));
        assert_eq!(list.locations[0].open_task_count, Some(2));

        let detail: LocationDetailResponse = serde_json::from_str(
            r#"{
                "location": {
                    "id": "location-1",
                    "name": "Dallas Cold Dock",
                    "location_type": "shipper",
                    "status": "active",
                    "address": "100 Cold Way",
                    "city": "Dallas",
                    "state": "TX",
                    "postal_code": "75201",
                    "country": "US",
                    "timezone": "America/Chicago",
                    "created_at": "2026-05-01T12:00:00Z",
                    "updated_at": "2026-05-28T12:00:00Z"
                },
                "geocode": {
                    "latitude": null,
                    "longitude": null,
                    "coordinates_restricted": true,
                    "geocode_state": "low confidence"
                },
                "contacts": [
                    {
                        "id": "contact-1",
                        "location_id": "location-1",
                        "name": "Dock desk",
                        "email": null,
                        "phone": "555-0100",
                        "role": "shipping",
                        "is_primary": true,
                        "created_at": "2026-05-01T12:00:00Z",
                        "updated_at": "2026-05-02T12:00:00Z"
                    }
                ],
                "hours": {
                    "timezone": "America/Chicago",
                    "weekly_hours": [{ "day": "monday", "open": "08:00", "close": "17:00" }],
                    "exceptions": null,
                    "updated_at": "2026-05-28T12:00:00Z"
                },
                "calendar": {
                    "timezone": "America/Chicago",
                    "holidays": null,
                    "temporary_closures": [],
                    "blackout_dates": null,
                    "special_operating_windows": null,
                    "updated_at": "2026-05-28T12:00:00Z"
                },
                "appointment_rules": {
                    "appointment_required": true,
                    "fcfs_allowed": false,
                    "appointment_method": "portal",
                    "scheduling_lead_time_hours": 24,
                    "credentials_reference": null,
                    "credentials_reference_present": true,
                    "setup_blockers": null
                },
                "access_rules": {
                    "dock_count": 12,
                    "trailer_drop_allowed": true,
                    "overnight_parking_allowed": false,
                    "ppe_required": true,
                    "ppe_requirements": "Vest",
                    "setup_blockers": null
                },
                "geofence": {
                    "location_id": "location-1",
                    "center_latitude": 32.7767,
                    "center_longitude": -96.797,
                    "radius_meters": 500,
                    "confidence": 0.91,
                    "enabled": true,
                    "source": "operator",
                    "updated_at": "2026-05-28T12:00:00Z"
                },
                "customers": [{ "id": "customer-1", "name": "Acme Foods", "status": "active" }],
                "carriers": [{ "id": "carrier-1", "name": "Blue Line", "status": "active" }],
                "load_history": [{ "id": "load-1", "reference": "SBR-1001", "status": "delivered", "completed_at": null }],
                "open_loads": null,
                "documents": [{ "id": "doc-1", "file_name": "dock.pdf", "document_type": "facility", "status": "ready", "updated_at": "2026-05-28T12:00:00Z" }],
                "risk_summary": ["Missing after-hours"],
                "data_quality": null,
                "audit_summary": [{ "id": "audit-1", "event_type": "location_update", "actor": "ops@saber.test", "created_at": "2026-05-28T12:00:00Z" }],
                "permissions": { "can_update": true, "can_export": true },
                "section_limits": { "contacts": 25, "documents": 25 }
            }"#,
        )
        .expect("location detail response should deserialize");

        assert_eq!(detail.location.name, "Dallas Cold Dock");
        assert_eq!(detail.contacts.len(), 1);
        assert_eq!(detail.hours.as_ref().unwrap().weekly_hours.len(), 1);
        assert!(detail.calendar.as_ref().unwrap().holidays.is_empty());
        assert!(detail
            .appointment_rules
            .as_ref()
            .unwrap()
            .setup_blockers
            .is_empty());
        assert!(detail.open_loads.is_empty());
        assert!(detail.activity.is_empty());
        assert_eq!(detail.customers[0].name, "Acme Foods");
        assert_eq!(detail.carriers[0].name, "Blue Line");
        assert_eq!(detail.documents[0].file_name, "dock.pdf");
        assert_eq!(detail.permissions.can_export, Some(true));
    }

    #[test]
    fn location_api_error_deserializes_nullable_operator_fields() {
        let error: LocationApiError = serde_json::from_str(
            r#"{
                "error": "location_detail_query_failed",
                "message": null,
                "correlation_id": "corr-123",
                "retryable": false
            }"#,
        )
        .expect("location api error should deserialize");

        assert_eq!(error.error, "location_detail_query_failed");
        assert_eq!(error.message, None);
        assert_eq!(error.correlation_id, Some("corr-123".to_string()));
        assert_eq!(error.retryable, Some(false));
    }

    #[test]
    fn location_directory_cells_map_all_required_columns() {
        let location = LocationRow {
            id: "location-1".to_string(),
            name: "Dallas Cold Dock".to_string(),
            location_type: Some("Warehouse".to_string()),
            status: Some("active".to_string()),
            address: Some("100 Cold Way".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            updated_at: "2026-05-28T12:00:00Z".to_string(),
            timezone: Some("America/Chicago".to_string()),
            primary_contact: Some("Dock desk".to_string()),
            linked_customer: Some("Acme Foods".to_string()),
            linked_carrier: Some("Blue Line".to_string()),
            appointment_required: Some(true),
            hours_status: Some("Current".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            geofence_status: Some("Enabled".to_string()),
            last_load: Some("SBR-1001".to_string()),
            open_loads: Some(4),
            risk_flags: Some("Missing after-hours".to_string()),
            owner: Some("ops@saber.test".to_string()),
            legal_name: None,
            geocode_state: None,
            geofence_radius: None,
            after_hours_contact: None,
            linked_customers: None,
            linked_carriers: None,
            notes: None,
            dispatch_instructions: None,
            restricted_instructions: None,
            precise_coordinates: None,
            audit_summary: None,
            open_task_count: None,
            tasks_route: None,
            can_update: None,
            can_manage_contacts: None,
            can_manage_hours: None,
            can_manage_appointments: None,
            can_manage_access: None,
            can_manage_geofence: None,
            can_export: None,
        };

        let cells = location_directory_cells(&location);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[0], "Dallas Cold Dock");
        assert_eq!(cells[1], "Warehouse");
        assert_eq!(cells[2], "active");
        assert_eq!(cells[3], "100 Cold Way");
        assert_eq!(cells[4], "Dallas");
        assert_eq!(cells[5], "TX");
        assert_eq!(cells[6], "75201");
        assert_eq!(cells[7], "America/Chicago");
        assert_eq!(cells[11], "Required");
        assert_eq!(cells[16], "4");
        assert_eq!(cells[18], "ops@saber.test");
    }

    #[test]
    fn location_selected_url_preserves_selected_state() {
        assert_eq!(
            location_selected_url("location 1"),
            "/locations?selected_id=location%201"
        );
    }

    #[test]
    fn location_filter_url_updates_one_filter_without_resetting_others() {
        assert_eq!(
            location_filter_url_with(
                "type=shipper&status=active&state=TX&owner=Ops&selected_id=loc-1",
                "owner",
                "Risk"
            ),
            "/locations?type=shipper&status=active&state=TX&selected_id=loc-1&owner=Risk"
        );
        assert_eq!(
            location_filter_url_with(
                "type=shipper&status=active&state=TX&owner=Ops&selected_id=loc-1",
                "status",
                ""
            ),
            "/locations?type=shipper&state=TX&owner=Ops&selected_id=loc-1"
        );
    }

    #[test]
    fn location_filters_match_required_type_status_state_flags_and_owner() {
        let location = LocationRow {
            id: "location-1".to_string(),
            name: "Dallas Cold Dock".to_string(),
            location_type: Some("shipper".to_string()),
            status: Some("blocked".to_string()),
            address: Some("100 Cold Way".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            updated_at: "2026-05-28T12:00:00Z".to_string(),
            timezone: Some("America/Chicago".to_string()),
            primary_contact: Some("Dock desk".to_string()),
            linked_customer: Some("Acme Foods".to_string()),
            linked_carrier: Some("Blue Line".to_string()),
            appointment_required: Some(true),
            hours_status: Some("Missing".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            geofence_status: Some("Missing".to_string()),
            last_load: Some("SBR-1001".to_string()),
            open_loads: Some(4),
            risk_flags: Some("missing geocode needs review".to_string()),
            owner: Some("ops@saber.test".to_string()),
            legal_name: None,
            geocode_state: None,
            geofence_radius: None,
            after_hours_contact: None,
            linked_customers: None,
            linked_carriers: None,
            notes: None,
            dispatch_instructions: None,
            restricted_instructions: None,
            precise_coordinates: None,
            audit_summary: None,
            open_task_count: None,
            tasks_route: None,
            can_update: None,
            can_manage_contacts: None,
            can_manage_hours: None,
            can_manage_appointments: None,
            can_manage_access: None,
            can_manage_geofence: None,
            can_export: None,
        };

        let filters = location_filters_from_query(
            "q=cold&type=shipper&status=blocked&state=TX&region=South&customer=Acme&carrier=Blue&appointment_required=required&missing_hours=true&missing_geocode=true&geofence_missing=true&blocked=true&needs_review=true&owner=ops&risk=geocode",
        );

        assert!(location_matches_filters(&location, &filters));
        assert_eq!(filters.q, "cold");
        assert_eq!(filters.risk, "geocode");
        assert!(!location_matches_filters(
            &location,
            &location_filters_from_query("owner=risk")
        ));
        assert!(!location_matches_filters(
            &location,
            &location_filters_from_query("q=phoenix")
        ));
        assert!(!location_matches_filters(
            &location,
            &location_filters_from_query("risk=detention")
        ));
    }

    #[test]
    fn location_list_route_forwards_filter_contract() {
        let route = location_list_route(&location_filters_from_query(
            "q=atl&type=receiver&status=active&state=GA&region=Southeast&customer=Acme&carrier=Blue&appointment_required=not_required&missing_hours=true&missing_geocode=true&geofence_missing=true&blocked=true&needs_review=true&owner=ops&risk=detention",
        ));

        assert!(route.contains("q=atl"));
        assert!(route.contains("limit=25"));
        assert!(route.contains("type=receiver"));
        assert!(route.contains("status=active"));
        assert!(route.contains("state=GA"));
        assert!(route.contains("region=Southeast"));
        assert!(route.contains("customer=Acme"));
        assert!(route.contains("carrier=Blue"));
        assert!(route.contains("appointment_required=not_required"));
        assert!(route.contains("missing_hours=true"));
        assert!(route.contains("missing_geocode=true"));
        assert!(route.contains("geofence_missing=true"));
        assert!(route.contains("blocked=true"));
        assert!(route.contains("needs_review=true"));
        assert!(route.contains("owner=ops"));
        assert!(!route.contains("risk=detention"));

        let short_search_route = location_list_route(&location_filters_from_query("q=a"));
        assert!(short_search_route.contains("q="));
        assert!(!short_search_route.contains("q=a"));
    }

    #[test]
    fn location_sort_rows_supports_stable_required_keys() {
        let mut rows = vec![
            LocationRow {
                id: "2".to_string(),
                name: "Beta Yard".to_string(),
                location_type: Some("yard".to_string()),
                status: Some("active".to_string()),
                address: Some("2 Yard Rd".to_string()),
                city: Some("Austin".to_string()),
                state: Some("TX".to_string()),
                postal_code: Some("78701".to_string()),
                country: "US".to_string(),
                updated_at: "2026-05-25T12:00:00Z".to_string(),
                timezone: Some("America/Chicago".to_string()),
                primary_contact: None,
                linked_customer: None,
                linked_carrier: None,
                appointment_required: Some(false),
                hours_status: Some("Current".to_string()),
                dock_restrictions: None,
                geofence_status: Some("Enabled".to_string()),
                last_load: Some("SBR-1002".to_string()),
                open_loads: Some(2),
                risk_flags: Some("Low".to_string()),
                owner: Some("z@saber.test".to_string()),
                legal_name: None,
                geocode_state: None,
                geofence_radius: None,
                after_hours_contact: None,
                linked_customers: None,
                linked_carriers: None,
                notes: None,
                dispatch_instructions: None,
                restricted_instructions: None,
                precise_coordinates: None,
                audit_summary: None,
                open_task_count: None,
                tasks_route: None,
                can_update: None,
                can_manage_contacts: None,
                can_manage_hours: None,
                can_manage_appointments: None,
                can_manage_access: None,
                can_manage_geofence: None,
                can_export: None,
            },
            LocationRow {
                id: "1".to_string(),
                name: "Acme Dock".to_string(),
                location_type: Some("shipper".to_string()),
                status: Some("blocked".to_string()),
                address: Some("1 Dock St".to_string()),
                city: Some("Dallas".to_string()),
                state: Some("TX".to_string()),
                postal_code: Some("75201".to_string()),
                country: "US".to_string(),
                updated_at: "2026-05-27T12:00:00Z".to_string(),
                timezone: Some("America/Chicago".to_string()),
                primary_contact: None,
                linked_customer: None,
                linked_carrier: None,
                appointment_required: Some(true),
                hours_status: Some("Missing".to_string()),
                dock_restrictions: None,
                geofence_status: Some("Missing".to_string()),
                last_load: Some("SBR-1009".to_string()),
                open_loads: Some(9),
                risk_flags: Some("High".to_string()),
                owner: Some("a@saber.test".to_string()),
                legal_name: None,
                geocode_state: None,
                geofence_radius: None,
                after_hours_contact: None,
                linked_customers: None,
                linked_carriers: None,
                notes: None,
                dispatch_instructions: None,
                restricted_instructions: None,
                precise_coordinates: None,
                audit_summary: None,
                open_task_count: None,
                tasks_route: None,
                can_update: None,
                can_manage_contacts: None,
                can_manage_hours: None,
                can_manage_appointments: None,
                can_manage_access: None,
                can_manage_geofence: None,
                can_export: None,
            },
        ];

        location_sort_rows(&mut rows, "open_loads_desc");
        assert_eq!(rows[0].id, "1");
        location_sort_rows(&mut rows, "owner_desc");
        assert_eq!(rows[0].id, "2");
        location_sort_rows(&mut rows, "updated_desc");
        assert_eq!(rows[0].id, "1");
    }

    #[test]
    fn location_pagination_bounds_cursor_and_preserves_selection() {
        let filters = location_filters_from_query("limit=999&cursor=75&selected_id=loc-1");

        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 75);
        assert_eq!(location_previous_cursor(&filters), 0);
        assert_eq!(location_next_cursor(&filters), 175);
        assert_eq!(
            location_pagination_url("status=active&selected_id=loc-1&cursor=75", 175),
            "/locations?status=active&selected_id=loc-1&cursor=175"
        );
    }

    #[test]
    fn location_list_route_forwards_sort_and_cursor_contract() {
        let route = location_list_route(&location_filters_from_query(
            "q=dallas&sort=updated_desc&limit=50&cursor=100&selected_id=loc-1",
        ));

        assert!(route.contains("q=dallas"));
        assert!(route.contains("sort=updated_desc"));
        assert!(route.contains("limit=50"));
        assert!(route.contains("cursor=100"));
        assert!(!route.contains("selected_id=loc-1"));
    }

    #[test]
    fn location_profile_rows_gate_restricted_fields_and_include_profile() {
        let location = location_profile_fixture();

        let restricted = location_profile_rows(&location, &[]);
        assert!(restricted.contains(&("Facility".to_string(), "Dallas Cold Dock".to_string())));
        assert!(restricted.contains(&("Legal/entity".to_string(), "Acme Cold LLC".to_string())));
        assert!(restricted.contains(&("Geocode".to_string(), "low confidence".to_string())));
        assert!(restricted.contains(&("Risk".to_string(), "Missing after-hours".to_string())));
        assert!(restricted.contains(&("Coordinates".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&(
            "Restricted instructions".to_string(),
            "Restricted".to_string()
        )));

        let allowed = location_profile_rows(
            &location,
            &[
                "locations.coordinates".to_string(),
                "locations.instructions".to_string(),
            ],
        );
        assert!(allowed.contains(&("Coordinates".to_string(), "32.7767,-96.7970".to_string())));
        assert!(allowed.contains(&(
            "Restricted instructions".to_string(),
            "Gate code in credential vault".to_string()
        )));
    }

    #[test]
    fn location_inspector_sections_cover_required_dense_sections() {
        let source = include_str!("locations.rs");
        let location = location_profile_fixture();
        let sections = location_inspector_sections(
            &location,
            &[
                LOCATION_PERMISSION_READ.to_string(),
                LOCATION_PERMISSION_UPDATE.to_string(),
                LOCATION_PERMISSION_CONTACT.to_string(),
                LOCATION_PERMISSION_HOURS.to_string(),
                LOCATION_PERMISSION_APPOINTMENT.to_string(),
                LOCATION_PERMISSION_ACCESS.to_string(),
                LOCATION_PERMISSION_GEOFENCE.to_string(),
                LOCATION_PERMISSION_RESTRICTED_INSTRUCTIONS.to_string(),
            ],
        );
        let titles = sections
            .iter()
            .map(|section| section.title)
            .collect::<Vec<_>>();

        assert_eq!(titles, LOCATION_INSPECTOR_SECTION_TITLES);
        assert!(source.contains("class=\"inspector-sections\""));
        assert!(source.contains("data-scroll-preserve=\"locations-inspector\""));
        assert!(source.contains("class=\"inspector-section\""));
        assert!(!source.contains("class=\"card inspector-section\""));

        for section in &sections {
            assert!(
                !section.rows.is_empty(),
                "inspector section should stay scannable: {}",
                section.title
            );
        }

        let contacts = sections
            .iter()
            .find(|section| section.title == "Contacts")
            .expect("contacts section");
        assert!(contacts
            .rows
            .contains(&("Primary".to_string(), "Dock desk".to_string())));
        assert!(contacts.links.iter().any(|(label, _)| label == "Contacts"));

        let geofence = sections
            .iter()
            .find(|section| section.title == "Geofence")
            .expect("geofence section");
        assert!(geofence
            .rows
            .contains(&("Coordinates".to_string(), "32.7767,-96.7970".to_string())));

        let tasks = sections
            .iter()
            .find(|section| section.title == "Tasks")
            .expect("tasks section");
        assert!(tasks
            .rows
            .contains(&("Open tasks".to_string(), "2".to_string())));

        let activity = sections
            .iter()
            .find(|section| section.title == "Activity")
            .expect("activity section");
        assert!(activity.rows.contains(&(
            "Restricted instructions".to_string(),
            "Gate code in credential vault".to_string()
        )));
    }

    #[test]
    fn location_inspector_sections_redact_sensitive_fields_without_permission() {
        let location = location_profile_fixture();
        let sections =
            location_inspector_sections(&location, &[LOCATION_PERMISSION_READ.to_string()]);

        let address = sections
            .iter()
            .find(|section| section.title == "Address")
            .expect("address section");
        assert!(address
            .rows
            .contains(&("Coordinates".to_string(), "Restricted".to_string())));

        let activity = sections
            .iter()
            .find(|section| section.title == "Activity")
            .expect("activity section");
        assert!(activity.rows.contains(&(
            "Restricted instructions".to_string(),
            "Restricted".to_string()
        )));
        assert!(!activity
            .links
            .iter()
            .any(|(label, _)| label == "Restricted"));
    }

    #[test]
    fn location_field_change_history_contract_renders_redacted_history_in_inspector() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "LocationFieldChangeHistoryRecord",
            "field_change_history: Vec<LocationFieldChangeHistoryRecord>",
            "title: \"Change History\"",
            "location_field_change_history_rows",
            "location_change_history_value",
            "No field-level location change history",
            "docs/locations-field-change-history.md",
            "scripts/locations-field-change-history-check.ps1",
            "location_change_history_query_failed",
            "GET /api/locations/:id",
            "PATCH /api/locations/:id",
        ] {
            assert!(
                source.contains(required),
                "missing Location field change history frontend term {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Location field change history route term {required}"
            );
        }

        let redacted = LocationFieldChangeHistoryRecord {
            field_name: "restricted_instructions".to_string(),
            previous_value: Some("Gate code 1234".to_string()),
            new_value: Some("Gate code 5678".to_string()),
            actor: Some("ops@saber.test".to_string()),
            timestamp: Some("2026-06-10T12:00:00Z".to_string()),
            route: Some("PUT /api/locations/:id/restricted-instructions".to_string()),
            reason: Some("security rotation".to_string()),
            value_redacted: true,
            correlation_id: Some("corr-location-change-1".to_string()),
            idempotency_key: Some("idem-location-change-1".to_string()),
        };
        let rows = location_field_change_history_rows(&[redacted]);
        assert_eq!(rows[0].0, "Restricted Instructions");
        assert!(rows[0].1.contains("Restricted -> Restricted"));
        assert!(!rows[0].1.contains("Gate code 1234"));
        assert!(!rows[0].1.contains("Gate code 5678"));
        assert_eq!(
            location_change_history_value(Some("visible"), false),
            "visible"
        );
        assert_eq!(location_change_history_value(None, false), "Empty");
        assert_eq!(
            location_change_history_value(Some("secret"), true),
            "Restricted"
        );
    }

    #[test]
    fn location_profile_links_cover_related_workflows() {
        let location = location_profile_fixture();
        let links = location_profile_links(
            &location,
            &[
                LOCATION_PERMISSION_READ.to_string(),
                LOCATION_PERMISSION_UPDATE.to_string(),
            ],
        );

        assert!(links.contains(&(
            "Loads".to_string(),
            "/loads?location=Dallas%20Cold%20Dock".to_string()
        )));
        assert!(links.contains(&(
            "Documents".to_string(),
            "/documents?location=Dallas%20Cold%20Dock".to_string()
        )));
        assert!(links.contains(&(
            "Tasks".to_string(),
            "/tasks?related_type=location&related=location-1".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/locations/location-1/audit".to_string()
        )));
        assert!(!links.iter().any(|(label, _)| label == "Contacts"));
    }

    #[test]
    fn location_permissions_gate_frontend_controls_and_workflow_links() {
        let source = include_str!("locations.rs");
        let location = location_profile_fixture();
        let restricted = vec![LOCATION_PERMISSION_READ.to_string()];
        let admin = vec![LOCATION_PERMISSION_ADMIN.to_string()];
        let full = vec![
            LOCATION_PERMISSION_READ.to_string(),
            LOCATION_PERMISSION_CREATE.to_string(),
            LOCATION_PERMISSION_UPDATE.to_string(),
            LOCATION_PERMISSION_CONTACT.to_string(),
            LOCATION_PERMISSION_HOURS.to_string(),
            LOCATION_PERMISSION_APPOINTMENT.to_string(),
            LOCATION_PERMISSION_ACCESS.to_string(),
            LOCATION_PERMISSION_GEOFENCE.to_string(),
            LOCATION_PERMISSION_RESTRICTED_INSTRUCTIONS.to_string(),
            LOCATION_PERMISSION_EXPORT.to_string(),
            LOCATION_PERMISSION_MERGE.to_string(),
            LOCATION_PERMISSION_ARCHIVE.to_string(),
        ];

        for expected in [
            "LOCATION_PERMISSION_READ",
            "LOCATION_PERMISSION_CREATE",
            "LOCATION_PERMISSION_UPDATE",
            "LOCATION_PERMISSION_CONTACT",
            "LOCATION_PERMISSION_HOURS",
            "LOCATION_PERMISSION_APPOINTMENT",
            "LOCATION_PERMISSION_ACCESS",
            "LOCATION_PERMISSION_GEOFENCE",
            "LOCATION_PERMISSION_RESTRICTED_INSTRUCTIONS",
            "LOCATION_PERMISSION_EXPORT",
            "LOCATION_PERMISSION_MERGE",
            "LOCATION_PERMISSION_ARCHIVE",
            "LOCATION_PERMISSION_ADMIN",
            "location_can_read",
            "location_can_create",
            "location_can_export",
            "location_tab_allowed",
            "location_export_route",
            "disabled=move || !location_can_read(&permissions.get())",
            "disabled=move || !location_can_export(&permissions.get())",
            "disabled=move || !location_can_create(&permissions.get())",
        ] {
            assert!(
                source.contains(expected),
                "missing location frontend permission contract {expected}"
            );
        }

        assert!(location_can_read(&restricted));
        assert!(!location_can_create(&restricted));
        assert!(!location_can_export(&restricted));
        assert!(location_can_create(&admin));
        assert!(location_can_export(&admin));
        assert!(location_tab_allowed("Directory", &restricted));
        assert!(!location_tab_allowed("Import", &restricted));
        assert!(location_tab_allowed("Import", &full));

        let full_links = location_profile_links(&location, &full);
        for expected in [
            "Contacts",
            "Hours",
            "Appointments",
            "Access",
            "Geofence",
            "Restricted",
            "Merge",
            "Archive",
        ] {
            assert!(
                full_links.iter().any(|(label, _)| label == expected),
                "missing permitted workflow link {expected}"
            );
        }

        let route = location_export_route(&location_filters_from_query(
            "q=dallas&type=warehouse&status=active&state=TX&owner=Ops&limit=50&customer=Acme&risk=detention",
        ));
        assert!(route.starts_with("/api/locations/export?"));
        assert!(route.contains("q=dallas"));
        assert!(route.contains("location_type=warehouse"));
        assert!(route.contains("status=active"));
        assert!(route.contains("state=TX"));
        assert!(route.contains("owner=Ops"));
        assert!(route.contains("limit=50"));
        assert!(!route.contains("customer=Acme"));
        assert!(!route.contains("risk=detention"));
    }

    #[test]
    fn selected_location_row_preserves_url_selection_without_placeholder() {
        let rows = vec![location_profile_fixture()];

        assert_eq!(
            selected_location_row(&rows, "location-1").map(|row| row.id),
            Some("location-1".to_string())
        );
        assert!(selected_location_row(&rows, "missing").is_none());
    }

    #[test]
    fn location_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Location"), "Location not found");
        assert_eq!(
            detail_error_message(500, "Location"),
            "Location unavailable"
        );
    }

    #[test]
    fn location_error_messages_are_terse_correlated_and_redacted() {
        let api_error = LocationApiError {
            error: "location_detail_query_failed".to_string(),
            message: Some("Service unavailable.".to_string()),
            correlation_id: Some("corr-123".to_string()),
            retryable: Some(false),
        };
        let secret_error = LocationApiError {
            error: "location_query_failed".to_string(),
            message: Some("Service unavailable.".to_string()),
            correlation_id: Some("secret-token-value".to_string()),
            retryable: Some(false),
        };

        assert_eq!(
            detail_error_message_with_api_error(500, "Location", Some(&api_error)),
            "Location unavailable Ref corr-123"
        );
        assert_eq!(
            location_list_error_message(500, Some(&api_error)),
            "Locations unavailable. Ref corr-123"
        );
        assert_eq!(
            location_list_error_message(403, Some(&api_error)),
            "Location access denied. Ref corr-123"
        );
        assert_eq!(
            location_list_error_message(500, Some(&secret_error)),
            "Locations unavailable."
        );
        assert!(!location_safe_error_reference("password-reset-1"));
        assert!(!location_safe_error_reference("authorization-header"));
        assert!(location_safe_error_reference("ops-correlation-1"));
    }

    #[test]
    fn location_validation_errors_use_stable_operator_messages() {
        let required = [
            (
                "missing_location_facility_name",
                "Location name is required.",
            ),
            ("invalid_location_type", "Choose a supported location type."),
            (
                "invalid_location_status",
                "Choose a supported location status.",
            ),
            (
                "invalid_location_address",
                "Enter a complete supported address.",
            ),
            (
                "invalid_location_timezone",
                "Choose a supported location timezone.",
            ),
            ("duplicate_location", "A matching location already exists."),
            (
                "invalid_location_contact",
                "Enter a reachable location contact.",
            ),
            (
                "invalid_location_hours_payload",
                "Enter valid location hours.",
            ),
            (
                "invalid_location_appointment_rule_payload",
                "Enter valid appointment rules.",
            ),
            (
                "invalid_location_access_rules_payload",
                "Enter valid access rules.",
            ),
            ("invalid_location_geofence", "Enter a valid geofence."),
            (
                "location_blocked",
                "This location is blocked for operational use.",
            ),
            ("forbidden", "Location access denied."),
            (
                "location_cross_company_forbidden",
                "The requested location is unavailable.",
            ),
        ];

        for (code, message) in required {
            assert_eq!(location_validation_error_message(code), Some(message));
        }
        assert_eq!(location_validation_error_message("sql_failed"), None);

        let error = LocationApiError {
            error: "invalid_location_type".to_string(),
            message: None,
            correlation_id: Some("corr-123".to_string()),
            retryable: Some(false),
        };
        assert_eq!(
            detail_error_message_with_api_error(400, "Location", Some(&error)),
            "Choose a supported location type. Ref corr-123"
        );
        assert_eq!(
            location_list_error_message(400, Some(&error)),
            "Choose a supported location type. Ref corr-123"
        );
    }

    fn location_profile_fixture() -> LocationRow {
        LocationRow {
            id: "location-1".to_string(),
            name: "Dallas Cold Dock".to_string(),
            location_type: Some("shipper".to_string()),
            status: Some("active".to_string()),
            address: Some("100 Cold Way".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            updated_at: "2026-05-28T12:00:00Z".to_string(),
            timezone: Some("America/Chicago".to_string()),
            primary_contact: Some("Dock desk".to_string()),
            linked_customer: Some("Acme Foods".to_string()),
            linked_carrier: Some("Blue Line".to_string()),
            appointment_required: Some(true),
            hours_status: Some("Current".to_string()),
            dock_restrictions: Some("53 ft only".to_string()),
            geofence_status: Some("Enabled".to_string()),
            last_load: Some("SBR-1001".to_string()),
            open_loads: Some(4),
            risk_flags: Some("Missing after-hours".to_string()),
            owner: Some("ops@saber.test".to_string()),
            legal_name: Some("Acme Cold LLC".to_string()),
            geocode_state: Some("low confidence".to_string()),
            geofence_radius: Some("500m".to_string()),
            after_hours_contact: Some("Guard desk".to_string()),
            linked_customers: Some("Acme Foods, Beta Grocery".to_string()),
            linked_carriers: Some("Blue Line, Roadrunner".to_string()),
            notes: Some("Confirm freezer dock before arrival".to_string()),
            dispatch_instructions: Some("Call dock desk at arrival".to_string()),
            restricted_instructions: Some("Gate code in credential vault".to_string()),
            precise_coordinates: Some("32.7767,-96.7970".to_string()),
            audit_summary: Some("Updated by ops".to_string()),
            open_task_count: Some(2),
            tasks_route: Some("/api/locations/location-1/tasks".to_string()),
            can_update: Some(true),
            can_manage_contacts: Some(true),
            can_manage_hours: Some(true),
            can_manage_appointments: Some(true),
            can_manage_access: Some(true),
            can_manage_geofence: Some(true),
            can_export: Some(true),
        }
    }
}
